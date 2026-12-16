#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/appUpdate.ts`
//! (Apache 2.0): updater state transitions, short errors and the version policy that stops old
//! builds. Only `botInsights` calls this.

use serde_json::{Value, json};

/// First background update check after launch.
pub const FIRST_CHECK_MS: u64 = 60_000;

/// Between background checks (4 hours).
pub const CHECK_EVERY_MS: u64 = 4 * 3_600_000;

/// First version-policy read after launch.
pub const POLICY_FIRST_MS: u64 = 5_000;

/// Between policy reads (30 minutes).
pub const POLICY_EVERY_MS: u64 = 30 * 60_000;

/// Between restart attempts for a downloaded update.
pub const RESTART_CHECK_MS: u64 = 30_000;

/// Message a stopped build shows.
pub const STOPPED_MESSAGE: &str = "This version is no longer supported. Update to continue.";

/// Whether an updater error means the machine is offline.
pub fn is_offline_error(message: &str) -> bool {
    ["ENOTFOUND", "EAI_AGAIN", "ECONNREFUSED", "ETIMEDOUT", "ERR_INTERNET_DISCONNECTED", "net::ERR_"]
        .iter()
        .any(|marker| message.contains(marker))
}

/// Whether an updater error means there is no release to find.
pub fn is_missing_release(message: &str) -> bool {
    ["404", "Unable to find latest version", "No published versions"].iter().any(|marker| message.contains(marker))
}

/// First line of an updater error, classified and capped (shortError).
pub fn short_error(message: &str) -> String {
    let line = message.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("Unknown update error");
    if is_missing_release(line) {
        return "No release found for this build.".to_owned();
    }
    if is_offline_error(line) {
        return "You appear to be offline. The update will be tried again later.".to_owned();
    }
    if line.chars().count() > 200 {
        format!("{}…", line.chars().take(199).collect::<String>())
    } else {
        line.to_owned()
    }
}

/// Updater state after an event (onEvent).
pub fn next_state(current: &Value, event: &Value, now_ms: u64) -> Value {
    let state = current["state"].as_str().unwrap_or("idle");
    match event["type"].as_str().unwrap_or("") {
        "checking" => {
            if state == "downloading" || state == "ready" {
                current.clone()
            } else {
                json!({"state": "checking", "checkedAt": current["checkedAt"].as_u64().unwrap_or(now_ms)})
            }
        }
        "none" => json!({"state": "up-to-date", "checkedAt": now_ms}),
        "available" => json!({
            "state": "downloading",
            "version": event["version"].as_str().unwrap_or(""),
            "percent": 0,
            "checkedAt": now_ms,
        }),
        "progress" => {
            if state != "downloading" {
                return current.clone();
            }
            let percent = clamp_percent(event["percent"].as_f64().unwrap_or(0.0));
            if current["percent"].as_u64() == Some(percent) {
                current.clone()
            } else {
                let mut out = current.clone();
                out["percent"] = Value::from(percent);
                out
            }
        }
        "downloaded" => json!({
            "state": "ready",
            "version": event["version"].as_str().unwrap_or(""),
            "checkedAt": current["checkedAt"].as_u64().unwrap_or(now_ms),
        }),
        "error" => {
            if state == "ready" {
                current.clone()
            } else {
                json!({
                    "state": "error",
                    "error": short_error(event["message"].as_str().unwrap_or("")),
                    "version": current["version"].as_str().unwrap_or(""),
                    "checkedAt": now_ms,
                })
            }
        }
        _ => current.clone(),
    }
}

/// Percent clamped to 0..100.
pub fn clamp_percent(percent: f64) -> u64 {
    percent.clamp(0.0, 100.0).floor() as u64
}

/// Whether a check may start.
pub fn can_check(state: &str) -> bool {
    state != "downloading" && state != "ready"
}

/// Whether an update waits to be installed.
pub fn is_ready(state: &str) -> bool {
    state == "ready"
}

/// Whether a version policy stops this version.
pub fn stopped_by(policy: &Value, version: &str) -> bool {
    let blocked =
        policy["blocked"].as_array().map_or(false, |list| list.iter().any(|item| item.as_str() == Some(version)));
    let below = policy["minVersion"].as_str().is_some_and(|minimum| compare_versions(version, minimum) < 0);
    blocked || below
}

/// Whether a phone may connect under a policy's phone rules.
pub fn phone_stopped(policy: &Value, platform: &str, version: &str) -> bool {
    if platform != "ios" && platform != "android" {
        return false;
    }
    let phone = &policy["phone"];
    phone.is_object() && stopped_by(phone, version)
}

/// Dotted version comparison (-1, 0 or 1).
pub fn compare_versions(left: &str, right: &str) -> i32 {
    let parse = |text: &str| -> Vec<i64> { text.split('.').map(|part| part.parse::<i64>().unwrap_or(0)).collect() };
    let a = parse(left);
    let b = parse(right);
    for index in 0..a.len().max(b.len()) {
        let x = a.get(index).copied().unwrap_or(0);
        let y = b.get(index).copied().unwrap_or(0);
        if x != y {
            return if x > y { 1 } else { -1 };
        }
    }
    0
}

/// Whether a downloaded update may restart now (shouldRestart, simplified).
pub fn should_restart(
    state: &str,
    ready_since: u64,
    last_activity: u64,
    busy_threads: usize,
    voice_call: bool,
    focused: bool,
    tried_before: bool,
    now_ms: u64,
) -> bool {
    if state != "ready" || tried_before || voice_call || focused {
        return false;
    }
    let settled = now_ms.saturating_sub(ready_since) >= RESTART_CHECK_MS;
    let idle = now_ms.saturating_sub(last_activity) >= RESTART_CHECK_MS;
    settled && idle && busy_threads == 0
}

/// Status label of a state.
pub fn status_label(state: &str) -> &'static str {
    match state {
        "checking" => "Checking for updates",
        "up-to-date" => "Up to date",
        "downloading" => "Downloading",
        "ready" => "Restart to install",
        "error" => "Update failed",
        "unsupported" => "Updates unavailable",
        _ => "Idle",
    }
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(state: &Value) -> Vec<(&'static str, String)> {
    vec![
        ("state", status_label(state["state"].as_str().unwrap_or("")).to_owned()),
        ("version", state["version"].as_str().unwrap_or("").to_owned()),
        ("percent", format!("{}", state["percent"].as_u64().unwrap_or(0))),
        ("check", count_label((CHECK_EVERY_MS / 3_600_000) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors() {
        assert!(is_offline_error("Error: ENOTFOUND github.com"));
        assert!(is_missing_release("HTTP 404"));
        assert!(short_error("HTTP 404\nstack").contains("No release"));
        assert!(short_error("net::ERR_INTERNET_DISCONNECTED").contains("offline"));
        assert_eq!(short_error("\n  boom\nrest"), "boom");
        assert_eq!(short_error(""), "Unknown update error");
        assert_eq!(short_error(&"x".repeat(300)).chars().count(), 200);
    }

    #[test]
    fn states() {
        let idle = json!({"state":"idle"});
        assert_eq!(next_state(&idle, &json!({"type":"checking"}), 10)["state"], "checking");
        assert_eq!(next_state(&idle, &json!({"type":"none"}), 10)["state"], "up-to-date");
        let downloading = next_state(&idle, &json!({"type":"available","version":"1.2"}), 10);
        assert_eq!(downloading["percent"], 0);
        let progress = next_state(&downloading, &json!({"type":"progress","percent":42.7}), 10);
        assert_eq!(progress["percent"], 42);
        let ready = next_state(&downloading, &json!({"type":"downloaded","version":"1.2"}), 10);
        assert_eq!(ready["state"], "ready");
        assert_eq!(next_state(&ready, &json!({"type":"error","message":"boom"}), 10)["state"], "ready");
        let failed = next_state(&idle, &json!({"type":"error","message":"boom"}), 10);
        assert_eq!(failed["error"], "boom");
        assert_eq!(clamp_percent(150.0), 100);
        assert_eq!(clamp_percent(-2.0), 0);
        assert!(can_check("idle"));
        assert!(!can_check("ready"));
        assert!(is_ready("ready"));
    }

    #[test]
    fn versions_and_restart() {
        assert!(stopped_by(&json!({"blocked":["1.0"]}), "1.0"));
        assert!(stopped_by(&json!({"minVersion":"1.2.0"}), "1.1.9"));
        assert!(!stopped_by(&json!({"minVersion":"1.2.0"}), "1.2.0"));
        assert!(phone_stopped(&json!({"phone":{"minVersion":"2.0"}}), "ios", "1.9"));
        assert!(!phone_stopped(&json!({"phone":{"minVersion":"2.0"}}), "windows", "1.9"));
        assert_eq!(compare_versions("1.2.10", "1.2.9"), 1);
        assert_eq!(compare_versions("1.2", "1.2.0"), 0);
        assert_eq!(compare_versions("1.1", "1.2"), -1);
        assert!(should_restart("ready", 0, 0, 0, false, false, false, 60_000));
        assert!(!should_restart("ready", 0, 0, 0, false, false, true, 60_000));
        assert!(!should_restart("ready", 0, 0, 1, false, false, false, 60_000));
        assert!(!should_restart("downloading", 0, 0, 0, false, false, false, 60_000));
        assert_eq!(status_label("ready"), "Restart to install");
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&json!({"state":"ready","version":"1.2","percent":100})).len(), 4);
    }
}
