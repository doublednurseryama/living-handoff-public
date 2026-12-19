# Local software — C5-A source preview

The executable is `handoff`, distinct from the conversational `lh` requests. Use a trusted local Git worktree with at least one commit. Build from source with a compatible installed Rust toolchain, Cargo and the platform C build tools needed for bundled SQLite. Git is required. On Linux, the fixed execution checks also require GNU timeout and a working compatible Cargo environment.

```sh
cargo build --release --locked
./target/release/handoff --help
```

On Windows the binary is `target/release/handoff.exe`. Use a disposable synthetic worktree for experiments, never a production journal. Installation is optional; use the chat method without it.

For a complete disposable lifecycle walkthrough, see [set up your own project](own-project.md). For conversational requests and fallback mapping, see [operating protocol](operating-protocol.md). The journal does not keep a global project registry or automatically persist all decisions, authority and unknowns; supporting records are the operator's responsibility.

## Commands

The global option `--project <path>` precedes the command and defaults to the current directory. Use `handoff <command> --help` for exact usage.

| Command | Purpose |
| --- | --- |
| `init <name> [--synthetic-format-2]` | Initialize local journal; format 1 default, format 2 synthetic opt-in. |
| `status` | Read current lifecycle state. |
| `start <task> <next>` | Record a task and next action, not execute it. |
| `checkpoint <note> <next>` | Record an explicit source checkpoint. |
| `park` / `resume` | Record lifecycle transition; not external process control. |
| `verify` | Basic source revision check, not full execution readiness. |
| `audit` | Structural validation, pending intent and integrity observations. |
| `export` | Export local journal events. |
| `packet [selection] [--readiness]` | Render a portable continuation packet. |
| `readiness [selection]` | Observe contract prerequisites and completion gaps. |
| `docs [--check <path>] [selection] [--readiness]` | Render documentation or compare an existing projection. |
| `docs --portable <manifest>` | Render a manifest-selected JSON snapshot and Markdown region to stdout; read-only, separate from legacy docs options. |
| `run-check --approve` | Legacy format-1 fixed check; requires clean checkpointed revision and an active project. |
| `run-task-check [selection] --check-id <id> --approve` | Run a selected contract's fixed check in a synthetic format-2 journal when gates pass. |
| `resolve-intent --intent-id <id> --reason <interrupted\|abandoned\|unknown> --note <note> --confirm-no-active-run --approve` | Explicitly close a pending intent as outcome unknown; not a rerun or completed task. |

Selection options: `--task-contract <path>` and `--contract-commit <commit>` together; optional `--expected-project-id <id>`. Contract selection and approval are distinct. A supplied ID is not proof of ownership. See the [fictional fixture](../tests/fixtures/task-contract-v1.json) and CLI help. Do not use the execution or resolution commands merely as examples to paste into a live project.

## Opt-in state v1

Bare `status` and `status --legacy` produce lifecycle JSON. They can omit a pending execution. For a current-state decision, select one of these views.

| Command | Output |
| --- | --- |
| `status --brief` | Source, lifecycle, ordered blockers, pending intent ID and next action. |
| `status --verbose` | Brief facts plus source anchor, integrity and recovery context. |
| `status --json` | One state v1 object. A valid observation may report blockers and exit successfully. |
| `packet --state-version 1` | Legacy packet plus `project_state`. |
| `readiness --state-version 1` | Legacy readiness plus `project_state` for the explicitly selected contract. |
| `docs --state-version 1` | Markdown with a state v1 section. Use identical options with `--check`. |
| `verify --state-version 1` | State v1 JSON. Exits 1 and reports blockers or unstable source when continuation is blocked. |

Use `project_state` for state v1 decisions in versioned packet and readiness. Contract-bound readiness requires both selection options. Packet and docs also need `--readiness` to include that assessment. Only state version 1 is supported. Journal format and state version are separate.

The global blockers are `REVISION_CHANGED`, `DIRTY_WORKTREE`, `PROJECT_PARKED`, `NO_NEXT_ACTION` and `EXECUTION_PENDING` in that order when present. A pending intent retains its exact ID and unknown outcome. Format 1 does not track execution intents. A stable recorded result can apply to the observed revision even when it failed. Dirty, invalidated, unstable or resolved-unknown evidence has unknown applicability. Raw outcomes remain available. Matching source endpoints establish point-in-time equality. Authority remains unknown. Keep state, packet and rendered journal documentation private.

## Opt-in portable documentation (C5-A)

This is a projection, not a public export of the journal itself. Use a disposable synthetic Git project to try it. C5-A adds no journal format, migration, decision register, automatic in-place write or journal-free freshness check. The existing commands retain their behavior.

The manifest is a regular file tracked in the subject commit. An example `portable.json` for a fictional project:

```json
{
  "portable_manifest": 1,
  "project_id": "0b5e6a52-3a53-4f0c-9d55-6c2f1a7e9b10",
  "project_label": "Example project",
  "audience": "public",
  "fields": [],
  "output": {
    "markdown": "HANDOFF.md",
    "snapshot": "portable-state.json"
  }
}
```

Commit the manifest in the disposable project and establish an appropriate journal checkpoint. The local private association file `.handoff/portable-binding.json` requires `portable_binding: 1`, the same project UUID, and `journal_init_id` matching the first journal event's ID. Inspect the local `handoff export` privately to identify that event. There is no binding creation command; create the file only with authority, keep it ignored and never share the raw ID or journal. A matching binding establishes an association, not authentication.

```sh
handoff docs --portable portable.json
```

Use the built executable path if it is not installed. The command reads the manifest's committed bytes and refuses dirty or unstable source observations and unsafe or mismatched inputs. The output is one JSON envelope containing `snapshot`, `markdown_region` and proposed output paths. Nine safety/status fields are mandatory even when `fields` is empty. The `repository` audience optionally selects `task`, `next_action` or `checkpoint_note`; the `public` audience refuses them. Task evidence declaring a different project is omitted with a count, but pending execution still blocks. Private journal IDs, timestamps and raw evidence are not exported by the normal public view. Review all selected metadata and outputs before sharing; a field allowlist is not a secret scanner.

This option cannot be combined with legacy `--check`, `--state-version`, `--readiness` or task-contract selection. It does not write either target or grant permission. Preserve generated artifacts deliberately and label their exact subject revision; no C5-B drift or CI check is provided.

## What the journal does and does not do

The local SQLite journal is under `.handoff/`. Journal data is not a public document; keep it private. C3 adds chained SHA-512 integrity links, a format-2 writer guard, fixed-check intent/result and explicit unknown-outcome resolution, and pre-intent toolchain checks. Chaining starts on the first compatible append for older format-2 histories; preceding legacy events are not covered. Structural validation is not authentication: a sufficiently privileged writer can alter local files, and local locking does not establish that no remote operation is running. Use trusted local directories and known writers. No automatic repair, distributed lock, universal agent integration or production-grade execution guarantee is asserted.
