#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/core/subscriptions.ts`: subscription rows, the
//! providers switched on and the model chip. Only `botInsights` calls this.

use serde_json::{Map, Value, json};

/// Anthropic's provider id, the one whose chip keeps the model name.
pub const ANTHROPIC_PROVIDER: &str = "anthropic";

/// Terminal tool that stands in for a missing Anthropic subscription.
pub const CLAUDE_CODE_TOOL: &str = "claude_code";

/// Fields a subscription row carries (SubscriptionStatus).
pub const STATUS_FIELDS: [&str; 6] = ["provider", "tool", "installed", "on", "signIn", "installUrl"];

/// Valid subscription rows from a host response; invalid rows are dropped (setSubscriptions).
pub fn read_subscriptions(value: &Value) -> Vec<Value> {
    let Some(array) = value.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(array.len());
    for raw in array {
        let Some(object) = raw.as_object() else {
            continue;
        };
        let Some(provider) = object.get("provider").and_then(Value::as_str) else {
            continue;
        };
        let Some(tool) = object.get("tool").and_then(Value::as_str) else {
            continue;
        };
        let mut row = Map::new();
        row.insert("provider".to_owned(), Value::String(provider.to_owned()));
        row.insert("tool".to_owned(), Value::String(tool.to_owned()));
        row.insert(
            "installed".to_owned(),
            Value::Bool(object.get("installed").and_then(Value::as_bool).unwrap_or(false)),
        );
        row.insert("on".to_owned(), Value::Bool(object.get("on").and_then(Value::as_bool).unwrap_or(false)));
        for field in ["signIn", "installUrl"] {
            let text = object.get(field).and_then(Value::as_str).unwrap_or("");
            row.insert(field.to_owned(), Value::String(text.to_owned()));
        }
        out.push(Value::Object(row));
    }
    out
}

/// A provider's row, if it has one (subscription).
pub fn subscription<'a>(rows: &'a [Value], provider: &str) -> Option<&'a Value> {
    rows.iter().find(|row| row["provider"].as_str() == Some(provider))
}

/// Providers whose switch is on (subscribedProviders).
pub fn subscribed_providers(rows: &[Value]) -> Vec<String> {
    let mut out = Vec::new();
    for provider in
        rows.iter().filter(|row| row["on"].as_bool() == Some(true)).filter_map(|row| row["provider"].as_str())
    {
        if !out.iter().any(|existing| existing == provider) {
            out.push(provider.to_owned());
        }
    }
    out
}

/// Whether a provider's subscription switch is on.
pub fn is_subscribed(rows: &[Value], provider: &str) -> bool {
    subscription(rows, provider).is_some_and(|row| row["on"].as_bool() == Some(true))
}

/// Whether a provider's terminal tool is installed.
pub fn is_installed(rows: &[Value], provider: &str) -> bool {
    subscription(rows, provider).is_some_and(|row| row["installed"].as_bool() == Some(true))
}

/// The terminal tool that answers for a provider.
pub fn tool_for(rows: &[Value], provider: &str) -> Option<&str> {
    subscription(rows, provider).and_then(|row| row["tool"].as_str())
}

/// Whether a switched-on provider still needs its tool installed.
pub fn needs_install(rows: &[Value], provider: &str) -> bool {
    is_subscribed(rows, provider) && !is_installed(rows, provider)
}

/// Number of providers with an installed, switched-on tool.
pub fn ready_count(rows: &[Value]) -> usize {
    rows.iter().filter(|row| row["on"].as_bool() == Some(true) && row["installed"].as_bool() == Some(true)).count()
}

/// Number of providers with an installed tool.
pub fn installed_count(rows: &[Value]) -> usize {
    rows.iter().filter(|row| row["installed"].as_bool() == Some(true)).count()
}

/// Number of providers with their switch on.
pub fn on_count(rows: &[Value]) -> usize {
    subscribed_providers(rows).len()
}

/// Rows after a switch is toggled, preserving order and adding a missing provider.
pub fn set_subscription(rows: &[Value], provider: &str, on: bool, tool: &str) -> Vec<Value> {
    let mut out: Vec<Value> = rows.to_vec();
    if let Some(row) = out.iter_mut().find(|row| row["provider"].as_str() == Some(provider)) {
        if let Some(object) = row.as_object_mut() {
            object.insert("on".to_owned(), Value::Bool(on));
        }
        return out;
    }
    let mut row = Map::new();
    row.insert("provider".to_owned(), Value::String(provider.to_owned()));
    row.insert("tool".to_owned(), Value::String(tool.to_owned()));
    row.insert("installed".to_owned(), Value::Bool(false));
    row.insert("on".to_owned(), Value::Bool(on));
    out.push(Value::Object(row));
    out
}

/// First switched-on and installed provider.
pub fn first_ready_provider(rows: &[Value]) -> Option<String> {
    rows.iter()
        .find(|row| row["on"].as_bool() == Some(true) && row["installed"].as_bool() == Some(true))
        .and_then(|row| row["provider"].as_str())
        .map(str::to_owned)
}

/// Text shown on the model chip (chipLabel).
pub fn chip_label(rows: &[Value], provider: &str, model: &str) -> String {
    if !is_subscribed(rows, provider) {
        return model.to_owned();
    }
    let tool = tool_for(rows, provider).unwrap_or("");
    if provider == ANTHROPIC_PROVIDER && !model.is_empty() { format!("{model} · {tool}") } else { tool.to_owned() }
}

/// The model part of a chip, when the provider keeps it.
pub fn model_suffix(provider: &str, model: &str) -> &str {
    if provider == ANTHROPIC_PROVIDER { model } else { "" }
}

/// One line describing a subscription row (subscriptionLine).
pub fn subscription_line(row: &Value) -> String {
    let provider = row["provider"].as_str().unwrap_or("");
    let label = crate::bdots_providers::provider_label(provider);
    let tool = row["tool"].as_str().unwrap_or("");
    let state = if row["on"].as_bool() == Some(true) { "on" } else { "off" };
    format!("{label} · {tool} · {state}")
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(rows: &[Value]) -> Vec<(&'static str, String)> {
    vec![
        ("providers", count_label(rows.len())),
        ("on", count_label(on_count(rows))),
        ("installed", count_label(installed_count(rows))),
        ("ready", count_label(ready_count(rows))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<Value> {
        read_subscriptions(&json!([
            {"provider":"anthropic","tool":"claude_code","installed":true,"on":true,"signIn":"/login","installUrl":"https://example.test"},
            {"provider":"openai","tool":"codex","installed":false,"on":true}
        ]))
    }

    #[test]
    fn parsing() {
        assert_eq!(STATUS_FIELDS.len(), 6);
        let parsed = rows();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0]["tool"], "claude_code");
        assert!(read_subscriptions(&json!({"provider":"x"})).is_empty());
        assert!(read_subscriptions(&json!([{"provider":"x","tool":7,"installed":true,"on":true}])).is_empty());
    }

    #[test]
    fn lookups() {
        let rows = rows();
        assert_eq!(subscription(&rows, "anthropic").map(|row| row["tool"].as_str().unwrap_or("")), Some("claude_code"));
        assert!(subscription(&rows, "missing").is_none());
        assert_eq!(subscribed_providers(&rows), ["anthropic", "openai"]);
        assert!(is_subscribed(&rows, "openai"));
        assert!(!is_subscribed(&rows, "missing"));
        assert!(is_installed(&rows, "anthropic"));
        assert!(!needs_install(&rows, "anthropic"));
        assert!(needs_install(&rows, "openai"));
        assert_eq!(tool_for(&rows, "openai"), Some("codex"));
        assert_eq!(ready_count(&rows), 1);
        assert_eq!(installed_count(&rows), 1);
        assert_eq!(on_count(&rows), 2);
        assert_eq!(first_ready_provider(&rows).as_deref(), Some("anthropic"));
    }

    #[test]
    fn chips_and_edits() {
        let rows = rows();
        assert_eq!(chip_label(&rows, "anthropic", "Opus"), "Opus · claude_code");
        assert_eq!(chip_label(&rows, "anthropic", ""), "claude_code");
        assert_eq!(chip_label(&rows, "openai", "GPT-5"), "GPT-5");
        assert_eq!(chip_label(&rows, "missing", "Fallback"), "Fallback");
        assert_eq!(model_suffix("anthropic", "Opus"), "Opus");
        assert_eq!(model_suffix("openai", "GPT-5"), "");
        let toggled = set_subscription(&rows, "anthropic", false, "claude_code");
        assert!(!is_subscribed(&toggled, "anthropic"));
        assert_eq!(toggled.len(), 2);
        let added = set_subscription(&rows, "other", true, "tool");
        assert_eq!(added.len(), 3);
    }

    #[test]
    fn presentation() {
        let rows = rows();
        assert!(subscription_line(&rows[0]).contains("claude_code"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&rows).len(), 4);
    }
}
