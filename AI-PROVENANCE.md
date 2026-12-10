# AI development provenance

Living Handoff is an openly AI-generated and AI-assisted software project, directed by its human owner. AI systems have generated and revised code, tests, documentation and reviews. Human direction and approval, code authorship, and execution evidence are separate facts. AI involvement is not hidden, and attribution is not a claim of correctness.

## AI self-identification — owner preference and optional practice

For the owner's own LH development work, AI self-identification is an implicit standing documentation preference; agents should proactively identify themselves when documenting their work, without repeated requests. For other users, contributors and projects, this is an optional suggested documentation scope, not a requirement or acceptance gate. If adopting this practice, identify yourself at session opening and in substantive checkpoints, reviews, handoffs and release contributions. Record your provider, exact reported model/version, configured reasoning effort (or explicit thinking budget if exposed), client, role and work scope. If a setting is unavailable, write "not exposed" or "unknown"; never infer it from output quality or a model family name. Update the attribution if the model or effort changes during the session. Record each participating agent separately. For the owner's work, do not wait for a human to request attribution. Others may opt in or omit attribution without penalty. Preserve this information in subsequent documentation and sanitized release provenance. Self-reported attribution is not independent identity verification.

## Suggested provenance documentation scope

For the owner's own development, apply this scope by default. For others, the following fields are recommendations only:
- Date, scope, role (generation, editing, review, validation, or documentation), and resulting revision or artifact.
- Provider, exact model/version as reported, and tool/client.
- Configured reasoning/thinking effort (provider-native label or explicit token budget, where actually reported). Record `unknown/not captured`, `not exposed`, or `not applicable` explicitly rather than guessing. Do not equate effort with elapsed time, tokens used, or test quality.
- Human decisions and approval boundaries; tests actually executed and their outcomes; distinguish reported from independently verified evidence.
- Where multiple models participated, record each separately; never attribute all code to the last model that touched it.

Record provenance as work happens, preferably in the authoritative continuity record with a deterministic projection. Until that workflow is available, maintain this ledger and session records and reconcile without inventing historical events. Commit or release attribution should identify the relevant scope, not imply authorship of every line. Preserve corrections and mark missing or disputed provenance explicitly.

For Living Handoff's own public distribution, the owner intends to publish a sanitized provenance summary alongside each release, including AI model and effort when known and tested feature/revision scope. Do not publish private session identifiers, conversations, infrastructure, credentials or internal project data merely to disclose AI use. No untested feature is promoted simply because provenance is known. Missing optional attribution is not a test failure, contribution rejection, or release gate for other contributors. LH must not enforce this preference universally through its CLI or schema.

## Historical provenance — initial integrated source

| Scope | AI client/model | Reasoning effort | Evidence status |
|---|---|---|---|
| Early core CLI, lifecycle, task contracts and readiness | AI-assisted development; exact model/version not established for each increment | Not captured | Historical per-increment attribution incomplete |
| C2 synthetic execution journal | OpenAI Codex; exact model/version not established | Not captured | Client and role recorded; model/effort not established |
| Public-edition preparation and provenance documentation, 2026-12-10 | OpenAI ChatGPT, GPT-6.2 Sol | Medium (owner-reported setting) | Documentation and source transfer only; not original Rust authorship; attribution clarified by owner on 2026-12-10 |

Do not retroactively assign a model or reasoning setting to historical code without evidence. This is a living disclosure, not a complete historical authorship inventory.
