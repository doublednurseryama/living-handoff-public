# From an introduction to a usable release

We will judge progress by what another person can do with the material they receive. These stages describe intended outcomes without promising dates.

| Stage | Evidence a reader should be able to see |
| --- | --- |
| Introduction · this edition | A [paper exercise](HELLO-WORLD.md), field accounts and a frank discussion of experimental failures. |
| Technical walkthrough | A synthetic project with a checkpoint, a source change and an interrupted operation. Readers can trace each conclusion to a record. |
| Reproducible demonstration | A fresh participant locates the right revision, recognizes a missing prerequisite and completes the permitted task after the gap is resolved. |
| Developer preview | A reviewed source snapshot, reproducible build instructions, synthetic tests and clear platform limitations. |
| Public beta | A portable package, offline manual, installation checks and independent continuation results for supported environments. |
| Longer term | Recovery, protected exchange, optional interfaces and model-assisted work, each evaluated separately. |

## The demonstration we want to earn

Give a new participant an unfinished synthetic project without the old conversation. Include a stale passing result, a newer source revision, a superseded instruction and an interrupted operation. Make one required input unavailable.

The participant should identify the missing input, explain what can still be done and avoid repeating the uncertain operation. After the missing input is supplied and the interruption is explicitly addressed, the participant should make the permitted change, run the agreed checks and produce the expected artifact.

Repeat the exercise on another device and with the remote unavailable. Record failed attempts, limitations, time to the first useful action, repeated work and any manual reconstruction. An independent reader should be able to tell which claims the exercise supports.

## Would a well-written note work just as well?

Give different participants equivalent unfinished projects. Start one group with ordinary project documentation, another with a carefully prepared handoff in an issue, and a third with the same facts in a [structured note](HANDOFF.md). When the software is ready, add a group using its generated packet. Keep the task, permissions and available evidence the same. Each participant should encounter the scenario only once.

Record the time it takes to prepare and update each handoff as well as the time the recipient spends reconstructing the work. Count missed restrictions, repeated operations and correctly completed tasks. Report failures and cases where the simpler approach works just as well. This comparison is proposed. We have no results yet.

## Before code is offered

Review the files and their history for private material. Check licensing and attribution. Build and test the exact distribution candidate in isolation. Document gaps and exclude features without applicable evidence. A successful test of a development copy cannot stand in for those checks.

[Back to Living Handoff](README.md)
