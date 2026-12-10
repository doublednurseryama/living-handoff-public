use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};
use uuid::Uuid;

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

    fn record(&self, conn: &Connection, kind: &str, execution: Value) -> String {
        let id = Uuid::new_v4().to_string();
        let event = json!({
            "id": id, "schema": 2, "kind": kind, "note": "", "next": "",
            "revision": {"commit": self.commit, "dirty": false}, "execution": execution,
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
    f.denied(&f.run_args(), "check failed or source changed");
    let events = f.projection("export");
    let result = &events[3]["event"]["execution"];
    assert_eq!(result["intent_id"], events[2]["event"]["id"]);
    assert_eq!(result["outcome"]["status"], "exited");
    assert_ne!(result["outcome"]["code"], 0);
    assert!(f.projection("packet")["pending_execution_intent"].is_null());
}

#[cfg(target_os = "linux")]
#[test]
fn missing_timeout_records_launch_failure_and_allows_an_approved_retry() {
    let f = Fixture::new(true);
    let git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("git"))
        .find(|path| path.is_file())
        .unwrap()
        .canonicalize()
        .unwrap();
    let git_only = f.root.join("target/git-only");
    fs::create_dir_all(&git_only).unwrap();
    std::os::unix::fs::symlink(git, git_only.join("git")).unwrap();
    let output = f
        .command(&f.run_args())
        .env("PATH", git_only)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("failure recorded locally"));

    let events = f.projection("export");
    let intent = &events[2]["event"];
    let failure = &events[3]["event"];
    assert_eq!(failure["execution"]["intent_id"], intent["id"]);
    assert_eq!(
        failure["execution"]["outcome"],
        json!({"status": "launch_failed"})
    );
    assert_eq!(failure["revision"], intent["revision"]);
    assert!(f.projection("packet")["pending_execution_intent"].is_null());

    f.denied(&f.run_args()[..7], "--approve required");
    assert_eq!(f.projection("export"), events);
    checked(f.cli(&f.run_args()));
    let events = f.projection("export");
    assert_eq!(events.as_array().unwrap().len(), 6);
    assert_ne!(events[4]["event"]["id"], intent["id"]);
    assert_eq!(
        events[5]["event"]["execution"]["intent_id"],
        events[4]["event"]["id"]
    );
    assert_eq!(events[5]["event"]["execution"]["outcome"]["code"], 0);
}
