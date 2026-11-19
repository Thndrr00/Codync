//! The binaries a render uses: where they are, how Settings points at them, and the sentence a
//! missing one gets.

use crate::hub::Hub;
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const KV: &str = "video.bins";
const FFMPEG_NAMES: &[&str] = &["ffmpeg"];
/// Names a headless Chromium may have on `PATH`; `codync-browser` is the desktop app's own helper.
const CHROMIUM_NAMES: &[&str] =
    &["chromium", "chromium-browser", "google-chrome", "google-chrome-stable", "chrome", "msedge", "codync-browser"];

/// The binaries a render uses.
#[derive(Debug)]
pub(super) struct Bins {
    pub(super) ffmpeg: PathBuf,
    pub(super) chromium: PathBuf,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
pub(super) struct Stored {
    pub(super) ffmpeg: String,
    pub(super) chromium: String,
}

/// `videoTools`: which binaries were found; `setVideoTools`: point at them (empty clears one).
pub(super) fn config(hub: &Hub, method: &str, b: &Value) -> Result<Value> {
    match method {
        "videoTools" => status(hub),
        "setVideoTools" => set(hub, b),
        other => bail!("unknown video tools method {other}"),
    }
}

fn status(hub: &Hub) -> Result<Value> {
    let stored = saved(hub)?;
    let ffmpeg = locate(&stored.ffmpeg, FFMPEG_NAMES);
    let chromium = chromium_bin(&stored);
    Ok(json!({
        "ffmpeg": ffmpeg.as_ref().map(|path| path.display().to_string()).unwrap_or_default(),
        "chromium": chromium.as_ref().map(|path| path.display().to_string()).unwrap_or_default(),
        "ready": ffmpeg.is_some() && chromium.is_some(),
        "configured": {"ffmpeg": stored.ffmpeg, "chromium": stored.chromium},
    }))
}

/// Saves the two paths; a field left out keeps its value and an empty string clears it.
fn set(hub: &Hub, b: &Value) -> Result<Value> {
    let mut stored = saved(hub)?;
    if let Some(value) = field(b, "ffmpeg")? {
        stored.ffmpeg = checked_bin(value, "ffmpeg")?;
    }
    if let Some(value) = field(b, "chromium")? {
        stored.chromium = checked_bin(value, "chromium")?;
    }
    hub.store.kv_set(KV, &serde_json::to_string(&stored)?)?;
    status(hub)
}

/// A trimmed string argument; absent and `null` mean "leave it as it is".
fn field<'a>(b: &'a Value, name: &str) -> Result<Option<&'a str>> {
    match b.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.as_str())),
        Some(_) => bail!("{name} must be a string"),
    }
}

/// A binary path or name; a path that names a separator must already exist.
fn checked_bin(value: &str, name: &str) -> Result<String> {
    let value = value.trim();
    ensure!(value.len() <= 4096 && !value.chars().any(char::is_control), "the {name} path isn't valid");
    if !value.is_empty() && value.contains(['/', '\\']) {
        ensure!(Path::new(value).is_file(), "the {name} path ({value}) doesn't exist");
    }
    Ok(value.to_owned())
}

pub(super) fn saved(hub: &Hub) -> Result<Stored> {
    let Some(text) = hub.store.kv_read(KV)? else { return Ok(Stored::default()) };
    if text.trim().is_empty() {
        return Ok(Stored::default());
    }
    Ok(serde_json::from_str(&text).unwrap_or_else(|error| {
        tracing::warn!(%error, "ignoring an invalid video tools setting");
        Stored::default()
    }))
}

/// A configured path first, then the names on `PATH`.
fn locate(configured: &str, names: &[&str]) -> Option<PathBuf> {
    let configured = configured.trim();
    if !configured.is_empty() {
        let path = PathBuf::from(configured);
        if path.is_file() {
            return Some(path);
        }
        // A bare name may still be found on PATH; a path with a separator is not a name.
        if !configured.contains(['/', '\\']) {
            return crate::agent::backends::which(configured);
        }
        return None;
    }
    names.iter().find_map(|name| crate::agent::backends::which(name))
}

fn chromium_bin(stored: &Stored) -> Option<PathBuf> {
    if stored.chromium.trim().is_empty() {
        locate("", CHROMIUM_NAMES).or_else(known_chromium)
    } else {
        locate(&stored.chromium, CHROMIUM_NAMES)
    }
}

/// Chromium installs that don't put themselves on `PATH`.
fn known_chromium() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        for root in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"] {
            let Some(root) = std::env::var_os(root) else { continue };
            for relative in [
                "Google/Chrome/Application/chrome.exe",
                "Chromium/Application/chrome.exe",
                "Microsoft/Edge/Application/msedge.exe",
            ] {
                let path = PathBuf::from(&root).join(relative);
                if path.is_file() {
                    return Some(path);
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        for path in [
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        ] {
            let path = PathBuf::from(path);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for path in [
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/usr/bin/google-chrome",
            "/usr/bin/google-chrome-stable",
            "/snap/bin/chromium",
        ] {
            let path = PathBuf::from(path);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

pub(super) fn require_available(stored: &Stored) -> Result<Bins> {
    let ffmpeg = locate(&stored.ffmpeg, FFMPEG_NAMES);
    let chromium = chromium_bin(stored);
    require_bins(ffmpeg, chromium, stored)
}

/// The headless Chromium a still uses (`visual_test`): the same search and the same sentence a
/// video's does, without needing ffmpeg.
pub(crate) fn chromium_only(hub: &Hub) -> Result<PathBuf> {
    let stored = saved(hub)?;
    match chromium_bin(&stored) {
        Some(chromium) => Ok(chromium),
        None => bail!("{}", chromium_message(&stored)),
    }
}

pub(super) fn require_bins(ffmpeg: Option<PathBuf>, chromium: Option<PathBuf>, stored: &Stored) -> Result<Bins> {
    match (ffmpeg, chromium) {
        (Some(ffmpeg), Some(chromium)) => Ok(Bins { ffmpeg, chromium }),
        (None, Some(_)) => bail!("{}", ffmpeg_message(stored)),
        (Some(_), None) => bail!("{}", chromium_message(stored)),
        (None, None) => bail!(
            "ffmpeg and Chromium aren't installed: install ffmpeg with `brew install ffmpeg`, `apt install ffmpeg` or `winget install Gyan.FFmpeg` and Google Chrome or Chromium, or set their paths in Settings."
        ),
    }
}

fn ffmpeg_message(stored: &Stored) -> String {
    let configured = stored.ffmpeg.trim();
    if configured.is_empty() {
        "ffmpeg isn't installed: install it with `brew install ffmpeg`, `apt install ffmpeg` or `winget install Gyan.FFmpeg`, or set its path in Settings.".to_owned()
    } else {
        format!(
            "The ffmpeg set in Settings ({configured}) doesn't exist: install ffmpeg with `brew install ffmpeg`, `apt install ffmpeg` or `winget install Gyan.FFmpeg`, or set the right path."
        )
    }
}

fn chromium_message(stored: &Stored) -> String {
    let configured = stored.chromium.trim();
    if configured.is_empty() {
        "Chromium isn't installed: install Google Chrome or Chromium, or set its path in Settings.".to_owned()
    } else {
        format!(
            "The Chromium set in Settings ({configured}) doesn't exist: install Google Chrome or Chromium, or set the right path."
        )
    }
}
