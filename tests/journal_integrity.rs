//! Format-2 tamper evidence (0.1-C3 increment 1). Synthetic journals only.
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

struct Repo {
    root: PathBuf,
    commit: String,
}

impl Repo {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("handoff-integrity-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let mut repo = Self {
            root,
            commit: String::new(),
        };
        repo.git(&["init", "-q"]);
        fs::write(repo.root.join(".gitignore"), "/.handoff/\n").unwrap();
        fs::write(repo.root.join("README"), "synthetic\n").unwrap();
        repo.git(&["add", "."]);
        repo.git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "Fixture",
        ]);
        repo.commit = repo.git(&["rev-parse", "HEAD"]);
        repo
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(&self.root)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_handoff"))
            .arg("--project")
            .arg(&self.root)
            .args(args)
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = self.cli(args);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    fn denied(&self, args: &[&str], reason: &str) {
        let out = self.cli(args);
        assert!(!out.status.success());
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains(reason), "{stderr}");
    }

    fn json(&self, args: &[&str]) -> Value {
        serde_json::from_str(&self.ok(args)).unwrap()
    }

    fn db(&self) -> Connection {
        Connection::open(self.root.join(".handoff/journal.sqlite3")).unwrap()
    }

    fn payloads(&self) -> Vec<String> {
        let db = self.db();
        let mut stmt = db
            .prepare("SELECT payload FROM events ORDER BY seq")
            .unwrap();
        let rows = stmt.query_map([], |r| r.get(0)).unwrap();
        rows.map(|r| r.unwrap()).collect()
    }

    fn format_2(&self) {
        self.ok(&["init", "Synthetic", "--synthetic-format-2"]);
        self.ok(&["start", "Task", "Next"]);
        self.ok(&["checkpoint", "Note", "Next"]);
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn new_format_2_events_form_a_verified_chain_with_a_projected_head() {
    let r = Repo::new();
    r.format_2();
    let payloads = r.payloads();
    let first: Value = serde_json::from_str(&payloads[0]).unwrap();
    assert_eq!(first["chain"], json!({"alg": "sha512", "prev": null}));
    for pair in payloads.windows(2) {
        let event: Value = serde_json::from_str(&pair[1]).unwrap();
        assert_eq!(event["chain"]["prev"], sha512(&pair[0]));
    }
    let head = sha512(payloads.last().unwrap());
    let audit = r.ok(&["audit"]);
    assert!(audit.contains("verified from event 1"), "{audit}");
    assert!(audit.contains(&head));
    let packet = r.json(&["packet"]);
    let summary = &packet["journal_integrity"]["summary"];
    assert_eq!(summary["head_digest"], head);
    assert_eq!(summary["algorithm"], "sha512");
    assert_eq!(summary["events"], 3);
    assert_eq!(summary["unchained_legacy_events"], 0);
    assert_eq!(packet["journal_integrity"]["writer_guard_installed"], true);
    assert!(r.ok(&["docs"]).contains("Journal integrity (format 2)"));
    assert_eq!(
        r.json(&["export"])[2]["event"]["chain"]["prev"],
        sha512(&payloads[1])
    );
}

#[test]
fn edits_deletions_insertions_and_downgrades_before_the_head_are_detected() {
    let cases: [(&str, &str); 6] = [
        (
            "UPDATE events SET payload = json_set(payload, '$.next', 'deploy to prod') WHERE seq = 2",
            "integrity chain mismatch",
        ),
        (
            "UPDATE events SET payload = json_set(payload, '$.injected', 1) WHERE seq = 1",
            "integrity chain mismatch",
        ),
        ("DELETE FROM events WHERE seq = 2", "sequence gap or reordering"),
        (
            "UPDATE events SET payload = json_remove(payload, '$.chain') WHERE seq = 3",
            "integrity chain missing after chained event",
        ),
        (
            "UPDATE events SET payload = json_set(payload, '$.chain.alg', 'sha256') WHERE seq = 3",
            "unsupported integrity algorithm",
        ),
        (
            "UPDATE events SET seq = seq + 10 WHERE seq = 3",
            "sequence gap or reordering",
        ),
    ];
    for (sql, reason) in cases {
        let r = Repo::new();
        r.format_2();
        r.db().execute(sql, []).unwrap();
        r.denied(&["audit"], reason);
        r.denied(&["verify"], reason);
        r.denied(&["checkpoint", "More", "Next"], reason);
    }
}

#[test]
fn deleting_and_renumbering_a_middle_event_is_detected_by_the_chain() {
    let r = Repo::new();
    r.format_2();
    let db = r.db();
    db.execute("DELETE FROM events WHERE seq = 2", []).unwrap();
    db.execute("UPDATE events SET seq = 2 WHERE seq = 3", [])
        .unwrap();
    r.denied(&["audit"], "integrity chain mismatch");
}

#[test]
fn head_changes_are_only_visible_against_a_recorded_head() {
    // Documented limit: the last event has no successor to vouch for it.
    let r = Repo::new();
    r.format_2();
    let before = r.json(&["packet"])["journal_integrity"]["summary"]["head_digest"].clone();
    r.db()
        .execute(
            "UPDATE events SET payload = json_set(payload, '$.next', 'altered') WHERE seq = 3",
            [],
        )
        .unwrap();
    let after = r.json(&["packet"])["journal_integrity"]["summary"]["head_digest"].clone();
    assert_ne!(before, after);
}

fn legacy_format_2() -> Repo {
    let r = Repo::new();
    fs::create_dir(r.root.join(".handoff")).unwrap();
    let db = r.db();
    db.execute_batch(
        "CREATE TABLE events (
            seq INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE,
            created TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
            payload TEXT NOT NULL
        );
        PRAGMA user_version = 2;",
    )
    .unwrap();
    for (kind, note, next) in [("init", "Legacy", ""), ("start", "Task", "Next")] {
        let id = Uuid::new_v4().to_string();
        let payload = json!({"schema": 2, "id": id, "kind": kind, "note": note, "next": next,
            "revision": {"commit": r.commit, "dirty": false}});
        db.execute(
            "INSERT INTO events (id, payload) VALUES (?1, ?2)",
            params![id, payload.to_string()],
        )
        .unwrap();
    }
    r
}

#[test]
fn legacy_unchained_format_2_journals_remain_valid_and_chain_on_next_append() {
    let r = legacy_format_2();
    let before = r.payloads();
    let audit = r.ok(&["audit"]);
    assert!(
        audit.contains("legacy format-2 events are unchained"),
        "{audit}"
    );
    assert_eq!(
        r.json(&["packet"])["journal_integrity"]["summary"]["chained_from_seq"],
        Value::Null
    );

    assert_eq!(
        r.json(&["packet"])["journal_integrity"]["writer_guard_installed"],
        false
    );
    assert_eq!(r.payloads(), before);
    r.ok(&["checkpoint", "Note", "Next"]);
    let payloads = r.payloads();
    assert_eq!(&payloads[..2], before);
    let appended: Value = serde_json::from_str(&payloads[2]).unwrap();
    assert_eq!(appended["chain"]["prev"], sha512(&payloads[1]));
    let audit = r.ok(&["audit"]);
    assert!(audit.contains("verified from event 3"), "{audit}");
    assert!(audit.contains("2 legacy unchained event(s)"), "{audit}");
    let summary = &r.json(&["packet"])["journal_integrity"]["summary"];
    assert_eq!(summary["chained_from_seq"], 3);
    assert_eq!(summary["unchained_legacy_events"], 2);
}

#[test]
fn upgraded_journal_rejects_legacy_and_downgraded_inserts() {
    let r = legacy_format_2();
    r.ok(&["checkpoint", "Upgrade", "Continue"]);
    let before = r.payloads();
    // This is the legacy SQL operation, with the same unchained event shape.
    // A downgrade of the algorithm also fails at the database boundary.
    let db = r.db();
    for chain in [None, Some(json!({"alg": "sha256", "prev": "a"}))] {
        let id = Uuid::new_v4().to_string();
        let mut event: Value = serde_json::from_str(&before[1]).unwrap();
        event["id"] = json!(id);
        if let Some(chain) = chain {
            event["chain"] = chain;
        }
        let error = db
            .execute(
                "INSERT INTO events (id, payload) VALUES (?1, ?2)",
                params![id, event.to_string()],
            )
            .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("requires a chain-capable Handoff writer"),
            "{error}"
        );
    }
    assert_eq!(r.payloads(), before);
    r.ok(&["audit"]);
    r.ok(&["checkpoint", "Another", "Continue"]);
    assert_eq!(r.payloads().len(), before.len() + 1);
}

#[test]
fn pre_guard_chained_history_gains_protection_without_rewriting_events() {
    let r = Repo::new();
    r.format_2();
    r.db()
        .execute_batch("DROP TRIGGER format_2_writer_guard")
        .unwrap();
    let before = r.payloads();
    assert!(r.ok(&["audit"]).contains("writer guard absent"));
    assert_eq!(
        r.json(&["packet"])["journal_integrity"]["writer_guard_installed"],
        false
    );
    r.ok(&["checkpoint", "Upgrade", "Continue"]);
    assert_eq!(&r.payloads()[..before.len()], before);
    assert!(r.ok(&["audit"]).contains("writer guard installed"));
}

#[test]
fn a_failed_first_append_rolls_back_guard_activation() {
    let r = legacy_format_2();
    let before = r.payloads();
    r.db()
        .execute_batch(
            "CREATE TRIGGER refuse_test_insert BEFORE INSERT ON events
             BEGIN SELECT RAISE(ABORT, 'synthetic refusal'); END",
        )
        .unwrap();
    r.denied(&["checkpoint", "Upgrade", "Continue"], "synthetic refusal");
    assert_eq!(r.payloads(), before);
    assert!(r.ok(&["audit"]).contains("writer guard absent"));
    r.db()
        .execute_batch("DROP TRIGGER refuse_test_insert")
        .unwrap();
    r.ok(&["checkpoint", "Retry", "Continue"]);
    assert!(r.ok(&["audit"]).contains("writer guard installed"));
}

#[test]
fn a_conflicting_writer_guard_definition_fails_closed() {
    let r = legacy_format_2();
    let before = r.payloads();
    r.db()
        .execute_batch(
            "CREATE TRIGGER format_2_writer_guard BEFORE INSERT ON events
             BEGIN SELECT 1; END",
        )
        .unwrap();
    let reason = "unexpected format-2 journal writer guard definition";
    r.denied(&["audit"], reason);
    r.denied(&["checkpoint", "Upgrade", "Continue"], reason);
    assert_eq!(r.payloads(), before);
}

#[test]
fn format_1_journals_gain_no_chain_or_integrity_projection() {
    let r = Repo::new();
    r.ok(&["init", "Legacy"]);
    r.ok(&["start", "Task", "Next"]);
    for payload in r.payloads() {
        assert!(!payload.contains("\"chain\""), "{payload}");
    }
    assert!(r.json(&["packet"]).get("journal_integrity").is_none());
    let audit = r.ok(&["audit"]);
    assert!(!audit.contains("Integrity chain"), "{audit}");
    let triggers: i64 = r
        .db()
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE type = 'trigger'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(triggers, 0);
    // Format 1 keeps its historical acceptance of gaps; no new rule applies.
    r.db()
        .execute("DELETE FROM events WHERE seq = 2", [])
        .unwrap();
    r.ok(&["audit"]);
}
