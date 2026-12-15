# Operator plan • 2.0

## First practice pair

Lantern only. Target Claude Opus 5.5 medium throughout, subject to operator confirmation. Use four isolated chats and no tools. Writer order A then B, recipient order B then A. The two starting conditions were drawn independently. Stop after one pair regardless of outcome. Preserve raw replies privately under R05 to R08. Label any solo scoring unblinded. Keep practice separate from formal data.

## Before a formal run

Record a dated plan with protocol checksum, operator, models as displayed, settings, isolation method, cases, number of pairs, timeout, scoring method and stopping rule. Set a fixed limit before starting (practice default five minutes per reply). Keep the model, tools and settings constant within each role across paired conditions. Draw writer and recipient starting orders independently, then counterbalance across pairs. Use different model combinations as separate groups. For example, compare both writing methods with Claude writing and a single fixed recipient model, then repeat with the roles reversed.

## Collection

Record what was actually pasted, any visible prior context and the full first output privately. No memory or shared files should connect chats. Record unknown isolation explicitly. Keep unconfirmed isolation separate from verified isolated data. Use neutral IDs and store the condition map apart from replies. Where feasible record elapsed seconds from submission to completion, model-reported tokens and operator work separately. Use NA for missing values.

Count note length by splitting body text on whitespace. Report marker errors and notes over 220 words separately. Transfer them intact. Never reward formatting or penalize length in the primary score. A timeout counts as an incomplete stage. Preserve partial text. A question or refusal alone fails that stage. A wrong input, known carryover or platform outage invalidates the pair. Keep the record and repeat the entire pair at most once, with new IDs. Do not retry weak responses.

## Analysis

Score before any repairs. Use one scores.csv row per stage per condition, linking the two stages through runs.csv and the pair ID. Enter transfer_complete on the recipient row. When no recipient can run, enter NA for its items and 0 for transfer_complete. Preserve flags and scores for partial work. If a writer timed out, mark the transfer incomplete even if a partial note was usable.

Tally both complete, only A complete, only B complete, neither complete. Divide 100 times (B-only minus A-only) by valid pairs to obtain the completion difference in percentage points. Report NA for zero valid pairs. Report invalid and unknown-isolation counts. Show item losses, flags, word counts, timing and repairs separately. Never combine note and recipient points into one score.

If a note omits a fact and the next assistant somehow recovers it, check for deduction or shared context before crediting continuity. A single model or scenario cannot establish broad reliability. Revise future keys under a new version and retain all earlier results.
