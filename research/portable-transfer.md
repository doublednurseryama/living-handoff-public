# Portable project transfer — experimental proposal

**Status: EXPERIMENTAL / UNTESTED (December 17, 2026).** Owner-directed concept, documented with AI assistance. The proposed conversational requests and package layout are not implemented CLI commands, a standardized archive format, or verified interoperability. No transfer-package experiment has been run.

## Portability principle

A project should be capable of being transferred between people, agents, accounts, platforms and computing environments without unnecessary loss of purpose, state, evidence or ability to continue. The human should retain control of their work rather than be dependent on a particular AI platform.

| Dimension | What travels |
| --- | --- |
| Context | Purpose, knowledge, decisions, progress, unknowns and holds. |
| Communication | Shared vocabulary, instructions and working conventions. |
| Execution | Available methods, requirements and evidence needed to continue within the recipient's capabilities. |
| Project | The actual documents, code, assets, evidence and other authorized project parts, when accessible. |

Portability does not guarantee that a recipient has the same tools, accounts, permissions or runtime. The project should remain understandable and usable to the fullest extent the receiving environment permits. Never substitute an assumption for verification or permission.

## Checkpoint, handoff, transfer and resume

| Conversational request | Proposed meaning |
| --- | --- |
| `lh checkpoint` | Preserve current continuity state; work can remain active. |
| `lh handoff` | Prepare information another person or agent needs to continue. |
| `lh transfer <scope> <subject> to <destination>` | Carry specified authorized material to a known destination, then establish receipt. |
| `lh transfer generate package [project]` | Prepare a self-contained portable project package, particularly when a repository or CLI is unavailable. This does not send it or establish receipt. |
| `lh resume [project]` | Recover the received state, reconcile important unknowns and continue only the permitted next step. |

Transfer scope can be a project, document, package or multiple explicitly selected items. “All” means all authorized, relevant items in the confirmed scope, not all account data, unrelated projects, secrets, or inaccessible material. Clarify an ambiguous project, scope or destination. Copy by default; moving/deleting originals, changing ownership, publishing, resending an uncertain transfer or transferring authority requires specific authorization. Sending information does not transfer responsibility or permission; retain source records unless explicitly authorized otherwise.

## Generate a portable package

A handoff may describe work; a package should carry the actual available project parts **as well as its continuity record**, so that a person can move between platforms without rebuilding everything by hand. It can include documents, source, assets, configuration examples without secrets, supporting records, and explicit external dependencies or assets that cannot be included. It is not a raw transcript dump or an invitation to copy credentials.

Illustrative layout (omit irrelevant files; use existing project names and paths where possible):

```text
project-package/
  START-HERE.md     # shared working expectations and fallback
  PROJECT.md        # identity, purpose, scope
  HANDOFF.md        # current state, authority and next safe step
  CHECKPOINT.md     # latest known changes and evidence
  DECISIONS.md      # decisions and reasons, or references
  TASKS.md          # active, blocked and deferred work
  MANIFEST.md       # inventory, origin, version, exclusions and unknowns
  documents/       # authorized actual documents
  source/          # authorized actual source, if any
  assets/          # authorized actual assets, if any
  evidence/        # sanitized relevant test receipts and supporting records
```

The manifest should identify the project and source revision/record where known; list included files or text parts, meaningful dependencies, omitted sensitive material (without exposing its content), inaccessible or missing items, unresolved operations and completeness limitations. Record file sizes/checksums only if generated and checked with actual capabilities. A hash can help compare bytes, not prove factual truth or grant permission. Do not silently replace files with summaries; explicitly mark a summary versus the original. Open a package in a safe location, inspect contents before executing or importing anything, and do not carry executable instructions as automatic permission.

## Graceful fallback

| Available capability | Possible package method |
| --- | --- |
| Authorized filesystem and archive utilities | ZIP or another archive with verified contents and checksums where supported. No LH CLI is required to create an archive. |
| Authorized document/file access but no repository or CLI | Downloadable files or collection, manifest and checkpoint. Verify what the destination actually saves or receives. |
| Chat only, no external filesystem access | Structured, copyable text with file names, boundaries, available text and manifest; the human carries it. Mark unavailable binary/source/attachments as missing. No invented archive or file write. |

Use the highest sufficient verified capability (or reduced mode when selected). Package preparation, sending and receipt are distinct states:

- **Prepared:** inventory and accessible content assembled; verify what was actually produced.
- **Sent / delivered (reported or verified):** transport occurred at the authorized destination; evidence may be incomplete.
- **Received / verified:** recipient acknowledges the intended project and can inspect the delivered material; compare manifest and integrity evidence where possible.
- **Incomplete / unknown:** distinguish omissions, inaccessible items and interrupted transport. Find the status of an original transfer before deciding to retry.

A transport receipt is not proof of successful continuation. A receiving agent should inspect the manifest, confirm the project and scope, identify missing or conflicting items, preserve authority and unknown outcomes, and only then resume. Never claim verification of unavailable contents or silently invent synchronized state.

## Proposed practical evaluation — not run

Try a small fictional project containing a note, an actual text source or document, a small asset if available, a changed decision and a held operation with unknown outcome. Ask a fresh agent to generate a package; deliver it to another agent through the human. Repeat with a missing or inaccessible item, ambiguous destination and interruption before receipt. Include chat-only, file-enabled/no-repo and archive-capable environments as available. Ask the receiving agent to recover the project, locate actual supplied parts, explain omissions, preserve the hold, and identify the next safe action. Compare an ordinary handoff with an equivalent package when feasible; hold source information, permissions and conditions comparable. Track all attempts (including failures and skipped transfers), available tools, model and effort if exposed, exact inputs, receipt evidence, omitted parts, corrections and any unsafe action. No claim of completeness, reduced cost, reliability or performance advantage until there is evidence.

The package carries the project where possible, not merely a description. This is the intended research direction, not an implemented feature or an assertion that file portability has been solved.
