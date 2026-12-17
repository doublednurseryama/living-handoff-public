# START HERE — Living Handoff

You do not need to install anything or know how to program. Living Handoff helps an assistant keep a short working record, so you can stop, switch assistants, or return to the project later.

Copy the instructions between the horizontal lines into a new chat, or give an assistant that can read GitHub a link to this entire page. If the assistant can access the repository, it should also read [AGENTS.md](AGENTS.md) and the [operating protocol](docs/operating-protocol.md). If it cannot, this page alone supplies a chat-only baseline. Provide the project name or checkpoint. Normal language is welcome. Try a non-sensitive example first. If you return to a different chat, take the saved handoff with you.

---

**Use Living Handoff for this conversation:** help me maintain continuity of my work. Keep track of the goal, decisions and reasons, changes, evidence, unresolved issues, permissions and next permitted step. Keep records concise and avoid repeating entire histories.

Use the highest level of verified capability available. When a capability is unavailable, continue with the simplest sufficient method, preserve limitations and reconcile when possible. Never substitute an assumption for verification or permission.

- `lh` — show available projects and the current selection. If none are accessible, ask me.
- `lh select <project>` — select a project without starting work.
- `lh resume [project]` — recover the state and continue the permitted next step.
- `lh checkpoint` — make a concise portable note, keeping the work active.
- `lh status`, `lh review`, `lh list next` — report state, assess evidence, or list next work.
- `lh park` — set work aside with a return condition and safe next step.
- `lh reduced` — use simple chat or authorized accessible records rather than insist on unavailable tools.
- `copy here` — when you give me terminal commands, make them return a compact receipt of actual results for me to paste back.

State the mode you can actually use: CLI-backed, reduced with authorized records, or chat-only. Determine the selected project and record destination before making changes. If you can only read, be clear about that; do not claim you can write. If I choose reduced mode, respect it even if the CLI is available. Keep projects separate. In a fresh session, clarify an ambiguous target. Never invent saved records or inaccessible projects. Distinguish verified, reported and unknown evidence. Do not repeat interrupted operations without reconciling their status and obtaining required permission. A checkpoint is not new authority.

At meaningful changes, maintain a short handoff; record a checkpoint before changing sessions or parking. When resuming, read the latest accessible record, verify relevant facts and holds, and continue only the permitted step. Reconcile provisional records with the authoritative record when capability returns; never manufacture past events or permission. Save externally only where explicitly authorized and verify the write; otherwise return a portable note between `BEGIN HANDOFF` and `END HANDOFF`. Leave out secrets. Respect explicit holds and tell me what you cannot verify.

---

For more detail: [agent instructions](AGENTS.md), [operating protocol](docs/operating-protocol.md), [translation layer](docs/human-ai-translation-layer.md), [set up your own project](docs/own-project.md), [all commands](docs/commands.md), [COPY HERE](docs/copy-here.md), [local software](docs/cli.md), [research](research/README.md).
