# Living Handoff

**How do you pick up a project when the person or AI assistant who knew what happened last is gone?**

Imagine opening a project on Monday morning. The last message says “Tests passed.” The code has changed since Friday. A second test run started just before the connection dropped. Should you run it again?

Git can tell you what changed. The message tells you what someone remembers. You still need to know which version passed, whether the second run finished and what you have permission to do next.

Living Handoff is a project to keep those answers with the work so people and AI assistants can continue across interruptions, machines and changes of stewardship. We call that **continuity management**.

**December 2026 · Project introduction.** This edition contains documentation and a hands-on exercise. The software is under development. There is no installation step or software release here.

[Try the two-minute handoff](HELLO-WORLD.md) · [Read the first field note](journal/01-why.md) · [See what we tested](EXPERIMENTS.md)

## A useful handoff can be short

> **Goal** — Check the change to the import routine.  
> **Evidence** — The previous revision passed 18 checks. The current revision has no confirmed result.  
> **Open question** — Run 42 started before the connection dropped. Its outcome is unknown.  
> **Permission** — Inspect the changes and report back. Leave the run alone.

That is a fictional example. It gives the next person enough information to make progress without mistaking an old success for a current one.

## What exists today

A Rust command-line prototype records project events in a local SQLite journal, observes Git revisions and produces readable summaries. Development work includes ways to represent interrupted checks. We are still testing how well a fresh session can turn those records into useful work.

The goal is for someone to open an unfamiliar project, find a specific unfinished task, check what is safe to do and complete the authorized work. We have seen encouraging recoveries and failures worth studying. The full goal still needs independent demonstration.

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
| Ask about privacy, AI or availability | [Frequently asked questions](FAQ.md) |
| Browse the stories behind the project | [Development journal](journal/README.md) |

## Help us improve the example

Try the exercise with someone who has never seen this project. Where did they have to guess? Which sentence helped them decide what to do next? We welcome feedback using invented examples. Please keep private conversations, project records and credentials out of public feedback.

**AI development disclosure.** People direct the project. AI systems have generated and reviewed code, tests and writing, including this introduction. [Authorship and evidence](AI-PROVENANCE.md) · [MIT license](LICENSE)
