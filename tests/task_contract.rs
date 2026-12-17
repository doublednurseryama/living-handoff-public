use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Output, Stdio},
};
use uuid::Uuid;

const CONTRACT: &str = include_str!("fixtures/task-contract-v1.json");
struct Fixture {
    root: PathBuf,
    commit: String,
}
impl Fixture {
    fn object_bytes(&self, kind: &str, oid: &str) -> Vec<u8> {
        let output = Command::new("git")
            .current_dir(&self.root)
            .args(["--no-replace-objects", "cat-file", kind, oid])
            .output()
            .unwrap();
        assert!(output.status.success());
        output.stdout
    }
    fn object_snapshot(&self) -> Vec<(PathBuf, Vec<u8>)> {
        fn collect(dir: &std::path::Path, rows: &mut Vec<(PathBuf, Vec<u8>)>) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    collect(&path, rows);
                } else {
                    rows.push((path.clone(), fs::read(path).unwrap()));
                }
            }
        }
        let mut rows = Vec::new();
        collect(&self.root.join(".git/objects"), &mut rows);
        rows.sort();
        rows
    }
    fn raw_object(&self, kind: &str, bytes: &[u8]) -> String {
        let mut child = Command::new("git")
            .current_dir(&self.root)
            .args(["hash-object", "-w", "-t", kind, "--no-filters", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(bytes).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }
    fn substitute(&self, original: &str, replacement: &str) {
        let object = |oid: &str| {
            self.root
                .join(".git/objects")
                .join(&oid[..2])
                .join(&oid[2..])
        };
        fs::remove_file(object(original)).unwrap();
        fs::copy(object(replacement), object(original)).unwrap();
    }
    fn new() -> Self {
        Self::with_format("sha1")
    }
    fn with_format(format: &str) -> Self {
        let root = std::env::temp_dir().join(format!("handoff-contract-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let mut f = Self {
            root,
            commit: String::new(),
        };
        f.git(&["init", "--object-format", format]);
        // These fixtures remove or replace loose objects directly.
        f.git(&["config", "gc.auto", "0"]);
        f.git(&["config", "maintenance.auto", "false"]);
        fs::write(f.root.join(".git/info/exclude"), ".handoff/\ntarget/\n").unwrap();
        fs::create_dir(f.root.join("tasks")).unwrap();
        fs::write(f.root.join("tasks/task.json"), CONTRACT).unwrap();
        fs::write(f.root.join("input.txt"), "synthetic input\n").unwrap();
        f.save("contract baseline");
        f.ok(&["init", "Same display name is not identity"]);
        f.ok(&["start", "Synthetic task", "Inspect contract"]);
        f.ok(&["checkpoint", "Reviewed baseline", "Inspect contract"]);
        f
    }
    fn git(&self, args: &[&str]) -> String {
        let o = Command::new("git")
            .current_dir(&self.root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        String::from_utf8(o.stdout).unwrap().trim().into()
    }
    fn save(&mut self, message: &str) {
        self.git(&["add", "."]);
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
        self.commit = self.git(&["rev-parse", "HEAD"]);
    }
    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_handoff"))
            .arg("--project")
            .arg(&self.root)
            .args(args)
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
    fn selected(&self, command: &str, commit: &str, path: &str) -> Output {
        self.cli(&[
            command,
            "--task-contract",
            path,
            "--contract-commit",
            commit,
        ])
    }
    fn state(&self, commit: &str) -> Value {
        let o = self.selected("packet", commit, "tasks/task.json");
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        serde_json::from_slice(&o.stdout).unwrap()
    }
    fn denied(&self, args: &[&str], reason: &str) {
        let o = self.cli(args);
        assert!(!o.status.success());
        assert!(
            String::from_utf8_lossy(&o.stderr).contains(reason),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
    }
}

fn replace_bytes(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let index = bytes
        .windows(from.len())
        .position(|window| window == from)
        .unwrap();
    [&bytes[..index], to, &bytes[index + from.len()..]].concat()
}
fn oid_bytes(oid: &str) -> Vec<u8> {
    oid.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn different_length_substitution_is_rejected_without_changing_journal_or_objects() {
    for format in ["sha1", "sha256"] {
        let f = Fixture::with_format(format);
        let state = f.state(&f.commit);
        let original = state["selected_task_context"]["blob_id"].as_str().unwrap();
        let altered = CONTRACT.replacen("Contract-loading", "Different-length-contract", 1);
        assert_ne!(altered.len(), CONTRACT.len());
        let replacement = f.raw_object("blob", altered.as_bytes());
        f.substitute(original, &replacement);
        // A damaged object can affect Git's worktree observation. Compare the
        // default view around the selected read while keeping the damage fixed.
        let default = f.ok(&["packet"]).stdout;
        let before = f.object_snapshot();
        let journal = fs::read(f.root.join(".handoff/journal.sqlite3")).unwrap();
        let output = f.selected("packet", &f.commit, "tasks/task.json");
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("integrity"));
        assert_eq!(before, f.object_snapshot());
        assert_eq!(
            journal,
            fs::read(f.root.join(".handoff/journal.sqlite3")).unwrap()
        );
        assert_eq!(default, f.ok(&["packet"]).stdout);
    }
}

#[test]
fn substituted_commits_root_trees_and_intermediate_tree_redirections_are_rejected() {
    for format in ["sha1", "sha256"] {
        for kind in ["commit", "root", "intermediate"] {
            let mut f = Fixture::with_format(format);
            let selected_commit = f.commit.clone();
            let original_blob = f.git(&["rev-parse", &format!("{}:tasks/task.json", f.commit)]);
            let root = f.git(&["rev-parse", &format!("{}^{{tree}}", f.commit)]);
            let subtree = f.git(&["rev-parse", &format!("{}:tasks", f.commit)]);
            let original_commit_bytes = f.object_bytes("commit", &selected_commit);
            // Keep HEAD healthy to exercise the selected historical chain.
            fs::write(
                f.root.join("tasks/task.json"),
                CONTRACT.replacen("Contract-loading", "Healthy-descendant", 1),
            )
            .unwrap();
            f.save("healthy descendant with different trees");
            let alternate_blob = f.raw_object(
                "blob",
                CONTRACT
                    .replacen("Contract-loading", "Contract-forging", 1)
                    .as_bytes(),
            );
            let alternate_subtree = f.raw_object(
                "tree",
                &replace_bytes(
                    &f.object_bytes("tree", &subtree),
                    &oid_bytes(&original_blob),
                    &oid_bytes(&alternate_blob),
                ),
            );
            let alternate_root = f.raw_object(
                "tree",
                &replace_bytes(
                    &f.object_bytes("tree", &root),
                    &oid_bytes(&subtree),
                    &oid_bytes(&alternate_subtree),
                ),
            );
            let (original, replacement) = match kind {
                "intermediate" => (subtree, alternate_subtree),
                "root" => (root, alternate_root),
                _ => {
                    let alternate_commit = f.raw_object(
                        "commit",
                        &replace_bytes(
                            &original_commit_bytes,
                            root.as_bytes(),
                            alternate_root.as_bytes(),
                        ),
                    );
                    (selected_commit.clone(), alternate_commit)
                }
            };
            assert_ne!(original, replacement);
            f.substitute(&original, &replacement);
            let output = f.selected("packet", &selected_commit, "tasks/task.json");
            assert!(
                !output.status.success(),
                "{format} {kind}: redirected chain accepted"
            );
            assert!(
                String::from_utf8_lossy(&output.stderr).contains("integrity"),
                "{format} {kind}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}

#[test]
fn missing_and_malformed_selected_tree_objects_fail_explicitly() {
    for format in ["sha1", "sha256"] {
        for malformed in [false, true] {
            let f = Fixture::with_format(format);
            let oid = f.git(&["rev-parse", &format!("{}:tasks", f.commit)]);
            let path = f.root.join(".git/objects").join(&oid[..2]).join(&oid[2..]);
            fs::remove_file(&path).unwrap();
            if malformed {
                fs::write(&path, "not a compressed Git object").unwrap();
            }
            let output = f.selected("packet", &f.commit, "tasks/task.json");
            assert!(!output.status.success());
            assert!(String::from_utf8_lossy(&output.stderr).contains("Git object lookup failed"));
        }
    }
}

#[test]
fn valid_raw_content_verification_preserves_bytes_and_writes_no_objects() {
    for format in ["sha1", "sha256"] {
        let mut f = Fixture::with_format(format);
        fs::write(f.root.join(".gitattributes"), "*.json -text\n").unwrap();
        let crlf = CONTRACT.replace('\n', "\r\n");
        fs::write(f.root.join("tasks/task.json"), &crlf).unwrap();
        f.save("raw CRLF specification");
        let before = f.object_snapshot();
        let journal = fs::read(f.root.join(".handoff/journal.sqlite3")).unwrap();
        let default = f.ok(&["packet"]).stdout;
        let selected = f.state(&f.commit);
        let blob = selected["selected_task_context"]["blob_id"]
            .as_str()
            .unwrap();
        assert_eq!(f.object_bytes("blob", blob), crlf.as_bytes());
        assert_eq!(before, f.object_snapshot());
        assert_eq!(
            journal,
            fs::read(f.root.join(".handoff/journal.sqlite3")).unwrap()
        );
        assert_eq!(default, f.ok(&["packet"]).stdout);
    }
}

#[test]
fn selected_object_metadata_and_aggregate_limits_are_enforced() {
    for format in ["sha1", "sha256"] {
        let f = Fixture::with_format(format);
        let root = f.git(&["rev-parse", &format!("{}^{{tree}}", f.commit)]);
        let commit_bytes = f.object_bytes("commit", &f.commit);
        let mut large_commit = commit_bytes.clone();
        large_commit.resize(65_537, b'x');
        let oid = f.raw_object("commit", &large_commit);
        let output = f.selected("packet", &oid, "tasks/task.json");
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("64 KiB"));
        let blob = f.git(&["rev-parse", &format!("{}:tasks/task.json", f.commit)]);
        let raw_blob = oid_bytes(&blob);
        let mut large_tree = Vec::new();
        for i in 0..4000 {
            large_tree.extend_from_slice(format!("100644 f{i:05}{}\0", "x".repeat(240)).as_bytes());
            large_tree.extend_from_slice(&raw_blob);
        }
        assert!(large_tree.len() > 1_048_576);
        let tree = f.raw_object("tree", &large_tree);
        let commit = f.raw_object(
            "commit",
            &replace_bytes(&commit_bytes, root.as_bytes(), tree.as_bytes()),
        );
        let output = f.selected("packet", &commit, "tasks/task.json");
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("1 MiB"));

        let mut filler = Vec::new();
        for i in 0..3500 {
            filler.extend_from_slice(format!("100644 f{i:05}{}\0", "x".repeat(240)).as_bytes());
            filler.extend_from_slice(&raw_blob);
        }
        let mut subtree = blob.clone();
        for index in 0..10 {
            let mut tree = Vec::new();
            if index == 0 {
                tree.extend_from_slice(&filler);
                tree.extend_from_slice(b"100644 task.json\0");
                tree.extend_from_slice(&oid_bytes(&subtree));
            } else {
                tree.extend_from_slice(b"40000 a\0");
                tree.extend_from_slice(&oid_bytes(&subtree));
                tree.extend_from_slice(&filler);
            }
            assert!(tree.len() <= 1_048_576);
            subtree = f.raw_object("tree", &tree);
        }
        let commit = f.raw_object(
            "commit",
            &replace_bytes(&commit_bytes, root.as_bytes(), subtree.as_bytes()),
        );
        let output = f.selected("packet", &commit, &("a/".repeat(9) + "task.json"));
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("8 MiB"),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn same_length_substituted_blob_is_rejected_by_content_identity() {
    for format in ["sha1", "sha256"] {
        let f = Fixture::with_format(format);
        let original = f.state(&f.commit)["selected_task_context"]["blob_id"]
            .as_str()
            .unwrap()
            .to_owned();
        let altered = CONTRACT.replacen("Contract-loading", "Contract-forging", 1);
        assert_eq!(altered.len(), CONTRACT.len());
        assert_ne!(altered, CONTRACT);
        let replacement = f.raw_object("blob", altered.as_bytes());
        assert_ne!(original, replacement);
        f.substitute(&original, &replacement);
        let result = f.selected("packet", &f.commit, "tasks/task.json");
        assert!(
            !result.status.success(),
            "{format}: substituted valid JSON accepted under original blob identity"
        );
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("integrity"),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[test]
fn sha256_selection_uses_real_objects_despite_replacement_refs() {
    let mut f = Fixture::with_format("sha256");
    let original_commit = f.commit.clone();
    let original = f.state(&original_commit)["selected_task_context"].clone();
    assert_eq!(original_commit.len(), 64);
    assert_eq!(original["blob_id"].as_str().unwrap().len(), 64);
    let mut contract: Value = serde_json::from_str(CONTRACT).unwrap();
    contract["objective"] = "Replacement content must not replace the pinned object".into();
    fs::write(f.root.join("tasks/task.json"), contract.to_string()).unwrap();
    f.save("different object");
    f.git(&["replace", &original_commit, &f.commit]);
    assert_eq!(original, f.state(&original_commit)["selected_task_context"]);
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn deterministic_context_and_default_views_preserve_journal_and_anchor() {
    let f = Fixture::new();
    let db = f.root.join(".handoff/journal.sqlite3");
    let bytes = fs::read(&db).unwrap();
    let default = f.ok(&["packet"]);
    let default_docs = f.ok(&["docs"]);
    let base: Value = serde_json::from_slice(&default.stdout).unwrap();
    assert!(base.get("selected_task_context").is_none());
    let state = f.state(&f.commit);
    assert_eq!(state, f.state(&f.commit));
    let context = &state["selected_task_context"];
    assert_eq!(context["source_baseline"], f.commit);
    assert_eq!(
        context["blob_id"],
        f.git(&["rev-parse", &format!("{}:tasks/task.json", f.commit)])
    );
    assert_eq!(
        context["specification"],
        serde_json::from_str::<Value>(CONTRACT).unwrap()
    );
    assert_eq!(context["journal_binding"], "not_established");
    assert_eq!(
        context["content_identity"],
        "verified_selected_commit_tree_blob_chain"
    );
    assert_eq!(context["readiness"], "not_evaluated");
    let mut without_context = state.clone();
    without_context
        .as_object_mut()
        .unwrap()
        .remove("selected_task_context");
    assert_eq!(without_context, base);
    let docs = f.selected("docs", &f.commit, "tasks/task.json");
    assert!(docs.status.success());
    assert_eq!(
        docs.stdout,
        f.selected("docs", &f.commit, "tasks/task.json").stdout
    );
    let rendered = String::from_utf8(docs.stdout.clone()).unwrap();
    let section = rendered
        .split("## Selected task context (not a journal binding)\n\n")
        .nth(1)
        .unwrap();
    let json_text = section
        .lines()
        .map(|s| s.strip_prefix("    ").unwrap_or(s))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(serde_json::from_str::<Value>(&json_text).unwrap(), *context);
    fs::write(f.root.join(".handoff/selected.md"), &docs.stdout).unwrap();
    f.ok(&[
        "docs",
        "--task-contract",
        "tasks/task.json",
        "--contract-commit",
        &f.commit,
        "--check",
        f.root.join(".handoff/selected.md").to_str().unwrap(),
    ]);
    assert_eq!(default.stdout, f.ok(&["packet"]).stdout);
    assert_eq!(default_docs.stdout, f.ok(&["docs"]).stdout);
    assert_eq!(bytes, fs::read(db).unwrap());
    let db = rusqlite::Connection::open_with_flags(
        f.root.join(".handoff/journal.sqlite3"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |row| row.get::<_, i32>(0))
            .unwrap(),
        1
    );
}

#[test]
fn pinned_selection_survives_head_and_worktree_changes_with_distinct_versions() {
    let mut f = Fixture::new();
    let a = f.commit.clone();
    let first = f.state(&a)["selected_task_context"].clone();
    fs::write(
        f.root.join("tasks/task.json"),
        "not JSON in mutable worktree",
    )
    .unwrap();
    assert_eq!(first, f.state(&a)["selected_task_context"]);
    let mut v: Value = serde_json::from_str(CONTRACT).unwrap();
    v["objective"] = "Version two of the same declared task".into();
    v["supersedes"] = json!({"commit":a,"path":"tasks/task.json"});
    fs::write(f.root.join("tasks/task.json"), v.to_string()).unwrap();
    f.save("new specification");
    let second = f.state(&f.commit)["selected_task_context"].clone();
    assert_eq!(first, f.state(&a)["selected_task_context"]);
    assert_eq!(first["task_id"], second["task_id"]);
    assert_ne!(first["blob_id"], second["blob_id"]);
    assert_ne!(first["source_baseline"], second["source_baseline"]);
    assert_eq!(f.state(&a)["source_checkpoint"]["revision"]["commit"], a);
    assert!(f.state(&a)["blockers"]
        .as_array()
        .unwrap()
        .contains(&json!("revision changed")));
}

#[test]
fn commit_path_and_option_errors_never_fall_back_to_filesystem() {
    let f = Fixture::new();
    for commit in ["HEAD", &f.commit[..12], &"0".repeat(40), &"a".repeat(64)] {
        assert!(!f
            .selected("packet", commit, "tasks/task.json")
            .status
            .success());
    }
    let blob = f.git(&["rev-parse", &format!("{}:tasks/task.json", f.commit)]);
    assert!(!f
        .selected("packet", &blob, "tasks/task.json")
        .status
        .success());
    for path in [
        "../tasks/task.json",
        "tasks/../tasks/task.json",
        "/tasks/task.json",
        "tasks\\task.json",
        "tasks//task.json",
        ":(glob)*",
        ".git/config",
        "tasks",
        "missing.json",
        "input.txt/task.json",
    ] {
        assert!(
            !f.selected("packet", &f.commit, path).status.success(),
            "{path}"
        );
    }
    fs::write(f.root.join("missing.json"), CONTRACT).unwrap();
    assert!(!f
        .selected("packet", &f.commit, "missing.json")
        .status
        .success());
    for args in [
        vec!["packet", "--task-contract", "tasks/task.json"],
        vec!["packet", "--contract-commit", &f.commit],
        vec![
            "packet",
            "--expected-project-id",
            "c9b083d0-233e-4e36-bbc6-d74188140458",
        ],
    ] {
        assert!(!f.cli(&args).status.success());
    }
}

#[test]
#[cfg(unix)]
fn git_symlinks_submodules_and_intermediate_components_are_rejected() {
    let mut f = Fixture::new();
    std::os::unix::fs::symlink("tasks/task.json", f.root.join("link.json")).unwrap();
    std::os::unix::fs::symlink("tasks", f.root.join("linked")).unwrap();
    f.git(&[
        "update-index",
        "--add",
        "--cacheinfo",
        &format!("160000,{},module", f.commit),
    ]);
    // Do not use git add . here: preserve the synthetic gitlink already staged.
    f.git(&["add", "link.json", "linked"]);
    f.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "-m",
        "nonregular objects",
    ]);
    let commit = f.git(&["rev-parse", "HEAD"]);
    for path in [
        "link.json",
        "linked/task.json",
        "module",
        "module/tasks/task.json",
    ] {
        assert!(
            !f.selected("packet", &commit, path).status.success(),
            "{path}"
        );
    }
    f.commit = commit;
}

#[test]
fn selected_project_context_does_not_mutate_or_bind_either_journal() {
    let a = Fixture::new();
    let mut b = Fixture::new();
    let mut contract: Value = serde_json::from_str(CONTRACT).unwrap();
    contract["project_id"] = "11e16427-36a2-48d5-b884-d49d5ab86dc6".into();
    fs::write(b.root.join("tasks/task.json"), contract.to_string()).unwrap();
    b.save("different declared project with same display name");
    let before_a = fs::read(a.root.join(".handoff/journal.sqlite3")).unwrap();
    let before_b = fs::read(b.root.join(".handoff/journal.sqlite3")).unwrap();
    let state = a.state(&a.commit);
    b.denied(
        &[
            "packet",
            "--task-contract",
            "tasks/task.json",
            "--contract-commit",
            &b.commit,
            "--expected-project-id",
            state["selected_task_context"]["project_id"]
                .as_str()
                .unwrap(),
        ],
        "differs from explicit expectation",
    );
    b.state(&b.commit);
    assert_eq!(
        before_a,
        fs::read(a.root.join(".handoff/journal.sqlite3")).unwrap()
    );
    assert_eq!(
        before_b,
        fs::read(b.root.join(".handoff/journal.sqlite3")).unwrap()
    );
    assert_eq!(state, a.state(&a.commit));
}

#[test]
fn oversized_blobs_and_missing_promisor_objects_are_not_fetched() {
    let mut f = Fixture::new();
    fs::write(f.root.join("tasks/huge.json"), vec![b' '; 65_537]).unwrap();
    f.save("oversized blob");
    let o = f.selected("packet", &f.commit, "tasks/huge.json");
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("64 KiB"));
    let oid = f.git(&["rev-parse", &format!("{}:tasks/task.json", f.commit)]);
    assert_eq!(f.git(&["cat-file", "-t", &oid]), "blob");
    let loose = f.root.join(".git/objects").join(&oid[..2]).join(&oid[2..]);
    fs::remove_file(&loose)
        .unwrap_or_else(|error| panic!("remove loose contract blob {}: {error}", loose.display()));
    let missing = Command::new("git")
        .current_dir(&f.root)
        .args(["cat-file", "-e", &oid])
        .output()
        .unwrap();
    assert_eq!(
        missing.status.code(),
        Some(1),
        "expected contract blob {oid} to be unavailable before configuring the promisor remote: {}",
        String::from_utf8_lossy(&missing.stderr)
    );
    f.git(&[
        "config",
        "remote.origin.url",
        "file:///definitely-missing-contract-remote",
    ]);
    f.git(&["config", "remote.origin.promisor", "true"]);
    f.git(&["config", "extensions.partialClone", "origin"]);
    let trace = f.root.join(".handoff/git-trace.txt");
    let o = Command::new(env!("CARGO_BIN_EXE_handoff"))
        .arg("--project")
        .arg(&f.root)
        .args([
            "packet",
            "--task-contract",
            "tasks/task.json",
            "--contract-commit",
            &f.commit,
        ])
        .env("GIT_TRACE", &trace)
        .output()
        .unwrap();
    assert!(!o.status.success());
    let trace = fs::read_to_string(trace).unwrap();
    assert!(
        !trace.contains(" fetch ") && !trace.contains("fetch-pack") && !trace.contains("remote-"),
        "{trace}"
    );
}

#[test]
fn project_expectation_and_unrelated_history_are_checked_without_claiming_binding() {
    let f = Fixture::new();
    let bytes = fs::read(f.root.join(".handoff/journal.sqlite3")).unwrap();
    f.denied(
        &[
            "packet",
            "--task-contract",
            "tasks/task.json",
            "--contract-commit",
            &f.commit,
            "--expected-project-id",
            "a1cc09a6-a9ee-4d9e-9bb2-62afb60cb85e",
        ],
        "differs from explicit expectation",
    );
    f.ok(&[
        "packet",
        "--task-contract",
        "tasks/task.json",
        "--contract-commit",
        &f.commit,
        "--expected-project-id",
        "c9b083d0-233e-4e36-bbc6-d74188140458",
    ]);
    f.git(&["checkout", "--orphan", "unrelated"]);
    f.git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "-m",
        "unrelated root",
    ]);
    assert!(!f
        .selected("packet", &f.commit, "tasks/task.json")
        .status
        .success());
    assert_eq!(
        bytes,
        fs::read(f.root.join(".handoff/journal.sqlite3")).unwrap()
    );
}

#[test]
fn declarations_are_inert_and_existing_execution_denials_remain() {
    let mut f = Fixture::new();
    let mut v: Value = serde_json::from_str(CONTRACT).unwrap();
    v["continuation"]["steps"] = json!([
        "```\nsh -c 'touch SHOULD-NOT-EXIST'\n```",
        "$(touch SHOULD-NOT-EXIST)"
    ]);
    fs::write(f.root.join("tasks/task.json"), v.to_string()).unwrap();
    f.save("untrusted instruction strings");
    f.ok(&["checkpoint", "Inspect inert contract", "Continue"]);
    f.state(&f.commit);
    assert!(f
        .selected("docs", &f.commit, "tasks/task.json")
        .status
        .success());
    assert!(!f.root.join("SHOULD-NOT-EXIST").exists());
    f.denied(&["run-check"], "--approve required");
    f.ok(&["park"]);
    f.state(&f.commit);
    f.denied(&["run-check", "--approve"], "parked");
    f.ok(&["resume"]);
    fs::write(f.root.join("dirty.txt"), "WIP").unwrap();
    f.state(&f.commit);
    f.denied(
        &["run-check", "--approve"],
        "checkpointed revision required",
    );
    f.denied(&["verify"], "dirty");
    fs::remove_file(f.root.join("dirty.txt")).unwrap();
    let pinned = f.commit.clone();
    f.save("changed HEAD");
    f.state(&pinned);
    f.ok(&["park"]);
    f.ok(&["resume"]);
    f.denied(&["verify"], "revision changed");
    f.denied(
        &["run-check", "--approve"],
        "checkpointed revision required",
    );
    f.denied(
        &[
            "run-check",
            "--task-contract",
            "tasks/task.json",
            "--contract-commit",
            &pinned,
        ],
        "unexpected argument",
    );
}

#[test]
fn nested_duplicate_keys_fail_through_the_real_git_loader() {
    let mut f = Fixture::new();
    for (old, new) in [
        ("\"schema\": 1", "\"schema\": 1, \"schema\": 1"),
        (
            "\"base\": \"selected_contract_commit\"",
            "\"base\": \"selected_contract_commit\", \"base\": \"selected_contract_commit\"",
        ),
    ] {
        fs::write(
            f.root.join("tasks/task.json"),
            CONTRACT.replacen(old, new, 1),
        )
        .unwrap();
        f.save("duplicate JSON keys");
        let o = f.selected("packet", &f.commit, "tasks/task.json");
        assert!(!o.status.success());
        assert!(String::from_utf8_lossy(&o.stderr).contains("duplicate JSON key"));
    }
}
