#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/views/usage.ts`: which plan pills are visible,
//! which card is open and when to refresh. Plan parsing and colours come from `bdots_plan`. Only
//! `botInsights` calls this.

use serde_json::{Value, json};

/// Local storage key for the last Claude usage (STORE_KEY).
pub const STORE_KEY: &str = "coucou.claudePlanUsage";

/// View in which the header pills are shown.
pub const OVERVIEW_VIEW: &str = "overview";

/// Island mode in which the compact Claude gauge is shown.
pub const COMPACT_MODE: &str = "compact";

/// Pills in display order, Claude first.
pub const PILL_KINDS: [&str; 2] = ["claude", "codex"];

/// Whether the header's Claude pill is shown (claudePillVisible).
pub fn claude_pill_visible(view: &str, settings: &Value) -> bool {
    view == OVERVIEW_VIEW
        && settings["showPlanInNotch"].as_bool() == Some(true)
        && settings["planRelayInstalled"].as_bool() == Some(true)
}

/// Whether the compact island's Claude gauge is shown (claudeCompactPillVisible).
pub fn claude_compact_pill_visible(mode: &str, settings: &Value) -> bool {
    mode == COMPACT_MODE
        && settings["showPlanInCompactIsland"].as_bool() == Some(true)
        && settings["planRelayInstalled"].as_bool() == Some(true)
}

/// Whether the header's Codex pill is shown (codexPillVisible).
pub fn codex_pill_visible(view: &str, settings: &Value) -> bool {
    view == OVERVIEW_VIEW && settings["showCodexPlanInNotch"].as_bool() == Some(true)
}

/// Whether a plan card is open and its pill is still enabled (planCardOpen).
pub fn plan_card_open(showing: bool, is_codex: bool, view: &str, mode: &str, settings: &Value) -> bool {
    if !showing {
        return false;
    }
    if is_codex {
        return codex_pill_visible(view, settings);
    }
    claude_pill_visible(view, settings) || claude_compact_pill_visible(mode, settings)
}

/// Whether a kind's pill is visible.
pub fn is_pill_visible(kind: &str, view: &str, mode: &str, settings: &Value) -> bool {
    match kind {
        "claude" => claude_pill_visible(view, settings) || claude_compact_pill_visible(mode, settings),
        "codex" => codex_pill_visible(view, settings),
        _ => false,
    }
}

/// Visible pills, in display order.
pub fn enabled_pills(view: &str, mode: &str, settings: &Value) -> Vec<&'static str> {
    PILL_KINDS.iter().copied().filter(|kind| is_pill_visible(kind, view, mode, settings)).collect()
}

/// Colour worn by Mochi while a plan card is open (openPlanColor).
pub fn open_plan_color(is_codex: bool, claude: Option<&Value>, codex: Option<&Value>, now: i64) -> &'static str {
    let usage = if is_codex { codex } else { claude };
    crate::bdots_plan::plan_color(crate::bdots_plan::dominant_pct(usage, now))
}

/// Whether the new numbers match the last ones (setClaudePlanUsage's `same`).
pub fn is_usage_same(previous: Option<&Value>, next: &Value) -> bool {
    let Some(previous) = previous else {
        return false;
    };
    for field in ["fiveHour", "sevenDay"] {
        if previous.get(field) != next.get(field) {
            return false;
        }
    }
    true
}

/// Whether the island must be notified after new numbers arrive.
pub fn should_notify(previous: Option<&Value>, next: &Value, mode: &str) -> bool {
    !is_usage_same(previous, next) || mode == "expanded"
}

/// Settings after a toggle is written.
pub fn set_flag(settings: &Value, key: &str, enabled: bool) -> Value {
    let mut out = settings.clone();
    if let Some(object) = out.as_object_mut() {
        object.insert(key.to_owned(), Value::Bool(enabled));
    }
    out
}

/// Whether Codex should be asked again when the pill is shown (refreshCodexPlanUsage).
pub fn should_refresh_codex(usage: Option<&Value>, now: i64, paused: bool, in_flight: bool) -> bool {
    !in_flight && !paused && crate::bdots_plan::codex_is_stale(usage, now)
}

/// Whether stored numbers were found (storedClaudePlanUsage).
pub fn has_stored_usage(raw: Option<&str>) -> bool {
    raw.is_some_and(|raw| !raw.is_empty())
}

/// The stored numbers restored through the shared plan parser.
pub fn restore_usage(raw: Option<&str>, now: i64) -> Value {
    let usage = crate::bdots_plan::restore_plan_usage(raw);
    crate::bdots_plan::parse_claude_plan(Some(&usage), now)
}

/// Label of the card's state.
pub fn card_state(showing: bool, is_codex: bool) -> &'static str {
    if !showing {
        "closed"
    } else if is_codex {
        "codex"
    } else {
        "claude"
    }
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(view: &str, mode: &str, settings: &Value, showing: bool) -> Vec<(&'static str, String)> {
    let pills = enabled_pills(view, mode, settings);
    vec![
        ("pills", count_label(pills.len())),
        ("view", view.to_owned()),
        ("mode", mode.to_owned()),
        ("card", card_state(showing, false).to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Value {
        json!({
            "showPlanInNotch": true,
            "planRelayInstalled": true,
            "showPlanInCompactIsland": true,
            "showCodexPlanInNotch": true
        })
    }

    #[test]
    fn visibility() {
        assert_eq!(STORE_KEY, "coucou.claudePlanUsage");
        assert_eq!(OVERVIEW_VIEW, "overview");
        assert_eq!(COMPACT_MODE, "compact");
        assert_eq!(PILL_KINDS, ["claude", "codex"]);
        let settings = settings();
        assert!(claude_pill_visible("overview", &settings));
        assert!(!claude_pill_visible("chat", &settings));
        assert!(claude_compact_pill_visible("compact", &settings));
        assert!(!claude_compact_pill_visible("expanded", &settings));
        assert!(codex_pill_visible("overview", &settings));
        assert!(!codex_pill_visible("chat", &settings));
        assert!(plan_card_open(true, false, "overview", "compact", &settings));
        assert!(plan_card_open(true, true, "overview", "compact", &settings));
        assert!(!plan_card_open(false, false, "overview", "compact", &settings));
        assert_eq!(enabled_pills("overview", "compact", &settings), ["claude", "codex"]);
        assert!(is_pill_visible("claude", "compact", "compact", &settings));
        assert!(!is_pill_visible("other", "overview", "compact", &settings));
    }

    #[test]
    fn numbers_and_refresh() {
        let next = json!({"fiveHour": {"utilization": 10}, "sevenDay": {"utilization": 20}});
        assert!(is_usage_same(Some(&next), &next));
        assert!(!is_usage_same(None, &next));
        assert!(!is_usage_same(Some(&json!({"fiveHour": 1})), &next));
        assert!(!should_notify(Some(&next), &next, "overview"));
        assert!(should_notify(Some(&next), &next, "expanded"));
        assert!(should_notify(None, &next, "overview"));
        assert!(should_refresh_codex(None, 1000, false, false));
        assert!(!should_refresh_codex(None, 1000, true, false));
        assert!(!should_refresh_codex(None, 1000, false, true));
        let fresh = json!({"updatedAt": 1000});
        assert!(!should_refresh_codex(Some(&fresh), 1000, false, false));
        assert!(has_stored_usage(Some("{}")));
        assert!(!has_stored_usage(Some("")));
        let restored = restore_usage(Some("{}"), 1000);
        assert!(restored.is_null());
    }

    #[test]
    fn presentation() {
        assert_eq!(open_plan_color(false, None, None, 1000), crate::bdots_plan::PLAN_COLORS[0]);
        assert_eq!(card_state(false, false), "closed");
        assert_eq!(card_state(true, true), "codex");
        let toggled = set_flag(&settings(), "showPlanInNotch", false);
        assert!(!claude_pill_visible("overview", &toggled));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary("overview", "compact", &settings(), true).len(), 4);
    }
}
