# AI development provenance

Living Handoff is an openly AI-generated and AI-assisted software project, directed by its human owner. AI systems have generated and revised code, tests, documentation and reviews. Human direction and approval, code authorship, and execution evidence are separate facts. AI involvement is not hidden, and attribution is not a claim of correctness.

## Permanent recording policy

For every AI-assisted development increment, review, or release preparation, record:
- Date, scope, role (generation, editing, review, validation, or documentation), and resulting revision or artifact.
- Provider, exact model/version as reported, and tool/client.
- Configured reasoning/thinking effort (provider-native label or explicit token budget, where actually reported). Record `unknown/not captured`, `not exposed`, or `not applicable` explicitly rather than guessing. Do not equate effort with elapsed time, tokens used, or test quality.
- Human decisions and approval boundaries; tests actually executed and their outcomes; distinguish reported from independently verified evidence.
- Where multiple models participated, record each separately; never attribute all code to the last model that touched it.

Record provenance as work happens, preferably in the authoritative continuity record with a deterministic projection. Until that workflow is available, maintain this ledger and session records and reconcile without inventing historical events. Commit or release attribution should identify the relevant scope, not imply authorship of every line. Preserve corrections and mark missing or disputed provenance explicitly.

For public distribution, publish a sanitized provenance summary alongside each release, including AI model and effort when known and tested feature/revision scope. Do not publish private session identifiers, conversations, infrastructure, credentials or internal project data merely to disclose AI use. No untested feature is promoted simply because provenance is known.

## Historical provenance — initial integrated source

| Scope | AI client/model | Reasoning effort | Evidence status |
|---|---|---|---|
| Early core CLI, lifecycle, task contracts and readiness | AI-assisted development; exact model/version not established for each increment | Not captured | Historical per-increment attribution incomplete |
| C2 synthetic execution journal | OpenAI Codex; exact model/version not established | Not captured | Client and role recorded; model/effort not established |
| Public-edition preparation and provenance documentation, 2026-12-10 | OpenAI ChatGPT, GPT-6.2 | Not exposed | Documentation and source transfer only; not original Rust authorship |

Do not retroactively assign a model or reasoning setting to historical code without evidence. This is a living disclosure, not a complete historical authorship inventory.
