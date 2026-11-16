//! Deterministic frame capture and MP4 encoding for a composition.

use super::bins::Bins;
use anyhow::{Context, Result, bail, ensure};
use std::path::{Path, PathBuf};
use std::time::Duration;

const FRAME_TIMEOUT: Duration = Duration::from_secs(30);
const FFMPEG_TIMEOUT: Duration = Duration::from_mins(8);
/// Time Chrome gives the page to load and settle before taking the screenshot.
const SETTLE_MS: u64 = 1000;
const MAX_OUTPUT: usize = 256 * 1024;

/// A render's private folder; dropping it removes the frames and the profile.
pub(super) struct Scratch {
    path: PathBuf,
}

impl Scratch {
    pub(super) fn new() -> Result<Self> {
        let path = std::env::temp_dir().join(format!("codync-video-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path).with_context(|| format!("creating {}", path.display()))?;
        Ok(Self { path })
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.path) {
            tracing::debug!(error = %error, path = %self.path.display(), "couldn't remove the video render's temporary folder");
        }
    }
}

pub(super) struct Job<'a> {
    pub(super) bins: &'a Bins,
    pub(super) html: &'a Path,
    pub(super) audio: Option<&'a Path>,
    pub(super) scratch: &'a Scratch,
    pub(super) fps: u32,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) frames: u64,
}

pub(super) async fn render(job: Job<'_>) -> Result<PathBuf> {
    let frames_dir = job.scratch.path.join("frames");
    std::fs::create_dir_all(&frames_dir).with_context(|| format!("creating {}", frames_dir.display()))?;
    let profile = job.scratch.path.join("profile");
    std::fs::create_dir_all(&profile).with_context(|| format!("creating {}", profile.display()))?;
    for index in 0..job.frames {
        let millis = super::millis_for_frame(index, job.fps);
        let url = super::seek_url(job.html, millis)?;
        let frame = frames_dir.join(format!("frame-{:05}.png", index + 1));
        capture(job.bins, &profile, &url, &frame, job.width, job.height)
            .await
            .with_context(|| format!("capturing frame {} of {}", index + 1, job.frames))?;
    }
    let output = job.scratch.path.join("video.mp4");
    encode(job.bins, &frames_dir, job.fps, job.audio, &output).await?;
    Ok(output)
}

async fn capture(bins: &Bins, profile: &Path, url: &str, frame: &Path, width: u32, height: u32) -> Result<()> {
    let mut command = tokio::process::Command::new(&bins.chromium);
    command
        .arg("--headless")
        .arg("--disable-gpu")
        .arg("--disable-dev-shm-usage")
        .arg("--hide-scrollbars")
        .arg("--mute-audio")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--disable-background-networking")
        .arg("--disable-extensions")
        .arg("--force-device-scale-factor=1")
        .arg("--run-all-compositor-stages-before-draw")
        .arg(format!("--window-size={width},{height}"))
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(format!("--screenshot={}", frame.display()))
        .arg(format!("--virtual-time-budget={SETTLE_MS}"))
        .arg(url);
    let answer = command_output(command, FRAME_TIMEOUT, "Chromium").await?;
    ensure!(answer.success, "Chromium couldn't capture a frame: {}", brief(&answer.stderr));
    ensure!(
        frame.is_file() && std::fs::metadata(frame).is_ok_and(|metadata| metadata.len() > 0),
        "Chromium didn't write the frame at {}",
        frame.display()
    );
    Ok(())
}

async fn encode(bins: &Bins, frames: &Path, fps: u32, audio: Option<&Path>, output: &Path) -> Result<()> {
    let pattern = frames.join("frame-%05d.png");
    let mut command = tokio::process::Command::new(&bins.ffmpeg);
    command
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-y")
        .arg("-framerate")
        .arg(fps.to_string())
        .arg("-i")
        .arg(&pattern)
        .arg("-vf")
        .arg("scale=trunc(iw/2)*2:trunc(ih/2)*2")
        .arg("-c:v")
        .arg("libx264")
        .arg("-preset")
        .arg("veryfast")
        .arg("-crf")
        .arg("23")
        .arg("-pix_fmt")
        .arg("yuv420p")
        .arg("-movflags")
        .arg("+faststart");
    if let Some(audio) = audio {
        command
            .arg("-i")
            .arg(audio)
            .arg("-map")
            .arg("0:v:0")
            .arg("-map")
            .arg("1:a:0")
            .arg("-c:a")
            .arg("aac")
            .arg("-af")
            .arg("apad")
            .arg("-shortest");
    }
    command.arg(output);
    let answer = command_output(command, FFMPEG_TIMEOUT, "ffmpeg").await?;
    ensure!(answer.success, "ffmpeg couldn't encode the video: {}", brief(&answer.stderr));
    ensure!(
        output.is_file() && std::fs::metadata(output).is_ok_and(|metadata| metadata.len() > 0),
        "ffmpeg didn't write the video"
    );
    Ok(())
}

struct CommandAnswer {
    success: bool,
    stderr: String,
}

/// Runs one binary under the host's process-tree ownership, so cancelling the render kills it.
async fn command_output(command: tokio::process::Command, timeout: Duration, what: &str) -> Result<CommandAnswer> {
    let answer = tokio::time::timeout(timeout, crate::agent::process::output::run(command, MAX_OUTPUT))
        .await
        .with_context(|| format!("{what} didn't finish within {} seconds", timeout.as_secs()))?
        .map_err(|error| error.context(format!("running {what}")))?;
    Ok(CommandAnswer {
        success: answer["success"].as_bool().unwrap_or(false),
        stderr: answer["stderr"].as_str().unwrap_or_default().to_owned(),
    })
}

/// A short one-line reason from a binary's error output.
fn brief(stderr: &str) -> String {
    let text = stderr.trim();
    if text.is_empty() {
        return "no details".to_owned();
    }
    let mut brief: String = text.lines().take(4).collect::<Vec<_>>().join(" ");
    if brief.chars().count() > 400 {
        brief = brief.chars().take(400).collect();
        brief.push('…');
    }
    brief
}

/// Copies the finished video beside the bot's work as `video-<timestamp>.mp4`, never over another file.
pub(super) fn write_video(cwd: &str, source: &Path) -> Result<PathBuf> {
    let dir = Path::new(cwd);
    ensure!(dir.is_dir(), "your working directory ({cwd}) doesn't exist");
    let stamp = crate::store::now_ms();
    for attempt in 0..8u32 {
        let name = if attempt == 0 { format!("video-{stamp}.mp4") } else { format!("video-{stamp}-{attempt}.mp4") };
        let path = dir.join(name);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                let copy = std::fs::File::open(source).and_then(|mut source| {
                    std::io::copy(&mut source, &mut file)?;
                    file.sync_all()
                });
                if let Err(error) = copy {
                    drop(file);
                    let _ = std::fs::remove_file(&path);
                    return Err(error).with_context(|| format!("writing {}", path.display()));
                }
                return Ok(path);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error).with_context(|| format!("writing {}", path.display())),
        }
    }
    bail!("couldn't find a free video name in {cwd}")
}
