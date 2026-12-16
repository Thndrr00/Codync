#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/backups.ts`
//! (Apache 2.0): which model a chat's turn goes to when its own can't answer, how long a
//! failed model is passed over and how the candidates are ordered. Only `botInsights` calls this.

use serde_json::{Value, json};

/// A model that just hit its plan limit is passed over this long.
pub const STRIKE_LIMIT_MS: u64 = 15 * 60_000;

/// A model that just failed to sign in is passed over this long.
pub const STRIKE_SIGN_IN_MS: u64 = 10 * 60_000;

/// A model that just went down is passed over this long.
pub const STRIKE_DOWN_MS: u64 = 5 * 60_000;

/// Separator of a strike's scope, provider and model.
pub const KEY_SEP: &str = "\u{0}";

/// Failure kind for a used-up plan.
pub const KIND_LIMIT: &str = "limit";

/// Failure kind for a signed-out agent.
pub const KIND_SIGN_IN: &str = "sign-in";

/// Failure kind for a model that can't answer.
pub const KIND_DOWN: &str = "down";

/// How long a failure kind is passed over.
pub fn strike_ms(reason: &str) -> u64 {
    match reason {
        KIND_LIMIT => STRIKE_LIMIT_MS,
        KIND_SIGN_IN => STRIKE_SIGN_IN_MS,
        _ => STRIKE_DOWN_MS,
    }
}

/// The broad kind of a failed turn's error.
pub fn failure_kind(error: &str) -> &'static str {
    let text = error.to_lowercase();
    let has = |markers: &[&str]| markers.iter().any(|marker| text.contains(marker));
    if has(&["usage limit", "rate limit", "quota", "limit reached", "limits reached", "out of usage"]) {
        KIND_LIMIT
    } else if has(&["sign in", "sign-in", "signed out", "logged out", "unauthorized", "401", "authentication"]) {
        KIND_SIGN_IN
    } else if has(&["network", "offline", "enotfound", "econn", "etimedout", "timeout", "connection"]) {
        "network"
    } else if has(&["stopped", "cancelled", "canceled", "aborted"]) {
        "stopped"
    } else if has(&["not installed", "not found", "enoent", "command not found"]) {
        "not-installed"
    } else if has(&["model", "overloaded", "capacity", "unavailable"]) {
        "model"
    } else {
        "other"
    }
}

/// Whether a backup answers for a failed turn, and which reason.
pub fn backup_reason(error: &str) -> Option<&'static str> {
    match failure_kind(error) {
        KIND_LIMIT => Some(KIND_LIMIT),
        KIND_SIGN_IN => Some(KIND_SIGN_IN),
        "network" | "stopped" | "not-installed" | "model" => Some(KIND_DOWN),
        _ => None,
    }
}

/// Whether two models name the same provider and model.
pub fn same_model(left: &Value, right: &Value) -> bool {
    left["providerId"].as_str() == right["providerId"].as_str()
        && left["modelId"].as_str().unwrap_or("") == right["modelId"].as_str().unwrap_or("")
}

/// The chat's own model: what it went back to last, or what it is on.
pub fn own_model(thread: &Value) -> Value {
    let own = thread.get("fallback").filter(|fallback| fallback.is_object()).unwrap_or(thread);
    let mut out = json!({"providerId": own["providerId"].as_str().unwrap_or("")});
    if let Some(model) = own["modelId"].as_str().filter(|model| !model.is_empty()) {
        out["modelId"] = Value::String(model.to_owned());
    }
    if let Some(effort) = own["effortId"].as_str().filter(|effort| !effort.is_empty()) {
        out["effort"] = Value::String(effort.to_owned());
    }
    out
}

/// The strike map key of a model in a scope.
pub fn model_key(scope: &str, model: &Value) -> String {
    format!(
        "{scope}{KEY_SEP}{}{KEY_SEP}{}",
        model["providerId"].as_str().unwrap_or(""),
        model["modelId"].as_str().unwrap_or("")
    )
}

/// Why a provider can't answer right now, if it can't (blocked's first checks).
pub fn provider_blocked(provider: Option<&Value>) -> Option<&'static str> {
    let provider = provider?;
    if provider["enabled"].as_bool() == Some(false) || provider["authStatus"].as_str() == Some("not_installed") {
        return Some(KIND_DOWN);
    }
    if provider["auth"]["state"].as_str() == Some("logged_out") {
        return Some(KIND_SIGN_IN);
    }
    None
}

/// Why a model can't answer now: provider, plan limit or a strike; undefined when it can.
pub fn blocked(
    provider: Option<&Value>,
    limit_out: bool,
    limit_back_at: Option<u64>,
    strike: Option<&Value>,
    now: u64,
) -> Option<(&'static str, Option<u64>)> {
    if let Some(reason) = provider_blocked(provider) {
        return Some((reason, None));
    }
    if limit_out {
        return Some((KIND_LIMIT, limit_back_at));
    }
    let strike = strike?;
    let until = strike["until"].as_u64().unwrap_or(0);
    if until > now {
        let reason = match strike["reason"].as_str().unwrap_or(KIND_DOWN) {
            KIND_LIMIT => KIND_LIMIT,
            KIND_SIGN_IN => KIND_SIGN_IN,
            _ => KIND_DOWN,
        };
        return Some((reason, Some(until)));
    }
    None
}

/// The until a strike records: the plan's reset, or the strike window.
pub fn strike_until(reason: &str, back_at: Option<u64>, now: u64) -> u64 {
    back_at.filter(|back_at| *back_at > now).unwrap_or_else(|| now.saturating_add(strike_ms(reason)))
}

/// A strike entry as stored.
pub fn strike_entry(reason: &str, back_at: Option<u64>, now: u64) -> Value {
    json!({"reason": reason, "until": strike_until(reason, back_at, now)})
}

/// The chat's own model, then the bot's backups, each once (candidates).
pub fn candidates(backups: &[Value], own: &Value) -> Vec<Value> {
    let mut out = vec![own.clone()];
    for backup in backups {
        if !out.iter().any(|candidate| same_model(candidate, backup)) {
            out.push(backup.clone());
        }
    }
    out
}

/// Whether a model was already tried this turn.
pub fn was_tried(tried: &[Value], model: &Value) -> bool {
    tried.iter().any(|candidate| same_model(candidate, model))
}

/// The first candidate that can answer, skipping tried and blocked ones.
pub fn pick(candidates: &[Value], tried: &[Value], blocked: &[bool]) -> Option<Value> {
    candidates
        .iter()
        .enumerate()
        .find(|(index, candidate)| !blocked.get(*index).copied().unwrap_or(false) && !was_tried(tried, candidate))
        .map(|(_, candidate)| candidate.clone())
}

/// The model's own name, or the agent's id on its default model.
pub fn label(model: &Value, name: Option<&str>) -> String {
    match model["modelId"].as_str().filter(|model| !model.is_empty()) {
        Some(model_id) => name.unwrap_or(model_id).to_owned(),
        None => model["providerId"].as_str().unwrap_or("").to_owned(),
    }
}

/// Short label of a backup reason.
pub fn reason_label(reason: &str) -> &'static str {
    match reason {
        KIND_LIMIT => "Plan limit",
        KIND_SIGN_IN => "Sign in needed",
        KIND_DOWN => "Unavailable",
        _ => "Other",
    }
}

/// Whole seconds left of a strike.
pub fn seconds_left(until: u64, now: u64) -> u64 {
    until.saturating_sub(now) / 1_000
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(backups: usize, strikes: usize, now: u64) -> Vec<(&'static str, String)> {
    vec![
        ("backups", count_label(backups)),
        ("strikes", count_label(strikes)),
        ("limit", count_label((strike_ms(KIND_LIMIT) / 60_000) as usize)),
        ("down", count_label((strike_ms(KIND_DOWN) / 60_000) as usize)),
        ("now", count_label((now / 1_000) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(provider: &str, id: Option<&str>) -> Value {
        let mut out = json!({"providerId": provider});
        if let Some(id) = id {
            out["modelId"] = Value::String(id.to_owned());
        }
        out
    }

    #[test]
    fn reasons() {
        assert_eq!(STRIKE_LIMIT_MS, 900_000);
        assert_eq!(STRIKE_SIGN_IN_MS, 600_000);
        assert_eq!(STRIKE_DOWN_MS, 300_000);
        assert_eq!(strike_ms("limit"), STRIKE_LIMIT_MS);
        assert_eq!(strike_ms("sign-in"), STRIKE_SIGN_IN_MS);
        assert_eq!(strike_ms("down"), STRIKE_DOWN_MS);
        assert_eq!(failure_kind("You hit the usage limit"), "limit");
        assert_eq!(failure_kind("Please sign in again"), "sign-in");
        assert_eq!(failure_kind("401 Unauthorized"), "sign-in");
        assert_eq!(failure_kind("ENOTFOUND api"), "network");
        assert_eq!(failure_kind("turn was stopped"), "stopped");
        assert_eq!(failure_kind("command not found"), "not-installed");
        assert_eq!(failure_kind("model overloaded"), "model");
        assert_eq!(failure_kind("something else"), "other");
        assert_eq!(backup_reason("rate limit"), Some("limit"));
        assert_eq!(backup_reason("logged out"), Some("sign-in"));
        assert_eq!(backup_reason("ETIMEDOUT"), Some("down"));
        assert_eq!(backup_reason("weird"), None);
        assert_eq!(reason_label("limit"), "Plan limit");
        assert_eq!(reason_label("sign-in"), "Sign in needed");
        assert_eq!(reason_label("down"), "Unavailable");
        assert_eq!(reason_label("other"), "Other");
    }

    #[test]
    fn models() {
        let one = model("codex", Some("gpt"));
        let same = model("codex", Some("gpt"));
        let other = model("codex", Some("o3"));
        assert!(same_model(&one, &same));
        assert!(!same_model(&one, &other));
        assert!(same_model(&model("codex", None), &model("codex", None)));
        let thread = json!({"providerId":"codex","modelId":"gpt","effortId":"high"});
        let own = own_model(&thread);
        assert_eq!(own["modelId"], "gpt");
        assert_eq!(own["effort"], "high");
        let fallback = json!({"fallback":{"providerId":"claude-code","modelId":"opus"},"providerId":"codex"});
        assert_eq!(own_model(&fallback)["providerId"], "claude-code");
        assert_eq!(own_model(&json!({"providerId":"codex"}))["providerId"], "codex");
        assert!(own_model(&json!({"providerId":"codex"})).get("modelId").is_none());
        assert_eq!(model_key("s", &one), "s\u{0}codex\u{0}gpt");
        assert_eq!(label(&one, Some("GPT")), "GPT");
        assert_eq!(label(&one, None), "gpt");
        assert_eq!(label(&model("codex", None), None), "codex");
    }

    #[test]
    fn blocked_models() {
        assert_eq!(provider_blocked(None), Some("down"));
        assert_eq!(provider_blocked(Some(&json!({"enabled":false}))), Some("down"));
        assert_eq!(provider_blocked(Some(&json!({"authStatus":"not_installed"}))), Some("down"));
        assert_eq!(provider_blocked(Some(&json!({"auth":{"state":"logged_out"}}))), Some("sign-in"));
        assert_eq!(provider_blocked(Some(&json!({"enabled":true,"auth":{"state":"logged_in"}}))), None);
        let ready = json!({"enabled":true,"auth":{"state":"logged_in"}});
        assert_eq!(blocked(Some(&ready), false, None, None, 1_000), None);
        assert_eq!(blocked(Some(&ready), true, Some(9_000), None, 1_000), Some(("limit", Some(9_000))));
        assert_eq!(blocked(None, false, None, None, 1_000), Some(("down", None)));
        assert_eq!(
            blocked(Some(&ready), false, None, Some(&json!({"reason":"sign-in","until":2_000})), 1_000),
            Some(("sign-in", Some(2_000)))
        );
        assert_eq!(
            blocked(Some(&ready), false, None, Some(&json!({"reason":"x","until":2_000})), 1_000),
            Some(("down", Some(2_000)))
        );
        assert_eq!(blocked(Some(&ready), false, None, Some(&json!({"reason":"down","until":500})), 1_000), None);
        assert_eq!(strike_until("limit", None, 0), STRIKE_LIMIT_MS);
        assert_eq!(strike_until("sign-in", None, 0), STRIKE_SIGN_IN_MS);
        assert_eq!(strike_until("down", Some(9_000), 0), 9_000);
        assert_eq!(strike_until("down", Some(0), 0), STRIKE_DOWN_MS);
        assert_eq!(strike_entry("limit", None, 0)["reason"], "limit");
        assert_eq!(seconds_left(9_000, 1_000), 8);
        assert_eq!(seconds_left(500, 1_000), 0);
    }

    #[test]
    fn picking() {
        let own = model("codex", Some("gpt"));
        let backups =
            vec![model("codex", Some("gpt")), model("claude-code", Some("opus")), model("claude-code", Some("opus"))];
        let all = candidates(&backups, &own);
        assert_eq!(all.len(), 2);
        assert_eq!(all[0]["providerId"], "codex");
        assert!(was_tried(&[own.clone()], &own));
        assert!(!was_tried(&[own.clone()], &backups[1]));
        assert_eq!(pick(&all, &[], &[]).unwrap()["providerId"], "codex");
        assert_eq!(pick(&all, &[own.clone()], &[]).unwrap()["providerId"], "claude-code");
        assert!(pick(&all, &[own.clone(), backups[1].clone()], &[]).is_none());
        assert_eq!(pick(&all, &[], &[true]).unwrap()["providerId"], "claude-code");
        assert!(pick(&all, &[], &[true, true]).is_none());
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1, 5_000).len(), 5);
    }
}
