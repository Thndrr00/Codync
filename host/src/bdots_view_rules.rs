#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/views/views.ts`: session ticker rules, colour
//! lightening and view/card gating. Pill categories come from `bdots_pills`, colour parsing from
//! `bdots_pill_colors`. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Minimum time between two clicks on a view button (CLICK_GUARD_MS).
pub const CLICK_GUARD_MS: u64 = 600;

/// Views the island can show, in build order.
pub const VIEW_NAMES: [&str; 12] = [
    "overview",
    "empty",
    "approval",
    "question",
    "error",
    "finished",
    "confused",
    "note",
    "settings",
    "diff",
    "recap",
    "placeholder",
];

/// Washes a card can use.
pub const WASHES: [&str; 8] = ["red", "green", "pink", "amber", "cyan", "indigo", "soft", "none"];

/// Categories whose pills belong to a session.
pub const SESSION_CATEGORIES: [&str; 2] = ["workspace", "agent"];

/// Whether a task has a session ticker (hasSessionTicker).
pub fn has_session_ticker(task: &Value) -> bool {
    if task["source"].as_str() == Some("agent") && task["isIntegration"].as_bool() != Some(true) {
        return true;
    }
    let category = pill_category(task["id"].as_str().unwrap_or(""));
    let is_session = SESSION_CATEGORIES.contains(&category)
        || (category.is_empty() && task["id"].as_str().unwrap_or("").starts_with("agent_"));
    is_session && (!is_idle(task) || session_steps(task) > 0)
}

/// Whether a task is an agent's own session.
pub fn is_agent_session(task: &Value) -> bool {
    task["source"].as_str() == Some("agent") && task["isIntegration"].as_bool() != Some(true)
}

/// Category of a pill id, empty when undeclared.
pub fn pill_category(id: &str) -> &'static str {
    crate::bdots_pills::pill_definition(id)["category"].as_str().unwrap_or("")
}

/// Number of steps in a task.
pub fn session_steps(task: &Value) -> usize {
    task["steps"].as_array().map_or(0, Vec::len)
}

/// Whether a task is idle.
pub fn is_idle(task: &Value) -> bool {
    let state = task["state"].as_str().unwrap_or("");
    state.is_empty() || state == "idle"
}

/// A task's colour lightened by an amount (lighten).
pub fn lighten(hex: &str, amount: f64) -> String {
    let Some((r, g, b)) = crate::bdots_pill_colors::rgb(hex) else {
        return "rgb(0,0,0)".to_owned();
    };
    let channel = |value: u8| (f64::from(value) + amount * 255.0).round().min(255.0).max(0.0) as u8;
    format!("rgb({},{},{})", channel(r), channel(g), channel(b))
}

/// A task's colour darkened by an amount.
pub fn darken(hex: &str, amount: f64) -> String {
    lighten(hex, -amount)
}

/// Whether the click guard has elapsed.
pub fn click_guard_elapsed(elapsed_ms: u64) -> bool {
    elapsed_ms >= CLICK_GUARD_MS
}

/// Whether a view name is known.
pub fn is_view(name: &str) -> bool {
    VIEW_NAMES.contains(&name)
}

/// A view name by index, wrapping around.
pub fn view_name(index: usize) -> &'static str {
    VIEW_NAMES.get(index % VIEW_NAMES.len()).copied().unwrap_or("overview")
}

/// Whether a wash name is known.
pub fn is_wash(wash: &str) -> bool {
    WASHES.contains(&wash)
}

/// Accent colour of a wash.
pub fn wash_color(wash: &str) -> &'static str {
    match wash {
        "red" => "#F4505E",
        "green" => "#34D399",
        "pink" => "#F472B6",
        "amber" => "#F7B32B",
        "cyan" => "#22D3EE",
        "indigo" => "#818CF8",
        "soft" => "#8E939C",
        _ => "#F5F6F8",
    }
}

/// Padding of a stacked card's children (stack).
pub fn stack_padding(left: f64, right: f64) -> Value {
    json!({"left": left, "right": right, "total": left + right})
}

/// Label of the agent who owns a task (agentWho).
pub fn agent_who(task: &Value, label: &str) -> String {
    let id = task["agent"].as_str().unwrap_or("");
    let name = crate::bdots_recap::agent_name(id);
    if name.is_empty() { label.to_owned() } else { format!("{name} · {label}") }
}

/// One line describing a task's ticker state.
pub fn ticker_line(task: &Value) -> String {
    let state = task["state"].as_str().unwrap_or("idle");
    format!("{} · {} · {}", agent_who(task, "agent"), state, session_steps(task))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(task: &Value, view: &str, elapsed_ms: u64) -> Vec<(&'static str, String)> {
    vec![
        ("ticker", if has_session_ticker(task) { "yes" } else { "no" }.to_owned()),
        ("steps", count_label(session_steps(task))),
        ("view", view.to_owned()),
        ("guard", if click_guard_elapsed(elapsed_ms) { "ready" } else { "hold" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticker_rules() {
        assert_eq!(CLICK_GUARD_MS, 600);
        let agent = json!({"id":"agent_codex","source":"agent","isIntegration":false,"state":"working","steps":[]});
        assert!(is_agent_session(&agent));
        assert!(has_session_ticker(&agent));
        let integration =
            json!({"id":"integration_claude","source":"agent","isIntegration":true,"state":"idle","steps":[]});
        assert!(!is_agent_session(&integration));
        assert!(!has_session_ticker(&integration));
        let idle = json!({"id":"agent_codex","state":"idle","steps":[{"text":"a"}]});
        assert!(has_session_ticker(&idle));
        let empty = json!({"id":"other","state":"idle","steps":[]});
        assert!(!has_session_ticker(&empty));
        assert_eq!(session_steps(&idle), 1);
        assert!(is_idle(&empty));
        assert!(!is_idle(&agent));
    }

    #[test]
    fn colours_and_guards() {
        assert_eq!(lighten("#000000", 0.5), "rgb(128,128,128)");
        assert_eq!(lighten("#FFFFFF", 0.5), "rgb(255,255,255)");
        assert_eq!(lighten("bad", 0.5), "rgb(0,0,0)");
        assert_eq!(darken("#FFFFFF", 0.5), "rgb(128,128,128)");
        assert!(!click_guard_elapsed(599));
        assert!(click_guard_elapsed(600));
        assert_eq!(wash_color("amber"), "#F7B32B");
        assert_eq!(wash_color("other"), "#F5F6F8");
        assert!(is_wash("indigo"));
        assert!(!is_wash("purple"));
    }

    #[test]
    fn views_and_presentation() {
        assert_eq!(VIEW_NAMES.len(), 12);
        assert_eq!(view_name(0), "overview");
        assert_eq!(view_name(12), "overview");
        assert!(is_view("settings"));
        assert!(!is_view("unknown"));
        assert_eq!(stack_padding(8.0, 12.0)["total"], 20.0);
        assert!(agent_who(&json!({"agent":"integration_claude"}), "agent").contains("Claude Code"));
        assert_eq!(agent_who(&json!({}), "you"), "you");
        assert!(ticker_line(&json!({"state":"working","steps":[]})).contains("working"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&json!({"state":"idle","steps":[]}), "overview", 700).len(), 4);
    }
}
