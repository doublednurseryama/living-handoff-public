# Living Handoff

**Continuity management for people working with AI.**

Living Handoff helps carry the state of a project across interruptions, sessions, models and tools: what is known, what changed, what is still unresolved, who can authorize action, and the next permitted step.

You can try it in an ordinary chat without installing anything.

- **[START HERE](START-HERE.md)** — the short introduction to give a new assistant.
- [All LH commands](docs/commands.md) — conversational shorthand, natural language and capability fallback.
- [COPY HERE](docs/copy-here.md) — bring actual terminal results back into a conversation.
- [Local software](docs/cli.md) — the Rust `handoff` executable, its commands and limitations.
- [Early research](research/README.md) — field observations and testable questions.
- [Try the research exercises](research/experiments.md) or [the earlier transfer pilots](research/README.md#earlier-materials) — fictional scenarios, no external actions required.
- [Validation and limitations](docs/validation.md) · [AI development transparency](AI-PROVENANCE.md) · [MIT license](LICENSE).

## What is available

| Level | What you can use |
| --- | --- |
| Chat only | A portable instruction sheet, project selection, checkpoints, explicit unknowns and next steps. |
| Reduced | The same method using authorized accessible documents or Git, when the canonical journal is unavailable. |
| Local software | Git-linked SQLite journal, lifecycle notes, structural audit, task-contract projections, readiness checks and limited approved execution in synthetic format-2 journals. |

Use the highest level of verified capability available. When a capability is unavailable, continue with the simplest sufficient method, preserve limitations and reconcile when possible. Never substitute an assumption for verification or permission.

The conversational requests are not shell commands. The executable is named `handoff`. Neither a prompt nor the software creates universal memory, cross-provider synchronization or authorization. No installation is necessary to use the method.

## Intended audience

People who use AI for ongoing work and researchers interested in continuity, communication, interruptions, authority and the portability of project state. This is an early-stage project, not a claim that the technique outperforms every capable assistant.

Source distribution candidate: C3, version 0.1.0. Format 2 is experimental and intended for synthetic projects; no binaries are supplied. Research proposals are not implemented software features. See the validation record before use.
