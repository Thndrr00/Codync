//! Notification rules, quiet hours and the daily digest. Push asks [`should_push`]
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

/// Whether this alert reaches the phone as its own notification. A queued alert is
/// returned as `false`: the digest loop sends it later.
pub fn should_push(
    hub: &Hub,
    bot: &crate::store::BotConfig,
    from: Option<&str>,
    title: &str,
    body: &str,
    kind: AlertKind,
) -> bool {
    let settings = match hub.store.notification_settings() {
        Ok(settings) => settings,
        Err(error) => {
            tracing::warn!(error = %error, "couldn't read notification rules; delivering this alert");
            return true;
        }
    };
    let event = event_name(kind);
    let rule = matching_rule(&settings, &bot.id, event);
    match rule.map(|rule| rule.channel.as_str()).unwrap_or("push") {
        "off" | "inApp" => return false,
        _ => {}
    }
    let (minute, _) = local_now(&settings);
    let quiet = window_for(rule, &settings).is_some_and(|(start, end)| in_window(start, end, minute));
    if quiet || settings.digest == "daily" {
        queue(hub, bot, from, title, body, kind);
        return false;
    }
    true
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
    // A rule's own window holds its alerts as long as the global one does.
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
    })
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
}
