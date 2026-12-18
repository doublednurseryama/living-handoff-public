//! C1 observations only. No task execution, permission grants or evidence writes.
use super::{Output, SelectedContract, MAX_CHAIN_BYTES};
use crate::{execution::Outcome, state, Conclusion, ExecutionEvidence, Result, Revision};
use serde_json::{json, Value};
use std::path::Path;

// Both backends share the projection. The fallback can only return Unknown.
#[cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    allow(dead_code)
)]
enum Inspection {
    Missing,
    File(Vec<u8>),
    Blocked(&'static str),
    Unknown(&'static str),
}
fn finding(id: impl Into<String>, status: &str, reason: &str) -> Value {
    json!({"id":id.into(),"status":status,"reason":reason})
}
fn aggregate(findings: &[Value]) -> &'static str {
    if findings.iter().any(|v| v["status"] == "blocked") {
        "blocked"
    } else if findings.iter().any(|v| v["status"] == "unknown") {
        "unknown"
    } else {
        "satisfied"
    }
}
fn condition(id: &str, value: Option<bool>, reason: &str) -> Value {
    finding(
        id,
        match value {
            Some(true) => "satisfied",
            Some(false) => "blocked",
            None => "unknown",
        },
        reason,
    )
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod native {
    use super::*;
    use std::{
        fs::{File, OpenOptions},
        io::{ErrorKind, Read},
        os::{
            fd::AsRawFd,
            unix::fs::{MetadataExt, OpenOptionsExt},
        },
        process::{Command, Stdio},
        time::{Duration, Instant},
    };

    const FILE_LIMIT: usize = 65_536;
    const PROBE_LIMIT: usize = 4096;
    const PROBE_SECONDS: u64 = 2;

    // Linux x86-64 UAPI values. No unsafe FFI or added dependency is required.
    const NOFOLLOW: i32 = 0o400000;
    const DIRECTORY: i32 = 0o200000;
    const NONBLOCK: i32 = 0o4000;

    fn open(path: &Path, directory: bool) -> std::io::Result<File> {
        OpenOptions::new()
            .read(true)
            .custom_flags(NOFOLLOW | NONBLOCK | if directory { DIRECTORY } else { 0 })
            .open(path)
    }
    fn error(e: &std::io::Error) -> Inspection {
        match e.kind() {
            ErrorKind::NotFound => Inspection::Missing,
            ErrorKind::PermissionDenied => Inspection::Blocked("file access denied"),
            _ if matches!(e.raw_os_error(), Some(20 | 40 | 6)) => {
                Inspection::Blocked("symlink, non-directory or unsupported object")
            }
            _ => Inspection::Unknown("file inspection failed"),
        }
    }
    pub(super) fn inspect(root: &Path, relative: &str) -> Inspection {
        if super::super::path(relative).is_err() {
            return Inspection::Blocked("invalid local path");
        }
        let mut dir = match open(root, true) {
            Ok(f) => f,
            Err(_) => return Inspection::Unknown("repository directory cannot be pinned"),
        };
        let device = match dir.metadata() {
            Ok(m) => m.dev(),
            Err(_) => return Inspection::Unknown("repository metadata unavailable"),
        };
        let parts: Vec<_> = relative.split('/').collect();
        for (i, part) in parts.iter().enumerate() {
            let fd_path = format!("/proc/self/fd/{}", dir.as_raw_fd());
            if std::fs::metadata(&fd_path).is_err() {
                return Inspection::Unknown("procfs descriptor access unavailable");
            }
            // Each directory descriptor remains live until its child is opened.
            // Only this trusted kernel fd link is followed; user components are not.
            let anchored = std::path::PathBuf::from(format!("{fd_path}/{part}"));
            let mut file = match open(&anchored, i + 1 < parts.len()) {
                Ok(f) => f,
                Err(e) => return error(&e),
            };
            let before = match file.metadata() {
                Ok(m) => m,
                Err(_) => return Inspection::Unknown("file metadata unavailable"),
            };
            if before.dev() != device {
                return Inspection::Blocked("cross-device path rejected");
            }
            if i + 1 < parts.len() {
                dir = file;
                continue;
            }
            if !before.is_file() || before.nlink() != 1 {
                return Inspection::Blocked("regular singly-linked file required");
            }
            if before.len() > FILE_LIMIT as u64 {
                return Inspection::Blocked("file exceeds 64 KiB");
            }
            let mut bytes = Vec::new();
            if file
                .by_ref()
                .take((FILE_LIMIT + 1) as u64)
                .read_to_end(&mut bytes)
                .is_err()
            {
                return Inspection::Unknown("bounded file read failed");
            }
            let after = match file.metadata() {
                Ok(m) => m,
                Err(_) => return Inspection::Unknown("file changed during inspection"),
            };
            if bytes.len() > FILE_LIMIT
                || bytes.len() as u64 != before.len()
                || (
                    before.len(),
                    before.mtime(),
                    before.mtime_nsec(),
                    before.ctime(),
                    before.ctime_nsec(),
                ) != (
                    after.len(),
                    after.mtime(),
                    after.mtime_nsec(),
                    after.ctime(),
                    after.ctime_nsec(),
                )
            {
                return Inspection::Blocked("file changed or exceeded bound while reading");
            }
            return Inspection::File(bytes);
        }
        Inspection::Blocked("invalid local path")
    }

    pub(super) fn probe(root: &Path, label: &str) -> Value {
        let (program, prefix) = match label {
            "git" => ("git", "git version "),
            "rustc" => ("rustc", "rustc "),
            "cargo" => ("cargo", "cargo "),
            "GNU timeout" => ("timeout", "timeout (GNU coreutils)"),
            _ => {
                return finding(
                    format!("tool:{label}"),
                    "unknown",
                    "unsupported prerequisite label; not executed",
                )
            }
        };
        let id = format!("tool:{label}");
        let mut child = match Command::new(program)
            .arg("--version")
            .current_dir(root)
            .env("RUSTUP_AUTO_INSTALL", "0")
            .env("CARGO_NET_OFFLINE", "true")
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => return finding(id, "blocked", "required version probe could not start"),
        };
        let stdout = child.stdout.take().expect("piped probe stdout");
        let reader = OpenOptions::new()
            .read(true)
            .custom_flags(NONBLOCK)
            .open(format!("/proc/self/fd/{}", stdout.as_raw_fd()));
        let mut reader = match reader {
            Ok(r) => r,
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return finding(id, "unknown", "nonblocking probe observation unavailable");
            }
        };
        drop(stdout);
        let start = Instant::now();
        let mut bytes = Vec::new();
        let mut eof = false;
        loop {
            let mut buffer = [0u8; 1024];
            match reader.read(&mut buffer[..(PROBE_LIMIT + 1 - bytes.len()).min(1024)]) {
                Ok(0) => eof = true,
                Ok(n) => bytes.extend_from_slice(&buffer[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return finding(id, "unknown", "probe output read failed");
                }
            }
            if bytes.len() > PROBE_LIMIT || start.elapsed() >= Duration::from_secs(PROBE_SECONDS) {
                let _ = child.kill();
                let _ = child.wait();
                return finding(id, "blocked", "version probe exceeded output/time bound");
            }
            match child.try_wait() {
                Ok(Some(status)) if eof => {
                    if !status.success() {
                        return finding(id, "blocked", "version probe failed");
                    }
                    let output = match std::str::from_utf8(&bytes) {
                        Ok(s) => s,
                        Err(_) => return finding(id, "blocked", "invalid version output"),
                    };
                    let first = output.lines().next().unwrap_or("").trim();
                    if !first.starts_with(prefix) {
                        return finding(id, "blocked", "unsupported or empty version response");
                    }
                    let mut result = finding(
                        id,
                        "satisfied",
                        "fixed version probe succeeded; tool availability only",
                    );
                    result["observed_version"] = first.into();
                    return result;
                }
                Ok(_) => {}
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return finding(id, "unknown", "probe exit status unavailable");
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
mod native {
    use super::*;
    pub(super) fn inspect(_: &Path, _: &str) -> Inspection {
        Inspection::Unknown("safe filesystem inspection requires Linux x86-64 with procfs")
    }
    pub(super) fn probe(_: &Path, label: &str) -> Value {
        finding(
            format!("tool:{label}"),
            "unknown",
            "probe profile requires Linux x86-64",
        )
    }
}

fn file_finding(id: &str, observation: &Inspection) -> Value {
    match observation {
        Inspection::Missing => finding(id, "blocked", "required file missing"),
        Inspection::File(bytes) => {
            let mut f = finding(id, "satisfied", "bounded regular file read");
            f["observed_bytes"] = bytes.len().into();
            f
        }
        Inspection::Blocked(reason) => finding(id, "blocked", reason),
        Inspection::Unknown(reason) => finding(id, "unknown", reason),
    }
}

// Format 1 evidence is never task-associated. Format 2 cites only the latest
// result whose intent names this contract's identity and single declared check,
// and only at the observed revision. It never establishes task completion.
fn required_tests(
    execution: state::ExecutionState<'_>,
    recent: &[ExecutionEvidence],
    selected: &SelectedContract<'_>,
) -> Value {
    if execution == state::ExecutionState::Untracked {
        return finding(
            "required_tests",
            "unknown",
            "schema-1 evidence is not task-associated; C1 does not execute or promote checks",
        );
    }
    let c = &selected.specification;
    let [check] = c.checks.as_slice() else {
        return finding(
            "required_tests",
            "unknown",
            "only a single declared check can be associated with format-2 evidence",
        );
    };
    let Some(latest) = recent.iter().find(|e| {
        e.check.project_id == c.project_id
            && e.check.task_id == c.task_id
            && e.check.blob_id == selected.oid
            && e.check.document_path == selected.document
            && e.check.selected_commit == selected.commit
            && e.check.check_id == check.id
    }) else {
        return finding(
            "required_tests",
            "unknown",
            "no task-associated format-2 result for the selected check in recent evidence",
        );
    };
    let (status, reason) = if !latest.current {
        (
            "unknown",
            "latest task-associated result was observed at a different or dirty revision",
        )
    } else {
        match &latest.conclusion {
            Conclusion::Pending | Conclusion::ResolvedUnknown { .. } =>
                ("unknown", "latest task-associated execution has no recorded outcome"),
            Conclusion::Result { outcome: Outcome::Exited { code }, source_unchanged: true, .. }
                if *code == check.expected_exit =>
                ("satisfied", "latest task-associated format-2 result matched the expected exit at the observed revision; task completion not established"),
            Conclusion::Result { .. } =>
                ("blocked", "latest task-associated format-2 result did not match the expected exit or source changed"),
        }
    };
    let mut result = finding("required_tests", status, reason);
    result["evidence_intent_id"] = json!(latest.id);
    result
}

/// Fixed version probes for the tools the fixed recipe launches (C3-B). Probe
/// results describe availability only, never build or test capability.
pub(super) fn probe_tools(root: &Path, labels: &[&str]) -> Vec<Value> {
    labels
        .iter()
        .map(|label| native::probe(root, label))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExecutionReadiness {
    BlockedByPrerequisites,
    BlockedByCore,
    Unknown,
}

impl ExecutionReadiness {
    fn from_observations(prerequisites: &str, core: &state::State<'_>) -> Self {
        if prerequisites == "blocked" {
            Self::BlockedByPrerequisites
        } else if !core.allows_basic_verification() {
            Self::BlockedByCore
        } else {
            Self::Unknown
        }
    }

    fn legacy_status(self) -> &'static str {
        match self {
            Self::BlockedByPrerequisites => "blocked",
            Self::BlockedByCore | Self::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Authorization {
    Unknown,
}

pub(crate) struct Assessment {
    pub(crate) execution: ExecutionReadiness,
    pub(crate) authorization: Authorization,
    pub(crate) after: Revision,
    legacy: Value,
}

impl Assessment {
    pub(crate) fn current_execution_status(&self) -> &'static str {
        match self.execution {
            ExecutionReadiness::BlockedByCore | ExecutionReadiness::BlockedByPrerequisites => {
                "blocked"
            }
            ExecutionReadiness::Unknown => "unknown",
        }
    }

    pub(crate) fn current_task(&self, unstable: bool) -> Value {
        let completion = if unstable {
            json!({"status": "unknown", "reason": "source endpoints changed", "task_completion": "not_established"})
        } else {
            self.legacy["completion_evidence"].clone()
        };
        json!({
            "execution_prerequisites": self.legacy["execution_prerequisites"],
            "execution_readiness": self.current_execution_status(),
            "authorization": "unknown",
            "completion_evidence": completion,
        })
    }

    pub(crate) fn legacy(mut self) -> Value {
        self.legacy["execution_readiness"] = json!({
            "status": self.execution.legacy_status(),
            "reason": "prerequisites do not establish actual authorization or successful execution",
        });
        self.legacy["authorization"] = json!({
            "status": match self.authorization { Authorization::Unknown => "unknown" },
            "reason": "external authorization not authenticated or granted; specification requests are inert",
        });
        self.legacy["source_after"] = json!(self.after);
        self.legacy
    }
}

pub(super) fn assess(
    root: &Path,
    observed: &Revision,
    core: &state::State<'_>,
    recent: &[ExecutionEvidence],
    selected: &SelectedContract<'_>,
) -> Result<Assessment> {
    let c = &selected.specification;
    let mut execution = vec![finding(
        "contract",
        "satisfied",
        "selected immutable chain and structure verified",
    )];
    execution.push(finding(
        "platform",
        if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            "satisfied"
        } else {
            "unknown"
        },
        "C1 supports Linux x86-64; no weaker filesystem fallback",
    ));
    execution.push(finding(
        "execution_shape",
        if c.checks.len() == 1 {
            "satisfied"
        } else {
            "unknown"
        },
        "C1 assesses one existing fixed check; other shapes are not supported",
    ));
    let facts = &core.facts;
    for (id, met, reason) in [
        (
            "observed_source_clean",
            facts.observed_clean,
            "observed source must be clean",
        ),
        (
            "checkpoint_clean",
            facts.anchor_clean,
            "dirty checkpoint remains blocked until explicit clean checkpoint",
        ),
        (
            "source_reconciled",
            facts.reconciled,
            "observed revision must match source reconciliation checkpoint",
        ),
        ("active", facts.active, "parked projects cannot execute"),
        (
            "next_action",
            facts.has_next_action,
            "recorded next action is advisory, never permission",
        ),
    ] {
        execution.push(condition(id, Some(met), reason));
    }
    for label in &c.prerequisites.tools {
        execution.push(native::probe(root, label));
    }
    let mut baseline_budget = MAX_CHAIN_BYTES;
    for input in &c.inputs {
        let observation = native::inspect(root, input);
        let id = format!("input:{input}");
        let mut result = file_finding(&id, &observation);
        if let Inspection::File(actual) = observation {
            let commit = selected.commit;
            match super::selected_blob_budget(
                root,
                commit,
                input,
                commit.len(),
                &mut baseline_budget,
            ) {
                Ok((_, baseline))
                    if !c.requested_scope.allowed_tracked_edits.contains(input)
                        && actual != baseline =>
                {
                    result = finding(
                        id,
                        "blocked",
                        "immutable input differs from verified baseline",
                    )
                }
                Ok(_) => {
                    result["baseline_reference"] = "verified".into();
                    result["baseline_comparison"] =
                        if c.requested_scope.allowed_tracked_edits.contains(input) {
                            "not_required_for_allowed_edit"
                        } else {
                            "exact_bytes_match"
                        }
                        .into();
                }
                Err(_) => {
                    result = finding(
                        id,
                        "blocked",
                        "required baseline input missing, invalid, or over verification budget",
                    )
                }
            }
        }
        execution.push(result);
    }
    let mut completion = vec![required_tests(core.execution, recent, selected)];
    for output in &c.outputs {
        let id = format!("output:{}", output.id());
        match output {
            Output::SourceChange { .. } => completion.push(finding(
                id,
                "unknown",
                "source-change criterion requires later evidence/review",
            )),
            Output::TextFile {
                path,
                expected_utf8,
                ..
            } => {
                let observation = native::inspect(root, path);
                match &observation {
                    Inspection::Missing => {
                        execution.push(finding(
                            format!("fresh:{path}"),
                            "satisfied",
                            "generated output absent; no cleanup performed",
                        ));
                        completion.push(finding(
                            id,
                            "blocked",
                            "expected generated artifact missing",
                        ));
                    }
                    Inspection::File(bytes) => {
                        execution.push(finding(format!("fresh:{path}"),"blocked","existing generated artifact requires explicitly authorized preparation; not removed"));
                        let matches = bytes == expected_utf8.as_bytes();
                        let mut observed = finding(id, if matches { "satisfied" } else { "blocked" }, "current byte comparison only; origin, freshness and task completion unverified");
                        observed["observed_bytes"] = bytes.len().into();
                        observed["matches_expected"] = matches.into();
                        completion.push(observed);
                    }
                    _ => {
                        execution.push(file_finding(&format!("fresh:{path}"), &observation));
                        completion.push(file_finding(&id, &observation));
                    }
                }
            }
        }
    }
    let after = crate::revision(root)?;
    execution.push(condition(
        "source_observation_stable",
        Some(
            state::ObservationStability::between(observed, &after)
                == state::ObservationStability::MatchingEndpoints,
        ),
        "endpoint source observations must match; not continuous mutation detection",
    ));
    let prerequisites = aggregate(&execution);
    Ok(Assessment {
        execution: ExecutionReadiness::from_observations(prerequisites, core),
        authorization: Authorization::Unknown,
        after,
        legacy: json!({
            "schema":1,"scope":"read_only_C1","execution_prerequisites":{"status":prerequisites,"findings":execution},
            "completion_evidence":{"status":aggregate(&completion),"findings":completion,"task_completion":"not_established"},
            "task_checks_executed":false,"journal_writes":false,
            "limitations":["point-in-time observations in a trusted controlled checkout", "tool versions do not verify cached dependencies or execution capability", "no task-associated execution evidence in C1", "hash ancestry policy and host trust remain as documented in 0.1-B"]
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use state::{ExecutionState, LifecycleKind, Snapshot};

    #[test]
    fn typed_readiness_blocks_on_each_core_condition() {
        let clean = Revision {
            commit: "a".repeat(40),
            dirty: false,
        };
        let dirty = Revision {
            commit: "a".repeat(40),
            dirty: true,
        };
        let stale = Revision {
            commit: "b".repeat(40),
            dirty: false,
        };
        let base = Snapshot {
            observed: &clean,
            anchored: &clean,
            lifecycle: LifecycleKind::Checkpoint,
            next: "review",
            execution: ExecutionState::Clear,
        };
        let make = |snapshot| state::evaluate(snapshot);
        for (fixture, expected) in [
            (base, ExecutionReadiness::Unknown),
            (
                Snapshot {
                    lifecycle: LifecycleKind::Park,
                    ..base
                },
                ExecutionReadiness::BlockedByCore,
            ),
            (
                Snapshot {
                    observed: &dirty,
                    ..base
                },
                ExecutionReadiness::BlockedByCore,
            ),
            (
                Snapshot {
                    anchored: &dirty,
                    ..base
                },
                ExecutionReadiness::BlockedByCore,
            ),
            (
                Snapshot {
                    observed: &stale,
                    ..base
                },
                ExecutionReadiness::BlockedByCore,
            ),
            (
                Snapshot {
                    next: " \u{2003}",
                    ..base
                },
                ExecutionReadiness::BlockedByCore,
            ),
            (
                Snapshot {
                    execution: ExecutionState::PendingUnknown {
                        id: "a1cc09a6-a9ee-4d9e-9bb2-62afb60cb85e",
                    },
                    ..base
                },
                ExecutionReadiness::BlockedByCore,
            ),
            (
                Snapshot {
                    execution: ExecutionState::Untracked,
                    ..base
                },
                ExecutionReadiness::Unknown,
            ),
        ] {
            assert_eq!(
                ExecutionReadiness::from_observations("satisfied", &make(fixture)),
                expected
            );
            assert_eq!(
                ExecutionReadiness::from_observations("unknown", &make(fixture)),
                expected
            );
            assert_eq!(
                ExecutionReadiness::from_observations("blocked", &make(fixture)),
                ExecutionReadiness::BlockedByPrerequisites
            );
        }
    }
}
