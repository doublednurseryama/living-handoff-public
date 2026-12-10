use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use uuid::Uuid;

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_handoff"))
        .arg("--project")
        .arg(root)
        .args(args)
        .output()
        .unwrap()
}

fn setup(root: &Path, name: &str, task: &str) {
    fs::create_dir(root).unwrap();
    for args in [
        &["init"][..],
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--allow-empty",
            "-m",
            "baseline",
        ][..],
    ] {
        assert!(Command::new("git")
            .current_dir(root)
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    assert!(cli(root, &["init", name]).status.success());
    assert!(cli(root, &["start", task, "Read fixture"]).status.success());
}

#[test]
fn explicit_project_journals_are_isolated() {
    let fixture =
        Fixture(std::env::temp_dir().join(format!("handoff-isolation-{}", Uuid::new_v4())));
    fs::create_dir(&fixture.0).unwrap();
    let a = fixture.0.join("a");
    let b = fixture.0.join("b");
    setup(&a, "Project Alpha", "Alpha task");
    setup(&b, "Project Beta", "Beta task");
    let b_before = cli(&b, &["packet"]);
    assert!(b_before.status.success());
    assert!(cli(&a, &["park"]).status.success());
    let a_after = cli(&a, &["packet"]);
    assert!(a_after.status.success());
    let a_state: serde_json::Value = serde_json::from_slice(&a_after.stdout).unwrap();
    assert_eq!(a_state["project"], "Project Alpha");
    assert_eq!(a_state["checkpoint"]["kind"], "park");
    let b_after = cli(&b, &["packet"]);
    assert!(b_after.status.success());
    assert_eq!(b_before.stdout, b_after.stdout);
    let b_state: serde_json::Value = serde_json::from_slice(&b_after.stdout).unwrap();
    assert_eq!(b_state["project"], "Project Beta");
    assert_eq!(b_state["task"], "Beta task");
    assert!(cli(&b, &["verify"]).status.success());
    assert!(!cli(&a, &["verify"]).status.success());
    assert!(cli(&a, &["audit"]).status.success());
    assert!(cli(&b, &["audit"]).status.success());
}
