#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/notifications.ts`
//! (Apache 2.0): where a notice goes (in-app toast or the OS), whether someone is at the computer,
//! the cloud notice counter and the OS settings deep links. Only `botInsights` calls this.

use serde_json::{Value, json};

/// The app id macOS finds the notification pane by.
pub const BUNDLE_ID: &str = "ai.appubot.desktop";

/// Keyboard or mouse used this recently: someone is at the computer.
pub const AT_COMPUTER_MS: u64 = 2 * 60_000;

/// Notices the cloud counter keeps for the heartbeat.
pub const CLOUD_NOTICES_KEPT: usize = 50;

/// Longest notice title.
pub const TITLE_MAX: usize = 128;

/// Longest notice body.
pub const BODY_MAX: usize = 1_024;

/// Notice levels, quietest first.
pub const LEVELS: [&str; 4] = ["info", "success", "warning", "error"];

/// Kinds of push a phone may get.
pub const PUSH_KINDS: [&str; 4] = ["finished", "question", "approval", "routine"];

/// Whether a level is one the app knows.
pub fn level_ok(level: &str) -> bool {
    LEVELS.contains(&level)
}

/// Whether a push kind is one a phone knows.
pub fn push_kind_ok(kind: &str) -> bool {
    PUSH_KINDS.contains(&kind)
}

/// Whether someone is at this computer: the window in front, or recent input with the screen unlocked.
pub fn at_computer(focused: bool, screen_locked: bool, idle_ms: Option<u64>) -> bool {
    if focused {
        return true;
    }
    if screen_locked {
        return false;
    }
    idle_ms.is_some_and(|idle| idle < AT_COMPUTER_MS)
}

/// Where a notice shows: a toast in the app, the OS notification, or both (the OS failed).
pub fn notice_channel(focused: bool, native_allowed: bool, desktop_switch: bool, access_off: bool) -> &'static str {
    if focused || !native_allowed || !desktop_switch || access_off { "in-app" } else { "native" }
}

/// Whether a notice that could not be shown natively falls back to the toast.
pub fn falls_back(showed: Option<bool>) -> bool {
    showed == Some(false)
}

/// A notice's payload as the apps receive it.
pub fn notice_payload(
    id: &str,
    title: &str,
    body: &str,
    thread_id: Option<&str>,
    group_id: Option<&str>,
    level: &str,
    kind: Option<&str>,
    ts: u64,
) -> Value {
    let mut out = json!({
        "id": id,
        "title": crate::bdots_agent_input::clip(title, TITLE_MAX),
        "body": crate::bdots_agent_input::clip(body, BODY_MAX),
        "level": if level_ok(level) { level } else { "info" },
        "ts": ts,
    });
    if let Some(thread) = thread_id.filter(|thread| !thread.is_empty()) {
        out["threadId"] = Value::String(thread.to_owned());
    }
    if let Some(group) = group_id.filter(|group| !group.is_empty()) {
        out["groupId"] = Value::String(group.to_owned());
    }
    if let Some(kind) = kind {
        out["kind"] = Value::String(kind.to_owned());
    }
    out
}

/// The thread a notice names: none when it is about another computer (the window could not place its id).
pub fn notice_thread(thread_id: Option<&str>, computer: Option<&str>) -> Option<&str> {
    if computer.is_some() { None } else { thread_id }
}

/// The cloud notice counter after one more notice.
pub fn next_seq(seq: u64) -> u64 {
    seq.saturating_add(1)
}

/// The notices kept after one more: the newest `CLOUD_NOTICES_KEPT`.
pub fn kept_notices(len: usize) -> usize {
    len.min(CLOUD_NOTICES_KEPT)
}

/// The first index to drop so at most `CLOUD_NOTICES_KEPT` stay.
pub fn drop_count(len: usize) -> usize {
    len.saturating_sub(CLOUD_NOTICES_KEPT)
}

/// The notices after a counter, oldest first.
pub fn notices_since<'a>(notices: &'a [Value], seq: u64) -> Vec<&'a Value> {
    notices.iter().filter(|notice| notice["seq"].as_u64().unwrap_or(0) > seq).collect()
}

/// Where clicking a notice goes: its chat on its computer, else the window itself.
pub fn click_target(thread_id: Option<&str>, group_id: Option<&str>, computer: Option<&str>) -> Value {
    let mut out = json!({"kind": "show"});
    if thread_id.is_some() || group_id.is_some() || computer.is_some() {
        out["kind"] = Value::String("openChat".to_owned());
        out["computer"] = Value::String(computer.unwrap_or("local").to_owned());
        if let Some(thread) = thread_id {
            out["threadId"] = Value::String(thread.to_owned());
        }
        if let Some(group) = group_id {
            out["groupId"] = Value::String(group.to_owned());
        }
    }
    out
}

/// The OS settings page that shows the app's notifications, when the system has one.
pub fn settings_url(platform: &str) -> Option<String> {
    match platform {
        "darwin" => {
            Some(format!("x-apple.systempreferences:com.apple.Notifications-Settings.extension?id={BUNDLE_ID}"))
        }
        "win32" => Some("ms-settings:notifications".to_owned()),
        _ => None,
    }
}

/// Whether the OS should be asked for permission now.
pub fn should_ask(desktop_switch: bool, access: &str) -> bool {
    desktop_switch && access == "not-asked"
}

/// Whether a native notification is worth trying.
pub fn wants_native(desktop_switch: bool, access: &str) -> bool {
    desktop_switch && access != "off"
}

/// The access value a read returns: one of the four.
pub fn access_ok(access: &str) -> bool {
    matches!(access, "granted" | "denied" | "off" | "not-asked" | "unknown")
}

/// A short label for an access value.
pub fn access_label(access: &str) -> &'static str {
    match access {
        "granted" => "Allowed",
        "denied" => "Not allowed",
        "off" => "Off",
        "not-asked" => "Not asked",
        _ => "Unknown",
    }
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(access: &str, seq: u64, kept: usize) -> Vec<(&'static str, String)> {
    vec![
        ("access", access_label(access).to_owned()),
        ("seq", count_label(usize::try_from(seq).unwrap_or(usize::MAX))),
        ("kept", count_label(kept)),
        ("idle", count_label((AT_COMPUTER_MS / 1_000) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_and_kinds() {
        assert_eq!(BUNDLE_ID, "ai.appubot.desktop");
        assert_eq!(AT_COMPUTER_MS, 120_000);
        assert_eq!(CLOUD_NOTICES_KEPT, 50);
        assert_eq!(LEVELS.len(), 4);
        assert_eq!(PUSH_KINDS.len(), 4);
        assert!(level_ok("error"));
        assert!(!level_ok("debug"));
        assert!(push_kind_ok("finished"));
        assert!(push_kind_ok("question"));
        assert!(!push_kind_ok("other"));
    }

    #[test]
    fn presence_and_channel() {
        assert!(at_computer(true, true, None));
        assert!(!at_computer(false, true, Some(0)));
        assert!(at_computer(false, false, Some(AT_COMPUTER_MS - 1)));
        assert!(!at_computer(false, false, Some(AT_COMPUTER_MS)));
        assert!(!at_computer(false, false, None));
        assert_eq!(notice_channel(true, true, true, false), "in-app");
        assert_eq!(notice_channel(false, false, true, false), "in-app");
        assert_eq!(notice_channel(false, true, false, false), "in-app");
        assert_eq!(notice_channel(false, true, true, true), "in-app");
        assert_eq!(notice_channel(false, true, true, false), "native");
        assert!(falls_back(Some(false)));
        assert!(!falls_back(Some(true)));
        assert!(!falls_back(None));
    }

    #[test]
    fn payloads() {
        let payload = notice_payload(
            "ntf_1",
            "Ada finished",
            "All done",
            Some("th1"),
            Some("g1"),
            "success",
            Some("finished"),
            10,
        );
        assert_eq!(payload["title"], "Ada finished");
        assert_eq!(payload["level"], "success");
        assert_eq!(payload["threadId"], "th1");
        assert_eq!(payload["groupId"], "g1");
        assert_eq!(payload["kind"], "finished");
        let bare = notice_payload("ntf_2", "x", "", None, None, "weird", None, 5);
        assert_eq!(bare["level"], "info");
        assert!(bare.get("threadId").is_none());
        assert!(bare.get("kind").is_none());
        assert_eq!(
            notice_payload("n", &"t".repeat(300), "", None, None, "info", None, 0)["title"]
                .as_str()
                .unwrap()
                .chars()
                .count(),
            TITLE_MAX
        );
        assert_eq!(notice_thread(Some("th1"), None), Some("th1"));
        assert_eq!(notice_thread(Some("th1"), Some("cloud")), None);
        assert_eq!(notice_thread(None, None), None);
    }

    #[test]
    fn cloud_counter() {
        assert_eq!(next_seq(0), 1);
        assert_eq!(next_seq(4), 5);
        assert_eq!(kept_notices(3), 3);
        assert_eq!(kept_notices(60), CLOUD_NOTICES_KEPT);
        assert_eq!(drop_count(3), 0);
        assert_eq!(drop_count(60), 10);
        let notices = vec![json!({"seq": 1}), json!({"seq": 2}), json!({"seq": 3})];
        assert_eq!(notices_since(&notices, 1).len(), 2);
        assert_eq!(notices_since(&notices, 3).len(), 0);
        assert_eq!(notices_since(&[], 0).len(), 0);
    }

    #[test]
    fn clicks_and_settings() {
        assert_eq!(click_target(None, None, None)["kind"], "show");
        let chat = click_target(Some("th1"), None, None);
        assert_eq!(chat["kind"], "openChat");
        assert_eq!(chat["computer"], "local");
        assert_eq!(chat["threadId"], "th1");
        assert_eq!(click_target(None, Some("g1"), Some("cloud"))["computer"], "cloud");
        assert_eq!(click_target(None, None, Some("cloud"))["kind"], "openChat");
        assert!(settings_url("darwin").unwrap().contains(BUNDLE_ID));
        assert_eq!(settings_url("win32").as_deref(), Some("ms-settings:notifications"));
        assert!(settings_url("linux").is_none());
        assert!(should_ask(true, "not-asked"));
        assert!(!should_ask(false, "not-asked"));
        assert!(!should_ask(true, "granted"));
        assert!(wants_native(true, "granted"));
        assert!(!wants_native(true, "off"));
        assert!(!wants_native(false, "granted"));
        assert!(access_ok("granted"));
        assert!(!access_ok("maybe"));
        assert_eq!(access_label("off"), "Off");
        assert_eq!(access_label("weird"), "Unknown");
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary("granted", 3, 3).len(), 4);
    }
}
