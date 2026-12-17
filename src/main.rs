#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
use execution::{Execution, LockObservation, Outcome, ResolutionReason, UnknownOutcome};
use rusqlite::{
    params, Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior,
};
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use uuid::Uuid;
mod execution;
mod integrity;
mod lock;
mod runner;
mod task_contract;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[arg(long, default_value = ".")]
    project: PathBuf,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    Init {
        name: String,
        /// Create a format-2 journal in a new synthetic project.
        #[arg(long)]
        synthetic_format_2: bool,
    },
    Status,
    Start {
        task: String,
        next: String,
    },
    Checkpoint {
        note: String,
        next: String,
    },
    Park,
    Resume,
    Verify,
    /// Validate the local journal without changing it or running project commands.
    Audit,
    Export,
    Packet {
        #[command(flatten)]
        selection: task_contract::Selection,
        #[arg(long, requires = "task_contract")]
        readiness: bool,
    },
    /// Observe task prerequisites and completion gaps without executing task checks.
    Readiness {
        #[command(flatten)]
        selection: task_contract::Selection,
    },
    /// Render current documentation or compare an existing local projection.
    Docs {
        #[arg(long)]
        check: Option<PathBuf>,
        #[command(flatten)]
        selection: task_contract::Selection,
        #[arg(long, requires = "task_contract")]
        readiness: bool,
    },
    RunCheck {
        #[arg(long)]
        approve: bool,
    },
    /// Run a selected contract's fixed check in a synthetic format-2 journal.
    RunTaskCheck {
        #[command(flatten)]
        selection: task_contract::Selection,
        #[arg(long)]
        check_id: String,
        #[arg(long)]
        approve: bool,
    },
    /// Close a pending format-2 execution intent as outcome unknown. Never infers
    /// an outcome and never reruns the check.
    ResolveIntent {
        /// Full ID of the pending intent, exactly as audit or packet reports it.
        #[arg(long)]
        intent_id: String,
        #[arg(long, value_enum)]
        reason: ResolutionReason,
        /// Operator note recorded with the resolution.
        #[arg(long)]
        note: String,
        /// Confirm that no run of this intent is active on any host.
        #[arg(long)]
        confirm_no_active_run: bool,
        #[arg(long)]
        approve: bool,
    },
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Revision {
    commit: String,
    dirty: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Event {
    schema: u32,
    id: String,
    kind: String,
    note: String,
    next: String,
    revision: Revision,
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    execution: Option<Execution>,
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    chain: Option<integrity::Chain>,
}

impl Event {
    fn decode(payload: &str) -> serde_json::Result<Self> {
        let mut event: Self = serde_json::from_str(payload)?;
        // Format 1 treated these as unknown fields. Decode them only for format 2.
        if event.schema == 2 {
            #[derive(Deserialize)]
            struct Format2Fields {
                execution: Option<Execution>,
                chain: Option<integrity::Chain>,
            }
            let fields = serde_json::from_str::<Format2Fields>(payload)?;
            event.execution = fields.execution;
            event.chain = fields.chain;
        }
        Ok(event)
    }
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .output()?;
    if !output.status.success() {
        return Err(format!("git {:?} failed", args).into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn revision(root: &Path) -> Result<Revision> {
    Ok(Revision {
        commit: git(root, &["rev-parse", "--verify", "HEAD"])?,
        dirty: !git(
            root,
            &[
                "status",
                "--porcelain",
                "--untracked-files=normal",
                "--",
                ".",
                ":(exclude).handoff",
            ],
        )?
        .is_empty(),
    })
}

fn journal(root: &Path, create: bool, read_only: bool) -> Result<Connection> {
    let dir = root.join(".handoff");
    if create {
        fs::create_dir(&dir)?;
    }
    if fs::symlink_metadata(&dir)?.file_type().is_symlink() {
        return Err("journal directory must not be a symlink".into());
    }
    let path = dir.join("journal.sqlite3");
    if path.exists() && fs::symlink_metadata(&path)?.file_type().is_symlink() {
        return Err("journal must not be a symlink".into());
    }
    let flags = if read_only {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    } else {
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | if create {
                OpenFlags::SQLITE_OPEN_CREATE
            } else {
                OpenFlags::empty()
            }
    };
    let conn = Connection::open_with_flags(path, flags)?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    if !create {
        journal_version(&conn)?;
    }
    Ok(conn)
}

fn journal_version(conn: &Connection) -> Result<u32> {
    match conn.query_row("PRAGMA user_version", [], |r| r.get(0))? {
        version @ (1 | 2) => Ok(version),
        _ => Err("unsupported journal schema".into()),
    }
}

fn latest(conn: &Connection) -> Result<Event> {
    let payload: String = conn.query_row("SELECT payload FROM events WHERE json_extract(payload, '$.kind') IN ('init', 'start', 'checkpoint', 'park', 'resume') ORDER BY seq DESC LIMIT 1", [], |r| r.get(0))?;
    Ok(Event::decode(&payload)?)
}

// Lifecycle observations never reconcile source state. Replay the explicit
// checkpoint anchor, including for schema-1 histories written by older CLIs.
fn source_checkpoint(conn: &Connection) -> Result<Event> {
    let payload: String = conn.query_row("SELECT payload FROM events WHERE json_extract(payload, '$.kind') IN ('init', 'checkpoint') ORDER BY seq DESC LIMIT 1", [], |r| r.get(0))?;
    Ok(Event::decode(&payload)?)
}

fn append(
    tx: &Transaction<'_>,
    kind: &str,
    note: String,
    next: String,
    rev: Revision,
) -> Result<()> {
    insert_event(
        tx,
        Event {
            schema: journal_version(tx)?,
            id: Uuid::new_v4().to_string(),
            kind: kind.into(),
            note,
            next,
            revision: rev,
            execution: None,
            chain: None,
        },
    )
}

// Activate the guard and link to the stored predecessor in the same write
// transaction as the append. A failed append rolls back the guard too.
fn insert_event(tx: &Transaction<'_>, mut event: Event) -> Result<()> {
    if event.schema == 2 {
        integrity::install_writer_guard(tx)?;
        let previous: Option<String> = tx
            .query_row(
                "SELECT payload FROM events ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .optional()?;
        event.chain = Some(integrity::link(previous.as_deref()));
    }
    tx.execute(
        "INSERT INTO events (id, payload) VALUES (?1, ?2)",
        params![event.id, serde_json::to_string(&event)?],
    )?;
    Ok(())
}

struct Audit {
    count: usize,
    pending: Option<String>,
    legacy_intent_pending: bool,
    resolved: usize,
    integrity: Option<integrity::Summary>,
    writer_guard_installed: bool,
}

const MAX_NOTE: usize = 4096;

// Structural consistency only: this does not authenticate history or prove factual claims.
fn audit(conn: &Connection) -> Result<Audit> {
    let version = journal_version(conn)?;
    let check: String = conn.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
    if check != "ok" {
        return Err("SQLite quick_check failed".into());
    }
    let mut stmt = conn.prepare("SELECT seq, id, payload FROM events ORDER BY seq")?;
    let mut rows = stmt.query([])?;
    let mut count = 0;
    let mut parked = false;
    let mut anchor = None;
    let mut pending = None;
    let mut chain = integrity::Verifier::default();
    let mut resolved = 0;
    while let Some(row) = rows.next()? {
        let seq: i64 = row.get(0)?;
        let id: String = row.get(1)?;
        let payload: String = row.get(2)?;
        let event = Event::decode(&payload).map_err(|_| format!("event {seq}: invalid payload"))?;
        let invalid = |reason: &str| -> Box<dyn Error> { format!("event {seq}: {reason}").into() };
        if event.schema != version || event.id != id || Uuid::parse_str(&id).is_err() {
            return Err(invalid("invalid schema or event ID"));
        }
        if version == 2 {
            chain
                .observe(seq, &payload, event.chain.as_ref())
                .map_err(invalid)?;
        }
        let hash = &event.revision.commit;
        if !matches!(hash.len(), 40 | 64) || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(invalid("invalid commit identifier"));
        }
        if count == 0 && event.kind != "init" {
            return Err(invalid("missing initial event"));
        }
        match (version, event.kind.as_str(), event.execution) {
            (2, "execution_intent", Some(Execution::Intent { check, .. }))
                if !parked && pending.is_none() =>
            {
                task_contract::uuid(&id).map_err(|_| invalid("invalid execution intent ID"))?;
                execution::validate_intent(&check, &event.revision, anchor.as_ref())
                    .map_err(|_| invalid("invalid execution intent association"))?;
                pending = Some((id, event.revision.commit.len(), event.chain.is_none()));
                count += 1;
                continue;
            }
            (2, "execution_result", Some(Execution::Result { intent_id, .. }))
                if pending.as_ref().is_some_and(|(id, hash_len, _)| {
                    id == &intent_id && *hash_len == event.revision.commit.len()
                }) =>
            {
                task_contract::uuid(&id).map_err(|_| invalid("invalid execution result ID"))?;
                task_contract::commit_id(&event.revision.commit)
                    .map_err(|_| invalid("invalid observed revision"))?;
                pending = None;
                count += 1;
                continue;
            }
            (
                2,
                "execution_resolution",
                Some(Execution::Resolution {
                    intent_id,
                    operator_confirmed_no_active_run: true,
                    ..
                }),
            ) if !parked
                && pending.as_ref().is_some_and(|(id, hash_len, _)| {
                    id == &intent_id && *hash_len == event.revision.commit.len()
                }) =>
            {
                task_contract::uuid(&id).map_err(|_| invalid("invalid execution resolution ID"))?;
                task_contract::commit_id(&event.revision.commit)
                    .map_err(|_| invalid("invalid observed revision"))?;
                if event.note.trim().is_empty() || event.note.len() > MAX_NOTE {
                    return Err(invalid("invalid resolution note"));
                }
                pending = None;
                resolved += 1;
                count += 1;
                continue;
            }
            (_, "execution_intent" | "execution_result" | "execution_resolution", _)
            | (_, _, Some(_)) => {
                return Err(invalid("invalid execution record or transition"));
            }
            _ => {}
        }
        match event.kind.as_str() {
            "init" if count == 0 => {}
            "start" | "checkpoint" if !parked => {
                if event.note.trim().is_empty() || event.next.trim().is_empty() {
                    return Err(invalid("missing task/note or next action"));
                }
            }
            "park" if !parked => parked = true,
            "resume" if parked => parked = false,
            "check_evidence" if version == 1 => {
                let record: serde_json::Value = serde_json::from_str(&event.note)
                    .map_err(|_| invalid("invalid check evidence"))?;
                let result = &record["result"];
                let success = result["success"].as_bool();
                let unchanged = record["revision_unchanged"].as_bool();
                let exit = &result["exit_code"];
                if result["recipe"].as_str() != Some("cargo test --offline --locked")
                    || result["started_unix"].as_u64().is_none()
                    || result["elapsed_ms"].as_u64().is_none()
                    || success.is_none()
                    || unchanged.is_none()
                    || !(result.get("exit_code").is_some()
                        && (exit.is_null() || exit.as_i64().is_some()))
                    || success != Some(exit.as_i64() == Some(0))
                {
                    return Err(invalid("inconsistent check evidence"));
                }
            }
            _ => {
                return Err(invalid(
                    "unknown event kind or invalid lifecycle transition",
                ))
            }
        }
        if matches!(event.kind.as_str(), "init" | "checkpoint") {
            anchor = Some(event.revision);
        }
        count += 1;
    }
    if count == 0 {
        return Err("empty journal".into());
    }
    Ok(Audit {
        count,
        legacy_intent_pending: pending.as_ref().is_some_and(|(_, _, legacy)| *legacy),
        pending: pending.map(|(id, _, _)| id),
        resolved,
        integrity: if version == 2 { chain.finish() } else { None },
        writer_guard_installed: version == 2 && integrity::writer_guard_installed(conn)?,
    })
}

// Single snapshot projection for machine and human views.
fn packet(conn: &Connection, rev: &Revision, audit: &Audit) -> Result<serde_json::Value> {
    let mut stmt = conn.prepare("SELECT seq, created, payload FROM events ORDER BY seq")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    let mut project = None;
    let mut task = None;
    let mut evidence = Vec::new();
    let mut executions: Vec<serde_json::Value> = Vec::new();
    for row in rows {
        let (seq, created, payload) = row?;
        let event = Event::decode(&payload)?;
        if let Some(execution) = &event.execution {
            project_execution(&mut executions, seq, &created, &event, execution, rev)?;
            continue;
        }
        match event.kind.as_str() {
            "init" => project = Some(event.note.clone()),
            "start" => task = Some(event.note.clone()),
            "check_evidence" => {
                let record: serde_json::Value = serde_json::from_str(&event.note)?;
                let current_revision =
                    !rev.dirty && !event.revision.dirty && event.revision.commit == rev.commit;
                let effective_success = record["result"]["success"].as_bool() == Some(true)
                    && record["revision_unchanged"].as_bool() == Some(true);
                evidence.push(serde_json::json!({"seq":seq,"created":created,"commit":event.revision.commit,"record":record,"matches_observed_revision":current_revision,"effective_success":effective_success}));
            }
            _ => {}
        }
    }
    let last = latest(conn)?;
    let source = source_checkpoint(conn)?;
    let mut blockers = Vec::new();
    if rev.commit != source.revision.commit {
        blockers.push("revision changed");
    }
    if rev.dirty || source.revision.dirty {
        blockers.push("dirty worktree; WIP recovery unavailable");
    }
    if last.kind == "park" {
        blockers.push("project parked");
    }
    if last.next.trim().is_empty() {
        blockers.push("no next action recorded");
    }
    if audit.pending.is_some() {
        blockers.push("execution intent has no result; outcome unknown");
    }
    evidence.reverse();
    evidence.truncate(5);
    let mut state = serde_json::json!({
        "schema": 1, "project": project, "task": task,
        "checkpoint": last, "source_checkpoint": source, "observed_revision": rev,
        "blockers": blockers, "recent_test_evidence": evidence,
        "execution_readiness": "not_fully_verified",
        "authorization": "Recorded next action is advisory; verify permission before execution.",
        "limitations": ["No source or WIP restoration", "No tool or permission preflight", "No external model access verification"]
    });
    if last.schema == 2 {
        state["pending_execution_intent"] = serde_json::json!(audit.pending);
        executions.reverse();
        executions.truncate(5);
        state["execution_evidence"] = serde_json::Value::Array(executions);
    }
    if let Some(summary) = &audit.integrity {
        state["journal_integrity"] = serde_json::json!({
            "summary": summary,
            "writer_guard_installed": audit.writer_guard_installed,
            "scope": "Tamper evidence for stored events before the head. Not authentication; truncation or a rewritten head is detectable only against an externally recorded head digest.",
        });
    }
    Ok(state)
}

// Format-2 execution records, one entry per intent. Observations only: a result
// never establishes task completion, and a pending intent has an unknown outcome.
fn project_execution(
    entries: &mut Vec<serde_json::Value>,
    seq: i64,
    created: &str,
    event: &Event,
    execution: &Execution,
    observed: &Revision,
) -> Result<()> {
    match execution {
        Execution::Intent { check, toolchain } => entries.push(serde_json::json!({
            "intent_id": event.id, "intent_seq": seq, "created": created,
            "check": check, "toolchain": toolchain, "intent_revision": event.revision,
            "matches_observed_revision": !observed.dirty && event.revision.commit == observed.commit,
            "state": "pending", "outcome": "unknown",
        })),
        Execution::Result {
            intent_id,
            started_unix,
            elapsed_ms,
            outcome,
        } => {
            let entry = entries
                .iter_mut()
                .rev()
                .find(|e| e["intent_id"] == *intent_id)
                .ok_or("execution result without intent")?;
            let source_unchanged = !event.revision.dirty
                && serde_json::to_value(&event.revision)? == entry["intent_revision"];
            let exit_zero = matches!(outcome, Outcome::Exited { code: 0 });
            entry["state"] = "result".into();
            entry["outcome"] = serde_json::to_value(outcome)?;
            entry["result_seq"] = seq.into();
            entry["started_unix"] = (*started_unix).into();
            entry["elapsed_ms"] = (*elapsed_ms).into();
            entry["result_revision"] = serde_json::to_value(&event.revision)?;
            entry["source_unchanged"] = source_unchanged.into();
            entry["effective_success"] = (exit_zero && source_unchanged).into();
        }
        Execution::Resolution { intent_id, reason, .. } => {
            let entry = entries
                .iter_mut()
                .rev()
                .find(|e| e["intent_id"] == *intent_id)
                .ok_or("execution resolution without intent")?;
            entry["state"] = "resolved_unknown".into();
            entry["resolution"] = serde_json::json!({
                "seq": seq, "created": created, "reason": reason,
                "note": event.note, "revision": event.revision,
                "meaning": "operator closed the intent; outcome remains unknown and is not test evidence",
            });
        }
    }
    Ok(())
}

fn render_docs(state: &serde_json::Value) -> Result<String> {
    // Indented code blocks keep free-form journal strings inert in Markdown.
    let mut out = String::from("# Living Handoff — current state\n\nGenerated from the local journal; do not edit. Private by default.\n\n");
    let mut sections = vec![
        ("Project", "project"),
        ("Task", "task"),
        ("Checkpoint", "checkpoint"),
        ("Source reconciliation checkpoint", "source_checkpoint"),
        ("Observed source revision", "observed_revision"),
        ("Blockers", "blockers"),
        ("Recent test evidence", "recent_test_evidence"),
        ("Execution readiness", "execution_readiness"),
        ("Authorization", "authorization"),
        ("Limitations", "limitations"),
    ];
    if state.get("selected_task_context").is_some() {
        sections.push((
            "Selected task context (not a journal binding)",
            "selected_task_context",
        ));
    }
    if state.get("task_readiness").is_some() {
        sections.push(("Read-only task readiness", "task_readiness"));
    }
    if state.get("pending_execution_intent").is_some() {
        sections.push(("Pending execution intent", "pending_execution_intent"));
    }
    if state.get("execution_evidence").is_some() {
        sections.push(("Execution evidence (format 2)", "execution_evidence"));
    }
    if state.get("journal_integrity").is_some() {
        sections.push(("Journal integrity (format 2)", "journal_integrity"));
    }
    for (label, key) in sections {
        out.push_str(&format!("## {label}\n\n"));
        for line in serde_json::to_string_pretty(&state[key])?.lines() {
            out.push_str("    ");
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    Ok(out)
}

fn packet_with_task(
    conn: &Connection,
    rev: &Revision,
    root: &Path,
    selection: &task_contract::Selection,
    readiness: bool,
) -> Result<serde_json::Value> {
    let mut state = packet(conn, rev, &audit(conn)?)?;
    if let Some(context) = selection.context(root, &rev.commit)? {
        if readiness {
            state["task_readiness"] = task_contract::assess(root, &state, &context)?;
        }
        state["selected_task_context"] = context;
    } else if readiness {
        return Err("readiness requires --task-contract and --contract-commit".into());
    }
    Ok(state)
}

fn run(cli: Cli) -> Result<()> {
    let root = cli.project.canonicalize()?;
    let git_root = PathBuf::from(git(&root, &["rev-parse", "--show-toplevel"])?).canonicalize()?;
    if root != git_root {
        return Err("select the Git repository root with --project".into());
    }
    let rev = revision(&root)?;
    if let Action::Init {
        name,
        synthetic_format_2,
    } = &cli.command
    {
        let version = if *synthetic_format_2 { 2 } else { 1 };
        let mut conn = journal(&root, true, false)?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(
            "CREATE TABLE events (
                seq INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE,
                created TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
                payload TEXT NOT NULL
            );",
        )?;
        tx.pragma_update(None, "user_version", version)?;
        append(&tx, "init", name.clone(), String::new(), rev)?;
        tx.commit()?;
        println!("Journal initialized");
        return Ok(());
    }
    let read_only = matches!(
        &cli.command,
        Action::Status
            | Action::Export
            | Action::Packet { .. }
            | Action::Readiness { .. }
            | Action::Verify
            | Action::Audit
            | Action::Docs { .. }
    );
    let mut conn = journal(&root, false, read_only)?;
    match cli.command {
        Action::Audit => {
            let snapshot = conn.transaction()?;
            let Audit {
                count,
                pending,
                resolved,
                integrity,
                writer_guard_installed,
                ..
            } = audit(&snapshot)?;
            println!("Journal structural validation passed: {count} events; authenticity and execution readiness not verified");
            if let Some(summary) = integrity {
                if writer_guard_installed {
                    println!("Format-2 writer guard installed");
                } else {
                    println!("Format-2 writer guard absent; legacy appends are not blocked");
                }
                match summary.chained_from_seq {
                    Some(seq) => println!(
                        "Integrity chain ({}) verified from event {seq}; head {}",
                        summary.algorithm, summary.head_digest
                    ),
                    None => println!(
                        "Integrity chain not present; legacy format-2 events are unchained"
                    ),
                }
                if summary.unchained_legacy_events > 0 {
                    println!(
                        "{} legacy unchained event(s) precede the chain; edits to them are not detectable",
                        summary.unchained_legacy_events
                    );
                }
            }
            if resolved > 0 {
                println!(
                    "{resolved} execution intent(s) resolved by an operator with outcome unknown"
                );
            }
            if let Some(id) = pending {
                println!("Pending execution intent {id}; outcome unknown");
            }
        }
        Action::Status => {
            let conn = conn.transaction()?;
            audit(&conn)?;
            println!("{}", serde_json::to_string_pretty(&latest(&conn)?)?);
        }
        Action::Export => {
            let conn = conn.transaction()?;
            audit(&conn)?;
            let mut stmt = conn.prepare("SELECT seq, created, payload FROM events ORDER BY seq")?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?;
            let mut events = Vec::new();
            for row in rows {
                let (seq, created, payload) = row?;
                events.push(serde_json::json!({"seq":seq,"created":created,"event":Event::decode(&payload)?}));
            }
            println!("{}", serde_json::to_string_pretty(&events)?);
        }
        Action::RunCheck { approve } => {
            if !approve {
                return Err("explicit --approve required for local code execution".into());
            }
            if journal_version(&conn)? != 1 {
                return Err(
                    "select a contract check with run-task-check for format-2 journals".into(),
                );
            }
            audit(&conn)?;
            let last = latest(&conn)?;
            if last.kind == "park" {
                return Err("project parked".into());
            }
            let source = source_checkpoint(&conn)?;
            if rev.dirty || source.revision.dirty || source.revision.commit != rev.commit {
                return Err("clean, checkpointed revision required".into());
            }
            let result = runner::check(&root)?;
            let after = revision(&root)?;
            let valid = !after.dirty && after.commit == rev.commit;
            let success = result.success && valid;
            let note = serde_json::to_string(
                &serde_json::json!({"result":result,"revision_unchanged":valid}),
            )?;
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            audit(&tx)?;
            append(&tx, "check_evidence", note, String::new(), rev)?;
            tx.commit()?;
            println!("Check evidence recorded locally; success: {success}");
            if !success {
                return Err("check failed or source changed".into());
            }
        }
        Action::RunTaskCheck {
            selection,
            check_id,
            approve,
        } => {
            if !approve {
                return Err("explicit --approve required for local code execution".into());
            }
            if journal_version(&conn)? != 2 {
                return Err("run-task-check requires a synthetic format-2 journal".into());
            }
            run_task_check(&mut conn, &root, &selection, check_id)?;
        }
        Action::ResolveIntent {
            intent_id,
            reason,
            note,
            confirm_no_active_run,
            approve,
        } => {
            if !approve {
                return Err("explicit --approve required to record a resolution".into());
            }
            if !confirm_no_active_run {
                return Err("--confirm-no-active-run required: confirm no run of this intent is active on any host".into());
            }
            if journal_version(&conn)? != 2 {
                return Err("resolve-intent requires a synthetic format-2 journal".into());
            }
            if note.trim().is_empty() || note.len() > MAX_NOTE {
                return Err("a non-empty resolution note of at most 4096 bytes is required".into());
            }
            resolve_intent(&mut conn, &root, intent_id, reason, note)?;
        }
        Action::Packet {
            selection,
            readiness,
        } => {
            let conn = conn.transaction()?;
            println!(
                "{}",
                serde_json::to_string_pretty(&packet_with_task(
                    &conn, &rev, &root, &selection, readiness
                )?)?
            );
        }
        Action::Readiness { selection } => {
            let conn = conn.transaction()?;
            println!(
                "{}",
                serde_json::to_string_pretty(&packet_with_task(
                    &conn, &rev, &root, &selection, true
                )?)?
            );
        }
        Action::Docs {
            check,
            selection,
            readiness,
        } => {
            let conn = conn.transaction()?;
            let rendered = render_docs(&packet_with_task(
                &conn, &rev, &root, &selection, readiness,
            )?)?;
            if let Some(path) = check {
                if fs::read(path)? != rendered.as_bytes() {
                    return Err(
                        "documentation projection is stale or modified; regenerate explicitly"
                            .into(),
                    );
                }
                println!("Documentation projection matches current journal and observed source");
            } else {
                print!("{rendered}");
            }
        }
        Action::Verify => {
            let conn = conn.transaction()?;
            let audit = audit(&conn)?;
            let last = latest(&conn)?;
            let source = source_checkpoint(&conn)?;
            let mut blockers = Vec::new();
            if source.revision.commit != rev.commit {
                blockers.push("revision changed");
            }
            if source.revision.dirty || rev.dirty {
                blockers.push("working tree dirty; WIP recovery not implemented");
            }
            if last.kind == "park" {
                blockers.push("project parked");
            }
            if last.next.trim().is_empty() {
                blockers.push("no next action recorded");
            }
            if audit.pending.is_some() {
                blockers.push("execution intent has no result; outcome unknown");
            }
            if !blockers.is_empty() {
                return Err(blockers.join("; ").into());
            }
            println!(
                "Basic revision check passed; full execution readiness is not yet implemented"
            );
        }
        action => {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let state = audit(&tx)?;
            // An unchained journal can still accept its legacy writer's result.
            // Starting a chain now would make that result impossible to append.
            if state.legacy_intent_pending
                && state
                    .integrity
                    .is_some_and(|summary| summary.chained_from_seq.is_none())
            {
                return Err("legacy execution intent is pending; let the original writer finish or explicitly resolve the intent before upgrading".into());
            }
            let last = latest(&tx)?;
            match action {
                Action::Start { task, next } => {
                    if last.kind == "park" {
                        return Err("resume parked project first".into());
                    }
                    if task.trim().is_empty() || next.trim().is_empty() {
                        return Err("task and next action required".into());
                    }
                    append(&tx, "start", task, next, rev)?;
                }
                Action::Checkpoint { note, next } => {
                    if last.kind == "park" {
                        return Err("resume parked project first".into());
                    }
                    if note.trim().is_empty() || next.trim().is_empty() {
                        return Err("note and next action required".into());
                    }
                    append(&tx, "checkpoint", note, next, rev)?;
                }
                Action::Park => {
                    if last.kind == "park" {
                        return Err("already parked".into());
                    }
                    append(&tx, "park", last.note, last.next, rev)?;
                }
                Action::Resume => {
                    if last.kind != "park" {
                        return Err("project is not parked".into());
                    }
                    if rev.dirty {
                        return Err("working tree dirty; resolve WIP before resuming; no WIP preservation is provided".into());
                    }
                    append(&tx, "resume", last.note, last.next, rev)?;
                }
                _ => unreachable!(),
            }
            tx.commit()?;
            println!("Journal updated; no command executed");
        }
    }
    Ok(())
}

fn resolve_intent(
    conn: &mut Connection,
    root: &Path,
    intent_id: String,
    reason: ResolutionReason,
    note: String,
) -> Result<()> {
    // Held until the resolution commits, so no new run can start meanwhile.
    let _lock = lock::ExecutionLock::acquire(root)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let Some(pending) = audit(&tx)?.pending else {
        return Err("no pending execution intent".into());
    };
    if pending != intent_id {
        return Err("--intent-id does not match the pending intent exactly".into());
    }
    if latest(&tx)?.kind == "park" {
        return Err("resume parked project first".into());
    }
    let observed = revision(root)?;
    task_contract::commit_id(&observed.commit)?;
    insert_event(
        &tx,
        Event {
            schema: 2,
            id: Uuid::new_v4().to_string(),
            kind: "execution_resolution".into(),
            note,
            next: String::new(),
            revision: observed,
            execution: Some(Execution::Resolution {
                intent_id: intent_id.clone(),
                reason,
                outcome: UnknownOutcome::Unknown,
                operator_confirmed_no_active_run: true,
                local_execution_lock: LockObservation::AcquiredByResolver,
            }),
            chain: None,
        },
    )?;
    audit(&tx)?;
    tx.commit()?;
    println!("Execution intent {intent_id} resolved with outcome unknown; no outcome inferred and no command executed");
    Ok(())
}

fn run_task_check(
    conn: &mut Connection,
    root: &Path,
    selection: &task_contract::Selection,
    check_id: String,
) -> Result<()> {
    // Held for the whole attempt and shared with the launched process tree.
    let lock = lock::ExecutionLock::acquire(root)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if audit(&tx)?.pending.is_some() {
        return Err("execution intent has no result; outcome unknown".into());
    }
    if latest(&tx)?.kind == "park" {
        return Err("project parked".into());
    }
    let source = source_checkpoint(&tx)?;
    let before = revision(root)?;
    if before.dirty || before != source.revision {
        return Err("clean, checkpointed revision required".into());
    }
    let check = selection.fixed_check(root, &before.commit, check_id)?;
    runner::preflight(root)?;
    // C3-B: a broken toolchain must be refused here, not recorded as a test outcome.
    let probes = task_contract::fixed_recipe_toolchain(root);
    let blocked: Vec<String> = probes
        .iter()
        .filter(|p| p["status"] == "blocked")
        .map(|p| {
            format!(
                "{} ({})",
                p["id"].as_str().unwrap_or("tool"),
                p["reason"].as_str().unwrap_or("blocked")
            )
        })
        .collect();
    if !blocked.is_empty() {
        return Err(format!(
            "toolchain preflight blocked: {}; no intent recorded and nothing executed",
            blocked.join("; ")
        )
        .into());
    }
    let toolchain = probes
        .into_iter()
        .map(|p| execution::ToolObservation {
            label: p["id"]
                .as_str()
                .unwrap_or("")
                .trim_start_matches("tool:")
                .to_owned(),
            status: p["status"].as_str().unwrap_or("unknown").to_owned(),
            observed_version: p["observed_version"].as_str().map(str::to_owned),
        })
        .collect();
    if revision(root)? != before {
        return Err("source changed during check preparation".into());
    }

    let intent_id = Uuid::new_v4().to_string();
    let source_commit = before.commit.clone();
    insert_event(
        &tx,
        Event {
            schema: 2,
            id: intent_id.clone(),
            kind: "execution_intent".into(),
            note: String::new(),
            next: String::new(),
            revision: before,
            execution: Some(Execution::Intent {
                check,
                toolchain: Some(toolchain),
            }),
            chain: None,
        },
    )?;
    tx.commit()?;

    // A wait or post-run observation error leaves the intent unresolved.
    let (observed, started_unix, elapsed_ms, outcome, (exited_ok, source_unchanged), launch_error) =
        match runner::attempt(root, lock.inheritable()?)? {
            runner::Attempt::Completed(result) => {
                let after = revision(root)?;
                task_contract::commit_id(&after.commit)?;
                if after.commit.len() != source_commit.len() {
                    return Err("source object format changed during check".into());
                }
                let unchanged = !after.dirty && after.commit == source_commit;
                let success = (result.success, unchanged);
                let outcome = match result.exit_code {
                    Some(code) => Outcome::Exited { code },
                    None => Outcome::NoExitCode {},
                };
                (
                    after,
                    result.started_unix,
                    result.elapsed_ms,
                    outcome,
                    success,
                    None,
                )
            }
            runner::Attempt::LaunchFailed {
                started_unix,
                elapsed_ms,
                error,
            } => (
                Revision {
                    commit: source_commit,
                    dirty: false,
                },
                started_unix,
                elapsed_ms,
                Outcome::LaunchFailed {},
                (false, true),
                Some(error),
            ),
        };
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if audit(&tx)?.pending.as_deref() != Some(intent_id.as_str()) {
        return Err(format!(
            "execution intent is no longer pending; observed outcome {} was not recorded",
            serde_json::to_string(&outcome)?
        )
        .into());
    }
    insert_event(
        &tx,
        Event {
            schema: 2,
            id: Uuid::new_v4().to_string(),
            kind: "execution_result".into(),
            note: String::new(),
            next: String::new(),
            revision: observed,
            execution: Some(Execution::Result {
                intent_id,
                started_unix,
                elapsed_ms: elapsed_ms.try_into()?,
                outcome,
            }),
            chain: None,
        },
    )?;
    tx.commit()?;
    if let Some(error) = launch_error {
        return Err(
            format!("fixed check could not launch (failure recorded locally): {error}").into(),
        );
    }
    let success = exited_ok && source_unchanged;
    println!("Task check result recorded locally; success: {success}");
    match (exited_ok, source_unchanged) {
        (true, true) => Ok(()),
        (false, true) => Err("fixed check failed; failing result recorded".into()),
        (true, false) => {
            Err("source changed during check; result recorded but not counted as success".into())
        }
        (false, false) => {
            Err("fixed check failed and source changed during check; result recorded".into())
        }
    }
}

fn main() {
    if let Err(error) = run(Cli::parse()) {
        eprintln!("handoff: {error}");
        std::process::exit(1);
    }
}

#[test]
fn bundled_sqlite_meets_rustsec_2026_0459_floor() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    let linked: String = db
        .query_row("SELECT sqlite_version()", [], |row| row.get(0))
        .unwrap();
    println!("sqlite_version() = {linked}");
    assert_eq!(linked, rusqlite::version());
    assert!(rusqlite::version_number() >= 3_054_000);
}
