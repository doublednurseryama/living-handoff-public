//! Opt-in state v1 projections. Legacy packet and status use separate renderers.
use crate::{
    execution::Outcome,
    state::{Blocker, ExecutionState, ObservationStability},
    task_contract::Assessment,
    Audit, Conclusion, PacketEvidence, ReadSnapshot, Revision,
};
use serde_json::{json, Value};

pub(crate) fn code(blocker: Blocker) -> &'static str {
    match blocker {
        Blocker::RevisionChanged => "REVISION_CHANGED",
        Blocker::DirtyWorktree => "DIRTY_WORKTREE",
        Blocker::ProjectParked => "PROJECT_PARKED",
        Blocker::NoNextAction => "NO_NEXT_ACTION",
        Blocker::ExecutionPending => "EXECUTION_PENDING",
    }
}

fn suggestion(blocker: Blocker) -> &'static str {
    match blocker {
        Blocker::RevisionChanged => "Compare the observed and anchored revisions.",
        Blocker::DirtyWorktree => "Identify the dirty observation and preserve unfinished work.",
        Blocker::ProjectParked => "Check who is authorized to resume the project.",
        Blocker::NoNextAction => "Confirm the next action with the project owner.",
        Blocker::ExecutionPending => "Inspect the original run before considering resolution.",
    }
}

fn applicability(
    stability: ObservationStability,
    observed_dirty: bool,
    observed_match: bool,
    evidence_issue: Option<&'static str>,
) -> (&'static str, Option<&'static str>) {
    let reason = evidence_issue.or(match (stability, observed_dirty) {
        (ObservationStability::ChangedEndpoints, _) => Some("source_endpoints_changed"),
        (ObservationStability::MatchingEndpoints, true) => Some("dirty_observed_revision"),
        (ObservationStability::MatchingEndpoints, false) => None,
    });
    match (reason, observed_match) {
        (Some(_), _) => ("unknown", reason),
        (None, true) => ("observed_revision", None),
        (None, false) => ("historical", None),
    }
}

fn limitations(
    execution: ExecutionState<'_>,
    audit: &Audit,
    has_task: bool,
    unstable: bool,
) -> Vec<&'static str> {
    let mut limits = vec![
        "Authorization is unauthenticated.",
        "Journal structure does not establish authenticity.",
    ];
    if audit.integrity.is_some() {
        limits.push("No independent head comparison.");
    }
    if execution == ExecutionState::Untracked {
        limits.push("Format 1 has no intent tracking.");
    }
    if !has_task {
        limits.push("No task assessment requested.");
    }
    if unstable {
        limits
            .push("Source endpoints changed during observation. Current applicability is unknown.");
    }
    limits
}

pub(crate) fn project(
    observed: &Revision,
    after: &Revision,
    read: &ReadSnapshot<'_>,
    audit: &Audit,
    evidence: &PacketEvidence,
    task: Option<(&Value, &Assessment)>,
) -> Value {
    let stability = ObservationStability::between(observed, after);
    let unstable = stability == ObservationStability::ChangedEndpoints;
    let core = &read.core;
    let pending = match core.execution {
        ExecutionState::PendingUnknown { id } => Some(json!({"id": id, "outcome": "unknown"})),
        ExecutionState::Untracked | ExecutionState::Clear => None,
    };
    let limits = limitations(core.execution, audit, task.is_some(), unstable);
    let mut results: Vec<_> = evidence
        .recent_checks
        .iter()
        .map(|entry| {
            let issue = if !entry.revision_unchanged {
                Some("source_changed_during_check")
            } else if entry.revision.dirty {
                Some("dirty_evidence_revision")
            } else {
                None
            };
            let (applicability, reason) = applicability(
                stability,
                observed.dirty,
                entry.matches_observed_revision,
                issue,
            );
            json!({
                "seq": entry.seq, "commit": entry.revision.commit, "record": entry.record,
                "effective_success": entry.effective_success,
                "applicability": applicability, "applicability_reason": reason,
            })
        })
        .collect();
    results.extend(evidence.executions.iter().filter_map(|entry| {
        let (state, outcome, success, issue) = match &entry.conclusion {
            Conclusion::Pending => return None,
            Conclusion::Result {
                outcome,
                source_unchanged,
                ..
            } => (
                "result",
                json!(outcome),
                Some(*source_unchanged && matches!(outcome, Outcome::Exited { code: 0 })),
                (!source_unchanged).then_some("source_changed_during_check"),
            ),
            Conclusion::ResolvedUnknown { .. } => (
                "resolved_unknown",
                json!("unknown"),
                None,
                Some("no_recorded_outcome"),
            ),
        };
        let (applicability, reason) =
            applicability(stability, observed.dirty, entry.current, issue);
        Some(json!({
            "intent_id": entry.id, "check": entry.check, "revision": entry.revision,
            "state": state, "outcome": outcome, "effective_success": success,
            "applicability": applicability, "applicability_reason": reason,
        }))
    }));
    let (execution_readiness, task) = match task {
        Some((context, assessment)) => (
            assessment.current_execution_status(),
            Some(json!({
                "project_id": context["project_id"], "task_id": context["task_id"],
                "selected_commit": context["selected_commit"], "document_path": context["document_path"],
                "blob_id": context["blob_id"], "assessment": assessment.current_task(unstable),
            })),
        ),
        None => (
            if core.allows_basic_verification() {
                "unknown"
            } else {
                "blocked"
            },
            None,
        ),
    };
    let basic = if !core.allows_basic_verification() {
        "blocked"
    } else if unstable {
        "unknown"
    } else {
        "verified"
    };
    json!({
        "state_version": 1,
        "project": evidence.project,
        "observed": observed,
        "source_observation": {
            "status": if unstable { "unstable" } else { "matching_endpoints" },
            "after": after,
        },
        "source_checkpoint": {
            "id": read.anchor.id, "commit": read.anchor.revision.commit, "dirty": read.anchor.revision.dirty,
        },
        "lifecycle": {"id": read.lifecycle.id, "kind": read.lifecycle.kind, "next": read.lifecycle.next},
        "pending_intent": pending,
        "integrity": {
            "journal_format": read.lifecycle.schema, "structure": "verified", "authenticity": "unknown",
            "intent_tracking": if core.execution == ExecutionState::Untracked { "untracked" } else { "tracked" },
            "chain": audit.integrity, "writer_guard_installed": audit.writer_guard_installed,
        },
        "evidence": results, "task": task,
        "basic_continuation": basic, "execution_readiness": execution_readiness, "authorization": "unknown",
        "blockers": core.blockers.iter().map(|b| json!({"code": code(*b), "suggestion": suggestion(*b)})).collect::<Vec<_>>(),
        "limitations": limits,
    })
}

pub(crate) fn human(
    observed: &Revision,
    after: &Revision,
    read: &ReadSnapshot<'_>,
    audit: &Audit,
    evidence: &PacketEvidence,
    verbose: bool,
) -> String {
    use std::fmt::Write;
    let clean = if observed.dirty { "dirty" } else { "clean" };
    let core = &read.core;
    let lifecycle = &read.lifecycle;
    let unstable =
        ObservationStability::between(observed, after) == ObservationStability::ChangedEndpoints;
    let project = evidence.project.as_deref().unwrap_or("");
    let mut out = format!(
        "{project:?} · {} · {} · working tree {clean}\n",
        lifecycle.kind, observed.commit,
    );
    if unstable {
        out.push_str("Source observation unstable. Current applicability unknown.\n");
    }
    for &blocker in &core.blockers {
        write!(out, "{}", code(blocker)).expect("write to String");
        if let (Blocker::ExecutionPending, ExecutionState::PendingUnknown { id }) =
            (blocker, core.execution)
        {
            write!(out, " · {id} · outcome unknown").expect("write to String");
        }
        out.push('\n');
        if verbose {
            writeln!(out, "  {}", suggestion(blocker)).expect("write to String");
        }
    }
    writeln!(
        out,
        "Next recorded action (advisory) — {:?}",
        lifecycle.next
    )
    .expect("write to String");
    out.push_str("Authorization unknown.\n");
    if verbose {
        let anchor = &read.anchor;
        writeln!(
            out,
            "Source anchor {} · {} · dirty {}",
            anchor.id, anchor.revision.commit, anchor.revision.dirty
        )
        .expect("write to String");
        let tracking = if core.execution == ExecutionState::Untracked {
            "untracked"
        } else {
            "tracked"
        };
        writeln!(out, "Journal format {} · structure verified · authenticity unknown · intent tracking {tracking}", lifecycle.schema).expect("write to String");
        let results = evidence
            .executions
            .iter()
            .filter(|entry| !matches!(entry.conclusion, Conclusion::Pending))
            .count();
        let readiness = if core.allows_basic_verification() {
            "unknown"
        } else {
            "blocked"
        };
        writeln!(out, "Evidence window {} completed or resolved observations · execution readiness {readiness}", evidence.recent_checks.len() + results).expect("write to String");
        if let Some(chain) = &audit.integrity {
            writeln!(out, "Chain algorithm {} · head {} · legacy unchained rows {} · writer guard installed {}",
                chain.algorithm, chain.head_digest, chain.unchained_legacy_events, audit.writer_guard_installed).expect("write to String");
        }
        for limit in limitations(core.execution, audit, false, unstable) {
            writeln!(out, "  {limit}").expect("write to String");
        }
    }
    out
}
