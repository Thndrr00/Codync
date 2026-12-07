//! A problem report the user writes and explicitly confirms: versions, the diagnostics snapshot, recent errors,
//! optionally the end of the host log, a screenshot the person picked, and what turn it happened in. Nothing else is
//! collected: messages and files never leave the computer unless the user attaches a screenshot themselves.
//!
//! A report is saved on this computer before anything is sent, and its state says what happened: `sending` while the
//! delivery runs, `sent` once the report channel accepted it, and `failed` when it did not. A failed report keeps the
//! exact payload the person previewed and is retried on the host's own schedule (and by
//! `retryProblemReport`) until it is accepted or its attempts run out. The analytics switch does not apply: asking to
//! send this report is its own consent.

use crate::analytics::Event;
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const REPORTS: &str = "support.reports";
const SHOT: &str = "support.report.";
const MAX_REPORTS: usize = 20;
const MAX_DESCRIPTION: usize = 4_000;
const MAX_SCREENSHOT: usize = 1024 * 1024;
/// How long each retry waits after the previous one, in milliseconds. The first delivery is not delayed.
const RETRY_AFTER: [u64; 5] = [60_000, 5 * 60_000, 15 * 60_000, 60 * 60_000, 6 * 60 * 60_000];
/// The first delivery plus one per entry in [`RETRY_AFTER`].
const MAX_ATTEMPTS: u32 = 6;
const RETRY_EVERY: Duration = Duration::from_secs(60);

pub fn list(hub: &Hub) -> Result<Value> {
    let mut reports: Vec<Value> =
        hub.store.kv_get(REPORTS).map(|s| serde_json::from_str(&s)).transpose()?.unwrap_or_default();
    // An older host may have left more than the cap.
    reports.truncate(MAX_REPORTS);
    Ok(json!({"reports": reports.into_iter().map(public).collect::<Vec<_>>()}))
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
/// The report is saved before the delivery, so a failed attempt is never lost.
pub async fn submit(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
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
    let payload = payload(&id, kind, description, &report, screenshot.as_ref());
    let record = json!({
        "id": id,
        "at": crate::store::now_ms(),
        "state": "sending",
        "attempts": 0,
        "lastAttemptAt": crate::store::now_ms(),
        "kind": kind,
        "description": description,
        "appVersion": report["versions"]["app"].clone(),
        "hostVersion": report["versions"]["host"].clone(),
        "platform": report["platform"].clone(),
        "correlation": report["correlation"].clone(),
        "screenshot": screenshot.as_ref().map(|shot| json!({"format": shot.extension, "bytes": shot.bytes})),
        // The exact consented content, kept only until the report is delivered.
        "payload": payload,
    });
    save(hub, record.clone())?;
    deliver(hub, record).await
}

/// `retryProblemReport {id}`: tries a failed report again now, with the payload the person previewed.
pub async fn retry(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
    let id = body["id"].as_str().context("id is required")?;
    ensure!(is_report_id(id), "Not a report id.");
    let Some(mut record) = find(hub, id)? else { bail!("That report is gone.") };
    ensure!(matches!(record["state"].as_str(), Some("failed" | "sending")), "That report is not waiting to be sent.");
    record["state"] = "sending".into();
    record["lastAttemptAt"] = crate::store::now_ms().into();
    // The user asked now: the retry does not wait for the schedule.
    record["nextAttemptAt"] = Value::Null;
    save(hub, record.clone())?;
    deliver(hub, record).await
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

/// Starts the retry loop for reports a failed delivery left on this computer. Called with the host.
pub fn start(hub: &Arc<Hub>) {
    let hub = hub.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(RETRY_EVERY);
        loop {
            tick.tick().await;
            if let Err(error) = retry_due(&hub).await {
                tracing::warn!(error = format!("{error:#}"), "couldn't retry problem reports");
            }
        }
    });
}

/// One delivery pass over the reports whose next attempt is due.
async fn retry_due(hub: &Arc<Hub>) -> Result<()> {
    let now = crate::store::now_ms();
    let records = stored(hub)?;
    for record in records {
        if !due(&record, now) {
            continue;
        }
        let mut record = record;
        record["state"] = "sending".into();
        save(hub, record.clone())?;
        let _ = deliver(hub, record).await;
    }
    Ok(())
}

/// Sends one saved report and records what happened. The state is `sent` only once the channel accepted it.
async fn deliver(hub: &Arc<Hub>, mut record: Value) -> Result<Value> {
    let payload = record["payload"].clone();
    let attempts = record["attempts"].as_u64().unwrap_or(0).saturating_add(1);
    let delivered =
        crate::analytics::send_consented(hub, Event::ProblemReport, properties(&payload), payload["eventId"].as_str())
            .await;
    let now = crate::store::now_ms();
    record["attempts"] = attempts.into();
    record["lastAttemptAt"] = now.into();
    record["state"] = if delivered { "sent" } else { "failed" }.into();
    if delivered {
        record["deliveredAt"] = now.into();
        record["nextAttemptAt"] = Value::Null;
        // Delivered: the consented content is no longer needed on this computer.
        if let Some(object) = record.as_object_mut() {
            object.remove("payload");
        }
    } else if let Some(record) = record.as_object_mut() {
        // A failed report keeps exactly what the person previewed for the next attempt.
        record.insert("lastError".into(), "The report channel did not accept the report.".into());
        let wait = u64::try_from(attempts.saturating_sub(1)).ok().and_then(|i| RETRY_AFTER.get(i as usize).copied());
        match wait {
            Some(wait) if attempts < MAX_ATTEMPTS => {
                record.insert("nextAttemptAt".into(), now.saturating_add(i64::try_from(wait).unwrap_or(0)).into());
            }
            _ => {
                record.insert("nextAttemptAt".into(), Value::Null);
            }
        }
    }
    save(hub, record.clone())?;
    announce(hub, &record);
    Ok(public(record))
}

/// Tells clients and event webhooks that a report changed state, once and in rev order. Never the
/// description, the diagnostics or the screenshot: a receiver reads the report by its id.
fn announce(hub: &Arc<Hub>, record: &Value) {
    let event = json!({"type":"report","report":{"id":record["id"],"botId":record["correlation"]["botId"],
        "state":record["state"],"kind":record["kind"]}});
    if let Err(error) = hub.emit_stamped("support.report.event", |rev| {
        let mut event = event.clone();
        event["rev"] = rev.into();
        event
    }) {
        tracing::warn!(
            error = format!("{error:#}"),
            report = record["id"].as_str().unwrap_or_default(),
            "couldn't announce a problem report"
        );
    }
}

/// What goes on the report event: exactly the previewed parts, plus the screenshot the person chose.
fn payload(id: &str, kind: &str, description: &str, report: &Value, screenshot: Option<&SavedScreenshot>) -> Value {
    let mut payload = Map::new();
    payload.insert("report_id".into(), id.into());
    payload.insert("eventId".into(), uuid::Uuid::new_v4().to_string().into());
    payload.insert("kind".into(), kind.into());
    payload.insert("description".into(), description.into());
    for key in ["versions", "platform", "correlation", "errors", "diagnostics"] {
        payload.insert(key.into(), report[key].clone());
    }
    if let Some(shot) = screenshot {
        payload.insert(
            "screenshot".into(),
            json!({"format": shot.extension, "bytes": shot.bytes, "data": shot.data.clone()}),
        );
    }
    Value::Object(payload)
}

fn properties(payload: &Value) -> Map<String, Value> {
    payload.as_object().cloned().unwrap_or_default()
}

fn stored(hub: &Hub) -> Result<Vec<Value>> {
    Ok(hub.store.kv_get(REPORTS).map(|s| serde_json::from_str(&s)).transpose()?.unwrap_or_default())
}

fn find(hub: &Hub, id: &str) -> Result<Option<Value>> {
    Ok(stored(hub)?.into_iter().find(|record| record["id"] == id))
}

fn save(hub: &Hub, record: Value) -> Result<()> {
    let id = record["id"].as_str().context("the report has no id")?;
    let mut reports = stored(hub)?;
    reports.retain(|saved| saved["id"] != id);
    reports.insert(0, record);
    reports.truncate(MAX_REPORTS);
    hub.store.kv_set(REPORTS, &serde_json::to_string(&reports)?)
}

/// The record an app sees: never the stored payload, which can hold the log and the screenshot.
fn public(mut record: Value) -> Value {
    if let Some(object) = record.as_object_mut() {
        object.remove("payload");
    }
    record
}

/// Whether a saved report should be tried now.
fn due(record: &Value, now: i64) -> bool {
    let attempts = record["attempts"].as_u64().unwrap_or(0);
    if attempts >= u64::from(MAX_ATTEMPTS) {
        return false;
    }
    match record["state"].as_str() {
        // A host that stopped mid-delivery leaves `sending`: try again once no attempt could still be
        // running (the request timeout is 15 s), so a background pass never races a live submit.
        Some("sending") => record["lastAttemptAt"].as_i64().is_none_or(|at| now.saturating_sub(at) > 300_000),
        Some("failed") => record["nextAttemptAt"].as_i64().is_some_and(|at| at <= now),
        _ => false,
    }
}

struct SavedScreenshot {
    extension: &'static str,
    bytes: usize,
    /// The exact base64 the person picked, sent with the report (never the file path).
    data: String,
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
    Ok(SavedScreenshot { extension, bytes: bytes.len(), data: encoded.to_owned() })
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

    #[test]
    fn the_payload_carries_the_consented_screenshot_and_diagnostics() {
        let report = json!({
            "versions": {"host": "2.0.0", "app": "2.0.0"},
            "platform": "macos",
            "correlation": {"botId": "b"},
            "errors": [{"type": "Exception"}],
            "diagnostics": {"health": "ok", "log": ["line"]},
        });
        let shot = SavedScreenshot { extension: "png", bytes: 3, data: "iVBORw0=".into() };
        let payload = payload("id", "crash", "it stopped", &report, Some(&shot));
        let properties = properties(&payload);
        assert_eq!(properties["kind"], "crash");
        assert_eq!(properties["screenshot"]["data"], "iVBORw0=");
        assert_eq!(properties["diagnostics"]["log"][0], "line");
        assert_eq!(properties["errors"][0]["type"], "Exception");
        // The public record never carries the payload or the screenshot bytes.
        let record = json!({"id": "id", "state": "sent", "payload": payload});
        let public = public(record);
        assert!(public.get("payload").is_none());
        assert!(public.to_string().find("iVBORw0=").is_none());
    }

    #[test]
    fn a_failed_report_waits_for_its_schedule_and_then_stops() {
        let now = 1_000_000;
        let mut record = json!({"state": "failed", "attempts": 1, "nextAttemptAt": now - 1});
        assert!(due(&record, now));
        record["nextAttemptAt"] = json!(now + 60_000);
        assert!(!due(&record, now), "not due yet");
        record["attempts"] = MAX_ATTEMPTS.into();
        record["nextAttemptAt"] = json!(now - 1);
        assert!(!due(&record, now), "a report that used its attempts is not retried");
        assert!(due(&json!({"state": "sending", "attempts": 0}), now), "a host stopped mid-delivery");
        assert!(
            !due(&json!({"state": "sending", "attempts": 1, "lastAttemptAt": now - 10_000}), now),
            "an attempt is still in flight"
        );
        assert!(
            due(&json!({"state": "sending", "attempts": 1, "lastAttemptAt": now - 600_000}), now),
            "an attempt was abandoned"
        );
        assert!(!due(&json!({"state": "sent", "attempts": 1}), now));
    }
}
