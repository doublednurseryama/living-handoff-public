# Living Handoff Public — current handoff

This is a real, public-safe continuity record for preparing this source distribution. It demonstrates the reduced mode of Living Handoff itself. It is not a template or proof of CLI journal use. For your own project, copy the [blank template](templates/HANDOFF.md) into your authorized record destination.

BEGIN HANDOFF

**Project:** Living Handoff Public (source distribution, C3 / 0.1.0).

**Goal:** Make the method independently usable and forkable: a new agent should be able to learn LH, use the highest verified sufficient capability (or reduced mode when selected), preserve continuity, and transfer work. Make the underlying research and limitations accessible.

**Mode and record:** Reduced / Git-backed documentation. The repository connector provides verified reads and authorized writes to the isolated release-review branch. No local CLI journal, synchronization or independent execution of the new distribution is established for this session.

**State:** Active release preparation. The source distribution and onboarding materials have been staged. C3 implementation remains unchanged by the onboarding work. No C4 changes are part of this distribution.

**Decisions and reasons:**

- Keep conversational `lh` separate from the `handoff` executable; human understanding comes before command syntax.
- Provide [START HERE](START-HERE.md), [agent instructions](AGENTS.md), [translation layer](docs/human-ai-translation-layer.md), [all commands](docs/commands.md), [COPY HERE](docs/copy-here.md), and [operating protocol](docs/operating-protocol.md).
- Include [own-project setup](docs/own-project.md), portable templates, prior exploratory research including unfavorable outcomes, and the MIT license. Forks may evolve independently.
- Show the method by including this project's own continuity records. Omit private operational records and unrelated identifying details.

**Evidence:** The [latest checkpoint](CHECKPOINT.md) records the reviewed baseline, changes, and verified document readback. Earlier C3 test results are documented in [validation and limitations](docs/validation.md); they apply to historical development revisions, not a fresh test of this distribution. [Research observations](research/README.md) are distinct from software validation.

**Open work and authority:** Independent clean-checkout build/test, fresh-agent onboarding trials, repository-history/privacy and release-notice review remain open. The owner approved preparing the review candidate; publication, merge, visibility changes and any new execution operations require their own authorization. Do not release simply because the handoff exists.

**Next permitted step:** Validate the exact candidate in a clean, authorized checkout and record its commit, environment, command outcomes and any blockers. Then conduct [fresh-agent acceptance trials](docs/onboarding-acceptance.md) in CLI-backed, reduced and chat-only modes when the necessary access exists. Bring the results and outstanding gates to the owner.

END HANDOFF

A later agent should verify the current branch and release status before acting. The containing revision preserves this note; the reviewed source baseline is recorded in CHECKPOINT.md. No automatic importer or cross-account memory is implied.
