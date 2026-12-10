use crate::{task_contract, Result, Revision};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CheckIdentity {
    pub project_id: String,
    pub task_id: String,
    pub selected_commit: String,
    pub document_path: String,
    pub blob_id: String,
    pub check_id: String,
    pub recipe: task_contract::Recipe,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Execution {
    Intent {
        check: CheckIdentity,
    },
    Result {
        intent_id: String,
        started_unix: u64,
        elapsed_ms: u64,
        outcome: Outcome,
    },
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Outcome {
    Exited { code: i32 },
    NoExitCode {},
    LaunchFailed {},
}

pub(crate) fn validate_intent(
    check: &CheckIdentity,
    revision: &Revision,
    anchor: Option<&Revision>,
) -> Result<()> {
    task_contract::uuid(&check.project_id)?;
    task_contract::uuid(&check.task_id)?;
    task_contract::commit_id(&check.selected_commit)?;
    task_contract::commit_id(&check.blob_id)?;
    task_contract::commit_id(&revision.commit)?;
    task_contract::path(&check.document_path)?;
    task_contract::validate_identifier(&check.check_id)?;
    if revision.dirty
        || anchor != Some(revision)
        || check.selected_commit.len() != revision.commit.len()
        || check.blob_id.len() != revision.commit.len()
    {
        return Err(
            "intent requires a clean checkpointed revision and matching object format".into(),
        );
    }
    Ok(())
}
