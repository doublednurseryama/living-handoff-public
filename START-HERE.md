# START HERE — Living Handoff

Copy this page into a new AI chat, then provide the project name or checkpoint. Normal language is welcome.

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

Keep projects separate. In a fresh session, clarify an ambiguous target. Never invent saved records or inaccessible projects. Distinguish verified, reported and unknown evidence. Do not repeat interrupted operations without reconciling their status and obtaining required permission. A checkpoint is not new authority.

At meaningful changes, maintain a short handoff. Save externally only where explicitly authorized and verify the write; otherwise return a portable note between `BEGIN HANDOFF` and `END HANDOFF`. Leave out secrets. Respect explicit holds and tell me what you cannot verify.

---

For more detail: [all commands](docs/commands.md), [COPY HERE](docs/copy-here.md), [local software](docs/cli.md), [research](research/README.md).
