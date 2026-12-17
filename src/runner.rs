use crate::Result;
use serde::Serialize;
use std::{
    io,
    path::Path,
    process::{Command, Stdio},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Serialize)]
pub struct Evidence {
    pub recipe: &'static str,
    pub started_unix: u64,
    pub elapsed_ms: u128,
    pub exit_code: Option<i32>,
    pub success: bool,
}

pub(crate) enum Attempt {
    Completed(Evidence),
    LaunchFailed {
        started_unix: u64,
        elapsed_ms: u128,
        error: io::Error,
    },
}

pub(crate) fn preflight(root: &Path) -> Result<()> {
    if !cfg!(target_os = "linux") {
        return Err("initial runner requires Linux with GNU timeout".into());
    }
    if !root.join("Cargo.lock").is_file() {
        return Err("Cargo.lock required; resolve dependencies separately".into());
    }
    Ok(())
}

pub fn check(root: &Path) -> Result<Evidence> {
    match attempt(root, Stdio::null())? {
        Attempt::Completed(evidence) => Ok(evidence),
        Attempt::LaunchFailed { error, .. } => Err(error.into()),
    }
}

// Format 1 passes a null stdin. Format 2 passes the execution lock descriptor, so
// the launched process tree keeps the lock held while it runs.
pub(crate) fn attempt(root: &Path, stdin: Stdio) -> Result<Attempt> {
    preflight(root)?;
    let started_unix = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let start = Instant::now();
    // Trusted local checkout only. Cargo can execute build scripts and tests.
    // Raw output is not saved or transmitted because it may contain secrets.
    let child = Command::new("timeout")
        .args([
            "--kill-after=10s",
            "10m",
            "cargo",
            "test",
            "--offline",
            "--locked",
        ])
        .current_dir(root)
        .stdin(stdin)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            return Ok(Attempt::LaunchFailed {
                started_unix,
                elapsed_ms: start.elapsed().as_millis(),
                error,
            });
        }
    };
    let status = child.wait()?;
    Ok(Attempt::Completed(Evidence {
        recipe: "cargo test --offline --locked",
        started_unix,
        elapsed_ms: start.elapsed().as_millis(),
        exit_code: status.code(),
        success: status.success(),
    }))
}
