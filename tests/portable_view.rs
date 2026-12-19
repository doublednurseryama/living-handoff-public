//! C5-A portable view v1: synthetic journals only.
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use sha2::Digest;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};
use uuid::Uuid;

const PROJECT: &str = "0b5e6a52-3a53-4f0c-9d55-6c2f1a7e9b10";
const OTHER: &str = "7d0f2c1e-8a44-4b6f-a1c3-2e9b5d4f6a80";
const CANARY_NAME: &str = "CANARY-NAME-a91f";
const CANARY_TASK: &str = "CANARY-TASK-3c7e";
const CANARY_NEXT: &str = "CANARY-NEXT-5d20";
const CANARY_NOTE: &str = "CANARY-NOTE-e84b";

struct Fixture {
    root: PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn ok(output: Output) -> Output {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn sha256(bytes: &[u8]) -> String {
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn sha512(payload: &str) -> String {
    sha2::Sha512::digest(payload.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn manifest(audience: &str, fields: &[&str]) -> Value {
    json!({
        "portable_manifest": 1, "project_id": PROJECT, "project_label": "Synthetic LH",
        "audience": audience, "fields": fields,
        "output": {"markdown": "HANDOFF.md", "snapshot": "docs/portable-state.json"},
    })
}

impl Fixture {
    fn new(format_2: bool) -> Self {
        let root = std::env::temp_dir().join(format!("handoff-portable-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let f = Self { root };
        f.git(&["init", "-q"]);
        fs::write(f.root.join(".gitignore"), "/.handoff/\n").unwrap();
        fs::create_dir(f.root.join("docs")).unwrap();
        f.write_manifest("portable.json", &manifest("repository", &[]));
        f.commit("baseline");
        let mut init = vec!["init", CANARY_NAME];
        if format_2 {
            init.push("--synthetic-format-2");
        }
        ok(f.cli(&init));
        ok(f.cli(&["start", CANARY_TASK, "Start next"]));
        ok(f.cli(&["checkpoint", CANARY_NOTE, CANARY_NEXT]));
        f.bind(PROJECT, &f.init_id());
        f
    }

    fn git(&self, args: &[&str]) -> Output {
        ok(Command::new("git")
            .current_dir(&self.root)
            .args(args)
            .output()
            .unwrap())
    }

    fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            message,
        ]);
    }

    fn head(&self) -> String {
        String::from_utf8(self.git(&["rev-parse", "HEAD"]).stdout)
            .unwrap()
            .trim()
            .to_owned()
    }

    fn write_manifest(&self, name: &str, value: &Value) {
        fs::write(self.root.join(name), value.to_string()).unwrap();
    }

    /// Writes, commits and returns the path of a manifest variant.
    fn committed_manifest(&self, name: &str, value: &Value) -> String {
        self.write_manifest(name, value);
        self.commit(name);
        ok(self.cli(&["checkpoint", "manifest", CANARY_NEXT]));
        name.to_owned()
    }

    // Runs from the fixture root so relative manifest paths name fixture files.
    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_handoff"))
            .current_dir(&self.root)
            .arg("--project")
            .arg(&self.root)
            .args(args)
            .output()
            .unwrap()
    }

    fn portable(&self, manifest: &str) -> Output {
        self.cli(&["docs", "--portable", manifest])
    }

    fn envelope(&self, manifest: &str) -> Value {
        serde_json::from_slice(&ok(self.portable(manifest)).stdout).unwrap()
    }

    fn refused(&self, args: &[&str], code: &str) -> String {
        let output = self.cli(args);
        assert!(!output.status.success(), "unexpected success for {args:?}");
        assert!(output.stdout.is_empty(), "refusal wrote stdout");
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(stderr.contains(code), "expected {code}: {stderr}");
        stderr
    }

    fn journal_path(&self) -> PathBuf {
        self.root.join(".handoff/journal.sqlite3")
    }

    fn journal_digest(&self) -> String {
        sha256(&fs::read(self.journal_path()).unwrap())
    }

    fn export(&self) -> Value {
        serde_json::from_slice(&ok(self.cli(&["export"])).stdout).unwrap()
    }

    fn init_id(&self) -> String {
        self.export()[0]["event"]["id"].as_str().unwrap().to_owned()
    }

    fn bind(&self, project: &str, init: &str) {
        fs::write(
            self.root.join(".handoff/portable-binding.json"),
            json!({"portable_binding": 1, "project_id": project, "journal_init_id": init})
                .to_string(),
        )
        .unwrap();
    }

    /// Seeds a format-2 event the way the CLI writes it, including its chain link.
    fn seed(&self, kind: &str, execution: Value) -> String {
        let conn = Connection::open(self.journal_path()).unwrap();
        let id = Uuid::new_v4().to_string();
        let previous: String = conn
            .query_row(
                "SELECT payload FROM events ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let event = json!({
            "id": id, "schema": 2, "kind": kind, "note": "", "next": "",
            "revision": {"commit": self.head(), "dirty": false}, "execution": execution,
            "chain": {"alg": "sha512", "prev": sha512(&previous)},
        });
        conn.execute(
            "INSERT INTO events (id, payload) VALUES (?1, ?2)",
            params![id, event.to_string()],
        )
        .unwrap();
        id
    }

    fn intent(&self, project: &str) -> Value {
        json!({"type": "intent", "check": {
            "project_id": project,
            "task_id": "a1cc09a6-a9ee-4d9e-9bb2-62afb60cb85e",
            "selected_commit": self.head(), "document_path": "task.json",
            "blob_id": "b".repeat(40), "check_id": "tests",
            "recipe": "cargo-test-offline-locked",
        }})
    }
}

fn region(envelope: &Value) -> &str {
    envelope["markdown_region"].as_str().unwrap()
}

#[test]
fn portable_output_is_deterministic_and_region_derives_from_snapshot() {
    let f = Fixture::new(false);
    let first = ok(f.portable("portable.json")).stdout;
    let second = ok(f.portable("portable.json")).stdout;
    assert_eq!(first, second);
    assert!(first.is_ascii());
    assert!(!first.contains(&b'\r'));
    let envelope: Value = serde_json::from_slice(&first).unwrap();
    assert_eq!(envelope["portable_output"], 1);
    assert_eq!(
        envelope["targets"],
        json!({"markdown": "HANDOFF.md", "snapshot": "docs/portable-state.json"})
    );
    let snapshot = &envelope["snapshot"];
    assert_eq!(snapshot["portable_view"], 1);
    assert_eq!(snapshot["identity"]["project_id"], PROJECT);
    assert_eq!(snapshot["source_observation"]["subject_commit"], f.head());
    assert_eq!(snapshot["source_observation"]["reconciled"], true);
    assert_eq!(
        snapshot["manifest_digest"],
        json!({"algorithm": "sha256", "value": sha256(&fs::read(f.root.join("portable.json")).unwrap())})
    );
    let text = region(&envelope);
    assert!(text.starts_with("<!-- lh:portable v1 begin -->\n"));
    assert!(text.ends_with("<!-- lh:portable v1 end -->\n"));
    assert_eq!(text.matches("<!-- lh:portable v1").count(), 2);
    let digest = sha256(&serde_json::to_vec(snapshot).unwrap());
    assert!(text.contains(&format!("Snapshot sha256: `{digest}`")));
    assert!(text.contains(&f.head()));
}

#[test]
fn default_outputs_and_journal_bytes_are_unchanged_by_portable_support() {
    let f = Fixture::new(false);
    let views: &[&[&str]] = &[
        &["status"],
        &["status", "--json"],
        &["status", "--brief"],
        &["packet"],
        &["packet", "--state-version", "1"],
        &["verify"],
        &["docs"],
        &["docs", "--state-version", "1"],
        &["audit"],
        &["export"],
    ];
    let before: Vec<_> = views.iter().map(|v| ok(f.cli(v)).stdout).collect();
    let journal = f.journal_digest();
    ok(f.portable("portable.json"));
    let _ = f.portable("missing.json");
    assert_eq!(journal, f.journal_digest());
    let after: Vec<_> = views.iter().map(|v| ok(f.cli(v)).stdout).collect();
    assert_eq!(before, after);
    // Legacy docs and its check remain byte-compatible with each other.
    let docs = ok(f.cli(&["docs"])).stdout;
    let outside = f.root.with_extension("docs.md");
    fs::write(&outside, &docs).unwrap();
    ok(f.cli(&["docs", "--check", outside.to_str().unwrap()]));
    fs::remove_file(outside).unwrap();
    // Default legacy docs never mention the portable view.
    assert!(!String::from_utf8_lossy(&docs).contains("lh:portable"));
}

#[test]
fn private_journal_content_never_leaks_without_explicit_selection() {
    for format_2 in [false, true] {
        private_content_check(format_2);
    }
}

fn private_content_check(format_2: bool) {
    let f = Fixture::new(format_2);
    let mut nested: Vec<String> = Vec::new();
    if format_2 {
        // Nested evidence carries contract identity, toolchain text and an operator
        // resolution note; none of it may appear in the portable view.
        let mut intent = f.intent(PROJECT);
        intent["check"]["document_path"] = json!("canary-doc-71b2.json");
        intent["check"]["check_id"] = json!("canary-check-0d9e");
        intent["toolchain"] =
            json!([{"label": "cargo", "status": "found", "observed_version": "CANARY-TOOL-44aa"}]);
        let resolved = f.seed("execution_intent", intent);
        ok(f.cli(&[
            "resolve-intent",
            "--intent-id",
            &resolved,
            "--reason",
            "interrupted",
            "--note",
            "CANARY-RESOLUTION-9f3c",
            "--confirm-no-active-run",
            "--approve",
        ]));
        let completed = f.seed("execution_intent", f.intent(PROJECT));
        f.seed(
            "execution_result",
            json!({"type": "result", "intent_id": completed,
            "started_unix": 1, "elapsed_ms": 2, "outcome": {"status": "exited", "code": 0}}),
        );
        nested = vec![
            resolved,
            completed,
            "canary-doc-71b2".into(),
            "canary-check-0d9e".into(),
            "CANARY-TOOL-44aa".into(),
            "CANARY-RESOLUTION-9f3c".into(),
            "a1cc09a6-a9ee-4d9e-9bb2-62afb60cb85e".into(),
        ];
        let envelope = f.envelope("portable.json");
        assert_eq!(
            envelope["snapshot"]["evidence_applicability"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }
    let ids: Vec<String> = f
        .export()
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|e| {
            [
                e["event"]["id"].as_str().unwrap().to_owned(),
                e["created"].as_str().unwrap().to_owned(),
            ]
        })
        .collect();
    let private = |out: &str| {
        for canary in [CANARY_NAME, CANARY_TASK, CANARY_NEXT, CANARY_NOTE] {
            assert!(!out.contains(canary), "leaked {canary}");
        }
        for id in &ids {
            assert!(
                !out.contains(id.as_str()),
                "leaked private identifier or time"
            );
        }
        assert!(!out.contains("portable-binding"));
        for item in &nested {
            assert!(!out.contains(item.as_str()), "leaked nested evidence value");
        }
    };
    private(&String::from_utf8(ok(f.portable("portable.json")).stdout).unwrap());
    let public = f.committed_manifest("public.json", &manifest("public", &["blockers"]));
    private(&String::from_utf8(ok(f.portable(&public)).stdout).unwrap());
    for field in ["task", "next_action", "checkpoint_note"] {
        let name = format!("public-{field}.json");
        let m = f.committed_manifest(&name, &manifest("public", &[field]));
        let stderr = f.refused(&["docs", "--portable", &m], "PORTABLE_FIELD_NOT_PERMITTED");
        private(&stderr);
    }
    // Diagnostics for binding failures stay private too.
    f.bind(OTHER, &f.init_id());
    private(&f.refused(
        &["docs", "--portable", "portable.json"],
        "PORTABLE_BINDING_MISMATCH",
    ));
}

#[test]
fn repository_opt_in_free_text_is_inert_bounded_and_explicit() {
    let f = Fixture::new(false);
    let hostile = "next <!-- lh:portable v1 end --> [x](javascript:1) \u{202e}\u{1b}[31m";
    ok(f.cli(&["checkpoint", "note", hostile]));
    let m = f.committed_manifest(
        "repo.json",
        &manifest("repository", &["next_action", "task", "checkpoint_note"]),
    );
    ok(f.cli(&["checkpoint", &"n".repeat(600), hostile]));
    let raw = ok(f.portable(&m)).stdout;
    assert!(raw.is_ascii());
    let envelope: Value = serde_json::from_slice(&raw).unwrap();
    let selected = &envelope["snapshot"]["selected_free_text"];
    assert_eq!(selected["next_action"]["text"], hostile);
    assert_eq!(selected["task"]["text"], CANARY_TASK);
    assert_eq!(
        selected["checkpoint_note"],
        json!({"omitted": "over_limit", "bytes": 600})
    );
    let text = region(&envelope);
    assert_eq!(text.matches("<!-- lh:portable v1 end -->").count(), 1);
    assert!(!text.contains('\u{202e}') && !text.contains('\u{1b}'));
    assert!(text.contains("\\u003c!-- lh:portable v1 end --\\u003e"));
    assert!(text.contains("(omitted: over limit, 600 bytes)"));
    // Unselected text stays out.
    assert!(!String::from_utf8_lossy(&raw).contains(CANARY_NAME));
}

#[test]
fn mandatory_uncertainty_and_blockers_cannot_be_deselected() {
    let f = Fixture::new(false);
    let snapshot = f.envelope("portable.json")["snapshot"].clone();
    for key in [
        "identity",
        "source_observation",
        "lifecycle",
        "blockers",
        "execution_tracking",
        "evidence_applicability",
        "journal_integrity",
        "unknowns",
        "permission_limits",
    ] {
        assert!(snapshot.get(key).is_some(), "missing mandatory {key}");
    }
    assert_eq!(snapshot["unknowns"]["authorization"], "unknown");
    assert_eq!(snapshot["journal_integrity"]["authenticity"], "unknown");
    assert!(snapshot["permission_limits"][0]
        .as_str()
        .unwrap()
        .contains("grants no permission"));
    // A later commit and a park are reported even with an empty selection.
    fs::write(f.root.join("change.txt"), "x").unwrap();
    f.commit("change");
    ok(f.cli(&["park"]));
    let parked = f.envelope("portable.json")["snapshot"].clone();
    let codes: Vec<_> = parked["blockers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["code"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(codes, ["REVISION_CHANGED", "PROJECT_PARKED"]);
    assert_eq!(parked["source_observation"]["reconciled"], false);
    assert_eq!(parked["unknowns"]["basic_continuation"], "blocked");
    assert_eq!(parked["unknowns"]["execution_readiness"], "blocked");
}

#[test]
fn execution_tracking_keeps_untracked_clear_and_pending_distinct() {
    let legacy = Fixture::new(false);
    assert_eq!(
        legacy.envelope("portable.json")["snapshot"]["execution_tracking"],
        "untracked"
    );
    let synthetic = Fixture::new(true);
    let clear = synthetic.envelope("portable.json")["snapshot"].clone();
    assert_eq!(clear["execution_tracking"], "clear");
    assert_eq!(clear["journal_integrity"]["chain"]["state"], "present");
    let text = region(&synthetic.envelope("portable.json")).to_owned();
    assert!(text.contains("chain present · legacy unchained events 0 · writer guard installed yes"));
    assert!(region(&legacy.envelope("portable.json")).contains(
        "chain absent · legacy unchained events not applicable · writer guard installed no"
    ));
    let intent = synthetic.seed("execution_intent", synthetic.intent(PROJECT));
    let pending = synthetic.envelope("portable.json")["snapshot"].clone();
    assert_eq!(pending["execution_tracking"], "pending_unknown");
    assert_eq!(pending["blockers"][0]["code"], "EXECUTION_PENDING");
    let raw = String::from_utf8(ok(synthetic.portable("portable.json")).stdout).unwrap();
    assert!(!raw.contains(&intent), "pending intent ID is private");
    synthetic.seed(
        "execution_result",
        json!({"type": "result", "intent_id": intent, "started_unix": 1,
            "elapsed_ms": 2, "outcome": {"status": "exited", "code": 1}}),
    );
    let done = synthetic.envelope("portable.json")["snapshot"].clone();
    assert_eq!(done["execution_tracking"], "clear");
    let evidence = &done["evidence_applicability"][0];
    assert_eq!(evidence["kind"], "task_check");
    assert_eq!(evidence["effective_success"], false);
    assert_eq!(evidence["applicability"], "observed_revision");
}

#[test]
fn binding_is_private_required_and_must_match() {
    let f = Fixture::new(false);
    let binding = f.root.join(".handoff/portable-binding.json");
    fs::remove_file(&binding).unwrap();
    f.refused(
        &["docs", "--portable", "portable.json"],
        "PORTABLE_BINDING_MISSING",
    );
    f.bind(PROJECT, OTHER);
    f.refused(
        &["docs", "--portable", "portable.json"],
        "PORTABLE_BINDING_MISMATCH",
    );
    f.bind(OTHER, &f.init_id());
    f.refused(
        &["docs", "--portable", "portable.json"],
        "PORTABLE_BINDING_MISMATCH",
    );
    let init = f.init_id();
    for bad in [
        "not json".to_owned(),
        format!(
            r#"{{"portable_binding":1,"project_id":"{PROJECT}","journal_init_id":"{init}","journal_init_id":"{init}"}}"#
        ),
        format!(r#"{{"portable_binding":2,"project_id":"{PROJECT}","journal_init_id":"{init}"}}"#),
        format!(
            r#"{{"portable_binding":1,"project_id":"{PROJECT}","journal_init_id":"{init}","extra":1}}"#
        ),
        format!(
            r#"{{"portable_binding":1,"project_id":"{}","journal_init_id":"{init}"}}"#,
            PROJECT.to_uppercase()
        ),
    ] {
        fs::write(&binding, &bad).unwrap();
        let stderr = f.refused(
            &["docs", "--portable", "portable.json"],
            "PORTABLE_BINDING_INVALID",
        );
        assert!(!stderr.contains(&init) && !stderr.contains(PROJECT));
    }
    // The binding is never tracked: it lives in the ignored journal directory.
    let tracked = String::from_utf8(f.git(&["ls-files"]).stdout).unwrap();
    assert!(!tracked.contains("portable-binding"));
}

#[test]
fn dirty_source_is_refused_without_output() {
    let f = Fixture::new(false);
    fs::write(f.root.join("wip.txt"), "unfinished").unwrap();
    f.refused(
        &["docs", "--portable", "portable.json"],
        "PORTABLE_DIRTY_SOURCE",
    );
    fs::remove_file(f.root.join("wip.txt")).unwrap();
    fs::write(
        f.root.join("portable.json"),
        manifest("repository", &["task"]).to_string(),
    )
    .unwrap();
    f.refused(
        &["docs", "--portable", "portable.json"],
        "PORTABLE_DIRTY_SOURCE",
    );
}

#[test]
fn manifest_validation_is_strict_and_paths_are_safe() {
    let f = Fixture::new(false);
    let base = manifest("repository", &[]);
    let with = |key: &str, value: Value| {
        let mut m = base.clone();
        m[key] = value;
        m
    };
    let output = |markdown: &str, snapshot: &str| {
        with(
            "output",
            json!({"markdown": markdown, "snapshot": snapshot}),
        )
    };
    let mut cases: Vec<(Value, &str)> = vec![
        (
            with("portable_manifest", json!(2)),
            "PORTABLE_MANIFEST_INVALID",
        ),
        (with("extra", json!(true)), "PORTABLE_MANIFEST_INVALID"),
        (
            with("project_id", json!("not-a-uuid")),
            "PORTABLE_MANIFEST_INVALID",
        ),
        (
            with("project_id", json!(PROJECT.to_uppercase())),
            "PORTABLE_MANIFEST_INVALID",
        ),
        (
            with("project_id", json!("00000000-0000-0000-0000-000000000000")),
            "PORTABLE_MANIFEST_INVALID",
        ),
        (
            with("project_label", json!("<b>x</b>")),
            "PORTABLE_MANIFEST_INVALID",
        ),
        (
            with("project_label", json!("")),
            "PORTABLE_MANIFEST_INVALID",
        ),
        (
            with("audience", json!("everyone")),
            "PORTABLE_MANIFEST_INVALID",
        ),
        (
            with("fields", json!(["raw_events"])),
            "PORTABLE_FIELD_UNKNOWN",
        ),
        (with("fields", json!(["created"])), "PORTABLE_FIELD_UNKNOWN"),
        (
            with("fields", json!(["next_action", "next_action"])),
            "PORTABLE_MANIFEST_INVALID",
        ),
    ];
    for (markdown, snapshot) in [
        ("../HANDOFF.md", "s.json"),
        ("/tmp/HANDOFF.md", "s.json"),
        ("HANDOFF.md", ".handoff/s.json"),
        (".git/HANDOFF.md", "s.json"),
        // Metadata directories are matched case-insensitively.
        (".GIT/HANDOFF.md", "s.json"),
        ("docs/.Git/HANDOFF.md", "s.json"),
        ("HANDOFF.md", ".HANDOFF/s.json"),
        ("HANDOFF.md", "docs/.HandOff/s.json"),
        ("docs/./HANDOFF.md", "s.json"),
        ("docs\\HANDOFF.md", "s.json"),
        ("HANDOFF.txt", "s.json"),
        ("HANDOFF.md", "s.yaml"),
        ("", "s.json"),
        ("same.md", "same.md"),
        ("C:/HANDOFF.md", "s.json"),
        ("docs/a:b.md", "s.json"),
        ("docs/CON.md", "s.json"),
        ("docs/con.tar.md", "s.json"),
        ("HANDOFF.md", "nul.json"),
        ("docs/x./HANDOFF.md", "s.json"),
        ("docs /HANDOFF.md", "s.json"),
        ("docs/a?.md", "s.json"),
        ("docs/a*.md", "s.json"),
        ("docs/a|b.md", "s.json"),
        ("docs/\u{e9}.md", "s.json"),
    ] {
        cases.push((output(markdown, snapshot), "PORTABLE_OUTPUT_PATH_UNSAFE"));
    }
    for (i, (value, code)) in cases.iter().enumerate() {
        let name = format!("m{i}.json");
        let m = f.committed_manifest(&name, value);
        f.refused(&["docs", "--portable", &m], code);
    }
    // Duplicate keys are rejected even though plain JSON parsers accept them.
    let dup = format!(
        r#"{{"portable_manifest":1,"project_id":"{PROJECT}","project_id":"{OTHER}","project_label":"x","audience":"repository","fields":[],"output":{{"markdown":"a.md","snapshot":"a.json"}}}}"#
    );
    fs::write(f.root.join("dup.json"), dup).unwrap();
    f.commit("dup");
    ok(f.cli(&["checkpoint", "dup", "next"]));
    f.refused(
        &["docs", "--portable", "dup.json"],
        "PORTABLE_MANIFEST_INVALID",
    );
    // Manifests outside the repository or under private directories are refused.
    let outside = f.root.with_extension("outside.json");
    fs::write(&outside, base.to_string()).unwrap();
    f.refused(
        &["docs", "--portable", outside.to_str().unwrap()],
        "PORTABLE_MANIFEST_PATH",
    );
    fs::remove_file(outside).unwrap();
    let private = f.root.join(".handoff/m.json");
    fs::write(&private, base.to_string()).unwrap();
    f.refused(
        &["docs", "--portable", private.to_str().unwrap()],
        "PORTABLE_MANIFEST_PATH",
    );
    fs::remove_file(private).unwrap();
    // Mixed-case metadata directories are private too. Only the temporary
    // manifest is removed: on case-insensitive file systems `.HANDOFF` and
    // `.Git` alias the fixture's real journal and Git directories.
    for dir in [".HANDOFF", ".Git", "docs/.HandOff"] {
        let parent = f.root.join(dir);
        fs::create_dir_all(&parent).unwrap();
        let path = parent.join("m.json");
        fs::write(&path, base.to_string()).unwrap();
        f.refused(
            &["docs", "--portable", path.to_str().unwrap()],
            "PORTABLE_MANIFEST_PATH",
        );
        fs::remove_file(&path).unwrap();
    }
    // Diagnostics never echo manifest input values.
    for (name, value) in [
        (
            "leak-type.json",
            with("project_label", json!(["CANARY-LABEL-6e1d"])),
        ),
        (
            "leak-field.json",
            with("CANARY-FIELD-2b7a", json!("CANARY-VALUE-8c5f")),
        ),
        (
            "leak-audience.json",
            with("audience", json!("CANARY-AUD-31fe")),
        ),
        (
            "leak-fields.json",
            with("fields", json!(["CANARY-SEL-90ad"])),
        ),
        ("leak-id.json", with("project_id", json!("CANARY-ID-5a0c"))),
    ] {
        let m = f.committed_manifest(name, &value);
        let output = f.cli(&["docs", "--portable", &m]);
        assert!(!output.status.success());
        assert!(
            !String::from_utf8_lossy(&output.stderr).contains("CANARY"),
            "{name}"
        );
    }
    fs::write(
        f.root.join("leak-syntax.json"),
        "{\"portable_manifest\": CANARY-SYNTAX}",
    )
    .unwrap();
    f.commit("syntax");
    ok(f.cli(&["checkpoint", "syntax", "next"]));
    let stderr = f.refused(
        &["docs", "--portable", "leak-syntax.json"],
        "PORTABLE_MANIFEST_INVALID",
    );
    assert!(!stderr.contains("CANARY") && stderr.contains("line 1"));
    // Oversized manifest.
    fs::write(f.root.join("big.json"), " ".repeat(70_000)).unwrap();
    f.commit("big");
    ok(f.cli(&["checkpoint", "big", "next"]));
    f.refused(
        &["docs", "--portable", "big.json"],
        "PORTABLE_MANIFEST_INVALID",
    );
}

#[test]
fn portable_conflicts_with_legacy_and_selection_flags() {
    let f = Fixture::new(false);
    let journal = f.journal_digest();
    let commit = f.head();
    for extra in [
        vec!["--check", "x.md"],
        vec!["--state-version", "1"],
        vec![
            "--task-contract",
            "t.json",
            "--contract-commit",
            commit.as_str(),
        ],
        vec![
            "--task-contract",
            "t.json",
            "--contract-commit",
            commit.as_str(),
            "--readiness",
        ],
        vec![
            "--task-contract",
            "t.json",
            "--contract-commit",
            commit.as_str(),
            "--expected-project-id",
            PROJECT,
        ],
    ] {
        let mut args = vec!["docs", "--portable", "portable.json"];
        args.extend(extra.iter().copied());
        let output = f.cli(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("cannot be used with"));
    }
    assert_eq!(journal, f.journal_digest());
    // Portable support is limited to docs.
    assert_eq!(
        f.cli(&["packet", "--portable", "portable.json"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        f.cli(&["status", "--portable", "portable.json"])
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn manifest_path_is_resolved_like_other_cli_paths() {
    let f = Fixture::new(false);
    let absolute = f.root.join("portable.json");
    let a = ok(f.portable(absolute.to_str().unwrap())).stdout;
    let b = ok(Command::new(env!("CARGO_BIN_EXE_handoff"))
        .current_dir(&f.root)
        .args(["docs", "--portable", "portable.json"])
        .output()
        .unwrap())
    .stdout;
    assert_eq!(a, b);
}

#[test]
fn manifest_must_be_tracked_in_the_subject_commit() {
    let f = Fixture::new(false);
    // Untracked: present in the working tree only.
    fs::write(
        f.root.join("untracked.json"),
        manifest("repository", &[]).to_string(),
    )
    .unwrap();
    f.refused(
        &["docs", "--portable", "untracked.json"],
        "PORTABLE_MANIFEST_NOT_IN_SUBJECT",
    );
    fs::remove_file(f.root.join("untracked.json")).unwrap();
    // Ignored: the tree is clean, but the manifest is not part of the subject.
    fs::write(f.root.join(".gitignore"), "/.handoff/\n/ignored/\n").unwrap();
    f.commit("ignore rule");
    ok(f.cli(&["checkpoint", "ignore rule", "next"]));
    fs::create_dir(f.root.join("ignored")).unwrap();
    fs::write(
        f.root.join("ignored/m.json"),
        manifest("repository", &[]).to_string(),
    )
    .unwrap();
    assert!(String::from_utf8(f.git(&["status", "--porcelain"]).stdout)
        .unwrap()
        .is_empty());
    f.refused(
        &["docs", "--portable", "ignored/m.json"],
        "PORTABLE_MANIFEST_NOT_IN_SUBJECT",
    );
    // Committed bytes, not working-tree bytes, define the manifest.
    let committed = fs::read(f.root.join("portable.json")).unwrap();
    f.git(&["update-index", "--skip-worktree", "portable.json"]);
    fs::write(
        f.root.join("portable.json"),
        manifest("public", &["blockers"]).to_string(),
    )
    .unwrap();
    let envelope = f.envelope("portable.json");
    assert_eq!(
        envelope["snapshot"]["manifest_digest"]["value"],
        sha256(&committed)
    );
    assert_eq!(envelope["snapshot"]["audience"], "repository");
}

#[test]
fn other_project_task_evidence_is_not_local_but_still_blocks() {
    let f = Fixture::new(true);
    let foreign = f.seed("execution_intent", f.intent(OTHER));
    let pending = f.envelope("portable.json")["snapshot"].clone();
    assert_eq!(pending["blockers"][0]["code"], "EXECUTION_PENDING");
    assert_eq!(pending["execution_tracking"], "pending_unknown");
    f.seed(
        "execution_result",
        json!({"type": "result", "intent_id": foreign,
        "started_unix": 1, "elapsed_ms": 2, "outcome": {"status": "exited", "code": 0}}),
    );
    let local = f.seed("execution_intent", f.intent(PROJECT));
    f.seed(
        "execution_result",
        json!({"type": "result", "intent_id": local,
        "started_unix": 1, "elapsed_ms": 2, "outcome": {"status": "exited", "code": 1}}),
    );
    let envelope = f.envelope("portable.json");
    let snapshot = &envelope["snapshot"];
    assert_eq!(snapshot["evidence_other_project_omitted"], 1);
    let evidence = snapshot["evidence_applicability"].as_array().unwrap();
    assert_eq!(evidence.len(), 1);
    assert_eq!(evidence[0]["effective_success"], false);
    assert!(region(&envelope).contains("1 task-check record(s) declaring another project omitted"));
    let raw = String::from_utf8(ok(f.portable("portable.json")).stdout).unwrap();
    assert!(!raw.contains(OTHER));
}

/// Changes the second `git status` answer to simulate a source change between
/// the two observations, deterministically, without changing the binary.
#[cfg(unix)]
#[test]
fn source_change_during_observation_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new(false);
    let shim = f.root.with_extension("gitshim");
    fs::create_dir(&shim).unwrap();
    let counter = shim.join("count");
    let script = format!(
        "#!/bin/sh\ncase \" $* \" in *\" status \"*)\n  n=$(cat '{c}' 2>/dev/null || echo 0); n=$((n+1)); echo $n > '{c}'\n  if [ \"$n\" -ge 2 ]; then echo ' M changed-during-observation'; exit 0; fi;;\nesac\nPATH=\"$SHIM_REAL_PATH\" exec git \"$@\"\n",
        c = counter.display()
    );
    fs::write(shim.join("git"), script).unwrap();
    fs::set_permissions(shim.join("git"), fs::Permissions::from_mode(0o755)).unwrap();
    let real = std::env::var("PATH").unwrap();
    let journal = f.journal_digest();
    let output = Command::new(env!("CARGO_BIN_EXE_handoff"))
        .current_dir(&f.root)
        .env("PATH", format!("{}:{real}", shim.display()))
        .env("SHIM_REAL_PATH", &real)
        .args([
            "--project",
            f.root.to_str().unwrap(),
            "docs",
            "--portable",
            "portable.json",
        ])
        .output()
        .unwrap();
    fs::remove_dir_all(&shim).unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("PORTABLE_UNSTABLE_SOURCE"));
    assert_eq!(journal, f.journal_digest());
}

#[cfg(unix)]
#[test]
fn symlinked_outputs_manifests_and_bindings_are_refused_on_unix() {
    symlink_refusals(|target, link| std::os::unix::fs::symlink(target, link));
}

/// Windows symlink creation needs Developer Mode or elevation. Where it is
/// unavailable the test reports an explicit skip instead of passing silently.
#[cfg(windows)]
#[test]
fn symlinked_outputs_manifests_and_bindings_are_refused_on_windows() {
    let probe = std::env::temp_dir().join(format!("handoff-symlink-probe-{}", Uuid::new_v4()));
    let target = std::env::temp_dir().join(format!("handoff-symlink-target-{}", Uuid::new_v4()));
    fs::write(&target, "probe").unwrap();
    let available = std::os::windows::fs::symlink_file(&target, &probe).is_ok();
    let _ = fs::remove_file(&probe);
    let _ = fs::remove_file(&target);
    if !available {
        eprintln!("SKIPPED: symlink creation unavailable on this Windows host");
        return;
    }
    symlink_refusals(|target, link| {
        if target.is_dir() {
            std::os::windows::fs::symlink_dir(target, link)
        } else {
            std::os::windows::fs::symlink_file(target, link)
        }
    });
}

fn symlink_refusals(link: impl Fn(&std::path::Path, &std::path::Path) -> std::io::Result<()>) {
    let f = Fixture::new(false);
    let outside = f.root.with_extension("outside");
    fs::create_dir(&outside).unwrap();
    link(&outside, &f.root.join("linkdir")).unwrap();
    let mut m = manifest("repository", &[]);
    m["output"]["markdown"] = json!("linkdir/HANDOFF.md");
    let name = f.committed_manifest("linkout.json", &m);
    f.refused(
        &["docs", "--portable", &name],
        "PORTABLE_OUTPUT_PATH_UNSAFE",
    );
    link(&f.root.join("portable.json"), &f.root.join("alias.json")).unwrap();
    f.commit("links");
    ok(f.cli(&["checkpoint", "links", "next"]));
    f.refused(
        &["docs", "--portable", "alias.json"],
        "PORTABLE_MANIFEST_PATH",
    );
    let binding = f.root.join(".handoff/portable-binding.json");
    let target = outside.join("binding.json");
    fs::rename(&binding, &target).unwrap();
    link(&target, &binding).unwrap();
    f.refused(
        &["docs", "--portable", "portable.json"],
        "PORTABLE_BINDING_INVALID",
    );
    fs::remove_dir_all(outside).unwrap();
}
