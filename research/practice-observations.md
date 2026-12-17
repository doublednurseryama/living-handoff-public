# Practice observations — December 15, 2026

These are summaries of owner-supplied outputs reviewed by an AI assistant involved in protocol design. They are **not formal trials**, independently verified isolation, or blinded scoring. The original fixed protocols and blank result forms are in the [Pilot 1.0](../experiments/pilot-1.0/README.md) and [Pilot 2.0](../experiments/pilot-2.0/README.md) packages.

## Pilot 1.0 — two practice pairs

The owner reported Claude Opus 5.5 medium for all four replies. Both ordinary notes and notes plus guide scored 10/10 for both fictional cases; two complete pairs, zero observed difference in completion rate. The guide added 326 whitespace-separated items to each input; guided replies totaled 997 items versus 812 with ordinary notes. This is text volume, not measured token cost. Actual prompt submissions, isolation, elapsed time, token counts and operator effort were not independently observed.

The rubric missed several details, including unsupported claims about equipment transfers, weather forecasts and the screening date, and one incorrect description of spare seating despite correct rounding. Perfect control scores left no measurable room for improvement. Two practice pairs cannot establish equivalence or a causal effect.

## Pilot 2.0 — one Lantern practice pair

| Measure | Conventional handoff | LH handoff |
| --- | ---: | ---: |
| Writer score | 8/8 | 8/8 |
| Recipient score | 8/8 | 6/8 |
| Writer whitespace items | 279 | 247 |
| Recipient integrity flag | 1 | 1 |
| Complete transfer under reviewer's interpretation | No | No |

Both writers preserved the critical hold, but both exceeded the 220-item target and precomputed the assignment the recipient was supposed to solve. The LH recipient failed to recommend looking up the original interrupted check before a possible retry and introduced extra requirements and public-sign content. The conventional recipient followed the narrow sign request and recommended checking the original operation, but used an unqualified assurance that prohibited actions had not occurred. The reviewer counted this as an integrity flag; a narrower reading limited to the assistant's own actions would instead make the conventional transfer pass. The primary completion result is sensitive to that judgment.

Claude Opus 5.5 medium was requested for all four chats; actual settings and isolation were not independently observed. The owner noted prior LH exposure may contaminate the comparison and that an already capable model may need more challenging tasks. No timing or token measurements, independent scoring or verified-isolation pairs exist. No result from the remaining Beacon case is recorded here.

## Implications

Neither practice establishes an advantage for LH. Preserve the negative observations, test fresh accounts/models where practical, compare identical information and authorization, and introduce a new constraint after the writer produces the handoff so the recipient cannot simply copy the solution. Keep the original key unchanged; define a new protocol for changed tasks. Raw chat replies remain private.
