use std::{
    ffi::OsString,
    io::{self, Read},
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use thiserror::Error;

#[derive(Debug, Clone)]
pub struct ProcessRequest {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub cwd: PathBuf,
    pub environment: Vec<(OsString, OsString)>,
    pub timeout: Duration,
    pub max_output_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOutput {
    pub success: bool,
    pub exit_code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

#[derive(Debug, Error)]
pub enum ProcessError {
    #[error("process could not be started")]
    Spawn(#[source] io::Error),
    #[error("process status could not be read")]
    Wait(#[source] io::Error),
    #[error("process timed out")]
    Timeout,
    #[error("process output exceeded the configured limit")]
    OutputTooLarge,
    #[error("process output reader failed")]
    Output(#[source] io::Error),
    #[error("process output reader stopped unexpectedly")]
    ReaderStopped,
}

pub trait ProcessRunnerPort: Send + Sync {
    /// Execute one trusted program with structured arguments and bounded output.
    ///
    /// # Errors
    ///
    /// Returns a typed process error for spawn, timeout, wait, or output failures.
    fn run(&self, request: &ProcessRequest) -> Result<ProcessOutput, ProcessError>;
}

#[derive(Debug, Default)]
pub struct SystemProcessRunner;

impl ProcessRunnerPort for SystemProcessRunner {
    fn run(&self, request: &ProcessRequest) -> Result<ProcessOutput, ProcessError> {
        let mut command = Command::new(&request.program);
        command
            .args(&request.args)
            .current_dir(&request.cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (key, value) in &request.environment {
            command.env(key, value);
        }

        let mut child = command.spawn().map_err(ProcessError::Spawn)?;
        let stdout = child.stdout.take().ok_or(ProcessError::ReaderStopped)?;
        let stderr = child.stderr.take().ok_or(ProcessError::ReaderStopped)?;
        let max_output_bytes = request.max_output_bytes;
        let stdout_reader = thread::spawn(move || read_bounded(stdout, max_output_bytes));
        let stderr_reader = thread::spawn(move || read_bounded(stderr, max_output_bytes));

        let deadline = Instant::now() + request.timeout;
        let status = loop {
            if let Some(status) = child.try_wait().map_err(ProcessError::Wait)? {
                break status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(ProcessError::Timeout);
            }
            thread::sleep(Duration::from_millis(15));
        };

        let stdout = join_reader(stdout_reader)??;
        let stderr = join_reader(stderr_reader)??;
        Ok(ProcessOutput {
            success: status.success(),
            exit_code: status.code(),
            stdout,
            stderr,
        })
    }
}

fn read_bounded(reader: impl Read, limit: usize) -> Result<Vec<u8>, ProcessError> {
    let maximum = u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1);
    let mut bytes = Vec::new();
    reader
        .take(maximum)
        .read_to_end(&mut bytes)
        .map_err(ProcessError::Output)?;
    if bytes.len() > limit {
        return Err(ProcessError::OutputTooLarge);
    }
    Ok(bytes)
}

fn join_reader(
    reader: thread::JoinHandle<Result<Vec<u8>, ProcessError>>,
) -> Result<Result<Vec<u8>, ProcessError>, ProcessError> {
    reader.join().map_err(|_| ProcessError::ReaderStopped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_output_over_the_limit() {
        let error = read_bounded(&b"abcdef"[..], 3).expect_err("output should be bounded");
        assert!(matches!(error, ProcessError::OutputTooLarge));
    }
}
