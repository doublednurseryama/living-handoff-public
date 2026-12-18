# Living Handoff Public — checkpoint

**Date:** December 17, 2026 (Central)  
**Mode:** LH reduced / Git-backed, active  
**Scope:** Personal-account public repository, main branch landing page and C3 source distribution.

## Observed state and decisions

The owner reported ownership transfer and public release. Repository metadata confirmed `samcovin/living-handoff-public`, public visibility, and `main` as the default branch. Main was still at `17dc02451c8da6559b11502cd9e3ea8ecc1ee8b6`, with an older C2 code-oriented README. The prepared C3 review candidate was at `b90c3688c966f29d0282f5cc840c3917b3c97a70`, five commits ahead without divergence.

The owner requested a readable front page for both nontechnical readers and academics, then explicitly approved promoting the prepared C3 source and public documentation to main, with the validation distinction noted. C4 remains in review.

## Evidence and changes

| Item | Evidence / status |
| --- | --- |
| C3 development integration | Owner-approved; integrated revision `3c8433633944e5bbf720f1d3ea552e2c5534bd8d`; development CI 77/77 locked online and offline, with separate platform and historical CLI evidence. |
| C3 public candidate source | All 19 source, manifest, license and test blob IDs freshly compared to the integrated revision: 19/19 identical. |
| Public documentation | Front page rewritten around the human problem, no-install first use, example, translation layer, research and technical reading paths. START HERE clarified; provenance and these working records updated. |
| Independent public build/tests | Not rerun for this distribution; no fresh runtime result asserted. |
| C4 | Not included; development acceptance pending. |
| Fresh-agent onboarding trials | Pending; procedure available. |
| Entire reachable history and release notices | Final review open, particularly before distributing binaries. |

The fixed fictional pilot packages and original evidence remain unchanged. Earlier show-and-tell [handoff](https://github.com/samcovin/living-handoff-public/blob/b90c3688c966f29d0282f5cc840c3917b3c97a70/HANDOFF.md) and [checkpoint](https://github.com/samcovin/living-handoff-public/blob/b90c3688c966f29d0282f5cc840c3917b3c97a70/CHECKPOINT.md) are retained at the pinned review revision. No CLI journal or test execution was accessed in this session.

## Next step

Verify the containing main revision and its reader-facing links; independently validate the public distribution and document actual results. Do not confuse source equivalence with a fresh test run. Preserve the exact evidence and do not promote C4 or distribute binaries without their own review and permission.

This record describes the owner-approved change and the baseline observed before writing it, not a self-reference to its containing commit. Readback and branch verification are the persistence check.

## Follow-up — experimental portable transfer proposal (December 17, 2026)

Main was read back at `b1b5d81383341578a967d8368aafeeea2c382640` after the owner-approved C3 public promotion. The owner identified `lh transfer` with scoped project/document/package transfer and `lh transfer generate package` as a portability principle: move the actual accessible project parts, not just its description, particularly with no repository or CLI. The owner requested the [experimental proposal](research/portable-transfer.md) be included in public documentation and explicitly marked untested. The new document and candidate-command index are documentation only. No source, existing pilot input, existing experiment baseline, journal, or release status change is authorized; no archive was generated and no transfer test was performed. Continue the independent C3 public-checkout validation and future acceptance trials. This follow-up records the proposal and prior observed main revision; verify the containing commit and readback for persistence.
