#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/credit.ts` (Apache 2.0):
//! the launch credit's agent, model rules, amounts and Claude Code environment. Only `botInsights`
//! calls this.

use serde_json::{Map, Value, json};

/// Provider id of the credit agent.
pub const APPUBOT_AI_ID: &str = "appubot-ai";

/// Agent name of the launch gift (PROMO_AGENT_NAME).
pub const PROMO_AGENT_NAME: &str = "Claude";

/// Profile name of the launch gift (PROMO_PROFILE_NAME).
pub const PROMO_PROFILE_NAME: &str = "AppuBot Launch Gift";

/// Environment Claude Code reads from the credit.
pub const ENV_KEYS: [&str; 9] = [
    "ANTHROPIC_BASE_URL",
    "ANTHROPIC_AUTH_TOKEN",
    "CLAUDE_CODE_DISABLE_FAST_MODE",
    "ANTHROPIC_MODEL",
    "CLAUDE_CODE_SUBAGENT_MODEL",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    "ANTHROPIC_DEFAULT_SONNET_MODEL",
    "ANTHROPIC_DEFAULT_OPUS_MODEL",
    "ANTHROPIC_DEFAULT_FABLE_MODEL",
];

/// Whether a provider is the credit agent (isAppubotAi).
pub fn is_appubot_ai(provider: &str) -> bool {
    provider == APPUBOT_AI_ID
}

/// Whether a model is one the credit pays for (Sonnet or Haiku).
pub fn is_credit_model(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();
    lower.contains("sonnet") || lower.contains("haiku")
}

/// Why a model or fast mode is refused, if it is (checkCreditPick).
pub fn check_pick(provider: &str, model: Option<&str>, fast: bool, gift: bool) -> Option<String> {
    if !is_appubot_ai(provider) {
        return None;
    }
    if let Some(model) = model {
        if gift && !is_credit_model(model) {
            return Some("AppuBot's launch gift runs its own Claude model only. Move this bot to your own Claude account to pick another.".to_owned());
        }
        if !is_credit_model(model) {
            return Some(
                "AppuBot AI runs Sonnet and Haiku only. Pick one of them, or move this bot to your own Claude account."
                    .to_owned(),
            );
        }
    }
    fast.then(|| "AppuBot AI has no fast mode. Move this bot to your own Claude account to use it.".to_owned())
}

/// Whether the credit is offered: a token and a base URL are here.
pub fn is_offered(token: Option<&str>, base_url: Option<&str>) -> bool {
    token.is_some_and(|token| !token.is_empty()) && base_url.is_some_and(|url| !url.is_empty())
}

/// Whether the credit can work right now: offered and enabled.
pub fn is_active(enabled: bool, token: Option<&str>, base_url: Option<&str>) -> bool {
    enabled && is_offered(token, base_url)
}

/// State of the credit for a card: off, paused, promo or active.
pub fn credit_state(enabled: bool, token: Option<&str>, base_url: Option<&str>, promo: Option<&str>) -> &'static str {
    if !is_offered(token, base_url) {
        "off"
    } else if !enabled {
        "paused"
    } else if promo.is_some_and(|id| !id.is_empty()) {
        "promo"
    } else {
        "active"
    }
}

/// Whether amounts may be shown (never for the free day).
pub fn shows_amounts(enabled: bool, promo: Option<&str>) -> bool {
    enabled && promo.map_or(true, |id| id.is_empty())
}

/// Share of the budget used, 0..1.
pub fn percent_used(used_cents: i64, budget_cents: i64) -> f64 {
    if budget_cents <= 0 { 0.0 } else { (used_cents.max(0) as f64 / budget_cents as f64).clamp(0.0, 1.0) }
}

/// Share of the budget left, 0..1.
pub fn percent_left(used_cents: i64, budget_cents: i64) -> f64 {
    1.0 - percent_used(used_cents, budget_cents)
}

/// Whether the status says the credit ran out.
pub fn is_exhausted(status: &Value) -> bool {
    status["exhausted"].as_bool() == Some(true)
}

/// Whether the launch bonus has ended for everyone.
pub fn is_ended(status: &Value) -> bool {
    status["ended"].as_bool() == Some(true)
}

/// The gift's one model (the status' default, else the protocol's).
pub fn gift_model(default: Option<&str>) -> &str {
    default.filter(|model| !model.is_empty()).unwrap_or("claude-sonnet")
}

/// The environment Claude Code gets for the credit agent.
pub fn env_for(state: &str, base_url: &str, token: &str, model: &str, gift: bool) -> Value {
    let mut env = Map::new();
    env.insert("ANTHROPIC_BASE_URL".to_owned(), Value::String(base_url.to_owned()));
    env.insert("ANTHROPIC_AUTH_TOKEN".to_owned(), Value::String(token.to_owned()));
    env.insert("CLAUDE_CODE_DISABLE_FAST_MODE".to_owned(), Value::String("1".to_owned()));
    env.insert("ANTHROPIC_MODEL".to_owned(), Value::String(model.to_owned()));
    if gift || state == "promo" {
        for key in [
            "CLAUDE_CODE_SUBAGENT_MODEL",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL",
            "ANTHROPIC_DEFAULT_SONNET_MODEL",
            "ANTHROPIC_DEFAULT_OPUS_MODEL",
            "ANTHROPIC_DEFAULT_FABLE_MODEL",
        ] {
            env.insert(key.to_owned(), Value::String(model.to_owned()));
        }
    }
    Value::Object(env)
}

/// Whether the first-credit defaults must be applied now.
pub fn should_apply_defaults(defaults_applied: bool, ended: bool, free_agent_adopted: bool) -> bool {
    !defaults_applied && !ended && !free_agent_adopted
}

/// One line describing the credit.
pub fn status_line(state: &str, used_cents: i64, budget_cents: i64) -> String {
    if shows_amounts(state == "active" || state == "paused", None) && budget_cents > 0 {
        format!(
            "{state} · {}% used · {used_cents}/{budget_cents}¢",
            (percent_used(used_cents, budget_cents) * 100.0).round() as i64
        )
    } else {
        state.to_owned()
    }
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(state: &str, used_cents: i64, budget_cents: i64) -> Vec<(&'static str, String)> {
    vec![
        ("state", state.to_owned()),
        ("used", format!("{}%", (percent_used(used_cents, budget_cents) * 100.0).round() as i64)),
        ("budget", format!("{budget_cents}¢")),
        ("models", count_label(2)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_and_models() {
        assert_eq!(APPUBOT_AI_ID, "appubot-ai");
        assert_eq!(PROMO_AGENT_NAME, "Claude");
        assert_eq!(PROMO_PROFILE_NAME, "AppuBot Launch Gift");
        assert_eq!(ENV_KEYS.len(), 9);
        assert!(is_appubot_ai("appubot-ai"));
        assert!(!is_appubot_ai("claude-code"));
        assert!(is_credit_model("claude-sonnet-4"));
        assert!(is_credit_model("Claude-Haiku"));
        assert!(!is_credit_model("claude-opus-4"));
        assert!(check_pick("claude-code", Some("claude-opus-4"), true, false).is_none());
        assert!(check_pick("appubot-ai", Some("claude-opus-4"), false, false).is_some());
        assert!(check_pick("appubot-ai", Some("claude-opus-4"), false, true).is_some());
        assert!(check_pick("appubot-ai", Some("claude-sonnet-4"), true, false).is_some());
        assert!(check_pick("appubot-ai", Some("claude-sonnet-4"), false, false).is_none());
    }

    #[test]
    fn states_and_amounts() {
        assert!(is_offered(Some("t"), Some("https://x")));
        assert!(!is_offered(None, Some("https://x")));
        assert!(is_active(true, Some("t"), Some("https://x")));
        assert!(!is_active(false, Some("t"), Some("https://x")));
        assert_eq!(credit_state(false, None, None, None), "off");
        assert_eq!(credit_state(false, Some("t"), Some("u"), None), "paused");
        assert_eq!(credit_state(true, Some("t"), Some("u"), Some("p1")), "promo");
        assert_eq!(credit_state(true, Some("t"), Some("u"), None), "active");
        assert!(shows_amounts(true, None));
        assert!(!shows_amounts(true, Some("p1")));
        assert_eq!(percent_used(50, 100), 0.5);
        assert_eq!(percent_used(50, 0), 0.0);
        assert_eq!(percent_used(150, 100), 1.0);
        assert_eq!(percent_left(25, 100), 0.75);
        assert!(is_exhausted(&json!({"exhausted":true})));
        assert!(is_ended(&json!({"ended":true})));
        assert_eq!(gift_model(Some("m")), "m");
        assert_eq!(gift_model(None), "claude-sonnet");
    }

    #[test]
    fn environment_and_defaults() {
        let env = env_for("active", "https://gw", "tok", "claude-sonnet-4", false);
        assert_eq!(env["ANTHROPIC_BASE_URL"], "https://gw");
        assert_eq!(env["ANTHROPIC_AUTH_TOKEN"], "tok");
        assert_eq!(env["CLAUDE_CODE_DISABLE_FAST_MODE"], "1");
        assert_eq!(env["ANTHROPIC_MODEL"], "claude-sonnet-4");
        assert!(env.get("ANTHROPIC_DEFAULT_OPUS_MODEL").is_none());
        let gift = env_for("promo", "https://gw", "tok", "gift", true);
        assert_eq!(gift["ANTHROPIC_DEFAULT_OPUS_MODEL"], "gift");
        assert_eq!(gift["CLAUDE_CODE_SUBAGENT_MODEL"], "gift");
        assert!(should_apply_defaults(false, false, false));
        assert!(!should_apply_defaults(true, false, false));
        assert!(!should_apply_defaults(false, true, false));
        assert!(!should_apply_defaults(false, false, true));
    }

    #[test]
    fn presentation() {
        assert!(status_line("active", 25, 100).contains("25%"));
        assert_eq!(status_line("off", 0, 0), "off");
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary("active", 25, 100).len(), 4);
    }
}
