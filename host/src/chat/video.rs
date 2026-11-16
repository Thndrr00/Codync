//! HTML + GSAP to MP4: the `chat` server's `render_video`.
//!
//! A composition is a self-contained HTML file that reads the `t` query parameter in milliseconds
//! and draws exactly that instant. The host opens it once per frame in headless Chromium, captures
//! the screenshot, and hands the numbered frames to ffmpeg. Both binaries belong to the computer:
//! the host never bundles them, and a missing one fails before any work starts, with the sentence
//! that says what to install.

mod bins;
mod render;

use crate::hub::Hub;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use url::Url;

/// Methods this module answers (see `api::dispatch`): the binaries' paths and saving them.
pub const METHODS: &[&str] = &["videoTools", "setVideoTools"];

pub const TOOLS: [&str; 1] = ["render_video"];

const DEFAULT_DURATION_SECS: f64 = 10.0;
const MIN_DURATION_SECS: f64 = 1.0;
const MAX_DURATION_SECS: u32 = 60;
const DEFAULT_FPS: u32 = 30;
const FPS_CHOICES: [u32; 3] = [24, 30, 60];
const DEFAULT_WIDTH: u32 = 1920;
const DEFAULT_HEIGHT: u32 = 1080;
const MIN_SIDE: u32 = 320;
const MAX_SIDE: u32 = 3840;
/// How long the whole render (frames plus encoding) may take.
const MAX_RENDER: Duration = Duration::from_mins(10);

pub fn tools() -> [Value; 1] {
    [json!({
        "name": "render_video",
        "description": "Render a self-contained HTML composition to an MP4 in your working directory and share it in your chat. The page must read the `t` query parameter in milliseconds and draw exactly that instant, with no autoplay: the host screenshots it at every frame. Give the HTML path, optionally its duration, fps, size and an audio file. Needs ffmpeg and headless Chromium on this computer; if either is missing it fails and says what to install.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "The composition's .html file, relative to your working directory or absolute inside it."},
                "duration": {"type": "number", "description": format!("Seconds to render, {MIN_DURATION_SECS} to {MAX_DURATION_SECS} (default {DEFAULT_DURATION_SECS}).")},
                "fps": {"type": "integer", "description": "Frames per second: 24, 30 or 60 (default 30)."},
                "width": {"type": "integer", "description": format!("Video width in pixels, {MIN_SIDE} to {MAX_SIDE} (default {DEFAULT_WIDTH}).")},
                "height": {"type": "integer", "description": format!("Video height in pixels, {MIN_SIDE} to {MAX_SIDE} (default {DEFAULT_HEIGHT}).")},
                "audio": {"type": "string", "description": "Optional audio file inside your workspace, mixed into the MP4."}
            },
            "required": ["path"]
        },
        "annotations": {"readOnlyHint": false, "idempotentHint": false}
    })]
}

/// `videoTools`: which binaries were found; `setVideoTools`: point at them (empty clears one).
pub fn config(hub: &Hub, method: &str, b: &Value) -> Result<Value> {
    bins::config(hub, method, b)
}

/// `render_video {path, duration?, fps?, width?, height?, audio?}`: one MP4, saved under the bot's
/// working directory and shared in its chat.
pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    ensure!(name == TOOLS[0], "unknown video tool: {name}");
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("Unknown bot.")?;
    ensure!(!row.config.is_group(), "a group has no workspace to render video in");
    let requested = match args.get("path") {
        Some(Value::String(value)) if !value.trim().is_empty() => value.trim(),
        _ => bail!("path is required"),
    };
    let duration = checked_duration(args)?;
    let fps = checked_fps(args)?;
    let width = checked_side(args, "width", DEFAULT_WIDTH)?;
    let height = checked_side(args, "height", DEFAULT_HEIGHT)?;
    let cwd = row.config.cwd.clone();
    let html = html_path(&cwd, requested)?;
    let audio = match args.get("audio") {
        None | Some(Value::Null) => None,
        Some(Value::String(value)) if value.trim().is_empty() => None,
        Some(Value::String(value)) => Some(audio_path(&cwd, value.trim())?),
        Some(_) => bail!("audio must be a string"),
    };
    let stored = bins::saved(hub)?;
    let bins = bins::require_available(&stored)?;
    let frames = frame_count(duration, fps);
    let scratch = render::Scratch::new()?;
    let job = render::Job {
        bins: &bins,
        html: &html,
        audio: audio.as_deref(),
        scratch: &scratch,
        fps,
        width,
        height,
        frames,
    };
    let rendered = tokio::time::timeout(MAX_RENDER, render::render(job)).await.map_err(|_| {
        anyhow!("rendering took longer than 10 minutes; try a shorter duration, lower fps or a smaller size")
    })??;
    let path = tokio::task::spawn_blocking(move || render::write_video(&cwd, &rendered)).await??;
    let size = std::fs::metadata(&path).with_context(|| format!("reading {}", path.display()))?.len();
    let attachment =
        crate::chat::outbox::call(hub, bot, "send_file", &json!({"path": path.display().to_string()})).await;
    let mut answer = json!({
        "path": path.display().to_string(),
        "size": size,
        "duration": duration,
        "fps": fps,
        "width": width,
        "height": height,
        "attached": attachment.is_ok(),
    });
    if let Err(error) = attachment {
        answer["attachmentError"] =
            format!("the video was rendered, but it couldn't be shared in the chat: {error:#}").into();
    }
    Ok(answer)
}

fn checked_duration(b: &Value) -> Result<f64> {
    let duration = match b.get("duration") {
        None | Some(Value::Null) => DEFAULT_DURATION_SECS,
        Some(value) => value.as_f64().context("duration must be a number")?,
    };
    ensure!(
        (MIN_DURATION_SECS..=f64::from(MAX_DURATION_SECS)).contains(&duration),
        "duration must be between {MIN_DURATION_SECS} and {MAX_DURATION_SECS} seconds"
    );
    Ok(duration)
}

fn checked_fps(b: &Value) -> Result<u32> {
    let fps = match b.get("fps") {
        None | Some(Value::Null) => DEFAULT_FPS,
        Some(value) => value.as_u64().and_then(|fps| u32::try_from(fps).ok()).context("fps must be 24, 30 or 60")?,
    };
    ensure!(FPS_CHOICES.contains(&fps), "fps must be 24, 30 or 60");
    Ok(fps)
}

fn checked_side(b: &Value, key: &str, default: u32) -> Result<u32> {
    let side = match b.get(key) {
        None | Some(Value::Null) => default,
        Some(value) => value
            .as_u64()
            .and_then(|side| u32::try_from(side).ok())
            .with_context(|| format!("{key} must be a whole number"))?,
    };
    ensure!((MIN_SIDE..=MAX_SIDE).contains(&side), "{key} must be between {MIN_SIDE} and {MAX_SIDE} pixels");
    Ok(side)
}

fn frame_count(duration: f64, fps: u32) -> u64 {
    // `duration` is 1 to 60 seconds and `fps` is 24, 30 or 60, so the rounded product is small.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = (duration * f64::from(fps)).round() as u64;
    count.max(1)
}

fn millis_for_frame(index: u64, fps: u32) -> u64 {
    index.saturating_mul(1000) / u64::from(fps)
}

/// The HTML file, canonicalized, and never outside the bot's workspace.
fn html_path(cwd: &str, requested: &str) -> Result<PathBuf> {
    let path = inside_workspace(cwd, requested, "the composition")?;
    ensure!(
        path.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("html") || extension.eq_ignore_ascii_case("htm")),
        "path must name an .html file"
    );
    ensure!(path.is_file(), "the composition {} doesn't exist", path.display());
    Ok(path)
}

fn audio_path(cwd: &str, requested: &str) -> Result<PathBuf> {
    let path = inside_workspace(cwd, requested, "the audio")?;
    ensure!(path.is_file(), "the audio {} isn't a file", path.display());
    Ok(path)
}

fn inside_workspace(cwd: &str, requested: &str, what: &str) -> Result<PathBuf> {
    ensure!(!cwd.trim().is_empty(), "this bot has no folder yet");
    ensure!(requested.len() <= 2048, "path must be at most 2048 bytes");
    let requested = Path::new(requested);
    ensure!(!requested.as_os_str().is_empty(), "path is required");
    let relative = !requested.is_absolute();
    if relative {
        ensure!(
            requested.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir)),
            "path can't leave your workspace"
        );
    }
    let root =
        Path::new(cwd).canonicalize().with_context(|| format!("your working directory ({cwd}) doesn't exist"))?;
    let candidate = if relative { root.join(requested) } else { requested.to_owned() };
    let path = candidate.canonicalize().with_context(|| format!("{what} {} doesn't exist", candidate.display()))?;
    ensure!(path.starts_with(&root), "path can't leave your workspace");
    Ok(path)
}

/// The page's address for one frame: the file, with `t` set to `millis`.
fn seek_url(path: &Path, millis: u64) -> Result<String> {
    let mut url = Url::from_file_path(path).map_err(|()| anyhow!("{} isn't an absolute path", path.display()))?;
    add_seek(&mut url, millis);
    Ok(url.to_string())
}

fn add_seek(url: &mut Url, millis: u64) {
    url.query_pairs_mut().append_pair("t", &millis.to_string());
}

#[cfg(test)]
#[path = "video_tests.rs"]
mod tests;
