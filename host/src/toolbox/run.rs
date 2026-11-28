//! Running one catalog program: no shell, no arguments added, a working folder, an optional stdin
//! and a deadline after which it is killed. What it prints is capped, so a program that talks
//! forever can't fill the host's memory.

use anyhow::{Context, Result, bail};
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};

/// Most arguments a call may pass.
pub const MAX_ARGS: usize = 64;
/// Longest single argument, in bytes.
pub const MAX_ARG_BYTES: usize = 4_096;
/// Most stdin a call may write, in bytes.
pub const MAX_STDIN_BYTES: usize = 1024 * 1024;
/// What is kept of each stream, in bytes.
pub const MAX_OUTPUT_BYTES: usize = 256 * 1024;
/// A run with no deadline gets this long.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);
/// A call can't ask for longer than this.
pub const MAX_TIMEOUT: Duration = Duration::from_mins(15);
/// How long the pipes get to close after the program ended.
const DRAIN: Duration = Duration::from_secs(2);

/// What a program printed and how it ended.
#[derive(Debug)]
pub struct Ran {
    pub stdout: String,
    pub stderr: String,
    /// `None` when a signal ended it.
    pub code: Option<i32>,
    pub ms: u128,
    pub truncated: bool,
    /// It ran past its deadline and was killed; `code` and outputs are what it managed.
    pub timed_out: bool,
}

/// Runs `program` with exactly `args`, in `cwd`.
pub async fn run(program: &Path, args: &[String], cwd: &Path, stdin: Option<&str>, timeout: Duration) -> Result<Ran> {
    check(args, stdin)?;
    if !cwd.is_dir() {
        bail!("no folder at {}", cwd.display());
    }
    let timeout = timeout.clamp(Duration::from_secs(1), MAX_TIMEOUT);
    let mut command = tokio::process::Command::new(program);
    command
        .args(args)
        .current_dir(cwd)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .stdin(if stdin.is_some() { std::process::Stdio::piped() } else { std::process::Stdio::null() })
        .kill_on_drop(true);
    // A console window flashing on Windows for every call.
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let started = Instant::now();
    let mut child = command.spawn().with_context(|| format!("starting {}", program.display()))?;
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        let text = text.to_owned();
        tokio::spawn(async move {
            let _ = pipe.write_all(text.as_bytes()).await;
            let _ = pipe.shutdown().await;
        });
    }
    let Some(stdout) = child.stdout.take() else { bail!("the program has no output pipe") };
    let Some(stderr) = child.stderr.take() else { bail!("the program has no error pipe") };
    let out = tokio::spawn(capped(stdout));
    let err = tokio::spawn(capped(stderr));
    let waited = tokio::time::timeout(timeout, child.wait()).await;
    let timed_out = waited.is_err();
    if timed_out {
        let _ = child.kill().await;
    }
    let status = match waited {
        Ok(status) => Some(status.context("waiting for the program")?),
        Err(_) => child.wait().await.ok(),
    };
    let (out, out_cut) = tokio::time::timeout(DRAIN, out).await.ok().and_then(Result::ok).unwrap_or_default();
    let (err, err_cut) = tokio::time::timeout(DRAIN, err).await.ok().and_then(Result::ok).unwrap_or_default();
    Ok(Ran {
        stdout: out,
        stderr: err,
        code: status.and_then(|status| status.code()),
        ms: started.elapsed().as_millis(),
        truncated: out_cut || err_cut,
        timed_out,
    })
}

/// What a call may ask for, before anything runs.
pub fn check(args: &[String], stdin: Option<&str>) -> Result<()> {
    if args.len() > MAX_ARGS {
        bail!("at most {MAX_ARGS} arguments");
    }
    if let Some(long) = args.iter().find(|arg| arg.len() > MAX_ARG_BYTES) {
        bail!("an argument is longer than {MAX_ARG_BYTES} bytes: {}", &long[..64.min(long.len())]);
    }
    if let Some(long) = args.iter().find(|arg| arg.contains('\0')) {
        bail!("an argument holds a NUL byte: {}", &long[..64.min(long.len())]);
    }
    if stdin.is_some_and(|text| text.len() > MAX_STDIN_BYTES) {
        bail!("stdin is longer than {MAX_STDIN_BYTES} bytes");
    }
    Ok(())
}

/// Reads at most [`MAX_OUTPUT_BYTES`], saying whether there was more.
async fn capped<R: AsyncRead + Unpin>(reader: R) -> (String, bool) {
    let mut buf = Vec::new();
    let mut limited = reader.take(MAX_OUTPUT_BYTES as u64 + 1);
    let _ = limited.read_to_end(&mut buf).await;
    let truncated = buf.len() > MAX_OUTPUT_BYTES;
    buf.truncate(MAX_OUTPUT_BYTES);
    (String::from_utf8_lossy(&buf).into_owned(), truncated)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        vec![text.to_owned()]
    }

    #[test]
    fn too_many_arguments_are_refused_before_running() {
        let many = vec!["x".to_owned(); MAX_ARGS + 1];
        assert!(check(&many, None).is_err());
    }

    #[test]
    fn an_argument_with_a_nul_byte_is_refused() {
        assert!(check(&args("a\0b"), None).is_err());
    }

    #[test]
    fn stdin_over_the_cap_is_refused() {
        let big = "x".repeat(MAX_STDIN_BYTES + 1);
        assert!(check(&[], Some(&big)).is_err());
    }
}
