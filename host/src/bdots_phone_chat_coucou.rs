#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/core/phone-chat.ts`: model ids, allowed lists and
//! the providers worth offering in the phone chat. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Maximum number of allowed models (MAX_ALLOWED).
pub const MAX_ALLOWED: usize = 50;

/// Providers with a model catalog in the phone chat.
pub const CHAT_PROVIDERS: [&str; 5] = ["anthropic", "openai", "gemini", "openrouter", "custom"];

/// Default models offered per provider.
pub const DEFAULT_MODELS: [(&str, &str); 5] = [
    ("anthropic", "claude-sonnet-4-5"),
    ("openai", "gpt-5"),
    ("gemini", "gemini-2.5-pro"),
    ("openrouter", "anthropic/claude-sonnet-4.5"),
    ("custom", "local"),
];

/// An id of the form `provider/model` (modelId).
pub fn model_id(provider: &str, model: &str) -> String {
    format!("{provider}/{model}")
}

/// The provider part of an id, or null when unknown (providerOf).
pub fn provider_of(id: &str) -> Option<&'static str> {
    let at = id.find('/')?;
    if at == 0 || at + 1 >= id.len() {
        return None;
    }
    let provider = &id[..at];
    CHAT_PROVIDERS.iter().find(|candidate| **candidate == provider).copied()
}

/// The model part of an id, or an empty string.
pub fn model_of(id: &str) -> &str {
    id.find('/').map_or("", |at| &id[at + 1..])
}

/// `allowed` with `id` ticked or unticked, without duplicates and capped (toggleModel).
pub fn toggle_model(allowed: &[String], id: &str, on: bool) -> Vec<String> {
    let mut rest: Vec<String> = allowed.iter().filter(|value| value.as_str() != id).cloned().collect();
    if on {
        rest.push(id.to_owned());
    }
    rest.truncate(MAX_ALLOWED);
    rest
}

/// Whether a model id is in the allowed list (isAllowed).
pub fn is_allowed(allowed: &[String], id: &str) -> bool {
    allowed.iter().any(|value| value == id)
}

/// Providers worth offering: a key for cloud ones, an address for servers (usableProviders).
pub fn usable_providers(has_key: &Value, urls: &Value) -> Vec<&'static str> {
    CHAT_PROVIDERS
        .iter()
        .filter(|provider| {
            let needs_url = **provider == "custom" || **provider == "openrouter";
            if needs_url {
                urls[**provider].as_str().is_some_and(|url| !url.is_empty())
            } else {
                has_key[**provider].as_bool() == Some(true)
            }
        })
        .copied()
        .collect()
}

/// The bare model ids of `allowed` that belong to `provider` (modelsOf).
pub fn models_of(allowed: &[String], provider: &str) -> Vec<String> {
    allowed.iter().filter(|id| provider_of(id) == Some(provider)).map(|id| model_of(id).to_owned()).collect()
}

/// Default allowed list: one model per provider (defaultAllowed).
pub fn default_allowed() -> Vec<String> {
    DEFAULT_MODELS.iter().map(|(provider, model)| model_id(provider, model)).collect()
}

/// The chip shown for a selected model.
pub fn model_chip(id: &str) -> String {
    match provider_of(id) {
        Some(provider) => format!("{provider}: {}", model_of(id)),
        None => id.to_owned(),
    }
}

/// Whether a provider has a model catalog.
pub fn has_catalog(provider: &str) -> bool {
    CHAT_PROVIDERS.contains(&provider)
}

/// Default model of a provider, or an empty string.
pub fn default_model(provider: &str) -> &'static str {
    DEFAULT_MODELS.iter().find(|(id, _)| *id == provider).map_or("", |(_, model)| *model)
}

/// Number of allowed ids for a provider.
pub fn allowed_for(allowed: &[String], provider: &str) -> usize {
    models_of(allowed, provider).len()
}

/// First allowed model of a provider, if any.
pub fn first_model(allowed: &[String], provider: &str) -> Option<String> {
    models_of(allowed, provider).into_iter().next()
}

/// All allowed ids with a valid provider prefix.
pub fn valid_allowed(allowed: &[String]) -> Vec<String> {
    allowed.iter().filter(|id| provider_of(id).is_some()).cloned().collect()
}

/// Add a model when it is not already allowed (addModel).
pub fn add_model(allowed: &[String], id: &str) -> Vec<String> {
    if is_allowed(allowed, id) { allowed.to_vec() } else { toggle_model(allowed, id, true) }
}

/// Remove a model when it is allowed (removeModel).
pub fn remove_model(allowed: &[String], id: &str) -> Vec<String> {
    if is_allowed(allowed, id) { toggle_model(allowed, id, false) } else { allowed.to_vec() }
}

/// One line describing the phone chat catalog (chatLine).
pub fn chat_line(allowed: usize, providers: usize) -> String {
    format!("{allowed} · {providers}")
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(allowed: usize, providers: usize, max: usize, capped: bool) -> Vec<(&'static str, String)> {
    vec![
        ("allowed", count_label(allowed)),
        ("providers", count_label(providers)),
        ("max", count_label(max)),
        ("capped", if capped { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_ids() {
        assert_eq!(MAX_ALLOWED, 50);
        assert_eq!(CHAT_PROVIDERS.len(), 5);
        assert_eq!(DEFAULT_MODELS.len(), 5);
        assert_eq!(model_id("openai", "gpt-5"), "openai/gpt-5");
        assert_eq!(provider_of("openai/gpt-5"), Some("openai"));
        assert_eq!(provider_of("unknown/x"), None);
        assert_eq!(provider_of("bad"), None);
        assert_eq!(model_of("openai/gpt-5"), "gpt-5");
        assert_eq!(model_of("bad"), "");
        assert!(has_catalog("gemini"));
        assert!(!has_catalog("other"));
        assert_eq!(default_model("openai"), "gpt-5");
        assert_eq!(default_model("other"), "");
    }

    #[test]
    fn allowed_lists() {
        let allowed = vec!["openai/gpt-5".to_owned(), "gemini/gemini-2.5-pro".to_owned()];
        let on = toggle_model(&allowed, "openai/gpt-5-mini", true);
        assert_eq!(on.len(), 3);
        assert!(is_allowed(&on, "openai/gpt-5-mini"));
        let off = toggle_model(&allowed, "openai/gpt-5", false);
        assert_eq!(off.len(), 1);
        assert_eq!(toggle_model(&allowed, "openai/gpt-5", true).len(), 2);
        let defaults = default_allowed();
        assert_eq!(defaults.len(), 5);
        assert_eq!(models_of(&defaults, "openai"), vec!["gpt-5"]);
        assert!(models_of(&defaults, "unknown").is_empty());
        assert_eq!(allowed_for(&defaults, "openai"), 1);
        assert_eq!(first_model(&defaults, "openai").as_deref(), Some("gpt-5"));
        assert_eq!(valid_allowed(&["openai/gpt-5".to_owned(), "bad".to_owned()]).len(), 1);
        assert_eq!(add_model(&allowed, "openai/gpt-5").len(), 2);
        assert_eq!(add_model(&allowed, "openai/gpt-5-mini").len(), 3);
        assert_eq!(remove_model(&allowed, "openai/gpt-5").len(), 1);
        assert_eq!(remove_model(&allowed, "missing").len(), 2);
        let many: Vec<String> = (0..60).map(|i| model_id("openai", &format!("m{i}"))).collect();
        assert_eq!(toggle_model(&many, "openai/extra", true).len(), MAX_ALLOWED);
    }

    #[test]
    fn providers_and_presentation() {
        let has_key = json!({"openai": true, "gemini": false});
        let urls = json!({"custom": "http://localhost", "openrouter": ""});
        let usable = usable_providers(&has_key, &urls);
        assert_eq!(usable, vec!["openai", "custom"]);
        assert_eq!(model_chip("openai/gpt-5"), "openai: gpt-5");
        assert_eq!(model_chip("bad"), "bad");
        assert_eq!(chat_line(5, 3), "5 · 3");
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(5, 2, 50, false).len(), 4);
    }
}
