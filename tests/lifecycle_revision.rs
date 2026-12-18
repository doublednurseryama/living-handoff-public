use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};
use uuid::Uuid;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let fixture =
            Self(std::env::temp_dir().join(format!("handoff-revision-{}", Uuid::new_v4())));
        fs::create_dir(&fixture.0).unwrap();
        fixture.git(&["init"]);
        fs::write(fixture.0.join(".git/info/exclude"), ".handoff/\n").unwrap();
        fixture.commit("revision A");
        fixture.ok(&["init", "Revision fixture"]);
        fixture.ok(&["start", "Task", "Inspect synthetic source"]);
        fixture.ok(&["checkpoint", "Reviewed A", "Continue synthetic task"]);
        fixture
    }

    fn git(&self, args: &[&str]) {
        let result = Command::new("git")
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    fn commit(&self, message: &str) {
        self.git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--allow-empty",
            "-m",
            message,
        ]);
    }

    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_handoff"))
            .arg("--project")
            .arg(&self.0)
            .args(args)
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str]) -> Output {
        let result = self.cli(args);
        assert!(
            result.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        result
    }

    fn blocked(&self, reason: &str) {
        let result = self.cli(&["verify"]);
        assert!(
            !result.status.success(),
            "verify unexpectedly passed: {}",
            String::from_utf8_lossy(&result.stdout)
        );
        assert!(String::from_utf8_lossy(&result.stderr).contains(reason));
        let packet: Value = serde_json::from_slice(&self.ok(&["packet"]).stdout).unwrap();
        assert!(packet["blockers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_str().unwrap().contains(reason)));
        assert!(String::from_utf8_lossy(&self.ok(&["docs"]).stdout).contains(reason));
    }

    fn events(&self) -> Vec<Value> {
        serde_json::from_slice(&self.ok(&["export"]).stdout).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn changed_revision_survives_park_resume_until_explicit_checkpoint() {
    let f = Fixture::new();
    let original = f.events();
    f.commit("revision B");
    f.blocked("revision changed");
    f.ok(&["park"]);
    f.blocked("revision changed");
    assert!(!f
        .cli(&["checkpoint", "Not allowed while parked", "Continue"])
        .status
        .success());
    f.ok(&["resume"]);
    // This assertion fails against the original implementation: resume blessed B.
    f.blocked("revision changed");
    f.ok(&[
        "start",
        "New task is not source reconciliation",
        "Inspect B",
    ]);
    f.blocked("revision changed");
    let denied = f.cli(&["run-check", "--approve"]);
    assert!(!denied.status.success());
    assert!(String::from_utf8_lossy(&denied.stderr).contains("checkpointed revision required"));
    f.ok(&[
        "checkpoint",
        "Explicitly reviewed B",
        "Continue synthetic task",
    ]);
    f.ok(&["verify"]);
    f.ok(&["park"]);
    f.ok(&["resume"]);
    f.ok(&["verify"]);
    assert_eq!(&f.events()[..original.len()], original.as_slice());
}

#[test]
fn dirty_lifecycle_observation_does_not_capture_wip_or_reconcile_head() {
    let f = Fixture::new();
    f.commit("revision B");
    fs::write(f.0.join("unsaved.txt"), "synthetic WIP").unwrap();
    f.ok(&["park"]);
    f.blocked("revision changed");
    let denied = f.cli(&["resume"]);
    assert!(!denied.status.success());
    assert!(String::from_utf8_lossy(&denied.stderr).contains("dirty"));
    fs::remove_file(f.0.join("unsaved.txt")).unwrap();
    f.ok(&["resume"]);
    f.blocked("revision changed");
    f.ok(&["checkpoint", "Reviewed clean B; WIP discarded", "Continue"]);
    f.ok(&["verify"]);
}

#[test]
fn dirty_checkpoint_remains_blocked_after_cleaning_and_lifecycle_transitions() {
    let f = Fixture::new();
    fs::write(f.0.join("unsaved.txt"), "synthetic WIP").unwrap();
    f.ok(&[
        "checkpoint",
        "Dirty observation only",
        "Review discarded WIP",
    ]);
    f.blocked("dirty");
    fs::remove_file(f.0.join("unsaved.txt")).unwrap();
    f.ok(&["park"]);
    f.ok(&["resume"]);
    f.blocked("dirty");
    let verify = f.cli(&["verify"]);
    assert_eq!(verify.status.code(), Some(1));
    assert!(verify.stdout.is_empty());
    assert_eq!(
        verify.stderr,
        b"handoff: working tree dirty; WIP recovery not implemented\n",
    );
    f.ok(&["checkpoint", "Explicit clean reconciliation", "Continue"]);
    f.ok(&["verify"]);
}

#[test]
fn unchanged_revision_lifecycle_and_read_only_commands_preserve_journal() {
    let f = Fixture::new();
    // A dirty lifecycle observation alone does not invalidate a clean source checkpoint.
    fs::write(f.0.join("unsaved.txt"), "temporary synthetic WIP").unwrap();
    f.ok(&["park"]);
    assert!(!f.cli(&["resume"]).status.success());
    fs::remove_file(f.0.join("unsaved.txt")).unwrap();
    f.ok(&["resume"]);
    f.ok(&["verify"]);
    f.ok(&["park"]);
    f.ok(&["resume"]);
    f.ok(&["verify"]);
    let docs = f.ok(&["docs"]);
    let projection = f.0.join(".handoff/status.md");
    fs::write(&projection, docs.stdout).unwrap();
    let db = f.0.join(".handoff/journal.sqlite3");
    let before = fs::read(&db).unwrap();
    for command in ["status", "packet", "docs", "export", "audit", "verify"] {
        f.ok(&[command]);
    }
    f.ok(&["docs", "--check", projection.to_str().unwrap()]);
    assert_eq!(before, fs::read(&db).unwrap());
    f.commit("revision B");
    f.blocked("revision changed");
    assert!(!f
        .cli(&["docs", "--check", projection.to_str().unwrap()])
        .status
        .success());
    assert_eq!(before, fs::read(&db).unwrap());
}

#[test]
fn legacy_schema_one_lifecycle_records_are_read_without_rewriting_history() {
    let f = Fixture::new();
    let original = f.events();
    f.commit("revision B");
    let output = Command::new("git")
        .current_dir(&f.0)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    let commit = String::from_utf8(output.stdout).unwrap().trim().to_owned();
    let path = f.0.join(".handoff/journal.sqlite3");
    let db = rusqlite::Connection::open(&path).unwrap();
    // Exact schema-1 payload shape emitted by the old CLI, including its bypass.
    for kind in ["park", "resume"] {
        let id = Uuid::new_v4().to_string();
        let event = serde_json::json!({"schema":1,"id":id,"kind":kind,"note":"Reviewed A","next":"Continue synthetic task","revision":{"commit":commit,"dirty":false}});
        db.execute(
            "INSERT INTO events (id,payload) VALUES (?1,?2)",
            rusqlite::params![id, event.to_string()],
        )
        .unwrap();
    }
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |row| row.get::<_, i32>(0))
            .unwrap(),
        1
    );
    drop(db);
    let before = fs::read(&path).unwrap();
    f.ok(&["audit"]);
    f.blocked("revision changed");
    assert_eq!(before, fs::read(&path).unwrap());
    let history = f.events();
    assert_eq!(&history[..original.len()], original.as_slice());
    f.ok(&["checkpoint", "Explicitly reconciled legacy B", "Continue"]);
    f.ok(&["verify"]);
    assert_eq!(&f.events()[..history.len()], history.as_slice());
}
