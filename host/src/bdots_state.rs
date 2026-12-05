#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/core/state.ts`: task placeholders, pill badges,
//! diff retention and the default settings. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Maximum number of diffs kept per pill (MAX_DIFFS_PER_PILL).
pub const MAX_DIFFS_PER_PILL: usize = 50;

/// How long a session diff is kept, in milliseconds (DIFF_TTL_MS).
pub const DIFF_TTL_MS: i64 = 3_600_000;

/// Badges a pill can show (PillBadge).
pub const PILL_BADGES: [&str; 3] = ["approval", "finished", "error"];

/// Sources of an agent task (AgentSource).
pub const AGENT_SOURCES: [&str; 3] = ["claudeCode", "n8n", "agent"];

/// Message roles in a chat (ChatMessage.role).
pub const MESSAGE_ROLES: [&str; 2] = ["user", "assistant"];

/// Default sound volume in the settings.
pub const DEFAULT_VOLUME: u64 = 70;

/// Default auto-close interval in seconds.
pub const DEFAULT_AUTO_CLOSE: u64 = 20;

/// Whether a badge is a known one (isBadge).
pub fn is_badge(value: Option<&str>) -> bool {
    value.is_some_and(|value| PILL_BADGES.contains(&value))
}

/// A fresh, idle task for a catalog pill (taskFor).
pub fn task_for(id: &str, name: &str, source: &str, color: &str) -> Value {
    json!({
        "id": id,
        "name": name,
        "color": color,
        "state": "idle",
        "stepIndex": 0,
        "steps": [],
        "source": source,
        "isIntegration": true,
    })
}

/// A task's state after an update (updateTask).
pub fn update_task(task: &Value, state: &str) -> Value {
    let mut next = task.clone();
    next["state"] = json!(state);
    next
}

/// Append a step to a task's step list (appendStep).
pub fn append_step(task: &Value, step: &str) -> Value {
    let mut next = task.clone();
    let mut steps = next["steps"].as_array().cloned().unwrap_or_default();
    steps.push(json!(step));
    next["steps"] = json!(steps);
    next
}

/// Set or clear a pill's badge (setPillBadge).
pub fn set_pill_badge(task: &Value, badge: Option<&str>) -> Value {
    let mut next = task.clone();
    match badge.filter(|badge| is_badge(Some(badge))) {
        Some(badge) => {
            next["badge"] = json!(badge);
        }
        None => {
            next.as_object_mut().map(|object| object.remove("badge"));
        }
    }
    next
}

/// A pill stays when its session ends if it is the main one or declared (isKept).
pub fn is_kept(id: &str, main_pill: &str, active: &[String]) -> bool {
    id == main_pill || active.iter().any(|value| value == id)
}

/// Whether a pill should be loaded for the given settings (loadIntegrationTasks).
pub fn should_load(id: &str, main_pill: &str, active: &[String]) -> bool {
    is_kept(id, main_pill, active)
}

/// A chat message with an incrementing id (ChatMessage).
pub fn chat_message(id: u64, role: &str, content: &str) -> Value {
    json!({"id": id, "role": role, "content": content})
}

/// A result item for the command palette (ResultItem).
pub fn result_item(label: &str, detail: &str, url: Option<&str>) -> Value {
    let mut item = json!({"label": label, "detail": detail});
    if let Some(url) = url.filter(|url| !url.is_empty()) {
        item["url"] = json!(url);
    }
    item
}

/// A search result with a note (SearchResult).
pub fn search_result(title: &str, items: &[Value], note: Option<&str>) -> Value {
    let mut result = json!({"title": title, "items": items});
    if let Some(note) = note.filter(|note| !note.is_empty()) {
        result["note"] = json!(note);
    }
    result
}

/// An integration's last report (IntegrationInfo).
pub fn integration_info(data: &Value, error: Option<&str>, loaded: bool, configured: bool) -> Value {
    json!({"data": data, "error": error, "loaded": loaded, "configured": configured})
}

/// Whether a session diff is still fresh (DIFF_TTL_MS).
pub fn diff_fresh(now_ms: i64, recorded_ms: i64) -> bool {
    now_ms - recorded_ms < DIFF_TTL_MS && now_ms >= recorded_ms
}

/// Cap a list of diffs to the retention limit.
pub fn trim_diffs(diffs: &[Value]) -> Vec<Value> {
    let skip = diffs.len().saturating_sub(MAX_DIFFS_PER_PILL);
    diffs.iter().skip(skip).cloned().collect()
}

/// One line describing a pill task (stateLine).
pub fn state_line(task: &Value) -> String {
    let name = task["name"].as_str().unwrap_or("");
    let state = task["state"].as_str().unwrap_or("idle");
    format!("{name} · {state}")
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(badges: usize, sources: usize, roles: usize, kept: bool) -> Vec<(&'static str, String)> {
    vec![
        ("badges", count_label(badges)),
        ("sources", count_label(sources)),
        ("roles", count_label(roles)),
        ("kept", if kept { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_badges() {
        assert_eq!(MAX_DIFFS_PER_PILL, 50);
        assert_eq!(DIFF_TTL_MS, 3_600_000);
        assert_eq!(PILL_BADGES.len(), 3);
        assert_eq!(AGENT_SOURCES.len(), 3);
        assert_eq!(MESSAGE_ROLES.len(), 2);
        assert_eq!(DEFAULT_VOLUME, 70);
        assert_eq!(DEFAULT_AUTO_CLOSE, 20);
        assert!(is_badge(Some("approval")));
        assert!(!is_badge(Some("busy")));
        assert!(!is_badge(None));
    }

    #[test]
    fn tasks() {
        let task = task_for("codex", "Codex", "agent", "#7C5CFC");
        assert_eq!(task["state"], "idle");
        assert_eq!(task["source"], "agent");
        assert_eq!(update_task(&task, "working")["state"], "working");
        let stepped = append_step(&task, "reading");
        assert_eq!(stepped["steps"].as_array().map_or(0, Vec::len), 1);
        assert_eq!(set_pill_badge(&task, Some("error"))["badge"], "error");
        assert!(set_pill_badge(&task, None).get("badge").is_none());
        assert!(set_pill_badge(&task, Some("busy")).get("badge").is_none());
        assert_eq!(state_line(&task), "Codex · idle");
    }

    #[test]
    fn pills_and_messages() {
        let active = vec!["spotify".to_owned()];
        assert!(is_kept("spotify", "codex", &active));
        assert!(is_kept("codex", "codex", &active));
        assert!(!is_kept("other", "codex", &active));
        assert!(should_load("spotify", "codex", &active));
        let message = chat_message(1, "user", "hi");
        assert_eq!(message["role"], "user");
        let item = result_item("Open", "file", None);
        assert!(item.get("url").is_none());
        let result = search_result("Files", &[item], Some("done"));
        assert_eq!(result["note"], "done");
        let info = integration_info(&json!({"ok":true}), None, true, true);
        assert_eq!(info["loaded"], true);
    }

    #[test]
    fn diffs_and_presentation() {
        assert!(diff_fresh(2_000_000, 1_000_000));
        assert!(!diff_fresh(4_000_000, 1_000_000));
        assert!(!diff_fresh(1_000_000, 2_000_000));
        let diffs = (0..60).map(|i| json!(i)).collect::<Vec<_>>();
        assert_eq!(trim_diffs(&diffs).len(), MAX_DIFFS_PER_PILL);
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(3, 3, 2, true).len(), 4);
    }
}
