//! Core continuation rules over an already audited journal and observed source.
use crate::Revision;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LifecycleKind {
    Init,
    Start,
    Checkpoint,
    Park,
    Resume,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExecutionState<'a> {
    Untracked,
    Clear,
    PendingUnknown { id: &'a str },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Snapshot<'state, 'intent> {
    pub(crate) observed: &'state Revision,
    pub(crate) anchored: &'state Revision,
    pub(crate) lifecycle: LifecycleKind,
    pub(crate) next: &'state str,
    pub(crate) execution: ExecutionState<'intent>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Blocker {
    RevisionChanged,
    DirtyWorktree,
    ProjectParked,
    NoNextAction,
    ExecutionPending,
}

pub(crate) struct ContinuationFacts {
    pub(crate) observed_clean: bool,
    pub(crate) anchor_clean: bool,
    pub(crate) reconciled: bool,
    pub(crate) active: bool,
    pub(crate) has_next_action: bool,
}

pub(crate) struct State<'a> {
    pub(crate) facts: ContinuationFacts,
    pub(crate) blockers: Vec<Blocker>,
    pub(crate) execution: ExecutionState<'a>,
}

impl State<'_> {
    pub(crate) fn allows_basic_verification(&self) -> bool {
        self.blockers.is_empty()
    }
}

pub(crate) fn evaluate<'intent>(snapshot: Snapshot<'_, 'intent>) -> State<'intent> {
    use Blocker::*;
    let facts = ContinuationFacts {
        observed_clean: !snapshot.observed.dirty,
        anchor_clean: !snapshot.anchored.dirty,
        reconciled: snapshot.observed.commit == snapshot.anchored.commit,
        active: snapshot.lifecycle != LifecycleKind::Park,
        has_next_action: !snapshot.next.trim().is_empty(),
    };
    let blockers = [
        (!facts.reconciled, RevisionChanged),
        (!facts.observed_clean || !facts.anchor_clean, DirtyWorktree),
        (!facts.active, ProjectParked),
        (!facts.has_next_action, NoNextAction),
        (
            matches!(snapshot.execution, ExecutionState::PendingUnknown { .. }),
            ExecutionPending,
        ),
    ]
    .into_iter()
    .filter_map(|(applies, blocker)| applies.then_some(blocker))
    .collect();

    State {
        facts,
        blockers,
        execution: snapshot.execution,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObservationStability {
    MatchingEndpoints,
    ChangedEndpoints,
}

impl ObservationStability {
    pub(crate) fn between(before: &Revision, after: &Revision) -> Self {
        if before == after {
            Self::MatchingEndpoints
        } else {
            Self::ChangedEndpoints
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Truth table indexed by fixture weights below. The expected sequences
    // are literal and independent of the evaluation predicates.
    use Blocker::{
        DirtyWorktree as D, ExecutionPending as E, NoNextAction as N, ProjectParked as P,
        RevisionChanged as R,
    };
    const EXPECTED: [&[Blocker]; 32] = [
        &[],
        &[E],
        &[N],
        &[N, E],
        &[P],
        &[P, E],
        &[P, N],
        &[P, N, E],
        &[D],
        &[D, E],
        &[D, N],
        &[D, N, E],
        &[D, P],
        &[D, P, E],
        &[D, P, N],
        &[D, P, N, E],
        &[R],
        &[R, E],
        &[R, N],
        &[R, N, E],
        &[R, P],
        &[R, P, E],
        &[R, P, N],
        &[R, P, N, E],
        &[R, D],
        &[R, D, E],
        &[R, D, N],
        &[R, D, N, E],
        &[R, D, P],
        &[R, D, P, E],
        &[R, D, P, N],
        &[R, D, P, N, E],
    ];

    fn revision(byte: char, len: usize, dirty: bool) -> Revision {
        Revision {
            commit: byte.to_string().repeat(len),
            dirty,
        }
    }

    #[test]
    fn endpoint_stability_compares_revision_and_dirty_flag() {
        use ObservationStability::{ChangedEndpoints, MatchingEndpoints};
        let before = revision('a', 40, false);
        for (after, expected) in [
            (revision('a', 40, false), MatchingEndpoints),
            (revision('b', 40, false), ChangedEndpoints),
            (revision('a', 40, true), ChangedEndpoints),
        ] {
            assert_eq!(ObservationStability::between(&before, &after), expected);
        }
    }

    #[test]
    fn all_240_inputs_match_the_independent_ordered_blocker_table() {
        use ExecutionState::{Clear, PendingUnknown};
        use LifecycleKind::{Checkpoint, Park, Resume};
        let mut sets = std::collections::BTreeSet::new();
        let mut count = 0;
        for (commit, revision_weight) in [('a', 0), ('b', 16)] {
            for (anchor_dirty, observed_dirty, dirty_weight) in [
                (false, false, 0),
                (true, false, 8),
                (false, true, 8),
                (true, true, 8),
            ] {
                let anchored = revision('a', 40, anchor_dirty);
                let observed = revision(commit, 40, observed_dirty);
                for (lifecycle, lifecycle_weight) in [(Checkpoint, 0), (Resume, 0), (Park, 4)] {
                    for (next, next_weight) in [
                        ("", 2),
                        (" \t\n", 2),
                        ("\u{2003}\u{3000}", 2),
                        ("next", 0),
                        (" next ", 0),
                    ] {
                        for (execution, execution_weight) in [
                            (Clear, 0),
                            (
                                PendingUnknown {
                                    id: "a1cc09a6-a9ee-4d9e-9bb2-62afb60cb85e",
                                },
                                1,
                            ),
                        ] {
                            let snapshot = Snapshot {
                                observed: &observed,
                                anchored: &anchored,
                                lifecycle,
                                next,
                                execution,
                            };
                            let expected = EXPECTED[revision_weight
                                + dirty_weight
                                + lifecycle_weight
                                + next_weight
                                + execution_weight];
                            let before = format!("{snapshot:?}");
                            let state = evaluate(snapshot);
                            let again = evaluate(snapshot);
                            assert_eq!(state.blockers, expected, "{snapshot:?}");
                            assert_eq!(state.blockers, again.blockers);
                            assert_eq!(state.execution, execution);
                            assert_eq!(state.execution, again.execution);
                            assert_eq!(state.allows_basic_verification(), expected.is_empty());
                            assert_eq!(format!("{snapshot:?}"), before);
                            sets.insert(state.blockers);
                            count += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(count, 240);
        assert_eq!(sets.len(), 32);
    }

    #[test]
    fn init_and_start_keep_format_one_execution_untracked() {
        let revision = revision('a', 40, false);
        for (lifecycle, next, expected) in [
            (LifecycleKind::Init, "", &[N][..]),
            (LifecycleKind::Start, "Start review", &[][..]),
        ] {
            let result = evaluate(Snapshot {
                observed: &revision,
                anchored: &revision,
                lifecycle,
                next,
                execution: ExecutionState::Untracked,
            });
            assert_eq!(result.blockers, expected);
            assert_eq!(result.execution, ExecutionState::Untracked);
        }
    }

    #[test]
    fn revision_comparison_uses_full_identity_and_preserves_case() {
        let anchored = revision('a', 64, false);
        let mut observed = revision('a', 64, false);
        observed.commit.replace_range(63.., "A");
        let pending = ExecutionState::PendingUnknown {
            id: "a1cc09a6-a9ee-4d9e-9bb2-62afb60cb85e",
        };
        let state = evaluate(Snapshot {
            observed: &observed,
            anchored: &anchored,
            lifecycle: LifecycleKind::Resume,
            next: "Continue",
            execution: pending,
        });
        assert_eq!(state.blockers, &[R, E]);
        assert_eq!(state.execution, pending);
    }
}
