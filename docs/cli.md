# Local software — C3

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
| `run-check --approve` | Legacy format-1 fixed check; requires clean checkpointed revision and an active project. |
| `run-task-check [selection] --check-id <id> --approve` | Run a selected contract's fixed check in a synthetic format-2 journal when gates pass. |
| `resolve-intent --intent-id <id> --reason <interrupted\|abandoned\|unknown> --note <note> --confirm-no-active-run --approve` | Explicitly close a pending intent as outcome unknown; not a rerun or completed task. |

Selection options: `--task-contract <path>` and `--contract-commit <commit>` together; optional `--expected-project-id <id>`. Contract selection and approval are distinct. A supplied ID is not proof of ownership. See the [fictional fixture](../tests/fixtures/task-contract-v1.json) and CLI help. Do not use the execution or resolution commands merely as examples to paste into a live project.

## What the journal does and does not do

The local SQLite journal is under `.handoff/`. Journal data is not a public document; keep it private. C3 adds chained SHA-512 integrity links, a format-2 writer guard, fixed-check intent/result and explicit unknown-outcome resolution, and pre-intent toolchain checks. Chaining starts on the first compatible append for older format-2 histories; preceding legacy events are not covered. Structural validation is not authentication: a sufficiently privileged writer can alter local files, and local locking does not establish that no remote operation is running. Use trusted local directories and known writers. No automatic repair, distributed lock, universal agent integration or production-grade execution guarantee is asserted.
