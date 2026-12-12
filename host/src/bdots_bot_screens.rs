#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/botScreens.ts`
//! (Apache 2.0): a bot's own screen on a cloud computer, when it sleeps, which screen a turn
//! uses and the row the status shows. Only `botInsights` calls this.

use serde_json::{Value, json};

/// A bot's screen unused this long sleeps.
pub const SLEEP_MS: u64 = 10 * 60_000;

/// How often unused screens are looked at.
pub const SWEEP_MS: u64 = 60_000;

/// A screen that is up.
pub const STATE_ON: &str = "on";

/// A screen that is starting.
pub const STATE_STARTING: &str = "starting";

/// A screen that sleeps (or could not start).
pub const STATE_ASLEEP: &str = "asleep";

/// A turn on the bot's own screen.
pub const MODE_OWN: &str = "own";

/// A turn on the computer's own shared screen.
pub const MODE_SHARED: &str = "shared";

/// Whether bots have screens of their own here.
pub fn enabled(has_host: bool) -> bool {
    has_host
}

/// Whether a device's live view can watch a bot's own screen here.
pub fn watchable(has_host: bool, has_live_source: bool) -> bool {
    has_host && has_live_source
}

/// Whether a bot's screen may be opened.
pub fn can_open(has_host: bool, bot_exists: bool) -> bool {
    has_host && bot_exists
}

/// Whether a screen is up.
pub fn is_awake(state: &str) -> bool {
    state == STATE_ON
}

/// Whether a screen sleeps.
pub fn is_asleep(state: &str) -> bool {
    state == STATE_ASLEEP
}

/// Whether a screen is starting.
pub fn is_starting(state: &str) -> bool {
    state == STATE_STARTING
}

/// The state after an open attempt: up, or asleep when it could not start.
pub fn open_state(ok: bool) -> &'static str {
    if ok { STATE_ON } else { STATE_ASLEEP }
}

/// Whether nothing uses a screen now: no step, no turn, nobody in control or watching.
pub fn idle(state: &str, opening: bool, has_computer: bool, status: &Value, watched: bool, watchers: usize) -> bool {
    if state != STATE_ON || opening || !has_computer || watched || watchers > 0 {
        return false;
    }
    let busy = status["busy"].as_bool() == Some(true);
    let thread = status["activeThreadId"].as_str().is_some_and(|id| !id.is_empty());
    let control = status.get("control").is_some_and(|control| !control.is_null());
    let waits = status["waits"].as_array().is_some_and(|waits| !waits.is_empty());
    !busy && !thread && !control && !waits
}

/// The sleep window, with an optional test override.
pub fn sleep_after(override_ms: Option<u64>) -> u64 {
    override_ms.unwrap_or(SLEEP_MS)
}

/// Whether an idle screen has been unused long enough to sleep.
pub fn should_sleep(idle: bool, now: u64, last_at: u64, after: u64) -> bool {
    idle && now.saturating_sub(last_at) >= after
}

/// A screen's last-use mark: used screens count as used now.
pub fn next_last_at(idle: bool, last_at: u64, now: u64) -> u64 {
    if idle { last_at } else { last_at.max(now) }
}

/// What a sweep does with one screen: skip, keep, or sleep.
pub fn sweep_decision(state: &str, idle: bool, now: u64, last_at: u64, after: u64) -> &'static str {
    if state != STATE_ON {
        return "skip";
    }
    if should_sleep(idle, now, last_at, after) {
        return "sleep";
    }
    if !idle {
        return "keep";
    }
    "keep"
}

/// Whether a turn has to stay on the computer's own screen.
pub fn uses_shared(has_host: bool, thread_id: Option<&str>, on_shared: &[String], bot_id: Option<&str>) -> bool {
    !has_host
        || thread_id.is_none_or(str::is_empty)
        || thread_id.is_some_and(|id| on_shared.iter().any(|shared| shared == id))
        || bot_id.is_none_or(str::is_empty)
}

/// The mode a turn runs in.
pub fn turn_mode(shared: bool) -> &'static str {
    if shared { MODE_SHARED } else { MODE_OWN }
}

/// The screen a thread may take after a failed open: the shared one.
pub fn mark_shared(on_shared: &mut Vec<String>, thread_id: &str) {
    if !on_shared.iter().any(|shared| shared == thread_id) {
        on_shared.push(thread_id.to_owned());
    }
}

/// The mark list without a finished turn.
pub fn clear_shared(on_shared: &[String], thread_id: &str) -> Vec<String> {
    on_shared.iter().filter(|shared| shared.as_str() != thread_id).cloned().collect()
}

/// How many devices watch bots' own screens.
pub fn watcher_count(watching: &[u64]) -> usize {
    watching.len()
}

/// Close options when a screen sleeps or its bot is gone.
pub fn close_options(forget: bool) -> Value {
    json!({"forget": forget})
}

/// The status row of one screen.
pub fn screen_row(bot_id: &str, state: &str, status: &Value) -> Value {
    let mut row = json!({
        "botId": bot_id,
        "state": state,
        "busy": status["busy"].as_bool().unwrap_or(false),
    });
    if let Some(thread) = status["activeThreadId"].as_str().filter(|id| !id.is_empty()) {
        row["activeThreadId"] = Value::String(thread.to_owned());
    }
    if let Some(control) = status.get("control").filter(|control| !control.is_null()) {
        row["control"] = control.clone();
    }
    if let Some(waits) = status["waits"].as_array().filter(|waits| !waits.is_empty()) {
        row["waits"] = Value::Array(waits.clone());
    }
    row
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(screens: &[Value]) -> Vec<(&'static str, String)> {
    let awake = screens.iter().filter(|row| row["state"].as_str() == Some(STATE_ON)).count();
    let busy = screens.iter().filter(|row| row["busy"].as_bool() == Some(true)).count();
    vec![
        ("screens", count_label(screens.len())),
        ("awake", count_label(awake)),
        ("busy", count_label(busy)),
        ("sleep", count_label((SLEEP_MS / 60_000) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status() -> Value {
        json!({"busy": false, "activeThreadId": "t1", "control": {"key": "k"}, "waits": ["w"]})
    }

    #[test]
    fn states() {
        assert_eq!(SLEEP_MS, 600_000);
        assert_eq!(SWEEP_MS, 60_000);
        assert!(enabled(true));
        assert!(!enabled(false));
        assert!(watchable(true, true));
        assert!(!watchable(true, false));
        assert!(can_open(true, true));
        assert!(!can_open(true, false));
        assert!(is_awake("on"));
        assert!(!is_awake("starting"));
        assert!(is_asleep("asleep"));
        assert!(!is_asleep("on"));
        assert!(is_starting("starting"));
        assert_eq!(open_state(true), "on");
        assert_eq!(open_state(false), "asleep");
    }

    #[test]
    fn idleness() {
        let quiet = json!({"busy": false});
        assert!(idle("on", false, true, &quiet, false, 0));
        assert!(!idle("on", true, true, &quiet, false, 0));
        assert!(!idle("starting", false, true, &quiet, false, 0));
        assert!(!idle("on", false, false, &quiet, false, 0));
        assert!(!idle("on", false, true, &quiet, true, 0));
        assert!(!idle("on", false, true, &quiet, false, 1));
        assert!(!idle("on", false, true, &json!({"busy": true}), false, 0));
        assert!(!idle("on", false, true, &status(), false, 0));
        assert!(!idle("on", false, true, &json!({"activeThreadId": ""}), false, 0));
        assert!(sweep_decision("on", true, 700_000, 0, 600_000) == "sleep");
        assert_eq!(sweep_decision("on", false, 700_000, 0, 600_000), "keep");
        assert_eq!(sweep_decision("on", true, 100, 0, 600_000), "keep");
        assert_eq!(sweep_decision("starting", true, 700_000, 0, 600_000), "skip");
        assert_eq!(sweep_decision("asleep", true, 700_000, 0, 600_000), "skip");
        assert_eq!(sleep_after(None), SLEEP_MS);
        assert_eq!(sleep_after(Some(5)), 5);
        assert!(should_sleep(true, 600_000, 0, SLEEP_MS));
        assert!(!should_sleep(false, 600_000, 0, SLEEP_MS));
        assert_eq!(next_last_at(true, 10, 20), 10);
        assert_eq!(next_last_at(false, 10, 20), 20);
        assert_eq!(next_last_at(false, 30, 20), 30);
    }

    #[test]
    fn turns_and_rows() {
        assert!(uses_shared(false, Some("t1"), &[], Some("b1")));
        assert!(uses_shared(true, None, &[], Some("b1")));
        assert!(uses_shared(true, Some(""), &[], Some("b1")));
        assert!(uses_shared(true, Some("t1"), &["t1".to_owned()], Some("b1")));
        assert!(uses_shared(true, Some("t1"), &[], None));
        assert!(!uses_shared(true, Some("t1"), &["t2".to_owned()], Some("b1")));
        assert_eq!(turn_mode(true), "shared");
        assert_eq!(turn_mode(false), "own");
        let mut shared = vec!["t1".to_owned()];
        mark_shared(&mut shared, "t1");
        mark_shared(&mut shared, "t2");
        assert_eq!(shared, ["t1", "t2"]);
        assert_eq!(clear_shared(&shared, "t1"), ["t2"]);
        assert_eq!(watcher_count(&[1, 2]), 2);
        assert_eq!(close_options(true)["forget"], true);
        assert_eq!(close_options(false)["forget"], false);
        let row = screen_row("b1", "on", &status());
        assert_eq!(row["botId"], "b1");
        assert_eq!(row["activeThreadId"], "t1");
        assert_eq!(row["control"]["key"], "k");
        assert_eq!(row["waits"][0], "w");
        let quiet = screen_row("b2", "on", &json!({"busy": true}));
        assert!(quiet.get("activeThreadId").is_none());
        assert!(quiet.get("waits").is_none());
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(&[row, quiet]).len(), 4);
    }
}
