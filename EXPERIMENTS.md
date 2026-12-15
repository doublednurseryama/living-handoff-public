# What we tested with a local model

Could a local AI assistant help a person carry work from one session to another? In December 2026 we tried a series of small, manually guided exercises with a local model identified by the operator as Qwen4-35B-A3B-GGUF. The operator supplied prompts and returned the answers for review. This was exploratory work with a single setup. The precise model file, runtime and inference settings were not independently captured.

The results below come from project records. A separate AI assistant (OpenAI Codex in ChatGPT Work Mode) prepared the Rust evaluation and reviewed the local model's output within the same project. No outside team has replicated the results. This edition omits the original prompts, source files, evaluation harness and raw logs, so readers cannot reproduce the runs from these pages alone.

## A short handoff survived a session change

One exercise asked for a handoff under 180 words. The response contained 151 whitespace-separated items. A fresh conversation received the packet and recovered the current revision, a restriction on repeating an interrupted operation and a hold on promotion. It also assumed it needed a particular kind of remote access without establishing that requirement.

This was a text exercise. The receiving session did not locate a checkout, run tests or complete the actual project work. We did not measure net token savings.

## A correct sentence hid a missing record

In another exercise, the model said an interrupted job had an unknown outcome. In the very same answer it returned an empty list of pending executions. A person reading the explanation might have understood the problem. A program reading just the list could have missed it.

We also saw a duplicate identifier detected correctly and then copied incorrectly. Both examples suggest checking exact values and relationships against source records before using extracted data.

## A small program passed 240 evaluation cases and failed one of its own tests

The model wrote a standalone Rust prototype that identifies reasons work may be blocked. A separate reviewer compiled it with Rust 1.100.1 on Linux and checked its behavior against expected results. The prototype was isolated from the application.

| Check | Original model output | Reviewer-corrected copy |
| --- | --- | --- |
| Compilation | Passed | Passed |
| Model-written unit tests | 12 of 13 passed | 13 of 13 passed |
| Reviewer-designed input cases | 240 of 240 passed | 240 of 240 passed |
| Strict Clippy check | Failed on nested formatting | Passed |

The failing test expected a missing next action while its input still contained “run tests.” The reviewer fixed the input and simplified formatting. The evaluation logic stayed the same.

The reviewer’s check crossed two revision comparisons, four combinations of worktree flags, three project states, five next-action strings and two execution states. That gives 240 inputs covering 32 combinations of the five possible blockers. These are cases for one small function, not 240 independent projects or model trials.

## A repair introduced another error

Given the original diagnostics, the model corrected the test and formatting but added an unrelated display branch. The revised program failed to compile. A reviewer removed that branch and verified the remaining changes. In a separate exercise, a focused prompt produced a plausible one-line fix that retained the branch. That last suggestion received source review only.

We changed both the scope of the task and the prompt. We cannot tell which made the repair easier.

## What would make this stronger?

Use previously unseen examples, preserve the same inputs across prompt variants and record first-attempt failures separately from repairs. Compare against a simple template wherever possible. Measure time spent correcting output as well as time spent generating it.

These observations describe prototype behavior. They do not establish reliability for unattended use or validate a release of Living Handoff.

[Read the field experiences](EXPERIENCES.md) · [See the proposed release tests](ROADMAP.md)
