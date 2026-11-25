//! `render_storyboard`: several compositions, one after another, in one MP4.

use super::{MAX_DURATION_SECS, MAX_SCENES, MAX_STORYBOARD_RENDER, MAX_STORYBOARD_SECS, bins, render};
use crate::hub::Hub;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

/// One scene: the page it draws and how long it runs.
#[derive(Debug)]
struct Scene {
    html: PathBuf,
    duration: f64,
}

/// `render_storyboard {scenes, audio?}`: each scene's frames, joined into one MP4 and shared in the
/// bot's chat.
pub(super) async fn call(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let cwd = crate::chat::media::workspace(hub, bot, "video")?;
    let scenes = scenes(&cwd, args)?;
    let audio = match args.get("audio") {
        None | Some(Value::Null) => None,
        Some(Value::String(value)) if value.trim().is_empty() => None,
        Some(Value::String(value)) => Some(super::audio_path(&cwd, value.trim())?),
        Some(_) => bail!("audio must be a string"),
    };
    let duration: f64 = scenes.iter().map(|scene| scene.duration).sum();
    let stored = bins::saved(hub)?;
    let bins = bins::require_available(&stored)?;
    let scratch = render::Scratch::new()?;
    let (fps, width, height) = (super::DEFAULT_FPS, super::DEFAULT_WIDTH, super::DEFAULT_HEIGHT);
    let joined = scratch.path().join("storyboard.mp4");
    let rendered = tokio::time::timeout(MAX_STORYBOARD_RENDER, async {
        let mut parts = Vec::with_capacity(scenes.len());
        for (index, scene) in scenes.iter().enumerate() {
            let output = scratch.path().join(format!("part-{:02}.mp4", index + 1));
            let job = render::Job {
                bins: &bins,
                html: &scene.html,
                audio: None,
                subtitles: None,
                scratch: &scratch,
                fps,
                width,
                height,
                frames: super::frame_count(scene.duration, fps),
            };
            render::render(job, &output)
                .await
                .with_context(|| format!("rendering scene {} of {}", index + 1, scenes.len()))?;
            parts.push(output);
        }
        render::concat(&bins, &parts, audio.as_deref(), &scratch, &joined).await?;
        Ok::<_, anyhow::Error>(joined)
    })
    .await
    .map_err(|_| anyhow!("rendering took longer than 20 minutes; try fewer or shorter scenes"))??;
    let path = tokio::task::spawn_blocking(move || crate::chat::media::copy_new(&cwd, &rendered, "storyboard", "mp4"))
        .await??;
    let size = std::fs::metadata(&path).with_context(|| format!("reading {}", path.display()))?.len();
    let attachment =
        crate::chat::outbox::call(hub, bot, "send_file", &json!({"path": path.display().to_string()})).await;
    let mut answer = json!({
        "path": path.display().to_string(),
        "size": size,
        "scenes": scenes.len(),
        "duration": duration,
        "fps": fps,
        "width": width,
        "height": height,
        "attached": attachment.is_ok(),
    });
    if let Err(error) = attachment {
        answer["attachmentError"] =
            format!("the storyboard was rendered, but it couldn't be shared in the chat: {error:#}").into();
    }
    Ok(answer)
}

/// The scene list, checked against the storyboard's caps before any binary runs.
fn scenes(cwd: &str, args: &Value) -> Result<Vec<Scene>> {
    let listed = args.get("scenes").and_then(Value::as_array).context("scenes must be a list of {html, duration}")?;
    ensure!(!listed.is_empty(), "scenes needs at least one scene");
    ensure!(listed.len() <= MAX_SCENES, "a storyboard holds at most {MAX_SCENES} scenes");
    let mut scenes = Vec::with_capacity(listed.len());
    let mut total = 0.0;
    for (index, item) in listed.iter().enumerate() {
        let number = index + 1;
        let requested = super::path_arg(item, "html").with_context(|| format!("scene {number} needs html"))?;
        let html = super::html_path(cwd, requested).map_err(|error| anyhow!("scene {number}: {error:#}"))?;
        let duration = item
            .get("duration")
            .and_then(Value::as_f64)
            .with_context(|| format!("scene {number} needs duration, in seconds"))?;
        ensure!(
            (super::MIN_DURATION_SECS..=f64::from(MAX_DURATION_SECS)).contains(&duration),
            "scene {number}: duration must be between {} and {MAX_DURATION_SECS} seconds",
            super::MIN_DURATION_SECS
        );
        total += duration;
        ensure!(total <= MAX_STORYBOARD_SECS, "a storyboard runs at most {MAX_STORYBOARD_SECS} seconds");
        scenes.push(Scene { html, duration });
    }
    Ok(scenes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("codync-storyboard-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("one.html"), "<!doctype html>").unwrap();
        std::fs::write(dir.join("two.html"), "<!doctype html>").unwrap();
        dir
    }

    #[test]
    fn a_storyboard_is_at_most_ten_scenes_and_ninety_seconds() {
        let dir = scratch_dir("caps");
        let cwd = dir.to_string_lossy().into_owned();
        let scene = |html: &str, duration: f64| json!({"html": html, "duration": duration});

        let two = scenes(&cwd, &json!({"scenes": [scene("one.html", 1.0), scene("two.html", 2.5)]})).unwrap();
        assert_eq!(two.len(), 2);
        assert_eq!(two[1].duration, 2.5);

        for (bad, why) in [
            (json!({}), "scenes must be a list"),
            (json!({"scenes": []}), "at least one scene"),
            (json!({"scenes": [scene("missing.html", 1.0)]}), "doesn't exist"),
            (json!({"scenes": [json!({"html": "one.html"})]}), "needs duration"),
            (json!({"scenes": [scene("one.html", 0.5)]}), "between"),
            (json!({"scenes": [scene("one.html", 61.0)]}), "between"),
            (json!({"scenes": [scene("one.html", 46.0), scene("two.html", 46.0)]}), "90 seconds"),
        ] {
            let error = scenes(&cwd, &bad).unwrap_err().to_string();
            assert!(error.contains(why), "{bad}: {error}");
        }

        let many: Vec<Value> = (0..=MAX_SCENES).map(|_| scene("one.html", 1.0)).collect();
        let error = scenes(&cwd, &json!({"scenes": many})).unwrap_err().to_string();
        assert!(error.contains(&MAX_SCENES.to_string()), "{error}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
