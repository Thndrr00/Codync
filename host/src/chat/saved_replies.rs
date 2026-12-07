//! Saved replies as text to insert: variables (`{{bot}}`, `{{computer}}`, `{{date}}`, `{{time}}`, `{{datetime}}`) are
//! filled from the chat and this computer when the reply is inserted, so one snippet reads right in every chat
//! (`expandSavedReply`). A placeholder this host doesn't fill stays as typed: a bot's own `{{topic}}` reaches it intact.

use crate::hub::Hub;
use anyhow::{Context, Result};
use serde_json::{Value, json};

/// The reply text's longest expansion, in characters.
const MAX_EXPANDED: usize = 64 * 1024;

/// `expandSavedReply {botId, text}` → `{text, variables}`: `text` with every known variable replaced, and the
/// `variables` that were filled (`name`, `value`), in the order they first appear.
pub fn expand(hub: &Hub, bot: &str, text: &str) -> Result<Value> {
    let name = hub.store.bot(bot)?.filter(|row| !row.deleted).context("Bot is no longer available.")?.config.name;
    let now = chrono::Local::now();
    let fills = [
        ("bot", name),
        ("computer", crate::service::host_name()),
        ("date", now.format("%Y-%m-%d").to_string()),
        ("time", now.format("%H:%M").to_string()),
        ("datetime", now.format("%Y-%m-%d %H:%M").to_string()),
    ];
    let mut filled: Vec<(&str, String)> = Vec::new();
    let mut expanded = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        expanded.push_str(&rest[..open]);
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else {
            // An unclosed `{{` is text, not a variable.
            expanded.push_str("{{");
            rest = after;
            continue;
        };
        let placeholder = &after[..close];
        match fills.iter().find(|(key, _)| *key == placeholder) {
            Some((key, value)) => {
                expanded.push_str(value);
                if !filled.iter().any(|(name, _)| name == key) {
                    filled.push((key, value.clone()));
                }
            }
            // Unknown: keep the braces exactly as the user typed them.
            None => {
                expanded.push_str("{{");
                expanded.push_str(placeholder);
                expanded.push_str("}}");
            }
        }
        rest = &after[close + 2..];
    }
    expanded.push_str(rest);
    if expanded.chars().count() > MAX_EXPANDED {
        anyhow::bail!("The reply is longer than 64 KB once its variables are filled.");
    }
    let variables: Vec<Value> = filled.into_iter().map(|(name, value)| json!({"name": name, "value": value})).collect();
    Ok(json!({"text": expanded, "variables": variables}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;
    use std::sync::Arc;

    fn fixture() -> (Arc<Hub>, String) {
        let dir = std::env::temp_dir().join(format!("codync-saved-replies-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": "b", "name": "Builder", "cwd": "/tmp"})).unwrap();
        store.save_bot(&cfg).unwrap();
        let identity = crate::remote::identity::Identity::load_or_create(&dir).unwrap();
        (Hub::new(store, "test".into(), identity, "token".into(), 19223), "b".to_owned())
    }

    #[test]
    fn known_variables_fill_and_unknown_ones_stay_verbatim() {
        let (hub, bot) = fixture();
        let answer = expand(&hub, &bot, "Hi from {{bot}}, {{date}} at {{time}}. Keep {{topic}} as is.").unwrap();
        let text = answer["text"].as_str().unwrap();
        assert!(text.starts_with("Hi from Builder, "), "{text}");
        assert!(text.ends_with("Keep {{topic}} as is."), "an unknown placeholder is untouched");
        let names: Vec<&str> =
            answer["variables"].as_array().unwrap().iter().filter_map(|v| v["name"].as_str()).collect();
        assert_eq!(names, ["bot", "date", "time"], "only the filled ones, once each");
        assert!(expand(&hub, "missing", "{{bot}}").is_err(), "a hidden bot fills nothing");
        assert!(expand(&hub, &bot, "no variables").unwrap()["variables"].as_array().unwrap().is_empty());
    }
}
