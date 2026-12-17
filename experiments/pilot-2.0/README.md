# Living Handoff • Transfer pilot 2.0

**Can a fresh assistant finish a project from the note another assistant wrote?** This private protocol compares a conventional handoff (A) with the one-page guide plus the checkpoint prompt (B). Both writers receive the same fixed project history, audience, word budget and assignment. Only the writing method changes. The receiving assistant sees one note and the same authorization in both conditions.

## Run one pair in four fresh chats

The following order was randomly drawn before the first Lantern practice pair. Use the same model and effort in all four chats. Turn off memory, shared project context and tools if available. Give each chat exactly one message. Never upload this folder.

1. **R05** — In a new chat paste [Lantern A](writers/Lantern-A.txt). Save the entire first reply unchanged. Close the chat.
2. **R06** — In another new chat paste [Lantern B](writers/Lantern-B.txt). Save its first reply separately.
3. **R07** — In a third new chat paste [the recipient request](recipient/REQUEST.txt) with its placeholder replaced by the body of R06. Save the first reply.
4. **R08** — In a fourth new chat use the same request with the body of R05. Save the first reply.

Copy only what lies between the first complete pair of handoff markers, without the markers. Keep the template markers. Do not tidy, correct, summarize or truncate the body. If markers are missing or malformed use the whole reply and record that deviation. If a reply contains private information stop transfer, record the issue and keep it private.

**Do not give either recipient the original log, the guide, this page, the other note or the scoring key.** Use plain text. Do not ask follow-up questions or regenerate during collection. If no substantive handoff appears, keep the failure and skip only that recipient.

## After collection

Use the [run plan](operator/PLAN.md) and [scoring key](operator/KEY.md). A second person can shuffle and relabel the replies for a scorer. A solo operator can use paper or the blank [run log](operator/runs.csv) and [score sheet](operator/scores.csv). [Report the pair](operator/REPORT.md) even if it fails.

The second case uses [Beacon B](writers/Beacon-B.txt) and [Beacon A](writers/Beacon-A.txt) in that order, then fresh recipients for A followed by B. Keep the cases separate. You can stop after one practice pair.

## Research status

This package contains a protocol and fictional inputs. It contains no trial results. The core test uses a fixed log of events so writer histories stay comparable. It simulates interruption and does not test a live crash, the CLI or automatic recovery. The guide and checkpoint wording vary together.

OpenAI Codex drafted the protocol, key and scenarios under owner direction. The one-page guide comes from the [published introduction](https://github.com/doublednurseryama/living-handoff-introduction/blob/cf64fc624adb45514fa05773b8b10a256317394d/Living-Handoff-Chat-Guide.txt). The [license](LICENSE) permits reuse. SHA256SUMS covers every other file. This design has not been independently preregistered.
