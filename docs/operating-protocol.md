# Living Handoff operating protocol

This is a practical agent procedure, not an automated orchestrator. It defines a minimum continuity workflow across different capabilities. [START HERE](../START-HERE.md) is the portable short version.

## 1. Establish the working context

Read the available instructions. Determine the intended project, task, authorized record destination and current permissions. If given a link, read the relevant files; do not merely acknowledge them. If links cannot be opened, ask for the appropriate text. If the project is ambiguous or records are missing, ask one concise question. Do not automatically make the LH distribution repository the target project.

A useful concise opening is: **Project / mode / last verified state / next permitted step / blockers**. Avoid repeatedly announcing the mode unless it changes.

| Mode | Verified prerequisites | Record method |
| --- | --- | --- |
| CLI-backed | Trusted local Git repository root, working compatible `handoff` executable and accessible journal (or authorized initialization). | CLI journal for lifecycle and revision records; authorized project documents for additional decisions, evidence and operation detail. |
| Reduced with records | Accessible authorized document store or Git repository; distinguish read and write permissions. | Short maintained handoff and supporting record links. |
| Chat-only | Conversation and any user-supplied text; no verified external persistence. | Portable handoff; human transfers it. |

A shell or GitHub connector alone does not establish CLI capability, a writable journal or permission. Check capability without installing or changing anything first. If a mode is unavailable or explicitly reduced, continue with the simplest adequate one. A broken or inaccessible journal is a blocker to treating it as authoritative; don't bypass execution holds by falling back. Read-only access can support review without any write. Don't claim automatic account-wide project discovery.

## 2. Select and recover

Use the current explicitly chosen project for unambiguous requests. For `lh`, list only projects visible through an authorized list or record, state coverage and mark current selection. `lh select <project>` selects without starting work. A named one-off review need not change selection. If no index is available, ask for a project or list; optional [project index template](../templates/PROJECTS.md) is manual, not a registry service.

For `lh resume`, locate the latest authorized checkpoint, read relevant supporting decisions and evidence, and compare to live facts when tools permit. Preserve existing permissions, pending operations, holds and unknowns. If conflicting checkpoints exist, establish lineage and resolve conflicts rather than blindly choosing the newest date. Resume the permitted next action only when safe; otherwise report what is blocking it.

## 3. Work, observe and record

Follow the understood task within authority. At meaningful changes, record what happened, what was observed, what was only reported, what remains unresolved and the next permitted step. Preserve decisions and reasons without repeating the entire conversation. Reference a source revision, receipt or record where applicable. Label dates/time zones when useful. Distinguish a proposed action from an authorized one, an attempted operation from a completed one, and success from absence of a failure report.

When giving terminal steps to a human, include a compact [COPY HERE](copy-here.md) return receipt derived from actual results. If no result comes back, leave the outcome unknown. Check the original operation before recommending a repeat; markers and disconnection do not establish execution status.

## 4. Checkpoint, review, park and transfer

- `lh status`: state current facts, evidence, pending items, holds and next step. No change implied.
- `lh review`: independent assessment where possible; flag assumptions, conflicts and proposed changes before making them.
- `lh list next`: order active, near-term and deferred items without starting them.
- `lh checkpoint`: capture portable state at a meaningful boundary; keep work active. Use the [handoff template](../templates/HANDOFF.md) as needed; omit irrelevant details.
- `lh park`: record the reason, return condition and first safe next step before setting work aside. Do not assume an in-flight process stopped.
- Transfer: provide the selected project identity, checkpoint and access path (or paste the contents) plus START HERE if the recipient is new. Do not supply credentials or unrelated histories. Confirm a recipient can retrieve the record if possible. A new agent may still need clarification.

In a writable authorized Git or document mode, update the current handoff and relevant records, read back the exact changes, and report the path/revision and actual persistence level. A local edit, local commit and remote push are different states; do not claim one from another. Commit/push only within permission. Do not publish records or change visibility as a side effect of handoff. In chat-only mode, return the note and ask the human to retain it.

## 5. CLI-backed lifecycle

Read [CLI documentation](cli.md) before issuing commands. The executable is `handoff`, not `lh`. Choose an explicit trusted Git repository root. Probe the executable with `--help`; use `audit`, `status`, `packet` and, when appropriate, `verify` for read-only inspection. Audit checks journal structure, not the truth of reported facts. A successful packet can contain blockers. Inspect output as well as exit status.

| Conversational action | CLI implementation when appropriate |
| --- | --- |
| Initialize a new project | `handoff --project <root> init <name>` only after checking no journal exists and initialization is authorized. Format 1 default; format 2 currently synthetic. |
| Start a task | `start <task> <next>` records a task; does not execute it. |
| Status or review | `status`, `packet`, `audit`, `verify` and/or `docs` with relevant supporting records. |
| Checkpoint | `checkpoint <note> <next>` records the observed source revision and next step. Store detailed authorized supporting records separately; retain unknowns, holds and permissions. |
| Park | Explicit checkpoint while active, then `park`; verify with packet. Does not stop external processes. |
| Resume | Inspect packet first. `resume` only for a parked journal with prerequisites met; otherwise recover state without appending a resume event. Reinspect after transition. |
| List/select | Select a root from the authorized project index; no built-in global registry or list command. |
| Reduced | No matching CLI command. Continue with accessible records/portable text; preserve original journal location and state. |
| Transfer | `packet` (and/or `docs`) plus necessary supporting records; remove sensitive fields before sharing. |

Use the same selected root for every invocation. Do not initialize over existing state. Do not use a new clean journal to conceal old pending work. Revision changes or dirty observations may block verification. Never silently discard, commit, stash or alter the user's work merely to make a check pass. Reconcile source explicitly after appropriate review; `start`, `park` and `resume` do not reconcile a changed revision. No automatic WIP recovery exists. Keep the journal directory private and excluded from Git; document projections written into authorized tracked files may themselves affect revision state.

The legacy fixed check and synthetic format-2 fixed task-check are separate explicit execution operations; neither is implied by resume or review. Inspect [CLI constraints](cli.md), toolchain, contract selection and authorization before proposing them. Unknown execution intent resolution requires specific operator confirmation that no run is active anywhere and fresh permission. Never infer this from a local lock, missing result or a chat ending. Do not record a pass/fail that is unknown.

## 6. Reconcile capability changes

When reverting from CLI-backed to reduced or portable mode, preserve the last observed journal state/reference, new provisional changes, evidence provenance, permissions and pending work. Do not claim synchronization. When the original record becomes accessible:

1. Verify identity, journal/revision and current worktree or document state.
2. Compare the original checkpoint and provisional record. Identify missing, duplicated and conflicting events; verify any uncertain outcome from its original source.
3. Resolve conflicts with the authorized owner where needed. Preserve factual uncertainty and restrictions. Do not replay historical commands or manufacture execution evidence.
4. With permission, append an explicit reconciliation checkpoint or maintain the authorized record, noting what was incorporated, what remains provisional and the next action. Do not rewrite the journal or backdate events. Verify readback and report which records were actually updated.

No automatic merge, distributed synchronization, permission escalation or universal agent integration is provided.

## 7. Keep the practice sustainable

A short accurate note is usually more useful than a transcript. Preserve only what a successor needs to proceed safely. Use a stable project identity and designated record location. If agents disagree, return the conflicting evidence to the authorized decision-maker. If the user chooses another mode, adjust the documentation method rather than treating reduced work as failure.

See [own project](own-project.md) for setup and a disposable CLI example; [onboarding acceptance](onboarding-acceptance.md) for proposed verification.
