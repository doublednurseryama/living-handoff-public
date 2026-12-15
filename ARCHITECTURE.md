# How a handoff takes shape

## The working prototype

The command-line prototype is written in Rust. A local SQLite journal holds project events. Git identifies source revisions. A view of the current project combines the recorded checkpoint with observations from the checkout. The journal stays local by default. A portable document is a selected view of the work.

| Question | Where the answer comes from | What it cannot establish alone |
| --- | --- | --- |
| What was the person trying to do? | Recorded task and next action | Whether that action is still permitted |
| Which code is present? | Observed Git revision and worktree state | Whether another machine has the same environment |
| What was tested? | Evidence tied to the observed revision | Whether a later revision works |
| What should the next person see? | A summary of selected records and current observations | Whether the person can complete the task |

## Following an interrupted check

In a test project, the operator can opt into the experimental journal format (format 2) and explicitly approve a fixed check. The current runner requires Linux and GNU timeout. It saves an intent record before trying to start the check. A separate result can then refer to that intent.

If the session ends between those records, the journal shows an unresolved intent. Even a check that never started could leave this trace. The runner blocks another selected check while that gap remains. Recovery is still under development.

In the [Equipment List exercise](HELLO-WORLD.md), Run 42 illustrates the missing result. The exercise tells you the run actually started, which an intent alone cannot establish. The earlier passing checks remain part of the history. A summary needs to show which revision they cover and why the current run is unresolved.

A structural audit can find inconsistencies in journal records. It cannot independently prove that a statement is true, authenticate its author or recover an unrecorded result.

## Where the design is going

We want the status display, verification command and handoff packet to use the same evaluation of project state. A short summary should preserve the same critical warnings as the detailed record. A future assistant could help explain the findings. The underlying checks must remain usable offline without calling a model.

Portability also needs a recovery test. Reading an exported summary demonstrates that a person can inspect it. Restoring a working project requires additional evidence about the journal, source, tools and any unfinished changes.

[Principles](PRINCIPLES.md) · [Roadmap](ROADMAP.md)
