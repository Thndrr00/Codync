//! Push via the Codync relay (it holds the APNs key; the host only holds opaque
//! per-device tickets the relay issued to the phone).
//!
//! Alerts cover completion, input requests, and failures;
//! none are sent while the phone app is connected (it's in the foreground).

use crate::LockExt;
use crate::hub::{BotStatus, Hub, Runtime};
use crate::remote::crypto;
use crate::store::BotConfig;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use x25519_dalek::StaticSecret;

/// Alert kinds (wire values double as the APNs category).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AlertKind {
    Done,
    NeedsInput,
    Failed,
    Paused,
}

impl AlertKind {
    /// The APNs category. An alert that carries an approval has its own, so only that one offers
    /// the Approve and Reject buttons: a question or a takeover has no option to answer.
    fn category(self, approval: bool) -> &'static str {
        match (self, approval) {
            (Self::Done, _) => "done",
            (Self::NeedsInput, true) => "needsInputApproval",
            (Self::NeedsInput, false) => "needsInput",
            (Self::Failed, _) => "failed",
            (Self::Paused, _) => "paused",
        }
    }
}

/// (bot id, kind) → last alert.
static LAST_SENT: LazyLock<Mutex<HashMap<(String, AlertKind), Instant>>> = LazyLock::new(Mutex::default);
/// Tickets the relay reported as dead (app uninstalled / token rotated); purged on the next push.
static GONE: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Seconds between the Unix epoch and Swift's `Date` reference date (2001-01-01).
const SWIFT_REFERENCE_EPOCH: f64 = 978_307_200.0;

fn relay_url(hub: &Hub) -> Option<String> {
    std::env::var("CODYNC_RELAY_URL").ok().or_else(|| hub.store.kv_get("relay_url")).filter(|u| !u.is_empty())
}

/// True when `key` was sent less than `min_gap` ago; otherwise records now.
fn throttled(key: (String, AlertKind), min_gap: Duration) -> bool {
    let mut last = LAST_SENT.locked();
    if last.get(&key).is_some_and(|t| t.elapsed() < min_gap) {
        return true;
    }
    last.insert(key, Instant::now());
    false
}

fn post(url: String, body: Value) {
    tokio::spawn(async move {
        match crate::http().post(&url).json(&body).timeout(Duration::from_secs(10)).send().await {
            Ok(r) if r.status().is_success() => {
                if let Some(notifications) = body["notifications"].as_array() {
                    match r.json::<Value>().await {
                        Ok(reply) => record_batch_results(notifications, &reply),
                        Err(error) => tracing::warn!(%error, "invalid relay batch response"),
                    }
                }
            }
            Ok(r) if r.status() == reqwest::StatusCode::GONE => {
                if let Some(t) = body["ticket"].as_str() {
                    GONE.locked().push(t.to_owned());
                }
            }
            Ok(r) => tracing::warn!(%url, status = %r.status(), "relay rejected push"),
            Err(error) => tracing::warn!(%url, %error, "relay unreachable"),
        }
    });
}

fn record_batch_results(notifications: &[Value], reply: &Value) {
    for result in reply["results"].as_array().into_iter().flatten() {
        let Some(index) = result["index"].as_u64().and_then(|index| usize::try_from(index).ok()) else { continue };
        let Some(ticket) = notifications.get(index).and_then(|item| item["ticket"].as_str()) else { continue };
        if result["status"] == 410 || result["superseded"] == true {
            GONE.locked().push(ticket.to_owned());
        } else if result["status"] != 200 {
            tracing::warn!(status = ?result["status"], "relay rejected a batched notification");
        }
    }
}

fn purge_dead_tickets(hub: &Hub) {
    for t in std::mem::take(&mut *GONE.locked()) {
        if let Err(error) = hub.store.remove_push_ticket(&t) {
            tracing::warn!(%error, "couldn't forget a dead push ticket");
        }
    }
}

/// The chat, its first two members (a group's avatar) and the speaker, just enough for the phone
/// to draw their faces even when its roster copy is older than the bot.
fn faces(hub: &Hub, bot: &BotConfig, from: Option<&str>) -> Vec<Value> {
    let face = |c: &BotConfig| {
        json!({"id": c.id, "kind": c.kind, "members": c.members, "name": c.name,
            "avatarColor": c.avatar_color, "avatarShape": c.avatar_shape})
    };
    let mut ids: Vec<&str> = bot.members.iter().take(2).map(String::as_str).collect();
    if let Some(from) = from.filter(|f| *f != bot.id && !ids.contains(f)) {
        ids.push(from);
    }
    std::iter::once(face(bot))
        .chain(ids.into_iter().filter_map(|id| hub.store.bot(id).ok().flatten()).map(|r| face(&r.config)))
        .collect()
}

/// `bot` is the chat the alert opens; `from` is the member bot speaking when that chat is a group.
pub fn notify(hub: &Hub, bot: &BotConfig, from: Option<&str>, title: &str, body: &str, kind: AlertKind) {
    notify_with(hub, bot, from, title, body, kind, None);
}

/// The same alert, carrying the pending approval a phone may answer from the notification itself
/// (`entryId` and the agent's real options). Only the kind that waits for input uses it.
pub fn notify_with(
    hub: &Hub,
    bot: &BotConfig,
    from: Option<&str>,
    title: &str,
    body: &str,
    kind: AlertKind,
    approval: Option<Value>,
) {
    purge_dead_tickets(hub);
    if bot.notify == Some(false) || bot.hidden || hub.phone_connected() {
        return;
    }
    // Rules, quiet hours, the digest and each device's own override decide before the relay
    // sees anything. The shared rules can already keep the alert from every device.
    let Some(settings) = notification_settings(hub) else { return };
    if crate::sync::notifications::delivery_for(
        &settings,
        None,
        &bot.id,
        kind,
        crate::sync::notifications::now_minute(&settings),
    )
    .is_none()
    {
        return;
    }
    // A new approval replaces the alert for the same chat: throttling it would leave the older card's
    // buttons on screen while the agent waits for the new one.
    if approval.is_none() && throttled((bot.id.clone(), kind), Duration::from_secs(5)) {
        return;
    }
    let Some(relay) = relay_url(hub) else { return };
    // The relay and APNs only see a generic line; the real one is sealed to each device (§6.7).
    let generic = match kind {
        AlertKind::NeedsInput => "A bot needs your response. Open Codync to review.",
        AlertKind::Done => "Your task is complete. Open Codync to read the result.",
        AlertKind::Failed => "A task could not finish. Open Codync to review the issue.",
        AlertKind::Paused => "A task paused before it was done. Open Codync to continue it.",
    };
    let subtitle = match kind {
        AlertKind::Done => "Task complete",
        AlertKind::NeedsInput => "Response needed",
        AlertKind::Failed => "Task failed",
        AlertKind::Paused => "Task paused",
    };
    let mut secret = json!({"title": crate::agent::acp::truncate(title, 80), "subtitle": subtitle,
        "body": crate::agent::acp::truncate(body, 400)});
    if let Some(from) = from.filter(|f| *f != bot.id) {
        secret["from"] = from.into();
    }
    secret["faces"] = faces(hub, bot, from).into();
    if let Some(approval) = approval {
        secret["approval"] = approval;
    }
    let secret = secret.to_string();
    let computer_id = hub.identity.computer_id();
    let mut notifications = Vec::new();
    let mut held = false;
    for t in hub.store.push_tickets() {
        if delivery(&settings, &t.device_key, &bot.id, kind) != crate::sync::notifications::Delivery::Push {
            held = true;
            continue;
        }
        let mut data = json!({"botId": bot.id, "computerId": computer_id, "ctx": t.ctx});
        if let Some(key) = t.push_key.as_deref().and_then(|k| crypto::unb64_n::<32>(k).ok()) {
            let eph = StaticSecret::from(crypto::random::<32>());
            match crypto::seal_push(&hub.identity.cid_raw(), &key, secret.as_bytes(), &eph) {
                Ok(sealed) => data["sealed"] = sealed.into(),
                Err(error) => tracing::warn!(error = format!("{error:#}"), "couldn't seal a notification"),
            }
        }
        notifications.push(json!({
            "ticket": t.ticket,
            "alert": {"title": "Codync", "body": generic},
            "mutableContent": true,
            "threadId": format!("{computer_id}:{}", bot.id),
            "category": kind.category(approval.is_some()),
            "data": data,
        }));
    }
    if held {
        crate::sync::notifications::queue_alert(hub, bot, from, title, body, kind);
    }
    if !notifications.is_empty() {
        post(format!("{relay}/push-batch"), json!({"notifications": notifications}));
    }
}

/// The current notification document, if it can be read; `None` means deliver nothing.
fn notification_settings(hub: &Hub) -> Option<crate::store::sync::NotificationSettings> {
    match hub.store.notification_settings() {
        Ok(settings) => Some(settings),
        Err(error) => {
            tracing::warn!(error = %error, "couldn't read notification rules; delivering this alert");
            None
        }
    }
}

/// What `device`'s delivery is now: the alert is judged against its own override.
fn delivery(
    settings: &crate::store::sync::NotificationSettings,
    device: &str,
    bot: &str,
    kind: AlertKind,
) -> crate::sync::notifications::Delivery {
    let minute = crate::sync::notifications::now_minute(settings);
    crate::sync::notifications::delivery_for(settings, Some(device), bot, kind, minute)
        .unwrap_or(crate::sync::notifications::Delivery::Silence)
}

/// One summary instead of the alerts held by quiet hours or the daily digest. It names
/// the bots and the count; the sealed payload holds the short lines. A device whose own
/// override silences it or turns the digest off is left out.
pub fn notify_digest(hub: &Hub, bot: &BotConfig, title: &str, body: &str, items: &[crate::store::sync::DigestItem]) {
    purge_dead_tickets(hub);
    if bot.notify == Some(false) || bot.hidden || hub.phone_connected() {
        return;
    }
    let Some(relay) = relay_url(hub) else { return };
    let settings = notification_settings(hub);
    let secret = json!({
        "title": crate::agent::acp::truncate(title, 80),
        "subtitle": "Summary",
        "body": crate::agent::acp::truncate(body, 400),
        "digest": items,
        "faces": faces(hub, bot, None),
    });
    let secret = secret.to_string();
    let computer_id = hub.identity.computer_id();
    let mut notifications = Vec::new();
    for t in hub.store.push_tickets() {
        if let Some(settings) = &settings
            && crate::sync::notifications::digest_skips(
                settings,
                &t.device_key,
                crate::sync::notifications::now_minute(settings),
            )
        {
            continue;
        }
        let mut data = json!({"botId": bot.id, "computerId": computer_id, "ctx": t.ctx, "digest": true});
        if let Some(key) = t.push_key.as_deref().and_then(|k| crypto::unb64_n::<32>(k).ok()) {
            let eph = StaticSecret::from(crypto::random::<32>());
            match crypto::seal_push(&hub.identity.cid_raw(), &key, secret.as_bytes(), &eph) {
                Ok(sealed) => data["sealed"] = sealed.into(),
                Err(error) => tracing::warn!(error = format!("{error:#}"), "couldn't seal a digest"),
            }
        }
        notifications.push(json!({
            "ticket": t.ticket,
            "alert": {"title": "Codync", "body": "Your bots have a summary. Open Codync to read it."},
            "mutableContent": true,
            "threadId": format!("{computer_id}:digest"),
            "category": "digest",
            "data": data,
        }));
    }
    if !notifications.is_empty() {
        post(format!("{relay}/push-batch"), json!({"notifications": notifications}));
    }
}

/// A routine starting or finishing updates the bot's Live Activity. The routine's name
/// stays off the wire: the card says a routine is running, not which one.
pub fn live_activity_routine(hub: &Hub, bot_id: &str, progress: Option<f64>, finished: bool) {
    purge_dead_tickets(hub);
    let Some(relay) = relay_url(hub) else { return };
    let tickets = if finished { hub.store.take_activity_tickets(bot_id) } else { hub.store.activity_tickets(bot_id) };
    if tickets.is_empty() {
        return;
    }
    let rt = hub.runtime(bot_id);
    #[allow(clippy::cast_precision_loss)]
    let started_at = rt.started_at.map(|ms| ms as f64 / 1000.0 - SWIFT_REFERENCE_EPOCH);
    let timestamp = crate::store::now_ms() / 1000;
    let activity = json!({
        "event": if finished { "end" } else { "update" },
        "timestamp": timestamp,
        "staleDate": timestamp + 15 * 60,
        "contentState": {
            "status": if finished { "idle" } else { "working" },
            "activity": "",
            "startedAt": started_at,
            "routine": true,
            "progress": progress,
        },
    });
    for ticket in tickets {
        post(format!("{relay}/push"), json!({"ticket": ticket, "liveActivity": activity}));
    }
}

/// Live Activities carry only status and dates. Task text stays in the encrypted channel.
pub fn live_activity_update(hub: &Hub, bot_id: &str, rt: &Runtime) {
    purge_dead_tickets(hub);
    let Some(relay) = relay_url(hub) else { return };
    let terminal = matches!(rt.status, BotStatus::Idle | BotStatus::Error);
    let tickets = if terminal { hub.store.take_activity_tickets(bot_id) } else { hub.store.activity_tickets(bot_id) };
    let activity = activity_payload(rt);
    for ticket in tickets {
        post(format!("{relay}/push"), json!({"ticket": ticket, "liveActivity": activity}));
    }
}

fn activity_payload(rt: &Runtime) -> Value {
    #[allow(clippy::cast_precision_loss)]
    let started_at = rt.started_at.map(|ms| ms as f64 / 1000.0 - SWIFT_REFERENCE_EPOCH);
    let terminal = matches!(rt.status, BotStatus::Idle | BotStatus::Error);
    // A routine only marks the card while its bot is live. An ended or unrelated task
    // never inherits a leftover step, and an out-of-range value is no step at all.
    let step =
        matches!(rt.status, BotStatus::Working | BotStatus::NeedsInput).then_some(rt.routine_step.as_ref()).flatten();
    let progress = step
        .map(crate::routines::RunStep::progress)
        .or_else(|| {
            matches!(rt.status, BotStatus::Working | BotStatus::NeedsInput).then_some(rt.routine_progress).flatten()
        })
        .filter(|p| (0.0..=1.0).contains(p));
    let timestamp = crate::store::now_ms() / 1000;
    json!({
        "event": if terminal { "end" } else { "update" },
        "timestamp": timestamp,
        "staleDate": timestamp + 15 * 60,
        "contentState": {"status": rt.status, "activity": "", "startedAt": started_at,
            "routine": progress.is_some(), "progress": progress,
            // Only the step's position, never its words: the relay refuses task text.
            "step": step.map(|s| s.index + 1), "steps": step.map(|s| s.total).filter(|t| *t > 0)},
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_alert_with_an_approval_offers_approve_and_reject() {
        assert_eq!(AlertKind::NeedsInput.category(true), "needsInputApproval");
        assert_eq!(AlertKind::NeedsInput.category(false), "needsInput");
        assert_eq!(AlertKind::Done.category(false), "done");
        assert_eq!(AlertKind::Failed.category(false), "failed");
        assert_eq!(AlertKind::Paused.category(false), "paused");
        assert_eq!(
            serde_json::to_string(&AlertKind::NeedsInput).unwrap(),
            "\"needsInput\"",
            "the wire value a question uses is unchanged"
        );
    }

    #[test]
    fn activity_failure_ends_with_error_and_never_includes_task_text() {
        let payload = activity_payload(&Runtime {
            status: BotStatus::Error,
            activity: "secret file".into(),
            ..Runtime::default()
        });
        assert_eq!(payload["event"], "end");
        assert_eq!(payload["contentState"]["status"], "error");
        assert_eq!(payload["contentState"]["activity"], "");
    }

    #[test]
    fn a_running_routine_keeps_its_step_bar_through_ordinary_updates() {
        let payload = activity_payload(&Runtime {
            status: BotStatus::Working,
            routine_progress: Some(0.55),
            ..Runtime::default()
        });
        assert_eq!(payload["contentState"]["routine"], true);
        assert_eq!(payload["contentState"]["progress"], 0.55);
        assert_eq!(payload["contentState"]["activity"], "");
    }

    #[test]
    fn an_ended_or_unrelated_task_never_reports_a_routine_step() {
        let ended =
            activity_payload(&Runtime { status: BotStatus::Idle, routine_progress: Some(1.0), ..Runtime::default() });
        assert_eq!(ended["event"], "end");
        assert_eq!(ended["contentState"]["routine"], false);
        assert!(ended["contentState"]["progress"].is_null());

        let unrelated =
            activity_payload(&Runtime { status: BotStatus::Working, routine_progress: None, ..Runtime::default() });
        assert_eq!(unrelated["contentState"]["routine"], false);
        assert!(unrelated["contentState"]["progress"].is_null());

        let out_of_range = activity_payload(&Runtime {
            status: BotStatus::Working,
            routine_progress: Some(1.4),
            ..Runtime::default()
        });
        assert_eq!(out_of_range["contentState"]["routine"], false);
    }

    #[test]
    fn waiting_for_input_stays_live_with_a_freshness_deadline() {
        let payload = activity_payload(&Runtime {
            status: BotStatus::NeedsInput,
            started_at: Some(978_307_201_000),
            ..Runtime::default()
        });
        assert_eq!(payload["event"], "update");
        assert_eq!(payload["contentState"]["startedAt"], 1.0);
        assert_eq!(payload["staleDate"].as_i64().unwrap() - payload["timestamp"].as_i64().unwrap(), 900);
    }
}
