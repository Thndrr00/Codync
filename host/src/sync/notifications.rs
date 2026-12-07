//! Notification rules, quiet hours and the daily digest. Push asks [`delivery_for`]
//! before it seals anything; while a digest or quiet window is on, the alert is kept
//! instead and [`digest_loop`] sends one summary when it is due.
//!
//! The rules live on the computer so every client edits the same list and a phone that
//! is asleep still respects them.

use crate::hub::Hub;
use crate::remote::push::AlertKind;
use crate::store::sync::{DigestItem, NotificationRule, NotificationSettings};
use chrono::{Datelike, Timelike};
use serde_json::json;
use std::time::Duration;

/// The local time where the person is, as (minutes from midnight, day number).
fn local_now(settings: &NotificationSettings) -> (u32, i32) {
    if !settings.timezone.is_empty()
        && let Ok(zone) = settings.timezone.parse::<chrono_tz::Tz>()
    {
        let now = chrono::Utc::now().with_timezone(&zone);
        return (now.hour() * 60 + now.minute(), now.ordinal() as i32);
    }
    let now = chrono::Local::now();
    (now.hour() * 60 + now.minute(), now.ordinal() as i32)
}

/// Whether `minute` is inside a quiet window. Equal ends mean the window is off.
pub fn in_window(start: u32, end: u32, minute: u32) -> bool {
    if start == end {
        return false;
    }
    if start < end { minute >= start && minute < end } else { minute >= start || minute < end }
}

/// How specific a rule is; the first match wins.
fn specificity(rule: &NotificationRule, bot: &str, event: &str) -> Option<u8> {
    let bot_matches = rule.bot_id.as_deref().is_none_or(|id| id == bot);
    let event_matches = rule.event == "all" || rule.event == event;
    if !bot_matches || !event_matches {
        return None;
    }
    Some(match (rule.bot_id.is_some(), rule.event != "all") {
        (true, true) => 0,
        (true, false) => 1,
        (false, true) => 2,
        (false, false) => 3,
    })
}

fn matching_rule<'a>(settings: &'a NotificationSettings, bot: &str, event: &str) -> Option<&'a NotificationRule> {
    settings
        .rules
        .iter()
        .filter(|rule| rule.enabled)
        .filter_map(|rule| specificity(rule, bot, event).map(|rank| (rank, rule)))
        .min_by_key(|(rank, _)| *rank)
        .map(|(_, rule)| rule)
}

fn event_name(kind: AlertKind) -> &'static str {
    match kind {
        AlertKind::Done => "done",
        AlertKind::NeedsInput => "needsInput",
        AlertKind::Failed => "failed",
        AlertKind::Paused => "paused",
    }
}

fn window_for(rule: Option<&NotificationRule>, settings: &NotificationSettings) -> Option<(u32, u32)> {
    match (rule.and_then(|r| r.quiet_start), rule.and_then(|r| r.quiet_end)) {
        (Some(start), Some(end)) => Some((start, end)),
        _ => settings.quiet_start.zip(settings.quiet_end),
    }
}

/// The quiet window for one device: its own window wins, then a matching rule's, then
/// the shared one.
fn device_window(
    settings: &NotificationSettings,
    device: Option<&str>,
    rule: Option<&NotificationRule>,
) -> Option<(u32, u32)> {
    if let Some(device) = device
        && let Some(override_rule) = settings.device_rule(device)
        && let (Some(start), Some(end)) = (override_rule.quiet_start, override_rule.quiet_end)
    {
        return Some((start, end));
    }
    window_for(rule, settings)
}

/// A device's channel: `off`/`inApp` from its override, else the matched rule's channel.
fn device_channel<'a>(
    settings: &'a NotificationSettings,
    device: Option<&str>,
    rule: Option<&'a NotificationRule>,
) -> &'a str {
    if let Some(device) = device
        && let Some(override_rule) = settings.device_rule(device)
        && !override_rule.channel.is_empty()
    {
        return override_rule.channel.as_str();
    }
    rule.map_or("push", |rule| rule.channel.as_str())
}

fn queue(hub: &Hub, bot: &crate::store::BotConfig, from: Option<&str>, title: &str, body: &str, kind: AlertKind) {
    let item = DigestItem {
        bot_id: bot.id.clone(),
        bot_name: bot.name.clone(),
        kind: event_name(kind).into(),
        title: title.chars().take(160).collect(),
        body: body.chars().take(400).collect(),
        from: from.map(str::to_owned),
        at: crate::store::now_ms(),
    };
    if let Err(error) = hub.store.queue_digest(item) {
        tracing::warn!(error = %error, "couldn't add an alert to the notification digest");
    }
}

/// How one alert reaches a device that the shared rules say may receive it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// Send it now as its own notification.
    Push,
    /// Keep it in the digest; the loop sends one summary later.
    Held,
    /// The device's own override turns it off entirely, or keeps it in its app.
    Silence,
}

/// What the shared rules and `device`'s own override say happens to `kind` right now.
/// `None` means the alert's own rule keeps it out of every system notification (its
/// bot's rule is off or in-app); `device`'s channel can still silence or hold it.
///
/// The digest is one summary the host sends to every device, so only the shared setting
/// holds alerts; a device's own `digest: off` just leaves it out of that summary.
pub fn delivery_for(
    settings: &NotificationSettings,
    device: Option<&str>,
    bot: &str,
    kind: AlertKind,
    minute: u32,
) -> Option<Delivery> {
    let event = event_name(kind);
    let rule = matching_rule(settings, bot, event);
    if rule.is_some_and(|rule| matches!(rule.channel.as_str(), "off" | "inApp")) {
        return None;
    }
    match device_channel(settings, device, rule) {
        "off" | "inApp" => return Some(Delivery::Silence),
        _ => {}
    }
    let quiet = device_window(settings, device, rule).is_some_and(|(start, end)| in_window(start, end, minute));
    if quiet || settings.digest == "daily" {
        return Some(Delivery::Held);
    }
    Some(Delivery::Push)
}

/// Whether a digest summary should skip `device`: its override silences it, turns the
/// summary off, or holds it in its own quiet window right now.
pub fn digest_skips(settings: &NotificationSettings, device: &str, minute: u32) -> bool {
    let Some(rule) = settings.device_rule(device) else { return false };
    if matches!(rule.channel.as_str(), "off" | "inApp") || rule.digest == "off" {
        return true;
    }
    matches!((rule.quiet_start, rule.quiet_end), (Some(start), Some(end)) if in_window(start, end, minute))
}

/// The local minute of `settings`'s zone, for `delivery_for`.
pub fn now_minute(settings: &NotificationSettings) -> u32 {
    local_now(settings).0
}

/// Adds this alert to the digest for the devices that hold it.
pub fn queue_alert(
    hub: &Hub,
    bot: &crate::store::BotConfig,
    from: Option<&str>,
    title: &str,
    body: &str,
    kind: AlertKind,
) {
    queue(hub, bot, from, title, body, kind);
}

/// The summary a digest push carries. Titles name the bot; message text stays out of the
/// lock screen, as every push body does.
pub fn digest_summary(items: &[DigestItem]) -> (String, String) {
    let mut unique: Vec<&str> = Vec::new();
    for item in items {
        if !unique.contains(&item.bot_name.as_str()) {
            unique.push(item.bot_name.as_str());
        }
    }
    unique.truncate(3);
    let title = if unique.len() == 1 {
        format!("{} · {} updates", unique[0], items.len())
    } else {
        format!("{} updates from your bots", items.len())
    };
    let latest = items.iter().rev().take(3).map(|item| {
        if item.body.is_empty() { format!("{}: {}", item.bot_name, item.title) } else { item.body.clone() }
    });
    (title, latest.collect::<Vec<_>>().join(" · "))
}

/// Whether this held alert's own rule keeps it back at `minute`.
fn held_by_rule(settings: &NotificationSettings, item: &DigestItem, minute: u32) -> bool {
    let rule = matching_rule(settings, &item.bot_id, &item.kind);
    window_for(rule, settings).is_some_and(|(start, end)| in_window(start, end, minute))
}

fn digest_due(hub: &Hub, items: &[DigestItem]) -> bool {
    let settings = match hub.store.notification_settings() {
        Ok(settings) => settings,
        Err(_) => return false,
    };
    let (minute, day) = local_now(&settings);
    // A rule's own window holds its alerts as long as the global one does. A device's own
    // window only decides whether that device is skipped, not whether the summary waits.
    if items.iter().any(|item| held_by_rule(&settings, item, minute)) {
        return false;
    }
    if items.len() >= crate::store::sync::MAX_DIGEST_ITEMS {
        return true;
    }
    if settings.digest == "daily" {
        let sent = hub.store.kv_get("sync.digest.lastDay").and_then(|day| day.parse::<i32>().ok());
        return sent != Some(day) && minute >= settings.digest_hour * 60;
    }
    true
}

/// Sends the held alerts when their window allows, once a minute.
pub async fn digest_loop(hub: std::sync::Arc<Hub>) {
    let mut tick = tokio::time::interval(Duration::from_secs(60));
    loop {
        tick.tick().await;
        flush_if_due(&hub);
    }
}

/// Public for the API's "send now" action and the timer.
pub fn flush_if_due(hub: &Hub) -> bool {
    let items = match hub.store.peek_digest() {
        Ok(items) if !items.is_empty() => items,
        _ => return false,
    };
    if !digest_due(hub, &items) {
        return false;
    }
    let taken = match hub.store.take_digest() {
        Ok(items) => items,
        Err(error) => {
            tracing::warn!(error = %error, "couldn't take the notification digest");
            return false;
        }
    };
    if let Ok(settings) = hub.store.notification_settings() {
        let (_, day) = local_now(&settings);
        if let Err(error) = hub.store.kv_set("sync.digest.lastDay", &day.to_string()) {
            tracing::warn!(error = %error, "couldn't record the digest day");
        }
    }
    if let Some(first) = taken.first()
        && let Ok(Some(row)) = hub.store.bot(&first.bot_id)
    {
        let (title, body) = digest_summary(&taken);
        crate::remote::push::notify_digest(hub, &row.config, &title, &body, &taken);
        // A desktop or terminal that is connected sees the same summary without a relay.
        let _ = hub.events.send(json!({
            "type": "notificationDigest",
            "title": title,
            "body": body,
            "botId": first.bot_id.clone(),
            "count": taken.len(),
        }));
        return true;
    }
    false
}

/// What the settings sheet shows: the saved rules plus the digest's pending alerts.
pub fn view(hub: &Hub) -> serde_json::Value {
    let settings = hub.store.notification_settings().unwrap_or_default();
    let pending = hub.store.peek_digest().unwrap_or_default();
    json!({
        "settings": settings,
        "pending": pending,
        "nextDigest": if settings.digest == "daily" { json!({"hour": settings.digest_hour, "timezone": settings.timezone}) } else { json!(null) },
        // The devices an alert can reach, so the sheet names each override's target even
        // before one is saved; an override for a device no longer paired still lists.
        "devices": devices(hub),
    })
}

/// Every device with a push ticket, plus any that only carry an override: the key push
/// and Live Activity tickets bind to, and the name to show.
fn devices(hub: &Hub) -> Vec<serde_json::Value> {
    let mut devices: Vec<serde_json::Value> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut push = |key: &str, name: &str| {
        if seen.iter().any(|seen| seen == key) {
            return;
        }
        seen.push(key.to_owned());
        devices.push(json!({"key": key, "name": name}));
    };
    // A device's override may outlive its push ticket (its app was uninstalled).
    for t in hub.store.push_tickets() {
        let row = hub.store.device(&t.device_key);
        let name = row.as_ref().map_or("This computer", |d| d.name.as_str());
        push(&t.device_key, name);
    }
    if let Ok(settings) = hub.store.notification_settings() {
        for rule in &settings.device_rules {
            push(&rule.device, if rule.name.is_empty() { &rule.device } else { &rule.name });
        }
    }
    devices
}

/// `setDeviceNotificationRule {device, name?, channel?, quietStart?, quietEnd?, digest?}`:
/// saves one device's override into the shared document. Empty `channel`/`digest` keep the
/// shared value; both quiet ends null use the shared window. A missing name keeps the last.
pub fn set_device_rule(hub: &Hub, device: &str, body: &serde_json::Value) -> anyhow::Result<serde_json::Value> {
    anyhow::ensure!(!device.is_empty(), "device is required");
    let mut settings = hub.store.notification_settings()?;
    let existing = settings.device_rule(device).cloned().unwrap_or_default();
    let mut rule = crate::store::sync::DeviceRuleOverride {
        device: device.to_owned(),
        name: body["name"].as_str().unwrap_or(&existing.name).to_owned(),
        channel: body["channel"].as_str().unwrap_or(&existing.channel).to_owned(),
        quiet_start: existing.quiet_start,
        quiet_end: existing.quiet_end,
        digest: body["digest"].as_str().unwrap_or(&existing.digest).to_owned(),
    };
    for (key, target) in [("quietStart", &mut rule.quiet_start), ("quietEnd", &mut rule.quiet_end)] {
        match body.get(key) {
            None => {}
            Some(serde_json::Value::Null) => *target = None,
            Some(value) => {
                let minutes = value.as_u64().ok_or_else(|| anyhow::anyhow!("{key} must be minutes from midnight"))?;
                *target = Some(u32::try_from(minutes).map_err(|_| anyhow::anyhow!("{key} is too large"))?);
            }
        }
    }
    settings.device_rules.retain(|saved| saved.device != device);
    settings.device_rules.push(rule);
    hub.store.save_notification_settings(&settings)?;
    Ok(view(hub))
}

/// `clearDeviceNotificationRule {device}`: forgets a device's override; it follows the
/// shared rules again.
pub fn clear_device_rule(hub: &Hub, device: &str) -> anyhow::Result<serde_json::Value> {
    let mut settings = hub.store.notification_settings()?;
    settings.device_rules.retain(|saved| saved.device != device);
    hub.store.save_notification_settings(&settings)?;
    Ok(view(hub))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_windows_wrap_midnight_and_equal_ends_turn_them_off() {
        assert!(in_window(22 * 60, 8 * 60, 23 * 60));
        assert!(in_window(22 * 60, 8 * 60, 7 * 60 + 59));
        assert!(!in_window(22 * 60, 8 * 60, 8 * 60));
        assert!(!in_window(22 * 60, 8 * 60, 21 * 60));
        assert!(!in_window(9 * 60, 9 * 60, 9 * 60));
        assert!(in_window(9 * 60, 17 * 60, 12 * 60));
    }

    #[test]
    fn the_most_specific_rule_wins() {
        let rule = |id: &str, bot: Option<&str>, event: &str, channel: &str| NotificationRule {
            id: id.into(),
            bot_id: bot.map(str::to_owned),
            event: event.into(),
            channel: channel.into(),
            quiet_start: None,
            quiet_end: None,
            enabled: true,
        };
        let settings = NotificationSettings {
            rules: vec![
                rule("everything", None, "all", "push"),
                rule("bot", Some("b1"), "all", "off"),
                rule("failed", Some("b1"), "failed", "push"),
            ],
            ..NotificationSettings::default()
        };
        assert_eq!(matching_rule(&settings, "b1", "done").unwrap().id, "bot");
        assert_eq!(matching_rule(&settings, "b1", "failed").unwrap().id, "failed");
        assert_eq!(matching_rule(&settings, "b2", "done").unwrap().id, "everything");
        let disabled = NotificationSettings {
            rules: vec![NotificationRule { enabled: false, ..settings.rules[2].clone() }],
            ..NotificationSettings::default()
        };
        assert!(matching_rule(&disabled, "b1", "failed").is_none());
    }

    #[test]
    fn a_rules_own_window_holds_its_digest_line() {
        let settings = NotificationSettings {
            rules: vec![NotificationRule {
                id: "quiet-bot".into(),
                bot_id: Some("b1".into()),
                event: "all".into(),
                channel: "push".into(),
                quiet_start: Some(22 * 60),
                quiet_end: Some(8 * 60),
                enabled: true,
            }],
            ..NotificationSettings::default()
        };
        let item = |bot: &str| DigestItem {
            bot_id: bot.into(),
            bot_name: bot.into(),
            kind: "done".into(),
            title: String::new(),
            body: String::new(),
            from: None,
            at: 1,
        };
        assert!(held_by_rule(&settings, &item("b1"), 23 * 60));
        assert!(!held_by_rule(&settings, &item("b1"), 12 * 60));
        assert!(!held_by_rule(&settings, &item("b2"), 23 * 60));
    }

    #[test]
    fn a_digest_names_the_bots_and_keeps_its_lines_short() {
        let items = vec![
            DigestItem {
                bot_id: "b1".into(),
                bot_name: "Builder".into(),
                kind: "done".into(),
                title: "Finished".into(),
                body: "The build passed".into(),
                from: None,
                at: 1,
            },
            DigestItem {
                bot_id: "b1".into(),
                bot_name: "Builder".into(),
                kind: "failed".into(),
                title: "Tests".into(),
                body: "Two tests failed".into(),
                from: None,
                at: 2,
            },
        ];
        let (title, body) = digest_summary(&items);
        assert!(title.contains("2 updates"));
        assert!(body.contains("Two tests failed"));
    }

    #[test]
    fn a_digest_summary_spans_bots_and_keeps_the_newest_three_lines() {
        let item = |id: &str, name: &str, body: &str, at: i64| DigestItem {
            bot_id: id.into(),
            bot_name: name.into(),
            kind: "done".into(),
            title: name.into(),
            body: body.into(),
            from: None,
            at,
        };
        let items = vec![
            item("b1", "Builder", "first", 1),
            item("b2", "Reviewer", "second", 2),
            item("b1", "Builder", "third", 3),
            item("b3", "Docs", "fourth", 4),
        ];
        let (title, body) = digest_summary(&items);
        assert!(title.contains("4 updates"), "{title}");
        assert_eq!(body.split(" · ").count(), 3);
        assert!(body.contains("second") && body.contains("third") && body.contains("fourth"));
        assert!(!body.contains("first"), "the oldest line makes room for the newest");
    }

    #[test]
    fn a_devices_own_override_silences_or_holds_only_that_device() {
        use crate::store::sync::DeviceRuleOverride;
        let settings = NotificationSettings {
            quiet_start: Some(22 * 60),
            quiet_end: Some(8 * 60),
            device_rules: vec![
                DeviceRuleOverride {
                    device: "phone".into(),
                    name: "iPhone".into(),
                    channel: "off".into(),
                    ..DeviceRuleOverride::default()
                },
                DeviceRuleOverride {
                    device: "tablet".into(),
                    name: "iPad".into(),
                    quiet_start: Some(12 * 60),
                    quiet_end: Some(13 * 60),
                    ..DeviceRuleOverride::default()
                },
            ],
            ..NotificationSettings::default()
        };
        let set = |device: Option<&str>, minute: u32| delivery_for(&settings, device, "b1", AlertKind::Done, minute);
        // The phone turned its own alerts off, though the shared rules would push at noon.
        assert_eq!(set(Some("phone"), 12 * 60), Some(Delivery::Silence));
        // The tablet's own lunch window holds it even though the shared window is at night.
        assert_eq!(set(Some("tablet"), 12 * 30), Some(Delivery::Held));
        assert_eq!(set(Some("tablet"), 15 * 60), Some(Delivery::Push));
        // A device with no override follows the shared window.
        assert_eq!(set(Some("laptop"), 23 * 60), Some(Delivery::Held));
        assert_eq!(set(Some("laptop"), 12 * 60), Some(Delivery::Push));
        assert_eq!(set(None, 12 * 60), Some(Delivery::Push));
    }

    #[test]
    fn a_digest_summary_skips_only_the_device_that_opted_out() {
        use crate::store::sync::DeviceRuleOverride;
        let settings = NotificationSettings {
            device_rules: vec![
                DeviceRuleOverride { device: "phone".into(), channel: "off".into(), ..DeviceRuleOverride::default() },
                DeviceRuleOverride { device: "tablet".into(), digest: "off".into(), ..DeviceRuleOverride::default() },
                DeviceRuleOverride {
                    device: "watch".into(),
                    quiet_start: Some(12 * 60),
                    quiet_end: Some(13 * 60),
                    ..DeviceRuleOverride::default()
                },
            ],
            ..NotificationSettings::default()
        };
        assert!(digest_skips(&settings, "phone", 9 * 60), "silenced entirely");
        assert!(digest_skips(&settings, "tablet", 9 * 60), "summary turned off");
        assert!(digest_skips(&settings, "watch", 12 * 30), "in its own quiet window");
        assert!(!digest_skips(&settings, "watch", 15 * 60));
        assert!(!digest_skips(&settings, "laptop", 9 * 60), "no override, no skip");
    }

    #[test]
    fn a_device_override_cannot_resurrect_a_rule_set_to_off() {
        use crate::store::sync::DeviceRuleOverride;
        let settings = NotificationSettings {
            rules: vec![NotificationRule {
                id: "off".into(),
                bot_id: Some("b1".into()),
                event: "all".into(),
                channel: "off".into(),
                quiet_start: None,
                quiet_end: None,
                enabled: true,
            }],
            device_rules: vec![DeviceRuleOverride {
                device: "phone".into(),
                name: "iPhone".into(),
                channel: "push".into(),
                ..DeviceRuleOverride::default()
            }],
            ..NotificationSettings::default()
        };
        assert_eq!(delivery_for(&settings, Some("phone"), "b1", AlertKind::Done, 12 * 60), None);
    }
}
