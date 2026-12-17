use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};
use uuid::Uuid;

fn sha512(payload: &str) -> String {
    use sha2::Digest;
    sha2::Sha512::digest(payload.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

struct Fixture {
    root: PathBuf,
    commit: String,
}

fn checked(output: Output) -> Output {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

impl Fixture {
    fn new(format_2: bool) -> Self {
        Self::with_source(format_2, "#[test]\nfn passes() { assert_eq!(2 + 2, 4); }\n")
    }

    fn with_source(format_2: bool, source: &str) -> Self {
        let root = std::env::temp_dir().join(format!("handoff-execution-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let git = |args: &[&str]| {
            checked(
                Command::new("git")
                    .current_dir(&root)
                    .args(args)
                    .output()
                    .unwrap(),
            )
        };
        git(&["init"]);
        fs::write(root.join(".gitignore"), "/.handoff/\n/target/\n").unwrap();
        fs::write(
            root.join("task.json"),
            include_bytes!("fixtures/task-contract-v1.json"),
        )
        .unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = 'fixture'\nversion = '0.1.0'\nedition = '2021'\n",
        )
        .unwrap();
        fs::write(
            root.join("Cargo.lock"),
            "version = 3\n\n[[package]]\nname = 'fixture'\nversion = '0.1.0'\n",
        )
        .unwrap();
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), source).unwrap();
        git(&["add", "."]);
        git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-m",
            "Fixture",
        ]);
        let commit = String::from_utf8(git(&["rev-parse", "HEAD"]).stdout)
            .unwrap()
            .trim()
            .to_owned();
        let fixture = Self { root, commit };
        if format_2 {
            checked(fixture.cli(&["init", "Synthetic journal", "--synthetic-format-2"]));
        } else {
            checked(fixture.cli(&["init", "Legacy journal"]));
        }
        checked(fixture.cli(&["start", "Fixture task", "Run fixture"]));
        fixture
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_handoff"));
        command
            .arg("--project")
            .arg(&self.root)
            .args(args)
            .env_remove("CARGO_TARGET_DIR");
        command
    }

    fn cli(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    fn denied(&self, args: &[&str], reason: &str) {
        let output = self.cli(args);
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(reason), "{stderr}");
    }

    fn projection(&self, command: &str) -> Value {
        serde_json::from_slice(&checked(self.cli(&[command])).stdout).unwrap()
    }

    fn connect(&self) -> Connection {
        Connection::open(self.root.join(".handoff/journal.sqlite3")).unwrap()
    }

    // Seeds a record the way the CLI writes it, including its integrity link, so
    // these tests exercise execution replay rather than chain verification.
    fn record(&self, conn: &Connection, kind: &str, execution: Value) -> String {
        self.record_note(conn, kind, "", execution)
    }

    fn record_note(&self, conn: &Connection, kind: &str, note: &str, execution: Value) -> String {
        let id = Uuid::new_v4().to_string();
        let previous: String = conn
            .query_row(
                "SELECT payload FROM events ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let event = json!({
            "id": id, "schema": 2, "kind": kind, "note": note, "next": "",
            "revision": {"commit": self.commit, "dirty": false}, "execution": execution,
            "chain": {"alg": "sha512", "prev": sha512(&previous)},
        });
        conn.execute(
            "INSERT INTO events (id, payload) VALUES (?1, ?2)",
            params![id, event.to_string()],
        )
        .unwrap();
        id
    }

    fn intent(&self) -> Value {
        json!({"type": "intent", "check": {
            "project_id": "c9b083d0-233e-4e36-bbc6-d74188140458",
            "task_id": "a1cc09a6-a9ee-4d9e-9bb2-62afb60cb85e",
            "selected_commit": self.commit, "document_path": "task.json",
            "blob_id": "b".repeat(self.commit.len()), "check_id": "tests",
            "recipe": "cargo-test-offline-locked",
        }})
    }

    fn run_args(&self) -> [&str; 8] {
        [
            "run-task-check",
            "--task-contract",
            "task.json",
            "--contract-commit",
            &self.commit,
            "--check-id",
            "tests",
            "--approve",
        ]
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn result(intent_id: &str) -> Value {
    json!({"type": "result", "intent_id": intent_id, "started_unix": 1,
        "elapsed_ms": 2, "outcome": {"status": "exited", "code": 1}})
}

#[test]
fn format_1_is_unchanged_and_cannot_be_reinitialized_as_format_2() {
    let f = Fixture::new(false);
    let before = f.projection("export");
    assert_eq!(before[0]["event"]["schema"], 1);
    assert!(before[0]["event"].get("execution").is_none());
    assert!(f
        .projection("packet")
        .get("pending_execution_intent")
        .is_none());
    assert!(!f
        .cli(&["init", "New name", "--synthetic-format-2"])
        .status
        .success());
    f.denied(&f.run_args(), "requires a synthetic format-2 journal");
    assert_eq!(f.projection("export"), before);
}

#[test]
fn format_1_ignores_extra_execution_fields() {
    let f = Fixture::new(false);
    let export = f.projection("export");
    let packet = f.projection("packet");
    let status = f.projection("status");
    let conn = f.connect();
    for execution in [
        json!(null),
        json!("legacy extension"),
        json!([1, true]),
        f.intent(),
    ] {
        conn.execute(
            "UPDATE events SET payload = json_set(payload, '$.execution', json(?1))",
            [execution.to_string()],
        )
        .unwrap();
        checked(f.cli(&["audit"]));
        assert_eq!(f.projection("export"), export);
        assert_eq!(f.projection("packet"), packet);
        assert_eq!(f.projection("status"), status);
    }
}

#[test]
fn pending_intent_is_valid_history_with_unknown_outcome_and_does_not_move_checkpoints() {
    let f = Fixture::new(true);
    let original = f.projection("packet");
    let conn = f.connect();
    let intent = f.record(&conn, "execution_intent", f.intent());
    let audit = checked(f.cli(&["audit"]));
    assert!(String::from_utf8_lossy(&audit.stdout).contains("outcome unknown"));
    let docs = checked(f.cli(&["docs"]));
    assert!(String::from_utf8_lossy(&docs.stdout).contains("outcome unknown"));
    f.denied(&["verify"], "outcome unknown");
    f.denied(&f.run_args(), "outcome unknown");
    let pending = f.projection("packet");
    assert_eq!(pending["pending_execution_intent"], intent);
    assert_eq!(pending["checkpoint"], original["checkpoint"]);
    assert_eq!(pending["source_checkpoint"], original["source_checkpoint"]);
    assert_eq!(pending["recent_test_evidence"], json!([]));

    f.record(&conn, "execution_result", result(&intent));
    let closed = f.projection("packet");
    assert!(closed["pending_execution_intent"].is_null());
    assert_eq!(closed["source_checkpoint"], original["source_checkpoint"]);
    assert_eq!(closed["recent_test_evidence"], json!([]));
    let events = f.projection("export");
    assert_eq!(events[3]["event"]["execution"]["outcome"]["code"], 1);

    f.record(&conn, "execution_result", result(&intent));
    f.denied(&["audit"], "invalid execution record or transition");
}

#[test]
fn audit_rejects_orphan_mismatched_overlapping_and_malformed_records() {
    let f = Fixture::new(true);
    let conn = f.connect();
    let wrong_id = Uuid::new_v4().to_string();
    f.record(&conn, "execution_result", result(&wrong_id));
    f.denied(&["audit"], "invalid execution record or transition");
    conn.execute("DELETE FROM events WHERE seq > 2", [])
        .unwrap();

    let mut invalid = f.intent();
    invalid["check"]["document_path"] = json!("../task.json");
    f.record(&conn, "execution_intent", invalid);
    f.denied(&["audit"], "invalid execution intent association");
    conn.execute("DELETE FROM events WHERE seq > 2", [])
        .unwrap();

    let dirty = f.record(&conn, "execution_intent", f.intent());
    conn.execute(
        "UPDATE events SET payload = json_set(payload, '$.revision.dirty', json('true')) WHERE id = ?1",
        [&dirty],
    ).unwrap();
    f.denied(&["audit"], "invalid execution intent association");
    conn.execute("DELETE FROM events WHERE seq > 2", [])
        .unwrap();

    let intent = f.record(&conn, "execution_intent", f.intent());
    f.record(&conn, "execution_intent", f.intent());
    f.denied(&["audit"], "invalid execution record or transition");
    conn.execute("DELETE FROM events WHERE seq > 3", [])
        .unwrap();

    f.record(&conn, "execution_result", result(&wrong_id));
    f.denied(&["audit"], "invalid execution record or transition");
    conn.execute("DELETE FROM events WHERE seq > 3", [])
        .unwrap();

    let mut malformed = result(&intent);
    malformed["outcome"]["code"] = json!("0");
    f.record(&conn, "execution_result", malformed);
    f.denied(&["audit"], "invalid payload");
}

#[test]
fn format_2_requires_explicit_approval_and_the_declared_check() {
    let f = Fixture::new(true);
    let mut args = f.run_args();
    f.denied(&args[..7], "--approve required");
    args[6] = "other";
    f.denied(&args, "check ID is not declared");
    f.denied(&["run-check", "--approve"], "select a contract check");
    #[cfg(not(target_os = "linux"))]
    f.denied(&f.run_args(), "requires Linux with GNU timeout");
    assert_eq!(f.projection("export").as_array().unwrap().len(), 2);
}

#[cfg(target_os = "linux")]
#[test]
fn fixed_runner_records_selected_intent_and_result() {
    let f = Fixture::new(true);
    checked(f.cli(&f.run_args()));
    let events = f.projection("export");
    let intent = &events[2]["event"];
    let result = &events[3]["event"];
    assert_eq!(intent["kind"], "execution_intent");
    assert_eq!(result["kind"], "execution_result");
    assert_eq!(result["execution"]["intent_id"], intent["id"]);
    let selection = f.run_args();
    let packet: Value = serde_json::from_slice(
        &checked(f.cli(&[
            "packet",
            selection[1],
            selection[2],
            selection[3],
            selection[4],
        ]))
        .stdout,
    )
    .unwrap();
    let check = &intent["execution"]["check"];
    for key in [
        "blob_id",
        "selected_commit",
        "document_path",
        "project_id",
        "task_id",
    ] {
        assert_eq!(check[key], packet["selected_task_context"][key]);
    }
    assert_eq!(check["check_id"], "tests");
    assert_eq!(intent["revision"], result["revision"]);
    assert_eq!(result["execution"]["outcome"]["code"], 0);
    assert!(packet["pending_execution_intent"].is_null());
}

#[cfg(target_os = "linux")]
#[test]
fn failed_fixed_check_records_a_result_and_closes_the_intent() {
    let f = Fixture::with_source(
        true,
        "#[test]\nfn fails() { panic!(\"synthetic failure\"); }\n",
    );
    f.denied(&f.run_args(), "fixed check failed; failing result recorded");
    let events = f.projection("export");
    let result = &events[3]["event"]["execution"];
    assert_eq!(result["intent_id"], events[2]["event"]["id"]);
    assert_eq!(result["outcome"]["status"], "exited");
    assert_ne!(result["outcome"]["code"], 0);
    assert!(f.projection("packet")["pending_execution_intent"].is_null());
}

#[cfg(target_os = "linux")]
fn path_with(f: &Fixture, links: &[&str], scripts: &[(&str, &str)]) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let dir = f.root.join("target/tool-path");
    fs::create_dir_all(&dir).unwrap();
    for tool in links {
        let real = std::env::split_paths(&std::env::var_os("PATH").unwrap())
            .map(|d| d.join(tool))
            .find(|p| p.is_file())
            .unwrap()
            .canonicalize()
            .unwrap();
        std::os::unix::fs::symlink(real, dir.join(tool)).unwrap();
    }
    for (name, body) in scripts {
        let path = dir.join(name);
        fs::write(&path, body).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    dir
}

// C2 recorded a launch failure when `timeout` was missing. C3-B refuses before
// recording an intent instead: nothing ran, so there is no outcome to record.
#[cfg(target_os = "linux")]
#[test]
fn missing_timeout_is_refused_before_any_intent_and_an_approved_retry_runs() {
    let f = Fixture::new(true);
    let git_only = path_with(&f, &["git"], &[]);
    let output = f
        .command(&f.run_args())
        .env("PATH", git_only)
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("toolchain preflight blocked"), "{stderr}");
    assert!(stderr.contains("tool:GNU timeout"), "{stderr}");
    assert!(stderr.contains("no intent recorded"), "{stderr}");
    let events = f.projection("export");
    assert_eq!(events.as_array().unwrap().len(), 2);

    f.denied(&f.run_args()[..7], "--approve required");
    checked(f.cli(&f.run_args()));
    let events = f.projection("export");
    assert_eq!(events.as_array().unwrap().len(), 4);
    let intent = &events[2]["event"]["execution"];
    let labels: Vec<&str> = intent["toolchain"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["label"].as_str().unwrap())
        .collect();
    assert_eq!(labels, ["GNU timeout", "cargo", "rustc"]);
    #[cfg(target_arch = "x86_64")]
    for tool in intent["toolchain"].as_array().unwrap() {
        assert_eq!(tool["status"], "satisfied", "{tool}");
        assert!(tool["observed_version"].is_string());
    }
    assert_eq!(events[3]["event"]["execution"]["outcome"]["code"], 0);
}

// CLI validation observation 1: a version-manager shim with no configured
// toolchain launched, exited 1 and was recorded as a failing test.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn broken_cargo_shim_is_refused_instead_of_recorded_as_a_test_failure() {
    let f = Fixture::new(true);
    let shim = path_with(
        &f,
        &["git", "timeout", "rustc"],
        &[(
            "cargo",
            "#!/bin/sh\necho 'shim: no version is set' >&2\nexit 1\n",
        )],
    );
    let output = f.command(&f.run_args()).env("PATH", shim).output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("tool:cargo (version probe failed)"),
        "{stderr}"
    );
    assert!(!stderr.contains("fixed check failed"), "{stderr}");
    assert_eq!(f.projection("export").as_array().unwrap().len(), 2);
    assert_eq!(f.projection("packet")["execution_evidence"], json!([]));
}

#[test]
fn seeded_launch_failures_and_pre_c3_intents_remain_valid_history() {
    let f = Fixture::new(true);
    let conn = f.connect();
    let intent = f.record(&conn, "execution_intent", f.intent());
    let mut failure = result(&intent);
    failure["outcome"] = json!({"status": "launch_failed"});
    f.record(&conn, "execution_result", failure);
    checked(f.cli(&["audit"]));
    let entry = &f.projection("packet")["execution_evidence"][0];
    assert_eq!(entry["outcome"], json!({"status": "launch_failed"}));
    assert!(entry["toolchain"].is_null());
    assert_eq!(entry["effective_success"], false);
}

#[test]
fn a_legacy_pending_run_can_record_its_result_before_guard_activation() {
    let f = Fixture::new(true);
    let conn = f.connect();
    let intent = f.record(&conn, "execution_intent", f.intent());
    // Represent the C2 database before any chained writer has appended.
    conn.execute_batch(
        "DROP TRIGGER format_2_writer_guard;
         UPDATE events SET payload = json_remove(payload, '$.chain');",
    )
    .unwrap();
    let before = f.projection("export");
    f.denied(
        &["checkpoint", "Upgrade", "Continue"],
        "legacy execution intent is pending",
    );
    assert_eq!(f.projection("export"), before);
    assert_eq!(
        f.projection("packet")["journal_integrity"]["writer_guard_installed"],
        false
    );

    let id = Uuid::new_v4().to_string();
    let event = json!({
        "schema": 2, "id": id, "kind": "execution_result", "note": "", "next": "",
        "revision": {"commit": f.commit, "dirty": false}, "execution": result(&intent),
    });
    conn.execute(
        "INSERT INTO events (id, payload) VALUES (?1, ?2)",
        params![id, event.to_string()],
    )
    .unwrap();
    checked(f.cli(&["checkpoint", "Upgrade", "Continue"]));
    let packet = f.projection("packet");
    assert_eq!(packet["execution_evidence"][0]["state"], "result");
    assert_eq!(packet["journal_integrity"]["writer_guard_installed"], true);
    assert_eq!(
        packet["journal_integrity"]["summary"]["chained_from_seq"],
        5
    );
}

// 0.1-C3 increment 2: format-2 evidence projection.
impl Fixture {
    fn required_tests(&self) -> Value {
        let out = checked(self.cli(&[
            "readiness",
            "--task-contract",
            "task.json",
            "--contract-commit",
            &self.commit,
        ]));
        let packet: Value = serde_json::from_slice(&out.stdout).unwrap();
        packet["task_readiness"]["completion_evidence"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == "required_tests")
            .unwrap()
            .clone()
    }

    #[cfg(target_os = "linux")]
    fn checkpoint_new_commit(&self) {
        fs::write(self.root.join("README"), "changed\n").unwrap();
        for args in [
            &["add", "README"][..],
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                "Next",
            ],
        ] {
            checked(
                Command::new("git")
                    .current_dir(&self.root)
                    .args(args)
                    .output()
                    .unwrap(),
            );
        }
        checked(self.cli(&["checkpoint", "Moved", "Continue"]));
    }
}

#[test]
fn format_2_evidence_projects_pending_and_recorded_outcomes() {
    let f = Fixture::new(true);
    assert_eq!(f.projection("packet")["execution_evidence"], json!([]));
    let none = f.required_tests();
    assert_eq!(none["status"], "unknown");
    assert!(none["reason"]
        .as_str()
        .unwrap()
        .contains("no task-associated"));

    let conn = f.connect();
    let intent = f.record(&conn, "execution_intent", f.intent());
    let pending = &f.projection("packet")["execution_evidence"][0];
    assert_eq!(pending["intent_id"], intent);
    assert_eq!(pending["state"], "pending");
    assert_eq!(pending["outcome"], "unknown");
    let docs = String::from_utf8(checked(f.cli(&["docs"])).stdout).unwrap();
    assert!(docs.contains("Execution evidence (format 2)"));

    f.record(&conn, "execution_result", result(&intent));
    let failed = &f.projection("packet")["execution_evidence"][0];
    assert_eq!(failed["state"], "result");
    assert_eq!(failed["outcome"], json!({"status": "exited", "code": 1}));
    assert_eq!(failed["source_unchanged"], true);
    assert_eq!(failed["effective_success"], false);
    // The seeded blob ID differs from the real contract blob, so readiness must
    // not associate this record with the selected task.
    assert_eq!(f.required_tests()["status"], "unknown");
}

#[test]
fn format_1_packets_gain_no_execution_evidence() {
    let f = Fixture::new(false);
    assert!(f.projection("packet").get("execution_evidence").is_none());
    let finding = f.required_tests();
    assert_eq!(finding["status"], "unknown");
    assert!(finding["reason"].as_str().unwrap().contains("schema-1"));
}

#[cfg(target_os = "linux")]
#[test]
fn readiness_cites_matching_format_2_results_only_at_the_observed_revision() {
    let f = Fixture::new(true);
    checked(f.cli(&f.run_args()));
    let packet = f.projection("packet");
    let entry = &packet["execution_evidence"][0];
    assert_eq!(entry["effective_success"], true);
    assert_eq!(entry["matches_observed_revision"], true);
    let finding = f.required_tests();
    assert_eq!(finding["status"], "satisfied", "{finding}");
    assert_eq!(finding["evidence_intent_id"], entry["intent_id"]);
    assert!(finding["reason"]
        .as_str()
        .unwrap()
        .contains("task completion not established"));

    f.checkpoint_new_commit();
    let moved = f.required_tests();
    assert_eq!(moved["status"], "unknown");
    assert!(moved["reason"]
        .as_str()
        .unwrap()
        .contains("different or dirty revision"));
}

#[cfg(target_os = "linux")]
#[test]
fn readiness_blocks_on_a_matching_failed_result() {
    let f = Fixture::with_source(
        true,
        "#[test]\nfn fails() { panic!(\"synthetic failure\"); }\n",
    );
    assert!(!f.cli(&f.run_args()).status.success());
    let finding = f.required_tests();
    assert_eq!(finding["status"], "blocked", "{finding}");
}

// 0.1-C3 increment 3: pending-intent recovery (C3-A).
fn resolve_args(intent: &str) -> Vec<String> {
    [
        "resolve-intent",
        "--intent-id",
        intent,
        "--reason",
        "interrupted",
        "--note",
        "Run host restarted; outcome not observed",
        "--confirm-no-active-run",
        "--approve",
    ]
    .map(String::from)
    .to_vec()
}

fn without(args: &[String], drop: &str) -> Vec<String> {
    args.iter().filter(|a| *a != drop).cloned().collect()
}

fn refs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

fn resolution(intent_id: &str, confirmed: bool) -> Value {
    json!({"type": "resolution", "intent_id": intent_id, "reason": "interrupted",
        "outcome": "unknown", "operator_confirmed_no_active_run": confirmed,
        "local_execution_lock": "acquired_by_resolver"})
}

#[test]
fn resolution_requires_approval_confirmation_exact_id_note_and_an_active_project() {
    let f = Fixture::new(true);
    let conn = f.connect();
    let intent = f.record(&conn, "execution_intent", f.intent());
    let args = resolve_args(&intent);
    let events = f.projection("export");

    f.denied(&refs(&without(&args, "--approve")), "--approve required");
    f.denied(
        &refs(&without(&args, "--confirm-no-active-run")),
        "--confirm-no-active-run required",
    );
    let mut wrong = args.clone();
    wrong[2] = Uuid::new_v4().to_string();
    f.denied(&refs(&wrong), "does not match the pending intent");
    wrong[2] = intent[..8].to_owned();
    f.denied(&refs(&wrong), "does not match the pending intent");
    let mut blank = args.clone();
    blank[6] = "   ".into();
    f.denied(&refs(&blank), "non-empty resolution note");
    blank[6] = "x".repeat(4097);
    f.denied(&refs(&blank), "non-empty resolution note");
    let mut inferred = args.clone();
    inferred[4] = "passed".into();
    f.denied(&refs(&inferred), "invalid value");
    assert_eq!(f.projection("export"), events);

    checked(f.cli(&["park"]));
    f.denied(&refs(&args), "resume parked project first");
    checked(f.cli(&["resume"]));

    let out = checked(f.cli(&refs(&args)));
    assert!(String::from_utf8_lossy(&out.stdout).contains("no outcome inferred"));
    let audit = String::from_utf8(checked(f.cli(&["audit"])).stdout).unwrap();
    assert!(audit.contains("1 execution intent(s) resolved"), "{audit}");
    assert!(!audit.contains("Pending execution intent"), "{audit}");
    checked(f.cli(&["verify"]));

    let packet = f.projection("packet");
    assert!(packet["pending_execution_intent"].is_null());
    let entry = &packet["execution_evidence"][0];
    assert_eq!(entry["intent_id"], intent);
    assert_eq!(entry["state"], "resolved_unknown");
    assert_eq!(entry["outcome"], "unknown");
    assert_eq!(entry["resolution"]["reason"], "interrupted");
    assert!(entry.get("effective_success").is_none());
    assert_eq!(f.required_tests()["status"], "unknown");

    let last = f.projection("export").as_array().unwrap().last().unwrap()["event"].clone();
    assert_eq!(last["kind"], "execution_resolution");
    assert_eq!(last["execution"]["outcome"], "unknown");
    assert_eq!(last["execution"]["operator_confirmed_no_active_run"], true);
    assert_eq!(
        last["execution"]["local_execution_lock"],
        "acquired_by_resolver"
    );

    f.denied(&refs(&args), "no pending execution intent");
    f.record(&conn, "execution_result", result(&intent));
    f.denied(&["audit"], "invalid execution record or transition");
}

#[test]
fn audit_rejects_forged_or_unconfirmed_resolutions() {
    let f = Fixture::new(true);
    let conn = f.connect();
    let orphan = Uuid::new_v4().to_string();
    f.record_note(
        &conn,
        "execution_resolution",
        "note",
        resolution(&orphan, true),
    );
    f.denied(&["audit"], "invalid execution record or transition");
    conn.execute("DELETE FROM events WHERE seq > 2", [])
        .unwrap();

    let intent = f.record(&conn, "execution_intent", f.intent());
    for (note, execution, reason) in [
        (
            "note",
            resolution(&intent, false),
            "invalid execution record or transition",
        ),
        ("", resolution(&intent, true), "invalid resolution note"),
        (
            "note",
            {
                let mut r = resolution(&intent, true);
                r["outcome"] = json!("passed");
                r
            },
            "invalid payload",
        ),
    ] {
        f.record_note(&conn, "execution_resolution", note, execution);
        f.denied(&["audit"], reason);
        conn.execute("DELETE FROM events WHERE seq > 3", [])
            .unwrap();
    }
    f.record_note(
        &conn,
        "execution_resolution",
        "note",
        resolution(&intent, true),
    );
    checked(f.cli(&["audit"]));
}

#[test]
fn format_1_cannot_record_resolutions() {
    let f = Fixture::new(false);
    let id = Uuid::new_v4().to_string();
    f.denied(
        &refs(&resolve_args(&id)),
        "requires a synthetic format-2 journal",
    );
}

#[test]
fn a_held_execution_lock_blocks_resolution_and_new_runs() {
    let f = Fixture::new(true);
    let conn = f.connect();
    let intent = f.record(&conn, "execution_intent", f.intent());
    let holder = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(f.root.join(".handoff/execution.lock"))
        .unwrap();
    holder.try_lock().unwrap();
    let events = f.projection("export");
    f.denied(&refs(&resolve_args(&intent)), "holds the execution lock");
    f.denied(&f.run_args(), "holds the execution lock");
    assert_eq!(f.projection("export"), events);
    // A concurrent fork can retain this fixture's descriptor until exec.
    // Release the synthetic lock explicitly before testing immediate recovery.
    holder.unlock().unwrap();
    drop(holder);
    checked(f.cli(&refs(&resolve_args(&intent))));
}

#[cfg(target_os = "linux")]
#[test]
fn killed_runner_keeps_the_lock_until_its_process_tree_exits_then_recovers() {
    use std::{
        thread::sleep,
        time::{Duration, Instant},
    };
    let f = Fixture::with_source(
        true,
        "#[test]\nfn waits_for_marker() {\n    \
         if let (Some(started), Some(marker)) = (std::env::var_os(\"LH_STARTED\"), std::env::var_os(\"LH_MARKER\")) {\n        \
         std::fs::write(started, b\"\").unwrap();\n        \
         let t = std::time::Instant::now();\n        \
         while std::path::Path::new(&marker).exists() && t.elapsed().as_secs() < 300 {\n            \
         std::thread::sleep(std::time::Duration::from_millis(20));\n        }\n    }\n}\n",
    );
    let scratch = std::env::temp_dir().join(format!("handoff-c3-{}", Uuid::new_v4()));
    fs::create_dir(&scratch).unwrap();
    let (started, marker) = (scratch.join("started"), scratch.join("marker"));
    fs::write(&marker, b"").unwrap();
    let mut runner = f
        .command(&f.run_args())
        .env("LH_STARTED", &started)
        .env("LH_MARKER", &marker)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(240);
    while !started.exists() {
        assert!(Instant::now() < deadline, "fixture test never started");
        sleep(Duration::from_millis(20));
    }
    // SIGKILL only the handoff process; its descendants keep running.
    runner.kill().unwrap();
    runner.wait().unwrap();
    let intent = f.projection("packet")["pending_execution_intent"]
        .as_str()
        .unwrap()
        .to_owned();
    f.denied(&refs(&resolve_args(&intent)), "holds the execution lock");
    f.denied(&f.run_args(), "holds the execution lock");

    fs::remove_file(&marker).unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        let out = f.cli(&refs(&resolve_args(&intent)));
        if out.status.success() {
            break;
        }
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(stderr.contains("holds the execution lock"), "{stderr}");
        assert!(Instant::now() < deadline, "lock never released");
        sleep(Duration::from_millis(50));
    }
    let events = f.projection("export");
    assert_eq!(events.as_array().unwrap().len(), 4);
    assert_eq!(events[3]["event"]["kind"], "execution_resolution");

    checked(f.cli(&f.run_args()));
    let packet = f.projection("packet");
    assert_eq!(packet["execution_evidence"][0]["state"], "result");
    assert_eq!(packet["execution_evidence"][0]["effective_success"], true);
    assert_eq!(packet["execution_evidence"][1]["state"], "resolved_unknown");
    checked(f.cli(&["audit"]));
    let _ = fs::remove_dir_all(scratch);
}
