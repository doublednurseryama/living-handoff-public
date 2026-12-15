# Living Handoff

**How do you pick up a project when the person or AI assistant who knew what happened last is gone?**

Imagine opening a project on Monday morning. The last message says “Tests passed.” The code has changed since Friday. A second test run started just before the connection dropped. Should you run it again?

Git can tell you what changed. The message tells you what someone remembers. You still need to know which version passed, whether the second run finished and what you have permission to do next.

Living Handoff is an independent, noncommercial research project in **continuity management**. We ask a practical question. What is the smallest record that lets someone else continue the work, understand what remains uncertain and know which actions they can take?

**December 2026 · Project introduction.** This edition contains documentation and a hands-on exercise. The software is under development. There is no installation step or software release here.

[Try the two-minute handoff](HELLO-WORLD.md) · [Read the first field note](journal/01-why.md) · [See what we tested](EXPERIMENTS.md)

## Why this matters

The project began as a side investigation while its owner was responsible for creating and maintaining data assets. Switching between computers and AI assistants often meant reconstructing decisions made just days earlier. A single missing instruction could change what the next assistant did.

We share what we try, where it fails and what we still need to test. If a carefully written note works as well as the prototype, that would be a useful finding.

The same problem can outlast a conversation. When a maintainer retires, the person taking over may inherit a working application and a note saying “Leave this alone until spring.” [Which spring?](journal/07-stewardship.md) Who can lift the restriction?

## A useful handoff can be short

> **Goal** — Check the change to the import routine.  
> **Evidence** — The previous revision passed 18 checks. The current revision has no confirmed result.  
> **Open question** — Run 42 started before the connection dropped. Its outcome is unknown.  
> **Permission** — Inspect the changes and report back. Leave the run alone.

That is a fictional example. It gives the next person enough information to make progress without mistaking an old success for a current one.

[Copy the blank handoff](HANDOFF.md) into a project you know. Ask someone else to use it. Where do they still have to guess?

## What exists today

A Rust command-line prototype records project events in a local SQLite journal, observes Git revisions and produces readable summaries. Development work includes ways to represent interrupted checks. We are still testing how well a fresh session can turn those records into useful work.

The goal is for someone to open an unfamiliar project, find a specific unfinished task, check what is safe to do and complete the authorized work. We have seen encouraging recoveries and failures worth studying. The full goal still needs independent demonstration.

A careful team can already capture these facts in an issue or a text file. The software aims to catch problems that are easy to miss by hand, such as a passing result attached to an older version. Whether it saves enough reconstruction work to justify the effort of maintaining the record is an [open question](ROADMAP.md).

## Where to start

| If you want to… | Read |
| --- | --- |
| See why a saved chat and a clean checkout can leave gaps | [The problem](THE-PROBLEM.md) |
| Try a handoff with another person or a fresh chat | [Hello, world](HELLO-WORLD.md) |
| Read anonymized accounts of interruptions and corrections | [Field experiences](EXPERIENCES.md) |
| Find the assumptions behind the design | [Principles](PRINCIPLES.md) |
| Follow one event from a journal to a summary | [Architecture](ARCHITECTURE.md) |
| Inspect a local model's successes and failures | [Experiments](EXPERIMENTS.md) |
| See what would justify releasing code | [Roadmap](ROADMAP.md) |
| Look up terms such as revision and worktree | [Short glossary](FAQ.md#short-glossary) |
| Ask about privacy, AI or availability | [Frequently asked questions](FAQ.md) |
| Browse the stories behind the project | [Development journal](journal/README.md) |

## How to read the evidence

The exercise and backup story are **fictional**. The field experiences are **owner reports**. The local-model results come from **internal experiments**. The roadmap describes **proposed tests**. A full handoff still awaits independent demonstration.

## Help us improve the example

Try the exercise with someone new to the project. [Tell us where they hesitated](FAQ.md#how-can-i-help) using only fictional details.

**AI development disclosure.** The project owner directs the work. Here, “we” refers to the owner and the AI assistants involved in development. AI systems have generated and reviewed code, tests and writing, including this introduction. [Authorship and evidence](AI-PROVENANCE.md) · [MIT license](LICENSE)
