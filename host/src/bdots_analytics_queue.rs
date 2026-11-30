#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/analytics.ts`
//! (Apache 2.0): the anonymous event queue, its batch rules and provider naming. Only
//! `botInsights` calls this.

use serde_json::{Value, json};

/// How often the queue is flushed.
pub const FLUSH_EVERY_MS: u64 = 30_000;

/// Queue length that triggers a flush.
pub const FLUSH_AT: usize = 20;

/// Most events kept while the backend is unreachable.
pub const MAX_QUEUE: usize = 500;

/// Longest a quit waits for the last flush.
pub const STOP_TIMEOUT_MS: u64 = 2_000;

/// Provider id without its profile suffix (providerBase).
pub fn provider_base(provider: &str) -> &str {
    provider.split(':').next().unwrap_or(provider)
}

/// How analytics names an agent: its built-in id, anything else "other" (agentKind).
pub fn agent_kind(provider: &str, builtins: &[String]) -> String {
    let base = provider_base(provider);
    if builtins.iter().any(|builtin| builtin == base) { base.to_owned() } else { "other".to_owned() }
}

/// Whether a config has the fields a client needs.
pub fn is_valid_config(config: &Value) -> bool {
    !config["key"].as_str().unwrap_or("").is_empty() && !config["host"].as_str().unwrap_or("").is_empty()
}

/// An event with its properties and timestamp.
pub fn event(name: &str, properties: Value) -> Value {
    json!({"event": name, "properties": properties, "timestamp": Value::Null})
}

/// Properties every event carries.
pub fn base_properties(distinct_id: &str, version: &str, os: &str, arch: &str) -> Value {
    json!({
        "distinct_id": distinct_id,
        "app": "desktop",
        "app_version": version,
        "os": os,
        "arch": arch,
        "$lib": "appubot-desktop",
    })
}

/// Queue after adding an event: oldest events go first past MAX_QUEUE.
pub fn capture(queue: &[Value], next: Value) -> Vec<Value> {
    let mut out = queue.to_vec();
    out.push(next);
    if out.len() > MAX_QUEUE {
        out.drain(0..out.len() - MAX_QUEUE);
    }
    out
}

/// Whether a flush should start now.
pub fn should_flush(queue_len: usize, sending: bool) -> bool {
    !sending && queue_len >= FLUSH_AT
}

/// The batch a flush takes: everything waiting.
pub fn take_batch(queue: &[Value]) -> Vec<Value> {
    queue.to_vec()
}

/// Failed events folded back in, keeping the newest that fit (flush's catch).
pub fn requeue(failed: &[Value], queue: &[Value]) -> Vec<Value> {
    let room = MAX_QUEUE.saturating_sub(queue.len());
    if room == 0 {
        return queue.to_vec();
    }
    let keep = failed.len().saturating_sub(room);
    let mut out: Vec<Value> = failed[keep..].to_vec();
    out.extend_from_slice(queue);
    out.truncate(MAX_QUEUE);
    out
}

/// Deadline for the final flush on quit.
pub fn stop_deadline(now_ms: u64) -> u64 {
    now_ms + STOP_TIMEOUT_MS
}

/// Whether the quit wait is over.
pub fn should_stop(now_ms: u64, deadline_ms: u64) -> bool {
    now_ms >= deadline_ms
}

/// Whether an event name is usable.
pub fn is_valid_event(name: &str) -> bool {
    !name.trim().is_empty()
}

/// Number of properties in an event.
pub fn property_count(event: &Value) -> usize {
    event["properties"].as_object().map_or(0, |properties| properties.len())
}

/// One line describing an event.
pub fn event_line(event: &Value) -> String {
    format!("{} · {} props", event["event"].as_str().unwrap_or(""), property_count(event))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(queue_len: usize, sending: bool) -> Vec<(&'static str, String)> {
    vec![
        ("queue", count_label(queue_len)),
        ("flush", count_label(FLUSH_AT)),
        ("max", count_label(MAX_QUEUE)),
        ("sending", if sending { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builtins() -> Vec<String> {
        vec!["claude-code".to_owned(), "codex".to_owned()]
    }

    #[test]
    fn providers() {
        assert_eq!(provider_base("claude-code:work"), "claude-code");
        assert_eq!(provider_base("codex"), "codex");
        assert_eq!(agent_kind("claude-code:work", &builtins()), "claude-code");
        assert_eq!(agent_kind("codex", &builtins()), "codex");
        assert_eq!(agent_kind("other", &builtins()), "other");
        assert!(is_valid_config(&json!({"key":"k","host":"h"})));
        assert!(!is_valid_config(&json!({"key":"","host":"h"})));
    }

    #[test]
    fn queue_rules() {
        assert_eq!(FLUSH_EVERY_MS, 30_000);
        assert_eq!(FLUSH_AT, 20);
        assert_eq!(MAX_QUEUE, 500);
        assert_eq!(STOP_TIMEOUT_MS, 2_000);
        assert!(!should_flush(19, false));
        assert!(should_flush(20, false));
        assert!(!should_flush(20, true));
        let mut queue: Vec<Value> = Vec::new();
        for index in 0..MAX_QUEUE + 2 {
            queue = capture(&queue, json!({"event":format!("e{index}")}));
        }
        assert_eq!(queue.len(), MAX_QUEUE);
        assert_eq!(queue[0]["event"], "e2");
        let failed: Vec<Value> = (0..3).map(|n| json!({"event":format!("f{n}")})).collect();
        let merged = requeue(&failed, &queue);
        assert_eq!(merged.len(), MAX_QUEUE);
        assert_eq!(merged[0]["event"], "f0");
        assert_eq!(take_batch(&failed).len(), 3);
    }

    #[test]
    fn events_and_timing() {
        let props = base_properties("id", "1.0", "windows", "x64");
        assert_eq!(props["app"], "desktop");
        let event = event("app_opened", props);
        assert_eq!(event["event"], "app_opened");
        assert_eq!(property_count(&event), 6);
        assert!(is_valid_event("app_opened"));
        assert!(!is_valid_event("  "));
        assert!(event_line(&event).contains("app_opened"));
        assert_eq!(stop_deadline(100), 2_100);
        assert!(!should_stop(2_099, 2_100));
        assert!(should_stop(2_100, 2_100));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(3, false).len(), 4);
    }
}
