//! `render_gif`: a short composition as a looping GIF, through the same frame capture as a video
//! and ffmpeg's own palette.

use super::{bins, render};
use crate::hub::Hub;
use anyhow::{Context, Result, anyhow, ensure};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

/// A GIF is a short loop: its frames cost more than a video's, and its file grows fast.
pub(super) const DEFAULT_SECS: f64 = 5.0;
pub(super) const MAX_SECS: f64 = 15.0;
pub(super) const DEFAULT_FPS: u32 = 12;
pub(super) const MAX_FPS: u32 = 30;
pub(super) const DEFAULT_WIDTH: u32 = 720;
pub(super) const MIN_WIDTH: u32 = 120;
pub(super) const MAX_WIDTH: u32 = 1920;
/// A GIF over this size is a video's worth of pixels; the file is refused, not cut.
const MAX_GIF: u64 = 50 * 1024 * 1024;
const MAX_RENDER: Duration = Duration::from_mins(10);
/// How long ffmpeg may take turning the frames into the palette and the GIF.
const MAX_ENCODE: Duration = Duration::from_mins(5);

/// `render_gif {path, duration?, fps?, width?}`: one GIF, saved under the bot's working directory
/// and shared in its chat.
pub(super) async fn call(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let cwd = crate::chat::media::workspace(hub, bot, "GIFs")?;
    let html = super::html_path(&cwd, super::path_arg(args, "path")?)?;
    let duration = super::checked_duration(args, DEFAULT_SECS, MAX_SECS)?;
    let fps = checked_fps(args)?;
    let width = checked_width(args)?;
    let height = height_for(width);
    let stored = bins::saved(hub)?;
    let bins = bins::require_available(&stored)?;
    let frames = super::frame_count(duration, fps);
    let scratch = render::Scratch::new()?;
    let gif = scratch.path().join("clip.gif");
    let rendered = tokio::time::timeout(MAX_RENDER, async {
        let frames_dir = render::capture_all(&bins, &html, &scratch, fps, width, height, frames).await?;
        encode(&bins, &frames_dir, fps, width, &gif).await?;
        Ok::<_, anyhow::Error>(gif)
    })
    .await
    .map_err(|_| {
        anyhow!("rendering took longer than 10 minutes; try a shorter duration, lower fps or a smaller width")
    })??;
    let size = std::fs::metadata(&rendered).with_context(|| format!("reading {}", rendered.display()))?.len();
    ensure!(size <= MAX_GIF, "the GIF is larger than 50 MiB; try fewer seconds, a lower fps or a smaller width");
    let path =
        tokio::task::spawn_blocking(move || crate::chat::media::copy_new(&cwd, &rendered, "gif", "gif")).await??;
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
            format!("the GIF was rendered, but it couldn't be shared in the chat: {error:#}").into();
    }
    Ok(answer)
}

/// The GIF's frames per second: a loop reads well slower than video, and every frame is work.
fn checked_fps(args: &Value) -> Result<u32> {
    let fps = match args.get("fps") {
        None | Some(Value::Null) => DEFAULT_FPS,
        Some(value) => value
            .as_u64()
            .and_then(|fps| u32::try_from(fps).ok())
            .with_context(|| format!("fps must be a whole number from 1 to {MAX_FPS}"))?,
    };
    ensure!((1..=MAX_FPS).contains(&fps), "fps must be from 1 to {MAX_FPS}");
    Ok(fps)
}

/// The GIF's width, in pixels; the height follows the video's 16:9 frame.
fn checked_width(args: &Value) -> Result<u32> {
    let width = match args.get("width") {
        None | Some(Value::Null) => DEFAULT_WIDTH,
        Some(value) => value
            .as_u64()
            .and_then(|width| u32::try_from(width).ok())
            .with_context(|| format!("width must be a whole number from {MIN_WIDTH} to {MAX_WIDTH}"))?,
    };
    ensure!((MIN_WIDTH..=MAX_WIDTH).contains(&width), "width must be from {MIN_WIDTH} to {MAX_WIDTH} pixels");
    Ok(width)
}

/// The height that matches a 16:9 width, even so the scale filter never rounds.
fn height_for(width: u32) -> u32 {
    let height = u64::from(width) * u64::from(super::DEFAULT_HEIGHT) / u64::from(super::DEFAULT_WIDTH);
    let height = u32::try_from(height).unwrap_or(super::DEFAULT_HEIGHT).max(2);
    height & !1
}

/// The frames as one looping GIF: one palette from the whole clip, then every frame mapped onto it.
async fn encode(
    bins: &bins::Bins,
    frames: &std::path::Path,
    fps: u32,
    width: u32,
    output: &std::path::Path,
) -> Result<()> {
    let pattern = frames.join("frame-%05d.png");
    let filter = format!(
        "scale={width}:-2:flags=lanczos,split[s0][s1];[s0]palettegen=stats_mode=diff[p];[s1][p]paletteuse=dither=sierra2_4a:diff_mode=rectangle"
    );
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
        .arg(&filter)
        .arg("-loop")
        .arg("0")
        .arg(output);
    let answer = render::command_output(command, MAX_ENCODE, "ffmpeg").await?;
    ensure!(answer.success, "ffmpeg couldn't encode the GIF: {}", one_line(&answer.stderr));
    ensure!(
        output.is_file() && std::fs::metadata(output).is_ok_and(|metadata| metadata.len() > 0),
        "ffmpeg didn't write the GIF"
    );
    Ok(())
}

/// The first lines of a binary's error, short enough for one sentence.
fn one_line(stderr: &str) -> String {
    let text = stderr.trim();
    if text.is_empty() {
        return "no details".to_owned();
    }
    text.lines().take(4).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gif_is_short_small_and_16_by_9() {
        assert_eq!(checked_fps(&json!({})).unwrap(), DEFAULT_FPS);
        assert_eq!(checked_fps(&json!({"fps": 1})).unwrap(), 1);
        assert_eq!(checked_fps(&json!({"fps": MAX_FPS})).unwrap(), MAX_FPS);
        for bad in [json!({"fps": 0}), json!({"fps": MAX_FPS + 1}), json!({"fps": "12"}), json!({"fps": 12.5})] {
            assert!(checked_fps(&bad).is_err(), "accepted {bad}");
        }

        assert_eq!(checked_width(&json!({})).unwrap(), DEFAULT_WIDTH);
        assert_eq!(checked_width(&json!({"width": MIN_WIDTH})).unwrap(), MIN_WIDTH);
        assert_eq!(checked_width(&json!({"width": MAX_WIDTH})).unwrap(), MAX_WIDTH);
        for bad in [json!({"width": MIN_WIDTH - 1}), json!({"width": MAX_WIDTH + 1}), json!({"width": "720"})] {
            assert!(checked_width(&bad).is_err(), "accepted {bad}");
        }

        assert_eq!(height_for(1920), 1080);
        assert_eq!(height_for(720), 404, "even, so the scale filter has nothing to round");
        assert_eq!(height_for(MIN_WIDTH), 66);
    }

    #[test]
    fn a_gif_duration_is_at_most_fifteen_seconds() {
        assert_eq!(super::super::checked_duration(&json!({}), DEFAULT_SECS, MAX_SECS).unwrap(), DEFAULT_SECS);
        assert_eq!(
            super::super::checked_duration(&json!({"duration": MAX_SECS}), DEFAULT_SECS, MAX_SECS).unwrap(),
            MAX_SECS
        );
        let error = super::super::checked_duration(&json!({"duration": 16}), DEFAULT_SECS, MAX_SECS).unwrap_err();
        assert!(error.to_string().contains("15"), "{error}");
    }
}
