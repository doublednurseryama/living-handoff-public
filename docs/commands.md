# LH conversational commands

Use these in chat, not a terminal. Natural-language equivalents are valid. The vocabulary is an evolving convention, not a standardized parser or an enforcement mechanism.

## Core and field-used requests

| Request | Intended meaning |
| --- | --- |
| `lh` | List visible authorized projects, state, next step and current selection. State coverage; ask if unavailable. |
| `lh select <project>` | Establish selection; do not start work. |
| `lh resume [project]` | Recover state and continue the next permitted step. |
| `lh checkpoint [project]` | Capture a short portable handoff; keep work active. |
| `lh review [project]` | Assess current evidence, limitations and next step; no changes implied. |
| `lh park [project] [until condition]` | Pause progression, preserve state, unresolved operations and return condition. |
| `lh reduced` | Continue with the simplest sufficient available method; record limitations and reconcile later. |
| `lh status [project]` | Report state, holds, outstanding operations and current next step. |
| `lh list next [project]` | List planned work in active, near-term and later order without launching tasks. |
| `copy here` | Generate a terminal return-receipt convention; see [COPY HERE](copy-here.md). |

The first six are the research participant guide's core. Reduced, status and list next have been used in field conversations; their definitions remain provisional, and selection/discovery has not been formally validated. A project can be named in a request without silently changing the persistent selection. Clarify ambiguity; a number is meaningful only against the current visible list.

## Additional proposed LH requests

These are research candidates, not established commands or CLI features.

| Candidate | Possible meaning |
| --- | --- |
| `lh changes [since date]` | Summarize documented changes over a stated interval. |
| `lh reconcile` | Compare provisional and authoritative records; report conflicts and obtain permission for changes. |
| `lh handoff` | Prepare a transfer packet suitable for another person/agent. |
| `lh transfer <scope> <subject> to <destination>` | Transport an authorized project, document, package or selected combination; establish receipt. Experimental / untested. |
| `lh transfer generate package [project]` | Prepare a portable project package of actual available parts plus continuity records; does not send it. Experimental / untested. See [portable transfer](../research/portable-transfer.md). |
| `lh verify` | Check a specified claim against available evidence. |
| `lh decisions` | List recorded decisions, reasons and authority. |
| `lh help` | Explain available commands and capabilities. |
| `lh switch temporary <project>` | Propose a temporary scope switch without losing original context. |
| `lh return` | Return to a previously established selection, if unambiguous. |

Ordinary qualifiers work too: “since Friday”, “until I have the log”, “review this without changing it”. Clarify rather than guess.

## Everyday interaction vocabulary under study

| Words | Possible interpretation |
| --- | --- |
| ok, ?, why, help | Acknowledgment or clarification, reasons, assistance. |
| pause, resume, park, stop, wait | Distinct states; stopping initiation does not prove an external operation stopped. |
| read, document, checkpoint | Inspect, preserve authorized records, or prepare portable state. |
| review, verify, status | Assess, validate against evidence, report current state. |
| copy here, handoff | Return evidence or transfer continuity. |
| next, continue, again, undo | Progress, repeat or reverse only within permission and known state. |
| go on, proceed, approved, yes, go ahead, do it | Affirmation of the particular understood proposal, not blanket authority. |
| agree, no, change | Agreement, rejection or targeted revision. |
| save for later, back burner | Retain an idea or lower its priority without deleting it. |
| `^`, `*` adjacent to a word | Proposed conversational insertion or correction conventions; never reinterpret literal code, math or Markdown. |

These are not reserved words. Mentioning a word in a list is not instructing an action. Resolve the target, scope, permission and actual effects before acting, especially after an interruption.

## Portable checkpoint

```text
BEGIN HANDOFF
Project:
Goal:
Decisions and reasons:
Changes:
Evidence (verified / reported / unknown):
Pending operations and holds:
Authority and limits:
Next permitted step:
END HANDOFF
```

Shorten when possible. Include only necessary information and no secrets. External persistence requires an authorized destination and verified write. A new agent may need the START HERE instructions as well as the checkpoint.
