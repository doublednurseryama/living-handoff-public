# Frequently asked questions

## Can I use this today?

You can [try the handoff exercise](HELLO-WORLD.md) and adapt the questions to your own notes. This edition contains no installable software.

## Do I need an AI assistant?

No. Give the exercise to a colleague, or set it aside and try it yourself later. A person should be able to understand the important facts without the original tool.

## How is this different from a README or issue tracker?

A well-kept issue can hold the entire [handoff](HANDOFF.md). The difficult part is keeping it accurate as the project changes. For example, the prototype can compare a recorded version with the files in front of you and flag a mismatch. A person still needs to decide whether the old instruction applies. We have yet to measure the benefit over carefully maintained notes.

## Does this replace Git?

Git remains responsible for source history. The prototype uses a local journal to preserve project events such as checkpoints and observations that can change while the source revision stays the same.

## Can I upload my project history for review?

Please use invented examples for public feedback. Private notes can contain customer details, file paths, account names and credentials. A generated summary can carry those details forward.

## Will it automatically resume an interrupted job?

No. The experimental runner blocks another selected check while a previous intent lacks a result. A missing result can mean the operation is still running, completed without a recorded result or stopped early. The intended response is to preserve that uncertainty and check the evidence before anyone decides whether another attempt is appropriate.

## Is any of this independently verified?

A second AI system within the project exercised a small generated Rust function. The [experiment notes](EXPERIMENTS.md) give the scope and failures. The [field experiences](EXPERIENCES.md) are personal accounts. A complete, independently reproducible software handoff remains a [release goal](ROADMAP.md).

## How can I help?

Open an issue titled **Handoff exercise feedback** in the repository where you found this introduction if its Issues tab is available. If someone gave you a copy, send your answers directly to that person.

- Which sentence made you hesitate?
- What did you think you could do next?
- Which missing detail would have changed your answer?

Use the fictional exercise or invent a scenario. Leave out real project records, private messages and credentials.

## Short glossary

- **Revision** means a recorded version of the project in Git.
- **Checkout** means the local copy of a project at a selected revision. The **worktree** contains the files you can edit, including changes Git has yet to record.
- **Journal** means a sequence of project events. A **checkpoint** records where work stood at a particular moment.
- **Structural audit** checks whether records fit together according to the journal rules. It cannot establish who wrote them or whether they are true.
- **Promotion** means accepting a candidate for the next stage of use or review.
- **Inference settings** control how a model generates an answer.
- **Clippy** is a tool that flags common mistakes and style issues in Rust programs.

[Back to Living Handoff](README.md)
