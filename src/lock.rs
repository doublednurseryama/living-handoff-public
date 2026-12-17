//! Local execution lock for format-2 task checks (0.1-C3).
//!
//! `run-task-check` holds an exclusive advisory lock on `.handoff/execution.lock`
//! and passes a duplicate of the locked descriptor to the launched process tree as
//! standard input. The lock therefore stays held while the launched processes keep
//! that descriptor open, even if the `handoff` process itself is killed. Recovery
//! refuses while it is held. Limits: same host and filesystem only; processes that
//! close or replace standard input drop their share; CLIs older than C3 never take
//! the lock; this is not a cross-host or container liveness guarantee.
use crate::Result;
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    path::Path,
    process::Stdio,
};

pub(crate) const HELD: &str =
    "a local task check holds the execution lock; a run may still be active";

pub(crate) struct ExecutionLock(File);

fn open(root: &Path) -> Result<File> {
    let path = root.join(".handoff").join("execution.lock");
    if fs::symlink_metadata(&path).is_ok_and(|m| !m.file_type().is_file()) {
        return Err("execution lock must be a regular file".into());
    }
    Ok(OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?)
}

impl ExecutionLock {
    /// Take the lock without waiting; refuse if another holder exists.
    pub(crate) fn acquire(root: &Path) -> Result<Self> {
        let file = open(root)?;
        match file.try_lock() {
            Ok(()) => Ok(Self(file)),
            Err(TryLockError::WouldBlock) => Err(HELD.into()),
            Err(TryLockError::Error(e)) => Err(format!("execution lock unavailable: {e}").into()),
        }
    }

    /// A descriptor sharing this lock, for the launched process tree.
    pub(crate) fn inheritable(&self) -> Result<Stdio> {
        Ok(Stdio::from(self.0.try_clone()?))
    }
}
