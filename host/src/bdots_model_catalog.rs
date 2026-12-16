#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/modelCatalog.ts` (Apache 2.0): each agent's model catalog — what
//! a picker may show, when a kept catalog is stale and has to be read again, which id a session is sent
//! for a model, and what a session's own report teaches the catalog.
//!
//! `bdots_model_prefs` decides the effort a model runs at and `bdots_providers` names the agents; neither
//! keeps a catalog. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The file the catalog is kept in.
pub const CATALOG_FILE: &str = "model-catalog.json";

/// The file's shape: a kept catalog of another shape is read again.
pub const FORMAT: u32 = 1;

/// How long a kept catalog is good for a picker.
pub const CATALOG_STALE_MS: i64 = 5 * 60_000;

/// Models opened per batch while reading their levels.
pub const DISCOVERY_BATCH: usize = 24;

/// How soon an agent is read again when a read missed some levels.
pub const UNREAD_RETRY_MS: u64 = 60_000;

/// The agents whose models take their options from a catalog of their own.
pub const OWN_CATALOG: [&str; 2] = ["claude-code", "codex"];

/// Whether a provider's id is one of those (its base, before any account suffix).
pub fn has_own_catalog(provider: &str) -> bool {
    let base = provider_base(provider);
    OWN_CATALOG.contains(&base)
}

/// The provider an id belongs to, before its account suffix (`claude-code/work` → `claude-code`).
pub fn provider_base(provider: &str) -> &str {
    provider.split('/').next().unwrap_or(provider)
}

/// Whether a catalog kept for `version` still teaches today's agent (a new version reads the levels again).
pub fn levels_outlive(kept: Option<&str>, version: Option<&str>) -> bool {
    match (kept, version) {
        (Some(kept), Some(version)) => kept == version,
        // neither said: the levels stay
        (None, None) => true,
        _ => false,
    }
}

/// Whether a catalog has to be read again: past its time, or made for another version.
pub fn needs_read(
    checked_at: i64,
    version: Option<&str>,
    kept_version: Option<&str>,
    now_ms: i64,
    force: bool,
) -> bool {
    force
        || crate::bdots_connstate::is_stale(checked_at, now_ms, CATALOG_STALE_MS)
        || !levels_outlive(kept_version, version)
}

/// Whether a read's answer is worth keeping: a list with no models is no answer.
pub fn worth_keeping(models: usize) -> bool {
    models > 0
}

/// The route a session is sent for a model: the id its session lists for it, else the id as it is.
pub fn route_for(routes: &[Value], model_id: &str) -> String {
    routes
        .iter()
        .find(|route| route["model"].as_str() == Some(model_id) || route["id"].as_str() == Some(model_id))
        .and_then(|route| route["route"].as_str().or_else(|| route["sessionId"].as_str()))
        .map_or_else(|| model_id.to_owned(), str::to_owned)
}

/// A model as a picker lists it: id, name, its levels and which one is default.
pub fn model_row(id: &str, name: &str, efforts: &[String], default_effort: Option<&str>) -> Value {
    let mut out = json!({
        "id": crate::bdots_agent_input::clip(id, 200),
        "name": if name.trim().is_empty() { id } else { name },
        "efforts": efforts,
    });
    if let Some(default) = default_effort.filter(|level| efforts.iter().any(|seen| seen == level)) {
        out["defaultEffort"] = Value::String(default.to_owned());
    }
    out
}

/// Whether what a session reported for a model teaches the catalog something new.
pub fn levels_differ(known: Option<&Value>, efforts: &[String], default_effort: Option<&str>) -> bool {
    let Some(known) = known else {
        return true;
    };
    let same_default = known["defaultEffort"].as_str() == default_effort;
    let same_efforts = known["efforts"].as_array().is_some_and(|list| {
        list.len() == efforts.len() && list.iter().zip(efforts).all(|(a, b)| a.as_str() == Some(b.as_str()))
    });
    !(same_default && same_efforts)
}

/// How many batches a read of `models` takes.
pub fn batches_for(models: usize) -> usize {
    models.div_ceil(DISCOVERY_BATCH).max(usize::from(models > 0))
}

/// Whether a read got to every model's levels.
pub fn read_complete(models: usize, read_levels: usize) -> bool {
    models > 0 && read_levels >= models
}

/// When an agent whose read missed levels is read again.
pub fn retry_at(finished_at: u64, complete: bool) -> Option<u64> {
    if complete { None } else { Some(finished_at.saturating_add(UNREAD_RETRY_MS)) }
}

/// The catalog a picker shows while a read goes on, and what it says about the last one.
pub fn catalog_state(kept_models: usize, version: Option<&str>, error: Option<&str>, now_ms: i64) -> Value {
    let mut out = json!({
        "models": kept_models,
        "format": FORMAT,
        "stale": kept_models == 0,
    });
    if let Some(version) = version.filter(|text| !text.is_empty()) {
        out["version"] = Value::String(version.to_owned());
    }
    if let Some(error) = error.filter(|text| !text.is_empty()) {
        out["error"] = Value::String(crate::bdots_agent_input::clip(error, 240));
        out["stale"] = Value::Bool(true);
    }
    let _ = now_ms;
    out
}

/// The model a chat starts on: the one the catalog names, else the first.
pub fn default_model(models: &[Value], named: Option<&str>) -> Option<String> {
    if let Some(named) = named.filter(|id| !id.is_empty()) {
        if models.iter().any(|model| model["id"].as_str() == Some(named)) {
            return Some(named.to_owned());
        }
    }
    models.first().and_then(|model| model["id"].as_str()).filter(|id| !id.is_empty()).map(str::to_owned)
}

/// The models a picker lists: the catalog's, else the ones the agent is known to offer.
pub fn picker_models(catalog: &[Value], known: &[Value]) -> Vec<Value> {
    if catalog.is_empty() { known.to_vec() } else { catalog.to_vec() }
}

/// The levels a model shows when the catalog names none: the ones the agent is known to take.
pub fn fallback_efforts(known: Option<&Value>) -> Vec<String> {
    known
        .and_then(|known| known["efforts"].as_array())
        .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// The line a picker shows under an agent: how many models and how old its catalog is.
pub fn catalog_line(models: usize, checked_at: i64, now_ms: i64) -> String {
    if models == 0 {
        return "No models read yet".to_owned();
    }
    let age = now_ms.saturating_sub(checked_at).max(0);
    let minutes = age / 60_000;
    let when = if minutes < 1 {
        "just now".to_owned()
    } else if minutes < 60 {
        format!("{minutes} min ago")
    } else {
        format!("{} h ago", minutes / 60)
    };
    format!("{models} models, read {when}")
}

/// Summary rows for the card.
pub fn summary(agents: usize, models: usize, stale: bool) -> Vec<(&'static str, String)> {
    vec![
        ("agents", crate::bdots_desk::compact_count(agents as u64)),
        ("models", crate::bdots_desk::compact_count(models as u64)),
        ("stale", if stale { "yes" } else { "no" }.to_owned()),
        ("batch", crate::bdots_desk::compact_count(DISCOVERY_BATCH as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(CATALOG_FILE, "model-catalog.json");
        assert_eq!(FORMAT, 1);
        assert_eq!(CATALOG_STALE_MS, 300_000);
        assert_eq!(DISCOVERY_BATCH, 24);
        assert_eq!(OWN_CATALOG.len(), 2);
        assert_eq!(UNREAD_RETRY_MS, 60_000);
    }

    #[test]
    fn provider_ids() {
        assert_eq!(provider_base("claude-code/work"), "claude-code");
        assert_eq!(provider_base("codex"), "codex");
        assert!(has_own_catalog("claude-code"));
        assert!(has_own_catalog("codex/team"));
        assert!(!has_own_catalog("grok"));
        assert!(!has_own_catalog(""));
    }

    #[test]
    fn versions() {
        assert!(levels_outlive(Some("1.2"), Some("1.2")));
        assert!(!levels_outlive(Some("1.2"), Some("1.3")));
        assert!(!levels_outlive(Some("1.2"), None));
        assert!(levels_outlive(None, None));
    }

    #[test]
    fn reading_again() {
        let now = 10 * CATALOG_STALE_MS;
        assert!(needs_read(now, Some("1.0"), Some("1.0"), now, true));
        assert!(needs_read(0, Some("1.0"), Some("1.0"), now, false));
        assert!(needs_read(now - CATALOG_STALE_MS - 1, Some("1.0"), Some("1.0"), now, false));
        assert!(!needs_read(now - 1_000, Some("1.0"), Some("1.0"), now, false));
        assert!(needs_read(now - 1_000, Some("1.1"), Some("1.0"), now, false));
        assert!(!worth_keeping(0));
        assert!(worth_keeping(1));
    }

    #[test]
    fn routing() {
        let routes =
            vec![json!({"model": "opus-5.5", "route": "opus"}), json!({"id": "gpt-5", "sessionId": "gpt-5-codex"})];
        assert_eq!(route_for(&routes, "opus-5.5"), "opus");
        assert_eq!(route_for(&routes, "gpt-5"), "gpt-5-codex");
        assert_eq!(route_for(&routes, "sonnet"), "sonnet");
        assert_eq!(route_for(&[], "anything"), "anything");
    }

    #[test]
    fn rows() {
        let row = model_row("opus", "Opus", &["low".to_owned(), "high".to_owned()], Some("high"));
        assert_eq!(row["defaultEffort"], "high");
        assert_eq!(row["efforts"].as_array().unwrap().len(), 2);
        let unnamed = model_row("gpt-5", "  ", &[], None);
        assert_eq!(unnamed["name"], "gpt-5");
        assert!(unnamed.get("defaultEffort").is_none());
        // a default the model doesn't offer is dropped
        let wrong = model_row("x", "X", &["low".to_owned()], Some("high"));
        assert!(wrong.get("defaultEffort").is_none());
    }

    #[test]
    fn learning() {
        let known = json!({"efforts": ["low", "high"], "defaultEffort": "high"});
        assert!(!levels_differ(Some(&known), &["low".to_owned(), "high".to_owned()], Some("high")));
        assert!(levels_differ(Some(&known), &["low".to_owned()], Some("high")));
        assert!(levels_differ(Some(&known), &["low".to_owned(), "high".to_owned()], Some("low")));
        assert!(levels_differ(None, &[], None));
    }

    #[test]
    fn batches_and_retries() {
        assert_eq!(batches_for(0), 0);
        assert_eq!(batches_for(1), 1);
        assert_eq!(batches_for(24), 1);
        assert_eq!(batches_for(25), 2);
        assert_eq!(batches_for(100), 5);
        assert!(read_complete(10, 10));
        assert!(!read_complete(10, 9));
        assert!(!read_complete(0, 0));
        assert_eq!(retry_at(1_000, true), None);
        assert_eq!(retry_at(1_000, false), Some(1_000 + UNREAD_RETRY_MS));
    }

    #[test]
    fn showing() {
        let state = catalog_state(3, Some("1.2"), None, 0);
        assert_eq!(state["models"], 3);
        assert_eq!(state["version"], "1.2");
        assert_eq!(state["stale"], false);
        let empty = catalog_state(0, None, None, 0);
        assert_eq!(empty["stale"], true);
        assert!(empty.get("version").is_none());
        let failed = catalog_state(3, None, "timed out", 0);
        assert_eq!(failed["stale"], true);
        assert_eq!(failed["error"], "timed out");

        let models = vec![json!({"id": "a"}), json!({"id": "b"})];
        assert_eq!(default_model(&models, Some("b")).as_deref(), Some("b"));
        assert_eq!(default_model(&models, Some("zz")).as_deref(), Some("a"));
        assert_eq!(default_model(&models, None).as_deref(), Some("a"));
        assert_eq!(default_model(&[], None), None);
        assert_eq!(picker_models(&[], &models).len(), 2);
        assert_eq!(picker_models(&models, &[]).len(), 2);
        assert_eq!(fallback_efforts(Some(&json!({"efforts": ["low", "high"]}))), ["low", "high"]);
        assert!(fallback_efforts(None).is_empty());
        assert_eq!(catalog_line(0, 0, 0), "No models read yet");
        assert_eq!(catalog_line(3, 0, 30_000), "3 models, read just now");
        assert_eq!(catalog_line(3, 0, 5 * 60_000), "3 models, read 5 min ago");
        assert_eq!(catalog_line(3, 0, 3 * 3_600_000), "3 models, read 3 h ago");
        assert_eq!(summary(2, 6, false).len(), 4);
    }
}
