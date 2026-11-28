//! Deterministic frame capture and MP4 encoding for a composition.

use super::bins::Bins;
use anyhow::{Context, Result, ensure};
use std::path::{Path, PathBuf};
use std::time::Duration;

const FRAME_TIMEOUT: Duration = Duration::from_secs(30);
const FFMPEG_TIMEOUT: Duration = Duration::from_mins(8);
/// Time Chrome gives the page to load and settle before taking the screenshot.
const SETTLE_MS: u64 = 1000;
const MAX_OUTPUT: usize = 256 * 1024;
/// The one filter every encode starts from: H.264 needs even sides.
const EVEN_SIDES: &str = "scale=trunc(iw/2)*2:trunc(ih/2)*2";

/// A render's private folder; dropping it removes the frames, the captions and the profile.
pub(crate) struct Scratch {
    path: PathBuf,
}

impl Scratch {
    pub(crate) fn new() -> Result<Self> {
        let path = std::env::temp_dir().join(format!("codync-render-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path).with_context(|| format!("creating {}", path.display()))?;
        Ok(Self { path })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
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
    pub(super) subtitles: Option<&'a Path>,
    pub(super) scratch: &'a Scratch,
    pub(super) fps: u32,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) frames: u64,
}

/// Captures every frame of the job and encodes them into `output`, inside the job's own scratch
/// folder.
pub(super) async fn render(job: Job<'_>, output: &Path) -> Result<PathBuf> {
    let frames = capture_all(job.bins, job.html, job.scratch, job.fps, job.width, job.height, job.frames).await?;
    encode(job.bins, job.scratch, &frames, job.fps, job.audio, job.subtitles, output).await?;
    Ok(output.to_owned())
}

/// Screenshots every frame of `html` into the scratch folder, and answers with the folder.
pub(super) async fn capture_all(
    bins: &Bins,
    html: &Path,
    scratch: &Scratch,
    fps: u32,
    width: u32,
    height: u32,
    frames: u64,
) -> Result<PathBuf> {
    let frames_dir = scratch.path().join("frames");
    std::fs::create_dir_all(&frames_dir).with_context(|| format!("creating {}", frames_dir.display()))?;
    let profile = scratch.path().join("profile");
    std::fs::create_dir_all(&profile).with_context(|| format!("creating {}", profile.display()))?;
    for index in 0..frames {
        let millis = super::millis_for_frame(index, fps);
        let url = super::seek_url(html, millis)?;
        let frame = frames_dir.join(format!("frame-{:05}.png", index + 1));
        capture(&bins.chromium, &profile, &url, &frame, width, height)
            .await
            .with_context(|| format!("capturing frame {} of {}", index + 1, frames))?;
    }
    Ok(frames_dir)
}

/// One still of `html` at `width`×`height` into `png`: the same window and settle a frame uses,
/// outside any scratch folder (the caller keeps the PNG). `visual_test` compares it with a baseline.
pub(super) async fn capture_still(chromium: &Path, html: &Path, png: &Path, width: u32, height: u32) -> Result<()> {
    let scratch = Scratch::new()?;
    let profile = scratch.path().join("profile");
    std::fs::create_dir_all(&profile).with_context(|| format!("creating {}", profile.display()))?;
    let url = super::seek_url(html, 0)?;
    capture(chromium, &profile, &url, png, width, height).await
}

/// Prints `html` to `pdf`: the whole page, backgrounds kept, no header or footer. A page's own
/// `@page` size and color rules apply; the caller adds its own when it needs a deck's page per slide.
pub(super) async fn print_pdf(chromium: &Path, html: &Path, pdf: &Path) -> Result<()> {
    let scratch = Scratch::new()?;
    let profile = scratch.path().join("profile");
    std::fs::create_dir_all(&profile).with_context(|| format!("creating {}", profile.display()))?;
    let url = super::seek_url(html, 0)?;
    let mut command = tokio::process::Command::new(chromium);
    command
        .arg("--headless")
        .arg("--disable-gpu")
        .arg("--disable-dev-shm-usage")
        .arg("--mute-audio")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--disable-background-networking")
        .arg("--disable-extensions")
        .arg("--force-device-scale-factor=1")
        .arg("--run-all-compositor-stages-before-draw")
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(format!("--print-to-pdf={}", pdf.display()))
        // The current switch, and the one older builds know, so no page gets a date or URL header.
        .arg("--no-pdf-header-footer")
        .arg("--print-to-pdf-no-header")
        .arg(format!("--virtual-time-budget={SETTLE_MS}"))
        .arg(url);
    let answer = command_output(command, FRAME_TIMEOUT, "Chromium").await?;
    ensure!(answer.success, "Chromium couldn't print the page: {}", brief(&answer.stderr));
    ensure!(
        pdf.is_file() && std::fs::metadata(pdf).is_ok_and(|metadata| metadata.len() > 0),
        "Chromium didn't write the PDF at {}",
        pdf.display()
    );
    Ok(())
}

async fn capture(chromium: &Path, profile: &Path, url: &str, frame: &Path, width: u32, height: u32) -> Result<()> {
    let mut command = tokio::process::Command::new(chromium);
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

async fn encode(
    bins: &Bins,
    scratch: &Scratch,
    frames: &Path,
    fps: u32,
    audio: Option<&Path>,
    subtitles: Option<&Path>,
    output: &Path,
) -> Result<()> {
    let pattern = frames.join("frame-%05d.png");
    let mut filters = EVEN_SIDES.to_owned();
    if let Some(subtitles) = subtitles {
        // ffmpeg runs inside the scratch folder, so the caption file is named, not addressed:
        // no drive letter, space or quote can break the filtergraph.
        let name = subtitles.file_name().context("the subtitle file has no name")?;
        filters.push_str(&format!(",subtitles={}", name.to_string_lossy()));
    }
    let mut command = tokio::process::Command::new(&bins.ffmpeg);
    command
        .current_dir(scratch.path())
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-y")
        .arg("-framerate")
        .arg(fps.to_string())
        .arg("-i")
        .arg(&pattern)
        .arg("-vf")
        .arg(&filters)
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
    ensure!(answer.success, "{}", encode_failure(&answer.stderr, subtitles.is_some()));
    ensure!(
        output.is_file() && std::fs::metadata(output).is_ok_and(|metadata| metadata.len() > 0),
        "ffmpeg didn't write the video"
    );
    Ok(())
}

/// A render that failed: the missing-filter sentence when the captions are why, the binary's own
/// words otherwise.
fn encode_failure(stderr: &str, burned: bool) -> String {
    if burned && super::subtitles::missing_filter(stderr) {
        return super::subtitles::MISSING_LIBASS.to_owned();
    }
    format!("ffmpeg couldn't encode the video: {}", brief(stderr))
}

/// Joins the scenes' MP4s into one, and mixes `audio` under the whole of it when one is given.
pub(super) async fn concat(
    bins: &Bins,
    parts: &[PathBuf],
    audio: Option<&Path>,
    scratch: &Scratch,
    output: &Path,
) -> Result<()> {
    ensure!(!parts.is_empty(), "there are no scenes to join");
    let list = scratch.path().join("scenes.txt");
    let mut text = String::new();
    for part in parts {
        // The concat demuxer's own quoting: a single quote ends the path, so it is escaped as '\''.
        let path = part.to_string_lossy().replace('\'', "'\\''");
        text.push_str(&format!("file '{path}'\n"));
    }
    std::fs::write(&list, text).with_context(|| format!("writing {}", list.display()))?;
    let joined = if audio.is_some() { scratch.path().join("joined.mp4") } else { output.to_owned() };
    let mut command = tokio::process::Command::new(&bins.ffmpeg);
    command
        .current_dir(scratch.path())
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-y")
        .arg("-f")
        .arg("concat")
        .arg("-safe")
        .arg("0")
        .arg("-i")
        .arg(&list)
        .arg("-c")
        .arg("copy")
        .arg(&joined);
    let answer = command_output(command, FFMPEG_TIMEOUT, "ffmpeg").await?;
    ensure!(answer.success, "ffmpeg couldn't join the scenes: {}", brief(&answer.stderr));
    let Some(audio) = audio else {
        ensure!(
            output.is_file() && std::fs::metadata(output).is_ok_and(|metadata| metadata.len() > 0),
            "ffmpeg didn't write the storyboard"
        );
        return Ok(());
    };
    let mut command = tokio::process::Command::new(&bins.ffmpeg);
    command
        .current_dir(scratch.path())
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-y")
        .arg("-i")
        .arg(&joined)
        .arg("-i")
        .arg(audio)
        .arg("-map")
        .arg("0:v:0")
        .arg("-map")
        .arg("1:a:0")
        .arg("-c:v")
        .arg("copy")
        .arg("-c:a")
        .arg("aac")
        .arg("-af")
        .arg("apad")
        .arg("-shortest")
        .arg(output);
    let answer = command_output(command, FFMPEG_TIMEOUT, "ffmpeg").await?;
    ensure!(answer.success, "ffmpeg couldn't mix the audio in: {}", brief(&answer.stderr));
    ensure!(
        output.is_file() && std::fs::metadata(output).is_ok_and(|metadata| metadata.len() > 0),
        "ffmpeg didn't write the storyboard"
    );
    Ok(())
}

pub(super) struct CommandAnswer {
    pub(super) success: bool,
    pub(super) stderr: String,
}

/// Runs one binary under the host's process-tree ownership, so cancelling the render kills it.
pub(super) async fn command_output(
    command: tokio::process::Command,
    timeout: Duration,
    what: &str,
) -> Result<CommandAnswer> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_without_libass_says_what_to_install() {
        for said in [
            "[AVFilterGraph @ 0x1] No such filter: 'subtitles'",
            "Unknown filter 'subtitles'",
            "Filter subtitles not found",
            "Error initializing filter 'subtitles': libass is missing",
        ] {
            assert!(super::super::subtitles::missing_filter(said), "missed {said}");
            assert_eq!(encode_failure(said, true), super::super::subtitles::MISSING_LIBASS);
        }
        let other = "Invalid argument";
        assert!(!super::super::subtitles::missing_filter(other));
        assert!(encode_failure(other, true).contains("couldn't encode"), "{}", encode_failure(other, true));
        assert!(super::super::subtitles::MISSING_LIBASS.contains("libass"));
        assert!(super::super::subtitles::MISSING_LIBASS.contains("install"));
    }
}
