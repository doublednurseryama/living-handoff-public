# Living Handoff

**A way to keep working with AI without having to start over.**

Imagine spending several days working on a project with an AI assistant. You make decisions, solve problems, try things that fail, and decide what to do next. Then the conversation ends, the assistant changes, or you simply need to walk away. When you return, much of that working context may be difficult to recover.

Living Handoff (LH) is an approach to **continuity management**. It preserves enough information about ongoing work that a person or another assistant can pick it up: the purpose, important decisions, evidence, unanswered questions, restrictions, and the next step. The aim is not to remember every conversation, but to preserve what matters.

It began as a practical solution to repeated interruptions in AI-assisted work. It has grown into an open-source software project and an exploration of how people and AI systems communicate and collaborate.

## Start here — no software required

**[START HERE](START-HERE.md)** is a short instruction sheet you can give to an AI assistant. You can try Living Handoff in a regular chat, even if you have never used GitHub or a command line.

1. Copy the START HERE instructions into a chat, or give an assistant that can read GitHub the link.
2. Work on a small project as you normally would.
3. Ask for an `lh checkpoint` when you want to stop.
4. Give that checkpoint and START HERE to another assistant, then say `lh resume`.

Look at whether the new assistant understands the project, retains its decisions and limitations, and knows what it may do next. You may still need to supply missing information. This is not automatic memory.

[Try a guided example](docs/own-project.md#chat-only) · [See the complete command list](docs/commands.md)

## What does a handoff look like?

Suppose you are organizing a small lecture:

- **Decision:** The lecture moved to Room B at 2 p.m.
- **Evidence:** The organizer confirmed the room change.
- **Unknown:** An equipment check was interrupted; no result was received.
- **Authority:** The organizer must approve sending the notice or repeating the check.
- **Next step:** Draft the notice, then establish the status of the original check.

A new assistant can use this brief record without reading the entire previous conversation. It should not turn the unknown check into a successful result or send the notice without permission.

The project itself uses this practice: [current handoff](HANDOFF.md) and [latest checkpoint](CHECKPOINT.md) show how this repository is being prepared and maintained.

## The idea behind it

Living Handoff uses a shared vocabulary for communicating intent, evidence and next steps. We call this emerging concept the [**Human–AI Translation Layer**](docs/human-ai-translation-layer.md). It is an approach to shared understanding, not a claim to have built a universal translator or a new AI model. Ordinary language is equally welcome.

The method adapts to the tools actually available. A related **experimental, untested** proposal is [portable project transfer](research/portable-transfer.md): carry actual authorized project documents, code and assets along with the handoff, even when a repository or CLI is unavailable.

| How you work | What Living Handoff can use |
| --- | --- |
| Ordinary chat | A short note that you carry to the next conversation. |
| Shared files or Git (reduced mode) | Accessible, authorized records that people and assistants can read and update. |
| Local command-line software | A Git-linked SQLite journal and tools for recording, inspecting and transferring project state. |

Use the highest level of verified capability available. When a capability is unavailable, use the simplest sufficient method, preserve its limitations, and reconcile later when possible. Never substitute an assumption for verification or permission.

## For researchers and curious readers

This is an exploratory, independently usable project, with several questions open to investigation:

- What information must survive an interruption for work to continue accurately?
- Can shared language help people and different AI models interpret intent and authority?
- How do concise handoffs compare with ordinary instructions, especially when tools, models or accounts change?
- Can smaller local AI models make effective use of this approach?

[Read the research overview](research/README.md), [practice observations](research/practice-observations.md), [local-model notes](research/local-model-notes.md), and [proposed exercises](research/experiments.md). The two earlier pilot packages are available with fictional inputs, scoring guidance and blank report forms.

The early observations include successes, failures, uncertainty and negative comparative results. Reported improvements in workflow are the owner's experience, not measured productivity gains. The research does not establish superiority over ordinary conversation, automatic memory, or general reliability across AI models. Independent replication and stronger comparisons remain welcome.

## For people who want to use, build or extend it

- [Agent instructions](AGENTS.md) and [operating protocol](docs/operating-protocol.md) — practical directions for a new assistant.
- [Set up your own project](docs/own-project.md) — chat-only, reduced and optional local software.
- [COPY HERE](docs/copy-here.md) — a convention for returning actual terminal results to an assistant.
- [Local software and CLI reference](docs/cli.md) — technical details for developers.
- [Validation and limitations](docs/validation.md) — what was tested, on which source, and what remains unverified.

This source preview contains **C5-A (version 0.1.0)** from development main. It retains C4's opt-in state views and adds an optional, read-only portable documentation projection: a reviewed manifest selects information for a JSON snapshot and a human-readable Markdown region. It does not automatically write documentation, verify its freshness in CI or register decisions. See the [CLI reference](docs/cli.md#opt-in-portable-documentation-c5-a) and [validation](docs/validation.md) for its evidence and limits. The chat and research exercises remain available without building the CLI.

## Try independent onboarding

Zero independent fresh-agent onboarding trials have been executed. Try the [onboarding exercise](docs/onboarding-acceptance.md) in chat-only, reduced (Git or documents), or CLI-backed mode. Share successful, failed, blocked, or inconclusive results in [GitHub Issues](https://github.com/samcovin/living-handoff-public/issues). Use fictional data and share only a redacted summary that contains no private project information.

## About this project

Living Handoff is directed by a human project owner and developed with AI assistance. [AI development provenance](AI-PROVENANCE.md) explains what is known about those contributions and their limitations.

The [MIT license](LICENSE) allows you to fork, modify and redistribute the project while retaining the applicable license notice. You are welcome to take the ideas, test them, disagree with them, or develop your own approach. There is no required proprietary service or dependency on the original private development repository.

**The goal is simple: make it easier to walk away from work, and easier to come back.**
