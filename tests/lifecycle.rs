use std::{fs, process::Command};
use uuid::Uuid;

#[test]
fn offline_journal_lifecycle() {
    let root = std::env::temp_dir().join(format!("handoff-test-{}", Uuid::new_v4()));
    fs::create_dir(&root).unwrap();
    let git = |args: &[&str]| {
        assert!(Command::new("git")
            .current_dir(&root)
            .args(args)
            .status()
            .unwrap()
            .success());
    };
    git(&["init"]);
    git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--allow-empty",
        "-m",
        "baseline",
    ]);
    fs::write(root.join(".git/info/exclude"), ".handoff/\n").unwrap();
    let cli = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_handoff"))
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap()
    };
    assert!(cli(&["init", "Fixture"]).status.success());
    assert!(!cli(&["init", "Duplicate"]).status.success());
    assert!(cli(&["start", "Task", "Run fixture tests"])
        .status
        .success());
    assert!(cli(&["checkpoint", "Progress", "Continue fixture"])
        .status
        .success());
    assert!(cli(&["verify"]).status.success());
    assert!(cli(&["audit"]).status.success());
    let docs = cli(&["docs"]);
    assert!(docs.status.success());
    assert_eq!(docs.stdout, cli(&["docs"]).stdout);
    assert!(String::from_utf8_lossy(&docs.stdout).contains("Continue fixture"));
    fs::write(root.join(".handoff/status.md"), &docs.stdout).unwrap();
    assert!(cli(&["docs", "--check", ".handoff/status.md"])
        .status
        .success());
    assert!(!cli(&["run-check"]).status.success());
    assert!(cli(&["park"]).status.success());
    assert!(!cli(&["docs", "--check", ".handoff/status.md"])
        .status
        .success());
    assert!(String::from_utf8_lossy(&cli(&["docs"]).stdout).contains("project parked"));
    assert!(!cli(&["run-check", "--approve"]).status.success());
    assert!(!cli(&["verify"]).status.success());
    assert!(!cli(&["checkpoint", "Unauthorized", "Continue"])
        .status
        .success());
    assert!(cli(&["resume"]).status.success());
    let output = cli(&["export"]);
    assert!(output.status.success());
    let events: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(events.as_array().unwrap().len(), 5);
    let packet = cli(&["packet"]);
    assert!(packet.status.success());
    let packet: serde_json::Value = serde_json::from_slice(&packet.stdout).unwrap();
    assert_eq!(packet["project"], "Fixture");
    assert_eq!(packet["task"], "Task");
    assert_eq!(packet["checkpoint"]["next"], "Continue fixture");
    assert_eq!(packet["execution_readiness"], "not_fully_verified");
    assert!(packet["blockers"].as_array().unwrap().is_empty());
    let docs = cli(&["docs"]);
    assert!(docs.status.success());
    fs::write(root.join(".handoff/status.md"), &docs.stdout).unwrap();
    assert!(cli(&["docs", "--check", ".handoff/status.md"])
        .status
        .success());
    fs::write(root.join(".handoff/status.md"), "edited").unwrap();
    assert!(!cli(&["docs", "--check", ".handoff/status.md"])
        .status
        .success());
    fs::write(root.join(".handoff/status.md"), &docs.stdout).unwrap();
    fs::write(root.join("dirty.txt"), "uncommitted").unwrap();
    assert!(!cli(&["docs", "--check", ".handoff/status.md"])
        .status
        .success());
    let packet = cli(&["packet"]);
    let packet: serde_json::Value = serde_json::from_slice(&packet.stdout).unwrap();
    assert!(!packet["blockers"].as_array().unwrap().is_empty());
    assert!(!cli(&["verify"]).status.success());
    assert!(cli(&["audit"]).status.success()); // dirty source is not journal corruption
    let db = rusqlite::Connection::open(root.join(".handoff/journal.sqlite3")).unwrap();
    db.execute(
        "UPDATE events SET payload=json_set(payload, '$.kind', 'resume') WHERE seq=2",
        [],
    )
    .unwrap();
    assert!(!cli(&["audit"]).status.success());
    db.execute(
        "UPDATE events SET payload=json_set(payload, '$.kind', 'start') WHERE seq=2",
        [],
    )
    .unwrap();
    assert!(cli(&["audit"]).status.success());
    db.execute(
        "UPDATE events SET payload=json_set(payload, '$.id', 'wrong') WHERE seq=2",
        [],
    )
    .unwrap();
    drop(db);
    for args in [
        &["audit"][..],
        &["packet"][..],
        &["status"][..],
        &["verify"][..],
        &["export"][..],
        &["docs"][..],
        &["checkpoint", "bad", "bad"][..],
    ] {
        let result = cli(args);
        assert!(!result.status.success(), "{args:?}");
        assert!(String::from_utf8_lossy(&result.stderr).contains("event 2"));
    }
    fs::remove_dir_all(root).unwrap();
}
