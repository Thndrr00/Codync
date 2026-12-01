//! A problem report the user writes and explicitly confirms: versions, the diagnostics snapshot, recent errors,
//! optionally the end of the host log and a screenshot, and what turn it happened in. Nothing else is collected:
//! messages and files never leave the computer unless the user attaches a screenshot themselves.
//!
//! The report is kept on this computer (the newest 20) and sent as one `problem_report` event, so the user can see
//! in the app that it was handed over. The analytics switch does not apply: asking to send this report is its own
//! consent.

use crate::LockExt;
use crate::analytics::Event;
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value, json};
use std::path::PathBuf;

const REPORTS: &str = "support.reports";
const SHOT: &str = "support.report.";
const MAX_REPORTS: usize = 20;
const MAX_DESCRIPTION: usize = 4_000;
const MAX_SCREENSHOT: usize = 1024 * 1024;

pub fn list(hub: &Hub) -> Result<Value> {
    let mut reports: Vec<Value> =
        hub.store.kv_get(REPORTS).map(|s| serde_json::from_str(&s)).transpose()?.unwrap_or_default();
    // An older host may have left more than the cap.
    reports.truncate(MAX_REPORTS);
    Ok(json!({"reports": reports}))
}

/// What the report will contain, built exactly as [`submit`] builds it. The app shows this before asking for
/// confirmation; `includeLog` and `includeErrors` decide whether those sections are part of it.
pub fn preview(hub: &Hub, body: &Value) -> Result<Value> {
    let include_log = body["includeLog"].as_bool().unwrap_or(false);
    let include_errors = body["includeErrors"].as_bool().unwrap_or(true);
    let correlation = correlation(hub, body)?;
    let mut diagnostics = crate::diagnostics::snapshot(hub)?;
    if !include_log && let Some(object) = diagnostics.as_object_mut() {
        object.remove("log");
    }
    let errors = if include_errors { crate::analytics::errors::recent() } else { Vec::new() };
    Ok(json!({
        "versions": {"host": env!("CARGO_PKG_VERSION"), "app": body["appVersion"].as_str().unwrap_or("")},
        "platform": platform(body),
        "correlation": correlation,
        "diagnostics": diagnostics,
        "errors": errors,
    }))
}

/// `submitProblemReport`: the user confirmed the preview. `consent` must be true; a report without it is refused.
pub fn submit(hub: &Hub, body: &Value) -> Result<Value> {
    ensure!(body["consent"].as_bool() == Some(true), "Confirm that this report may be sent.");
    let description = body["description"].as_str().unwrap_or_default().trim();
    ensure!(
        description.chars().count() <= MAX_DESCRIPTION,
        "A problem description is at most {MAX_DESCRIPTION} characters."
    );
    ensure!(!description.contains('\0'), "A problem description cannot contain a NUL character.");
    let kind = match body["kind"].as_str().unwrap_or("problem") {
        "problem" => "problem",
        "crash" => "crash",
        _ => bail!("A report is a problem or a crash."),
    };
    ensure!(kind == "crash" || description.chars().count() >= 3, "Describe what went wrong.");

    let id = uuid::Uuid::new_v4().to_string();
    let report = preview(hub, body)?;
    let screenshot = body["screenshot"].as_str().map(|value| save_screenshot(hub, &id, value)).transpose()?;
    let correlation = report["correlation"].clone();
    let diagnostics = report["diagnostics"].clone();
    let errors = report["errors"].clone();
    let versions = report["versions"].clone();
    let platform = report["platform"].clone();

    let mut properties = Map::new();
    properties.insert("report_id".into(), id.clone().into());
    properties.insert("kind".into(), kind.into());
    properties.insert("description".into(), description.into());
    properties.insert("versions".into(), versions.clone());
    properties.insert("platform".into(), platform.clone());
    properties.insert("correlation".into(), correlation.clone());
    properties.insert("errors".into(), errors.clone());
    if let Some(log) = diagnostics.get("log") {
        properties.insert("log".into(), log.clone());
    }
    if let Some(shot) = &screenshot {
        properties.insert("screenshot".into(), json!({"format": shot.extension, "bytes": shot.bytes}));
    }
    crate::analytics::capture_consented(hub, Event::ProblemReport, properties);

    let record = json!({
        "id": id,
        "at": crate::store::now_ms(),
        "state": "sent",
        "kind": kind,
        "description": description,
        "appVersion": versions["app"],
        "hostVersion": versions["host"],
        "platform": platform,
        "correlation": correlation,
        "screenshot": screenshot.as_ref().map(|shot| json!({"format": shot.extension, "bytes": shot.bytes})),
    });
    let mut reports = list(hub)?["reports"].as_array().cloned().unwrap_or_default();
    reports.insert(0, record.clone());
    reports.truncate(MAX_REPORTS);
    hub.store.kv_set(REPORTS, &serde_json::to_string(&reports)?)?;
    Ok(json!({"report": record}))
}

/// The screenshot of a report, for the app's own status view. Local callers only: it never crosses the channel.
pub fn screenshot(hub: &Hub, body: &Value) -> Result<Value> {
    let id = body["id"].as_str().context("id is required")?;
    ensure!(is_report_id(id), "Not a report id.");
    let Some(value) = hub.store.kv_get(&format!("{SHOT}{id}.screenshot")) else {
        bail!("That report has no screenshot.");
    };
    let saved: Value = serde_json::from_str(&value)?;
    let bytes = std::fs::read(saved["path"].as_str().context("the screenshot path is missing")?)?;
    Ok(json!({
        "format": saved["format"],
        "data": STANDARD.encode(bytes),
    }))
}

struct SavedScreenshot {
    extension: &'static str,
    bytes: usize,
}

fn save_screenshot(hub: &Hub, id: &str, value: &str) -> Result<SavedScreenshot> {
    // A data URL from a browser's file picker is accepted; the bytes are what is checked.
    let encoded = value.rsplit(',').next().unwrap_or(value);
    let bytes = STANDARD.decode(encoded).context("The screenshot is not valid base64.")?;
    ensure!(!bytes.is_empty() && bytes.len() <= MAX_SCREENSHOT, "A screenshot is at most 1 MB.");
    let extension = image_extension(&bytes).context("Attach a PNG, JPEG or WebP screenshot.")?;
    let folder = crate::service::data_dir().join("support");
    std::fs::create_dir_all(&folder).context("Couldn't create the support folder.")?;
    let path: PathBuf = folder.join(format!("{id}.{extension}"));
    std::fs::write(&path, &bytes).context("Couldn't save the screenshot.")?;
    hub.store.kv_set(
        &format!("{SHOT}{id}.screenshot"),
        &json!({"path": path.to_string_lossy(), "format": extension}).to_string(),
    )?;
    Ok(SavedScreenshot { extension, bytes: bytes.len() })
}

fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some("png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("webp")
    } else {
        None
    }
}

fn platform(body: &Value) -> &'static str {
    match body["platform"].as_str().unwrap_or("") {
        "ios" => "ios",
        "android" => "android",
        "macos" => "macos",
        "linux" => "linux",
        "windows" => "windows",
        _ => "other",
    }
}

/// Which bot, turn and entry the report is about, when the app knows. Only identifiers and categories, never text.
fn correlation(hub: &Hub, body: &Value) -> Result<Value> {
    let mut correlation = Map::new();
    if let Some(bot) = body["botId"].as_str().filter(|b| !b.is_empty()) {
        correlation.insert("botId".into(), bot.into());
        if let Some(record) = hub.store.bot(bot)? {
            correlation.insert("agent".into(), record.config.backend.clone().into());
        }
    }
    if let Some(entry_id) = body["entryId"].as_str().filter(|e| !e.is_empty()) {
        if let Some(entry) = hub.store.entry(entry_id) {
            if correlation.get("botId").is_some_and(|b| b != &entry.bot_id) {
                bail!("That message belongs to another bot.");
            }
            correlation.insert("botId".into(), entry.bot_id.clone().into());
            correlation.insert("entryId".into(), entry.id.clone().into());
            correlation.insert("entryKind".into(), entry.kind.clone().into());
            correlation.insert("turn".into(), entry.turn.into());
            correlation.insert("entryState".into(), entry.data["status"].clone());
        }
    }
    correlation.insert("sessionId".into(), crate::analytics::session_id(hub).into());
    Ok(Value::Object(correlation))
}

fn is_report_id(id: &str) -> bool {
    id.len() == 36 && uuid::Uuid::parse_str(id).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screenshot_is_png_jpeg_or_webp_and_nothing_else() {
        assert_eq!(image_extension(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]), Some("png"));
        assert_eq!(image_extension(&[0xff, 0xd8, 0xff, 0xe0]), Some("jpg"));
        assert_eq!(image_extension(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(image_extension(b"GIF89a"), None);
        assert_eq!(image_extension(b"<svg></svg>"), None);
    }

    #[test]
    fn a_report_is_problem_or_crash_and_a_problem_needs_words() {
        assert!(MAX_DESCRIPTION >= 500);
        assert_eq!(platform(&json!({"platform": "ios"})), "ios");
        assert_eq!(platform(&json!({"platform": "plan9"})), "other");
        assert!(is_report_id(&uuid::Uuid::new_v4().to_string()));
        assert!(!is_report_id("not-a-report"));
    }
}
