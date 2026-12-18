#![cfg(all(target_os = "linux", target_arch = "x86_64"))]
use serde_json::{json, Value};
use std::{
    fs,
    os::unix::fs::{symlink, PermissionsExt},
    path::PathBuf,
    process::{Command, Output},
    time::Instant,
};
use uuid::Uuid;

struct Fixture {
    root: PathBuf,
    baseline: String,
    tools: PathBuf,
}
impl Fixture {
    fn new(edit: impl FnOnce(&mut Value)) -> Self {
        let root = std::env::temp_dir().join(format!("handoff-readiness-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let tools = root.join(".tools");
        fs::create_dir(&tools).unwrap();
        let mut f = Self {
            root,
            baseline: String::new(),
            tools,
        };
        f.git(&["init", "-q"]);
        fs::write(
            f.root.join(".git/info/exclude"),
            ".handoff/\n.tools/\ntarget/\n",
        )
        .unwrap();
        fs::create_dir(f.root.join("tasks")).unwrap();
        let mut contract: Value =
            serde_json::from_str(include_str!("fixtures/task-contract-v1.json")).unwrap();
        contract["inputs"] = json!(["input.txt", "readonly.txt"]);
        edit(&mut contract);
        fs::write(f.root.join("tasks/task.json"), contract.to_string()).unwrap();
        fs::write(f.root.join("input.txt"), "editable\n").unwrap();
        fs::write(f.root.join("readonly.txt"), "immutable\n").unwrap();
        f.commit();
        f.baseline = f.git(&["rev-parse", "HEAD"]);
        let git_path = std::env::split_paths(&std::env::var_os("PATH").unwrap())
            .map(|p| p.join("git"))
            .find(|p| p.is_file())
            .unwrap();
        f.script("git",&format!("if [ \"$1\" = --version ]; then printf 'git version fixture\\n'; else exec '{}' \"$@\"; fi",git_path.display()));
        for (program, version) in [
            ("rustc", "rustc fixture"),
            ("cargo", "cargo fixture"),
            ("timeout", "timeout (GNU coreutils) fixture"),
        ] {
            f.script(program,&format!("if [ \"$1\" != --version ]; then printf unexpected > '{}/.handoff/TASK-RAN'; exit 99; fi\nprintf '{version}\\n'",f.root.display()));
        }
        f.ok(&["init", "Synthetic C1"]);
        f.ok(&["start", "Read only", "Observe prerequisites"]);
        f.checkpoint();
        f
    }
    fn git(&self, args: &[&str]) -> String {
        let o = Command::new("git")
            .current_dir(&self.root)
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8(o.stdout).unwrap().trim().into()
    }
    fn commit(&self) {
        self.git(&["add", "."]);
        self.git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "synthetic readiness state",
            "--allow-empty",
        ]);
    }
    fn checkpoint(&self) {
        self.ok(&["checkpoint", "Reviewed source", "Observe prerequisites"]);
    }
    fn script(&self, name: &str, body: &str) {
        let path = self.tools.join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_handoff"))
            .arg("--project")
            .arg(&self.root)
            .args(args)
            .env("PATH", &self.tools)
            .output()
            .unwrap()
    }
    fn ok(&self, args: &[&str]) -> Output {
        let o = self.cli(args);
        assert!(
            o.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        o
    }
    fn packet(&self) -> Value {
        serde_json::from_slice(
            &self
                .ok(&[
                    "readiness",
                    "--task-contract",
                    "tasks/task.json",
                    "--contract-commit",
                    &self.baseline,
                ])
                .stdout,
        )
        .unwrap()
    }
    fn finding(&self, id: &str) -> Value {
        self.packet()["task_readiness"]["execution_prerequisites"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["id"] == id)
            .unwrap()
            .clone()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn readonly_assessment_preserves_default_views_journal_worktree_and_anchor() {
    let f = Fixture::new(|_| {});
    let default = f.ok(&["packet"]);
    let docs = f.ok(&["docs"]);
    let journal = fs::read(f.root.join(".handoff/journal.sqlite3")).unwrap();
    let status = f.git(&["status", "--porcelain"]);
    let state = f.packet();
    let assessment = &state["task_readiness"];
    assert_eq!(assessment["execution_prerequisites"]["status"], "satisfied");
    assert_eq!(assessment["execution_readiness"]["status"], "unknown");
    assert_eq!(assessment["authorization"]["status"], "unknown");
    assert_eq!(assessment["completion_evidence"]["status"], "blocked");
    assert_eq!(assessment["task_checks_executed"], false);
    assert_eq!(state, f.packet());
    let packet = f.ok(&[
        "packet",
        "--readiness",
        "--task-contract",
        "tasks/task.json",
        "--contract-commit",
        &f.baseline,
    ]);
    assert_eq!(
        serde_json::from_slice::<Value>(&packet.stdout).unwrap(),
        state
    );
    let selected_docs = f.ok(&[
        "docs",
        "--readiness",
        "--task-contract",
        "tasks/task.json",
        "--contract-commit",
        &f.baseline,
    ]);
    let text = String::from_utf8(selected_docs.stdout.clone()).unwrap();
    let section = text
        .split("## Read-only task readiness\n\n")
        .nth(1)
        .unwrap();
    let json = section
        .lines()
        .map(|s| s.strip_prefix("    ").unwrap_or(s))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(serde_json::from_str::<Value>(&json).unwrap(), *assessment);
    let path = f.root.join(".handoff/readiness.md");
    fs::write(&path, selected_docs.stdout).unwrap();
    f.ok(&[
        "docs",
        "--readiness",
        "--task-contract",
        "tasks/task.json",
        "--contract-commit",
        &f.baseline,
        "--check",
        path.to_str().unwrap(),
    ]);
    assert_eq!(default.stdout, f.ok(&["packet"]).stdout);
    assert_eq!(docs.stdout, f.ok(&["docs"]).stdout);
    assert_eq!(
        journal,
        fs::read(f.root.join(".handoff/journal.sqlite3")).unwrap()
    );
    assert_eq!(status, f.git(&["status", "--porcelain"]));
    assert!(!f.root.join(".handoff/TASK-RAN").exists());
}

#[test]
fn installed_fixed_tools_are_probed_without_task_execution() {
    let f = Fixture::new(|_| {});
    let output = Command::new(env!("CARGO_BIN_EXE_handoff"))
        .arg("--project")
        .arg(&f.root)
        .args([
            "readiness",
            "--task-contract",
            "tasks/task.json",
            "--contract-commit",
            &f.baseline,
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let state: Value = serde_json::from_slice(&output.stdout).unwrap();
    let prerequisites = &state["task_readiness"]["execution_prerequisites"];
    assert_eq!(
        prerequisites["status"], "satisfied",
        "readiness findings:\n{:#}",
        prerequisites["findings"]
    );
    assert_eq!(state["task_readiness"]["task_checks_executed"], false);
}

#[test]
fn probe_failures_unknown_labels_and_unsupported_shapes_do_not_claim_readiness() {
    let f = Fixture::new(|c| {
        c["prerequisites"]["tools"] =
            json!(["git", "rustc", "GNU timeout", "touch SHOULD-NOT-RUN"]);
    });
    f.script("rustc", "exit 23");
    fs::remove_file(f.tools.join("timeout")).unwrap();
    assert_eq!(f.finding("tool:rustc")["status"], "blocked");
    assert_eq!(f.finding("tool:GNU timeout")["status"], "blocked");
    assert_eq!(f.finding("tool:touch SHOULD-NOT-RUN")["status"], "unknown");
    assert!(!f.root.join("SHOULD-NOT-RUN").exists());
    let multiple = Fixture::new(|c| {
        c["checks"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"other","recipe":"cargo-test-offline-locked","expected_exit":0}))
    });
    assert_eq!(multiple.finding("execution_shape")["status"], "unknown");
    assert_eq!(
        multiple.packet()["task_readiness"]["execution_prerequisites"]["status"],
        "unknown"
    );
    let unknown =
        Fixture::new(|c| c["prerequisites"]["tools"] = json!(["unsupported prerequisite"]));
    let assessment = unknown.packet()["task_readiness"].clone();
    assert_eq!(assessment["execution_prerequisites"]["status"], "unknown");
    assert_eq!(assessment["execution_readiness"]["status"], "unknown");
    assert_eq!(assessment["authorization"]["status"], "unknown");
    assert_eq!(assessment["task_checks_executed"], false);
}

#[test]
fn probe_output_and_time_are_bounded_and_invalid_responses_fail() {
    let f = Fixture::new(|c| c["prerequisites"]["tools"] = json!(["rustc"]));
    f.script("rustc", "printf 'unexpected tool\\n'");
    assert_eq!(f.finding("tool:rustc")["status"], "blocked");
    f.script("rustc", "exec /usr/bin/head -c 8192 /dev/zero");
    assert!(f.finding("tool:rustc")["reason"]
        .as_str()
        .unwrap()
        .contains("bound"));
    f.script("rustc", "exec /bin/sleep 10");
    let t = Instant::now();
    assert_eq!(f.finding("tool:rustc")["status"], "blocked");
    assert!(t.elapsed().as_secs() < 6);
}

#[test]
fn source_change_during_a_probe_invalidates_the_observation() {
    let f = Fixture::new(|c| c["prerequisites"]["tools"] = json!(["rustc"]));
    f.script(
        "rustc",
        &format!(
            "printf changed > '{}/input.txt'\nprintf 'rustc fixture\\n'",
            f.root.display()
        ),
    );
    let state = f.packet();
    let findings = state["task_readiness"]["execution_prerequisites"]["findings"]
        .as_array()
        .unwrap();
    assert_eq!(
        findings
            .iter()
            .find(|v| v["id"] == "source_observation_stable")
            .unwrap()["status"],
        "blocked"
    );
    assert_eq!(
        state["task_readiness"]["execution_readiness"]["status"],
        "blocked"
    );
}

#[test]
fn missing_oversized_nonregular_and_linked_inputs_are_blocked_without_following_links() {
    let f = Fixture::new(|_| {});
    let path = f.root.join("input.txt");
    fs::remove_file(&path).unwrap();
    assert_eq!(f.finding("input:input.txt")["status"], "blocked");
    fs::write(&path, vec![b'x'; 65_537]).unwrap();
    assert!(f.finding("input:input.txt")["reason"]
        .as_str()
        .unwrap()
        .contains("64 KiB"));
    fs::remove_file(&path).unwrap();
    symlink("readonly.txt", &path).unwrap();
    assert_eq!(f.finding("input:input.txt")["status"], "blocked");
    fs::remove_file(&path).unwrap();
    fs::hard_link(f.root.join("readonly.txt"), &path).unwrap();
    assert!(f.finding("input:input.txt")["reason"]
        .as_str()
        .unwrap()
        .contains("singly-linked"));
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_eq!(f.finding("input:input.txt")["status"], "blocked");
    fs::remove_dir(&path).unwrap();
    assert!(Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap()
        .success());
    let start = Instant::now();
    assert_eq!(f.finding("input:input.txt")["status"], "blocked");
    assert!(start.elapsed().as_secs() < 3);
}

#[test]
fn intermediate_symlinks_and_missing_baseline_objects_fail_closed() {
    let f = Fixture::new(|c| c["inputs"] = json!(["nested/file.txt"]));
    fs::create_dir(f.root.join("outside")).unwrap();
    fs::write(
        f.root.join("outside/file.txt"),
        "private synthetic sentinel",
    )
    .unwrap();
    symlink("outside", f.root.join("nested")).unwrap();
    assert_eq!(f.finding("input:nested/file.txt")["status"], "blocked");
    fs::remove_file(f.root.join("nested")).unwrap();
    fs::create_dir(f.root.join("nested")).unwrap();
    fs::write(f.root.join("nested/file.txt"), "new but absent in baseline").unwrap();
    assert!(f.finding("input:nested/file.txt")["reason"]
        .as_str()
        .unwrap()
        .contains("baseline"));
}

#[test]
fn editable_and_immutable_baseline_inputs_are_distinguished() {
    let f = Fixture::new(|_| {});
    fs::write(f.root.join("input.txt"), "authorized source progress\n").unwrap();
    f.commit();
    f.checkpoint();
    assert_eq!(
        f.packet()["task_readiness"]["execution_prerequisites"]["status"],
        "satisfied"
    );
    fs::write(
        f.root.join("readonly.txt"),
        "changed tests or other immutable input\n",
    )
    .unwrap();
    f.commit();
    f.checkpoint();
    assert!(f.finding("input:readonly.txt")["reason"]
        .as_str()
        .unwrap()
        .contains("differs"));
}

#[test]
fn artifacts_are_observed_without_cleanup_or_completion_promotion() {
    let f = Fixture::new(|_| {});
    fs::create_dir(f.root.join("target")).unwrap();
    let path = f.root.join("target/result.txt");
    fs::write(&path, "fixture\n").unwrap();
    let bytes = fs::read(&path).unwrap();
    let state = f.packet();
    let a = &state["task_readiness"];
    assert_eq!(a["execution_prerequisites"]["status"], "blocked");
    assert_eq!(a["completion_evidence"]["status"], "unknown");
    assert_eq!(a["authorization"]["status"], "unknown");
    assert_eq!(bytes, fs::read(&path).unwrap());
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    assert_eq!(f.finding("fresh:target/result.txt")["status"], "blocked");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(&path, "wrong\n").unwrap();
    assert_eq!(
        f.packet()["task_readiness"]["completion_evidence"]["status"],
        "blocked"
    );
    fs::write(&path, vec![b'x'; 65_537]).unwrap();
    assert!(f.finding("fresh:target/result.txt")["reason"]
        .as_str()
        .unwrap()
        .contains("64 KiB"));
    assert_eq!(fs::metadata(&path).unwrap().len(), 65_537);
    fs::remove_file(&path).unwrap();
    symlink("../readonly.txt", &path).unwrap();
    assert_eq!(f.finding("fresh:target/result.txt")["status"], "blocked");
    assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink());
}

#[test]
fn dirty_parked_stale_and_dirty_checkpoint_guards_survive_assessment() {
    let f = Fixture::new(|_| {});
    fs::write(f.root.join("input.txt"), "WIP\n").unwrap();
    assert_eq!(f.finding("observed_source_clean")["status"], "blocked");
    f.checkpoint();
    fs::write(f.root.join("input.txt"), "editable\n").unwrap();
    assert_eq!(f.finding("checkpoint_clean")["status"], "blocked");
    f.checkpoint();
    f.ok(&["park"]);
    assert_eq!(f.finding("active")["status"], "blocked");
    f.ok(&["resume"]);
    f.commit();
    let before = f.ok(&["packet"]);
    assert_eq!(f.finding("source_reconciled")["status"], "blocked");
    assert_eq!(before.stdout, f.ok(&["packet"]).stdout);
    assert!(!f.cli(&["run-check"]).status.success());
    assert!(!f.cli(&["run-check", "--approve"]).status.success());
}

#[test]
fn legacy_success_or_failure_never_establishes_task_completion() {
    let f = Fixture::new(|_| {});
    for success in [true, false] {
        let id = Uuid::new_v4().to_string();
        let note = json!({"result":{"recipe":"cargo test --offline --locked","started_unix":1,"elapsed_ms":1,"exit_code":if success{0}else{101},"success":success},"revision_unchanged":true});
        let payload = json!({"schema":1,"id":id,"kind":"check_evidence","note":note.to_string(),"next":"","revision":{"commit":f.baseline,"dirty":false}});
        let db = rusqlite::Connection::open(f.root.join(".handoff/journal.sqlite3")).unwrap();
        db.execute(
            "INSERT INTO events(id,payload) VALUES (?1,?2)",
            rusqlite::params![id, payload.to_string()],
        )
        .unwrap();
        drop(db);
        let state = f.packet();
        assert_eq!(
            state["task_readiness"]["completion_evidence"]["findings"][0]["status"],
            "unknown"
        );
        assert_eq!(
            state["task_readiness"]["completion_evidence"]["task_completion"],
            "not_established"
        );
    }
    f.ok(&["verify"]);
}

#[test]
fn selection_is_mandatory_and_invalid_contracts_never_run_probes() {
    let f = Fixture::new(|_| {});
    f.script(
        "rustc",
        &format!(
            "printf probed > '{}/.handoff/PROBED'\nprintf 'rustc fixture\\n'",
            f.root.display()
        ),
    );
    assert!(!f.cli(&["readiness"]).status.success());
    assert!(!f.cli(&["packet", "--readiness"]).status.success());
    assert!(!f
        .cli(&[
            "readiness",
            "--approve",
            "--task-contract",
            "tasks/task.json",
            "--contract-commit",
            &f.baseline
        ])
        .status
        .success());
    let output = f.cli(&[
        "readiness",
        "--task-contract",
        "tasks/task.json",
        "--contract-commit",
        "HEAD",
    ]);
    assert!(!output.status.success());
    assert!(!f.root.join(".handoff/TASK-RAN").exists());
    assert!(!f.root.join(".handoff/PROBED").exists());
}

#[test]
fn state_v1_withholds_positive_current_completion_when_source_endpoints_change() {
    let f = Fixture::new(|c| c["prerequisites"]["tools"] = json!(["rustc"]));
    fs::create_dir(f.root.join("target")).unwrap();
    fs::write(f.root.join("target/result.txt"), "fixture\n").unwrap();
    f.script(
        "rustc",
        &format!(
            "printf changed > '{}/input.txt'\nprintf 'rustc fixture\n'",
            f.root.display(),
        ),
    );
    let journal = f.root.join(".handoff/journal.sqlite3");
    let before = fs::read(&journal).unwrap();
    let output = f.ok(&[
        "readiness",
        "--state-version",
        "1",
        "--task-contract",
        "tasks/task.json",
        "--contract-commit",
        &f.baseline,
    ]);
    let packet: Value = serde_json::from_slice(&output.stdout).unwrap();
    let legacy = packet["task_readiness"]["completion_evidence"]["findings"]
        .as_array()
        .unwrap();
    assert!(legacy
        .iter()
        .any(|f| f["id"] == "output:result" && f["status"] == "satisfied"));
    let state = &packet["project_state"];
    assert_eq!(state["source_observation"]["status"], "unstable");
    assert_eq!(state["basic_continuation"], "unknown");
    assert_eq!(state["execution_readiness"], "blocked");
    assert_eq!(
        state["task"]["assessment"]["completion_evidence"]["status"],
        "unknown"
    );
    assert!(state["task"]["assessment"]["completion_evidence"]
        .get("findings")
        .is_none());
    assert_eq!(fs::read(journal).unwrap(), before);
}

#[test]
fn versioned_read_keeps_its_snapshot_when_a_wal_writer_checkpoints_mid_assessment() {
    let f = Fixture::new(|c| c["prerequisites"]["tools"] = json!(["rustc"]));
    let conn = rusqlite::Connection::open(f.root.join(".handoff/journal.sqlite3")).unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
    let before: Value = serde_json::from_slice(&f.ok(&["status"]).stdout).unwrap();
    f.script(
        "rustc",
        &format!(
            "'{}' --project '{}' checkpoint 'Concurrent fixture checkpoint' 'Next fixture action' >/dev/null || exit 1\nprintf 'rustc fixture\n'",
            env!("CARGO_BIN_EXE_handoff"), f.root.display(),
        ),
    );
    let output = f.ok(&[
        "readiness",
        "--state-version",
        "1",
        "--task-contract",
        "tasks/task.json",
        "--contract-commit",
        &f.baseline,
    ]);
    let packet: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(packet["checkpoint"], before);
    assert_eq!(packet["project_state"]["lifecycle"]["id"], before["id"]);
    assert_eq!(
        packet["project_state"]["source_checkpoint"]["id"],
        before["id"]
    );
    assert_eq!(
        packet["project_state"]["source_observation"]["status"],
        "matching_endpoints"
    );
    let later: Value = serde_json::from_slice(&f.ok(&["status", "--json"]).stdout).unwrap();
    assert_ne!(later["lifecycle"]["id"], before["id"]);
    assert_eq!(later["lifecycle"]["next"], "Next fixture action");
}
