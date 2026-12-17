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
        /// C3-B probe observations taken before the intent was recorded. Absent
        /// in intents written before C3.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        toolchain: Option<Vec<ToolObservation>>,
    },
    Result {
        intent_id: String,
        started_unix: u64,
        elapsed_ms: u64,
        outcome: Outcome,
    },
    /// Operator-declared closure of a pending intent. It records why the outcome
    /// is unknown; it never records or implies pass, fail or task completion.
    Resolution {
        intent_id: String,
        reason: ResolutionReason,
        outcome: UnknownOutcome,
        operator_confirmed_no_active_run: bool,
        local_execution_lock: LockObservation,
    },
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ToolObservation {
    pub label: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed_version: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ResolutionReason {
    /// The run's process or host stopped before a result was recorded.
    Interrupted,
    /// The operator chose not to wait for or pursue the outcome.
    Abandoned,
    /// The cause is not known.
    Unknown,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum UnknownOutcome {
    Unknown,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LockObservation {
    AcquiredByResolver,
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
