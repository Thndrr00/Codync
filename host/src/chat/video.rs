//! HTML + GSAP to MP4, to a storyboard of scenes, or to a looping GIF: the `chat` server's
//! `render_video`, `render_storyboard` and `render_gif`.
//!
//! A composition is a self-contained HTML file that reads the `t` query parameter in milliseconds
//! and draws exactly that instant. The host opens it once per frame in headless Chromium, captures
//! the screenshot, and hands the numbered frames to ffmpeg. Both binaries belong to the computer:
//! the host never bundles them, and a missing one fails before any work starts, with the sentence
//! that says what to install.

mod bins;
mod gif;
mod render;
mod storyboard;
mod subtitles;

pub(crate) use render::Scratch;

use crate::hub::Hub;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use url::Url;

/// Methods this module answers (see `api::dispatch`): the binaries' paths and saving them.
pub const METHODS: &[&str] = &["videoTools", "setVideoTools"];

pub const TOOLS: [&str; 3] = ["render_video", "render_storyboard", "render_gif"];

const DEFAULT_DURATION_SECS: f64 = 10.0;
pub(super) const MIN_DURATION_SECS: f64 = 1.0;
pub(super) const MAX_DURATION_SECS: u32 = 60;
pub(super) const DEFAULT_FPS: u32 = 30;
const FPS_CHOICES: [u32; 3] = [24, 30, 60];
pub(super) const DEFAULT_WIDTH: u32 = 1920;
pub(super) const DEFAULT_HEIGHT: u32 = 1080;
const MIN_SIDE: u32 = 320;
const MAX_SIDE: u32 = 3840;
/// How many scenes one storyboard may hold, and how long they may run together.
pub(super) const MAX_SCENES: usize = 10;
pub(super) const MAX_STORYBOARD_SECS: f64 = 90.0;
/// How long the whole render (frames plus encoding) may take.
const MAX_RENDER: Duration = Duration::from_mins(10);
/// A storyboard renders every scene's frames one after another before joining them.
pub(super) const MAX_STORYBOARD_RENDER: Duration = Duration::from_mins(20);

pub fn tools() -> [Value; 3] {
    [
        json!({
            "name": "render_video",
            "description": "Render a self-contained HTML composition to an MP4 in your working directory and share it in your chat. The page must read the `t` query parameter in milliseconds and draw exactly that instant, with no autoplay: the host screenshots it at every frame. Give the HTML path, optionally its duration, fps, size, an audio file, a narration to speak over it, or subtitles to burn in. Needs ffmpeg and headless Chromium on this computer; if either is missing it fails and says what to install.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "The composition's .html file, relative to your working directory or absolute inside it."},
                    "duration": {"type": "number", "description": format!("Seconds to render, {MIN_DURATION_SECS} to {MAX_DURATION_SECS} (default {DEFAULT_DURATION_SECS}).")},
                    "fps": {"type": "integer", "description": "Frames per second: 24, 30 or 60 (default 30)."},
                    "width": {"type": "integer", "description": format!("Video width in pixels, {MIN_SIDE} to {MAX_SIDE} (default {DEFAULT_WIDTH}).")},
                    "height": {"type": "integer", "description": format!("Video height in pixels, {MIN_SIDE} to {MAX_SIDE} (default {DEFAULT_HEIGHT}).")},
                    "audio": {"type": "string", "description": "Optional audio file inside your workspace, mixed into the MP4."},
                    "narration": {
                        "type": "object",
                        "description": "Optional words to speak over the video: the host makes the audio with the audio provider set in Settings, then mixes it in.",
                        "properties": {
                            "text": {"type": "string", "description": "What to say, in plain words."},
                            "voice": {"type": "string", "description": "Optional voice id; by default the one set in Settings."}
                        },
                        "required": ["text"]
                    },
                    "subtitles": {
                        "type": "array",
                        "description": "Optional captions burned into the picture, each from a second to a second.",
                        "items": {
                            "type": "object",
                            "properties": {
                                "from": {"type": "number", "description": "When the caption appears, in seconds from the start."},
                                "to": {"type": "number", "description": "When it goes away, in seconds from the start."},
                                "text": {"type": "string", "description": "The caption's words."}
                            },
                            "required": ["from", "to", "text"]
                        }
                    }
                },
                "required": ["path"]
            },
            "annotations": {"readOnlyHint": false, "idempotentHint": false}
        }),
        json!({
            "name": "render_storyboard",
            "description": format!("Render several HTML compositions one after another into a single MP4, in your working directory, and share it in your chat. Each scene is a page that reads the `t` query parameter in milliseconds, as render_video's page does. At most {MAX_SCENES} scenes and {MAX_STORYBOARD_SECS} seconds in all. Needs ffmpeg and headless Chromium on this computer."),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scenes": {
                        "type": "array",
                        "description": format!("The scenes, in order, 1 to {MAX_SCENES}."),
                        "items": {
                            "type": "object",
                            "properties": {
                                "html": {"type": "string", "description": "The scene's .html file, relative to your working directory or absolute inside it."},
                                "duration": {"type": "number", "description": format!("Seconds this scene runs, {MIN_DURATION_SECS} to {MAX_DURATION_SECS}.")}
                            },
                            "required": ["html", "duration"]
                        }
                    },
                    "audio": {"type": "string", "description": "Optional audio file inside your workspace, mixed under the whole storyboard."}
                },
                "required": ["scenes"]
            },
            "annotations": {"readOnlyHint": false, "idempotentHint": false}
        }),
        json!({
            "name": "render_gif",
            "description": "Render a short HTML composition to a looping GIF in your working directory and share it in your chat. Same page rule as render_video: read the `t` query parameter in milliseconds and draw that instant. At most 15 seconds. Needs ffmpeg and headless Chromium on this computer.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "The composition's .html file, relative to your working directory or absolute inside it."},
                    "duration": {"type": "number", "description": format!("Seconds to render, {} to {} (default {}).", MIN_DURATION_SECS, gif::MAX_SECS, gif::DEFAULT_SECS)},
                    "fps": {"type": "integer", "description": format!("Frames per second, 1 to {} (default {}).", gif::MAX_FPS, gif::DEFAULT_FPS)},
                    "width": {"type": "integer", "description": format!("GIF width in pixels, {} to {} (default {}).", gif::MIN_WIDTH, gif::MAX_WIDTH, gif::DEFAULT_WIDTH)}
                },
                "required": ["path"]
            },
            "annotations": {"readOnlyHint": false, "idempotentHint": false}
        }),
    ]
}

/// `videoTools`: which binaries were found; `setVideoTools`: point at them (empty clears one).
pub fn config(hub: &Hub, method: &str, b: &Value) -> Result<Value> {
    bins::config(hub, method, b)
}

/// The three video tools, chosen by name.
pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "render_video" => render_video(hub, bot, args).await,
        "render_storyboard" => storyboard::call(hub, bot, args).await,
        "render_gif" => gif::call(hub, bot, args).await,
        other => bail!("unknown video tool: {other}"),
    }
}

/// `render_video {path, duration?, fps?, width?, height?, audio?, narration?, subtitles?}`: one
/// MP4, saved under the bot's working directory and shared in its chat.
async fn render_video(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let (cwd, html, config) = composition(hub, bot, args)?;
    let duration = checked_duration(args, DEFAULT_DURATION_SECS, f64::from(MAX_DURATION_SECS))?;
    let fps = checked_fps(args)?;
    let width = checked_side(args, "width", DEFAULT_WIDTH)?;
    let height = checked_side(args, "height", DEFAULT_HEIGHT)?;
    let audio = match args.get("audio") {
        None | Some(Value::Null) => None,
        Some(Value::String(value)) if value.trim().is_empty() => None,
        Some(Value::String(value)) => Some(audio_path(&cwd, value.trim())?),
        Some(_) => bail!("audio must be a string"),
    };
    let narration = narration(args)?;
    ensure!(audio.is_none() || narration.is_none(), "give either audio or narration, not both");
    let cues = subtitles::cues(args.get("subtitles"))?;
    let stored = bins::saved(hub)?;
    let bins = bins::require_available(&stored)?;
    let frames = frame_count(duration, fps);
    let scratch = render::Scratch::new()?;
    // The narration is made before any frame is captured, so a provider that isn't set up stops
    // the render at once instead of after minutes of frames.
    let spoken = match narration {
        Some(words) => Some(speak(hub, &config, &words, &scratch).await?),
        None => None,
    };
    let sound = spoken.as_deref().or(audio.as_deref());
    let srt = if cues.is_empty() { None } else { Some(subtitles::write(scratch.path(), &cues)?) };
    let job = render::Job {
        bins: &bins,
        html: &html,
        audio: sound,
        subtitles: srt.as_deref(),
        scratch: &scratch,
        fps,
        width,
        height,
        frames,
    };
    let output = scratch.path().join("video.mp4");
    let rendered = tokio::time::timeout(MAX_RENDER, render::render(job, &output)).await.map_err(|_| {
        anyhow!("rendering took longer than 10 minutes; try a shorter duration, lower fps or a smaller size")
    })??;
    let path =
        tokio::task::spawn_blocking(move || crate::chat::media::copy_new(&cwd, &rendered, "video", "mp4")).await??;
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
        "narrated": spoken.is_some(),
        "subtitles": cues.len(),
        "attached": attachment.is_ok(),
    });
    if let Err(error) = attachment {
        answer["attachmentError"] =
            format!("the video was rendered, but it couldn't be shared in the chat: {error:#}").into();
    }
    Ok(answer)
}

/// The words a render speaks over itself, when the bot asked for narration.
#[derive(Debug)]
struct Narration {
    text: String,
    voice: Option<String>,
}

/// `narration: {text, voice?}`; absent or `null` means none.
fn narration(args: &Value) -> Result<Option<Narration>> {
    let Some(value) = args.get("narration").filter(|value| !value.is_null()) else { return Ok(None) };
    ensure!(value.is_object(), "narration must be an object with text and an optional voice");
    let text =
        value["text"].as_str().map(str::trim).filter(|text| !text.is_empty()).context("narration.text is required")?;
    let voice = match value.get("voice") {
        None | Some(Value::Null) => None,
        Some(Value::String(voice)) if voice.trim().is_empty() => None,
        Some(Value::String(voice)) => Some(voice.trim().to_owned()),
        Some(_) => bail!("narration.voice must be a string"),
    };
    Ok(Some(Narration { text: text.to_owned(), voice }))
}

/// Makes the spoken audio inside the render's scratch folder, with the audio provider.
async fn speak(
    hub: &Arc<Hub>,
    config: &crate::store::BotConfig,
    narration: &Narration,
    scratch: &render::Scratch,
) -> Result<PathBuf> {
    let bytes = crate::chat::audio::synthesize(hub, Some(config), &narration.text, narration.voice.as_deref())
        .await
        .context("the narration couldn't be made, so nothing was rendered")?;
    let path = scratch.path().join("narration.mp3");
    tokio::fs::write(&path, &bytes).await.with_context(|| format!("writing {}", path.display()))?;
    Ok(path)
}

/// The bot's workspace, its composition and its provider settings, checked before any binary runs.
fn composition(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<(String, PathBuf, crate::store::BotConfig)> {
    let (cwd, config) = crate::chat::media::bot(hub, bot, "video")?;
    let html = html_path(&cwd, path_arg(args, "path")?)?;
    Ok((cwd, html, config))
}

/// A named path argument, trimmed and never empty.
pub(super) fn path_arg<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    match args.get(key) {
        Some(Value::String(value)) if !value.trim().is_empty() => Ok(value.trim()),
        Some(Value::String(_) | Value::Null) | None => bail!("{key} is required"),
        Some(_) => bail!("{key} must be a string"),
    }
}

/// A whole number of seconds: the tool's own default, and never past `most`.
pub(super) fn checked_duration(b: &Value, default: f64, most: f64) -> Result<f64> {
    let duration = match b.get("duration") {
        None | Some(Value::Null) => default,
        Some(value) => value.as_f64().context("duration must be a number")?,
    };
    ensure!(
        (MIN_DURATION_SECS..=most).contains(&duration),
        "duration must be between {MIN_DURATION_SECS} and {most} seconds"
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

pub(super) fn frame_count(duration: f64, fps: u32) -> u64 {
    // `duration` is a few seconds and `fps` is small, so the rounded product is small.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = (duration * f64::from(fps)).round() as u64;
    count.max(1)
}

fn millis_for_frame(index: u64, fps: u32) -> u64 {
    index.saturating_mul(1000) / u64::from(fps)
}

/// One still of an HTML page, for `visual_test`: the hidden renderer's window, size and settle,
/// with no video around it. The PNG lands at `png`.
pub(crate) async fn capture_still(hub: &Hub, html: &Path, png: &Path, width: u32, height: u32) -> Result<()> {
    let chromium = bins::chromium_only(hub)?;
    render::capture_still(&chromium, html, png, width, height).await
}

/// A printed PDF of an HTML page, for `exportArtifactFile`: the same hidden renderer a still uses.
pub(crate) async fn print_pdf(hub: &Hub, html: &Path, pdf: &Path) -> Result<()> {
    let chromium = bins::chromium_only(hub)?;
    render::print_pdf(&chromium, html, pdf).await
}

/// The HTML file, canonicalized, and never outside the bot's workspace.
pub(super) fn html_path(cwd: &str, requested: &str) -> Result<PathBuf> {
    let path = crate::chat::media::workspace_file(cwd, requested, "the composition")?;
    ensure!(
        path.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("html") || extension.eq_ignore_ascii_case("htm")),
        "path must name an .html file"
    );
    ensure!(path.is_file(), "the composition {} doesn't exist", path.display());
    Ok(path)
}

pub(super) fn audio_path(cwd: &str, requested: &str) -> Result<PathBuf> {
    let path = crate::chat::media::workspace_file(cwd, requested, "the audio")?;
    ensure!(path.is_file(), "the audio {} isn't a file", path.display());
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
