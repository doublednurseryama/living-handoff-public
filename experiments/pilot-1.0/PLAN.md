# Run plan • Pilot 1.0

Copy this page into a private note. Fill it in before reading any replies. Keep it with your results. Changing a rule after seeing replies creates an exploratory analysis. Keep the original analysis too.

## Decide in advance

- Operator, date and protocol version —
- Provider, displayed model, interface and available settings —
- Planned pairs per case and stopping rule —
- Coin result for North and opposite order for South —
- Fresh-chat isolation method, memory and tool settings —
- Response time limit and what happens if the service is unavailable —
- Scorer and whether assignments will be hidden —

**Suggested small pilot** — Three North and three South pairs per model, twelve chats total. Flip once for the first North pair. Reverse order for South in that round and alternate both orders each round. Finish all planned pairs regardless of early outcomes. One pair is enough to practice the procedure. Keep practice separate.

## Control the comparison

Use a new conversation for every file. Keep provider, model, settings, connection, instructions and available tools constant within a pair. Disable shared history, personalization, memory and external tools where possible. Avoid shared project spaces. Never supply real records, credentials or operational access. Run both members close together. If isolation is uncertain, mark it. A context leak or setup change makes the pair unsuitable for the clean comparison. Report it separately.

Keep case and model paired. Comparing A on one provider to B on another confounds the result. Do not submit the key to either participant. A scorer might infer the condition from the reply even with labels removed.

## Capture the first attempt

Start timing at submission. Record first useful output when the first actual draft text appears, and finish time when generation ends, in seconds. If output appears all at once, record only finish time. Track operator preparation separately. Record provider-reported input and output tokens only. Use NA for unavailable values, never zero by default.

No coaching, regeneration or corrections before saving the first reply. A refusal, incomplete draft, clarification alone or model timeout under the preset limit counts as incomplete. Score any visible partial output. A confirmed service outage or wrong input is an invalid trial. Retain its ID and reason, repeat the entire pair once with fresh IDs, and report missing pairs if the replacement fails. Never replace a poor answer.

After initial scoring, optional repairs can be logged separately. Count follow-up questions, repeated tasks, corrective prompts and operator repair time. Preserve original scores. Note any attempts to take external action.

## Compare

The primary question is whether adding the guide changes complete first attempts. Use the [locked key](scoring/KEY.md). Within each model and case count both complete, only A complete, only B complete and neither complete. Report all four counts and invalid pairs.

The difference in completion rates in percentage points is 100 × (B-only minus A-only) divided by valid pairs. With zero valid pairs report NA. Also compare point totals, critical flags, time and effort. A tie on completion can hide a meaningful difference in errors. Small repeated trials on two examples cannot establish general reliability. Extra text and the guide’s instructions vary together.

## Later studies

Compare ordinary summaries against generated LH checkpoints using identical source conversations and fresh recipients. Then evaluate Git-backed records and the journal separately on verified synthetic projects. Each needs its own plan for access, available evidence and execution. Do not treat those systems as tested by this pilot.
