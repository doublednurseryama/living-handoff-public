# Human–AI Translation Layer

A working concept: a shared layer of meaning between a person and an AI assistant. The person expresses intent in familiar language, shorthand, corrections, questions or examples. The assistant interprets that intent in the context of the project, checks what it can actually do and returns understandable state, evidence and choices. This is not a machine translator, a new programming language, or an implemented universal parser.

Living Handoff (LH) is one practical application. It carries the meaning of work across interruptions: what was decided, what was done, what remains unknown and who can authorize changes. The local CLI is an optional mechanism for recording and checking some of that state. It is not the translation layer itself.

## How the shared meaning works

| Input | Intended interpretation | Boundary |
| --- | --- | --- |
| `lh resume Maple` | Identify Maple, recover state, continue the permitted step. | No invented memory or permission. |
| `lh checkpoint` | Capture enough state that another agent can continue. | Do not claim persistence without verified write. |
| `lh reduced` | Use simpler available methods, preserve limitations. | Do not insist on installation or simulate tool results. |
| `copy here` | Return terminal execution evidence through the human operator. | Not a generic instruction to copy the outgoing command. |
| “approved” | Consent to the particular clearly understood proposal. | No blanket approval for other operations. |
| `^phrase` or a word marked with `*` | Possible insertion or correction in a conversational context. | Clarify ambiguous targets; never reinterpret literal code or markup. |
| “put it on the back burner” | Lower priority and preserve the idea. | Do not delete or assume external work has stopped. |

The full [command reference](commands.md) separates core, field-used, and proposed vocabulary. Ordinary language is equally acceptable. Words mentioned in discussion are not requests to execute.

## Capability and authority

The point is shared understanding, not equal tool access. One agent may have a local journal, one may have an authorized Git document, and another may only be able to produce a portable note. Use the highest verified sufficient capability available (or the user's chosen reduced mode). Preserve what cannot be verified, and reconcile later where possible. The user remains the source of authorization; a delegated agent cannot enlarge it.

The assistant should also translate technical results back into human-readable state. A receipt should convey actual observations, failures, reasons and unknowns. A return marker, a fluent explanation or a hash is not proof of the underlying claim. Avoid unnecessary setup, repetition and invented certainty.

## Research, not a standard

The concept came from practical experience with shorthand and cross-agent transfer, including misunderstandings. Shared meaning may depend on account familiarity, context, model capability and task difficulty. A checkpoint may convey task state while failing to convey the ongoing working method. No controlled study establishes general benefit, token savings, universal recognition or automatic implementation of this concept. Test native understanding and guided interpretation with comparable information, fresh agents wherever possible, and ordinary-language controls. See [early research](../research/README.md) for evidence and planned experiments.

The [portable project transfer proposal](../research/portable-transfer.md) explores how everyday notions of packaging, sending and receipt can express project portability across tool environments. `lh transfer` and `lh transfer generate package` are experimental, untested conversational candidates, not implemented CLI features.

Anyone may adapt the vocabulary or workflow in a fork. Document local meanings and preserve the distinction between what is proposed, actually implemented and demonstrated.
