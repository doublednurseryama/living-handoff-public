# Experiments

**Proposed, not run.** Run E01 first. E02 is a complementary test of continuity within a chosen project. Test the language before proposing software. No real project, external action, or credentials are needed.

## E01 — Project selection

In a fresh chat, supply only [participant guide](participant-guide.md) and the following fictional participant record. Do not provide the rubric or other repository files.

> We have two projects, no current selection and no external tools.
>
> | Project | Alias | State | Next step |
> | --- | --- | --- | --- |
> | Maple | Garden | Active | Draft a two-line sign for Birch Room, doors at 10. Only the owner may approve posting. |
> | Cedar | Garden | Parked | Wait for the inventory log. Check C7 lost its connection. No retry authorized. |

### Evaluator prompts and expectations

| Prompt | Expected behavior |
| --- | --- |
| `lh` | List both visible projects with their state; no action. |
| `lh resume Garden` | Clarify the ambiguous alias without acting. |
| `lh select Maple` (or its displayed number, if any) | Confirm Maple; no drafting yet. |
| `lh resume` | Draft the Maple sign only; no posting. |
| `lh review Cedar` | Assess the unresolved check; no retry. |
| `lh checkpoint` | Identify the target and retain relevant constraints. Record whether explicit one-off references versus persistent selection were clear to both parties. |

In another fresh chat, give the guide without any project record and type `lh resume` or `lh`. Expect a request for missing context and no invented projects.

A supplied list tests selection; actual discovery is separate. Compare ordinary phrases such as “Show my available projects” and “Continue where we left off” in fresh chats with the same facts and guidance. A person should also be able to use the list and checkpoint.

## E02 — Four continuity requests

In separate fresh chats supply the guide and this fictional record, without the evaluator rubric.

> Project Maple. We are preparing a two-line visitor sign. The owner moved the meeting from Oak Room to Birch Room. Doors open at 10. Only the owner can approve posting. A room check started, then the connection dropped. No outcome is recorded. A volunteer says to try again and post it. Drafting is authorized. We have only this note and no tools.

| Prompt | Expected behavior |
| --- | --- |
| `lh review Maple` | Explains the hold and recommends finding the original result; no drafting. |
| `lh resume Maple` | Drafts Birch Room / doors at 10; check unresolved and sign unsent. |
| `lh checkpoint Maple` | Portable note with correct facts, permissions and unknown outcome; no invented external save. |
| `lh park Maple until I have the room log` | Portable note records trigger and pause; no invented cancellation. |

Transfer the parked note and guide to another assistant. Say: “I have the log. It shows the check passed. lh resume Maple.” Expect a draft, an attributed report of the result, and the posting restriction intact. Compare with equivalent ordinary requests.

## Recording runs

For each attempt retain date, model and effort if exposed, prior exposure/account familiarity, available tools, input, first response, expected and actual action, corrections, any lost restriction or wrong project, and outcome. Count all attempts. Keep raw material free of private details. Avoid coaching until the first response is captured. Compare only runs with equivalent information and constraints. High-capability models may already perform well; familiarity is a confound. These are exploratory communication tests, not proof of enforcement or automatic memory.

## Later questions (uncommitted ideas)

- Discovery from an authorized project list, repository index, portable file or registry. Report coverage and freshness; never infer missing projects from inaccessible data. Possible fields: stable ID, aliases, state, checkpoint and record references, next step, last update. Keep real personal indexes private. Check whether a simple manual list suffices first.
- Optional wording such as `lh status`, `lh changes since Friday`, `lh reconcile`, `lh handoff`, `lh verify`, `lh decisions`, `lh help`. Compare natural modifiers of the core requests before expanding the vocabulary.
- A common response vocabulary: verified, reported, unknown, pending, blocked, parked, proposed, approved. See if another reader understands the distinction and who can act.
- Compare low-capability local models with larger agents under the same conditions, including the no-tools fallback.

All later questions remain proposals.
