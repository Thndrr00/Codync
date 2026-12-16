#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/agentSetup.ts`
//! (Apache 2.0): the first-start install of Claude Code on a cloud computer, its attempts,
//! retry delays, status states and short installer errors. Only `botInsights` calls this.

use serde_json::{Value, json};

/// The agent every plan's computer gets at its first start.
pub const SETUP_PROVIDER_ID: &str = "claude-code";

/// Name shown while it is set up.
pub const SETUP_NAME: &str = "Claude Code";

/// Waits between tries within one setup.
pub const RETRY_DELAYS_MS: [u64; 2] = [15_000, 60_000];

/// After giving up: tried again this much later in the background.
pub const LATER_MS: u64 = 15 * 60_000;

/// Longest installer error kept.
pub const ERROR_MAX: usize = 200;

/// Tries in all, the first one plus the delays.
pub const ATTEMPTS: u64 = RETRY_DELAYS_MS.len() as u64 + 1;

/// The base id of a provider, without its profile suffix.
pub fn provider_base(id: &str) -> &str {
    id.split(':').next().unwrap_or(id)
}

/// Whether a provider runs Claude Code's own CLI (Claude Code, its profiles, AppuBot AI).
pub fn covers(provider_id: Option<&str>) -> bool {
    provider_id.is_some_and(|id| provider_base(id) == SETUP_PROVIDER_ID)
}

/// Whether a computer sets Claude Code up: cloud, not stopped, and its plan not ended.
pub fn applies(cloud: bool, stopped: bool, cloud_state: &str) -> bool {
    cloud && !stopped && cloud_state != "export-only"
}

/// Waits between tries: after the first, then after the second (none after the last).
pub fn retry_delay(attempt: u64) -> Option<u64> {
    let index = usize::try_from(attempt.checked_sub(1)?).ok()?;
    RETRY_DELAYS_MS.get(index).copied()
}

/// Whether an attempt is the last one.
pub fn is_last_attempt(attempt: u64) -> bool {
    attempt >= ATTEMPTS
}

/// Whether a provider needs the setup: only when it is known missing.
pub fn needs_install(installed: Option<bool>) -> bool {
    installed == Some(false)
}

/// Whether a session may start without waiting for the setup.
pub fn can_proceed(covers: bool, done: bool, applies: bool) -> bool {
    !covers || done || !applies
}

/// Whether a session waits for a setup that is running.
pub fn must_wait(covers: bool, done: bool, applies: bool, running: bool) -> bool {
    covers && !done && applies && running
}

/// Whether the background retry may be scheduled now.
pub fn can_schedule_later(stopped: bool, has_later: bool) -> bool {
    !stopped && !has_later
}

/// The installer's last words, short (lastLine).
pub fn last_line(output: &str) -> Option<String> {
    let line = output.lines().map(str::trim).filter(|line| !line.is_empty()).next_back()?;
    Some(crate::bdots_agent_input::clip(line, ERROR_MAX))
}

/// State while an attempt installs.
pub fn installing(attempt: u64, started_at: u64) -> Value {
    json!({
        "providerId": SETUP_PROVIDER_ID,
        "name": SETUP_NAME,
        "state": "installing",
        "attempt": attempt,
        "startedAt": started_at,
    })
}

/// State while an attempt waits for its retry.
pub fn retrying(attempt: u64, started_at: u64, retry_at: u64, error: Option<&str>) -> Value {
    let mut out = json!({
        "providerId": SETUP_PROVIDER_ID,
        "name": SETUP_NAME,
        "state": "retrying",
        "attempt": attempt,
        "startedAt": started_at,
        "retryAt": retry_at,
    });
    if let Some(error) = error.filter(|error| !error.is_empty()) {
        out["error"] = Value::String(crate::bdots_agent_input::clip(error, ERROR_MAX));
    }
    out
}

/// State after the last failed attempt.
pub fn failed(attempt: u64, started_at: u64, error: Option<&str>) -> Value {
    let mut out = json!({
        "providerId": SETUP_PROVIDER_ID,
        "name": SETUP_NAME,
        "state": "failed",
        "attempt": attempt,
        "startedAt": started_at,
    });
    if let Some(error) = error.filter(|error| !error.is_empty()) {
        out["error"] = Value::String(crate::bdots_agent_input::clip(error, ERROR_MAX));
    }
    out
}

/// When the next try may start.
pub fn retry_at(now: u64, attempt: u64) -> Option<u64> {
    retry_delay(attempt).map(|delay| now.saturating_add(delay))
}

/// Whether a state still needs the apps' notice.
pub fn is_pending(state: &str) -> bool {
    matches!(state, "installing" | "retrying" | "failed")
}

/// Whether a state is the last failure.
pub fn is_failed(state: &str) -> bool {
    state == "failed"
}

/// Percent of the setup's attempts done.
pub fn progress(attempt: u64) -> u64 {
    (attempt.min(ATTEMPTS) * 100) / ATTEMPTS
}

/// Short label for a setup state.
pub fn status_label(state: &str) -> &'static str {
    match state {
        "installing" => "Setting up Claude Code",
        "retrying" => "Retrying Claude Code setup",
        "failed" => "Claude Code setup failed",
        _ => "Claude Code ready",
    }
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(state: &Value) -> Vec<(&'static str, String)> {
    let kind = state["state"].as_str().unwrap_or("ready");
    vec![
        ("provider", SETUP_PROVIDER_ID.to_owned()),
        ("state", status_label(kind).to_owned()),
        ("attempt", count_label(state["attempt"].as_u64().unwrap_or(0) as usize)),
        ("later", count_label((LATER_MS / 60_000) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_and_cloud() {
        assert_eq!(SETUP_PROVIDER_ID, "claude-code");
        assert_eq!(SETUP_NAME, "Claude Code");
        assert_eq!(RETRY_DELAYS_MS, [15_000, 60_000]);
        assert_eq!(LATER_MS, 900_000);
        assert_eq!(ERROR_MAX, 200);
        assert_eq!(ATTEMPTS, 3);
        assert_eq!(provider_base("claude-code:work"), "claude-code");
        assert_eq!(provider_base("codex"), "codex");
        assert!(covers(Some("claude-code")));
        assert!(covers(Some("claude-code:work")));
        assert!(!covers(Some("codex")));
        assert!(!covers(None));
        assert!(applies(true, false, "active"));
        assert!(!applies(false, false, "active"));
        assert!(!applies(true, true, "active"));
        assert!(!applies(true, false, "export-only"));
        assert_eq!(retry_delay(1), Some(15_000));
        assert_eq!(retry_delay(2), Some(60_000));
        assert_eq!(retry_delay(3), None);
        assert_eq!(retry_delay(0), None);
        assert!(is_last_attempt(3));
        assert!(!is_last_attempt(2));
        assert!(needs_install(Some(false)));
        assert!(!needs_install(Some(true)));
        assert!(!needs_install(None));
        assert!(can_proceed(false, false, true));
        assert!(can_proceed(true, true, true));
        assert!(can_proceed(true, false, false));
        assert!(!can_proceed(true, false, true));
        assert!(must_wait(true, false, true, true));
        assert!(!must_wait(true, true, true, true));
        assert!(!must_wait(true, false, true, false));
        assert!(can_schedule_later(false, false));
        assert!(!can_schedule_later(true, false));
        assert!(!can_schedule_later(false, true));
    }

    #[test]
    fn errors() {
        assert_eq!(last_line("one\ntwo  \n\n").as_deref(), Some("two"));
        assert_eq!(last_line("   "), None);
        assert_eq!(last_line(&"x".repeat(300)).map(|line| line.chars().count()), Some(200));
        let now = 10_000;
        assert_eq!(retry_at(now, 1), Some(25_000));
        assert_eq!(retry_at(now, 3), None);
    }

    #[test]
    fn states() {
        let installing = installing(1, 1_000);
        assert_eq!(installing["state"], "installing");
        assert_eq!(installing["providerId"], "claude-code");
        let retrying = retrying(1, 1_000, 16_000, Some("boom"));
        assert_eq!(retrying["state"], "retrying");
        assert_eq!(retrying["retryAt"], 16_000);
        assert_eq!(retrying["error"], "boom");
        let failed = failed(3, 1_000, None);
        assert_eq!(failed["state"], "failed");
        assert!(failed.get("error").is_none());
        assert!(is_pending("installing"));
        assert!(is_pending("retrying"));
        assert!(is_pending("failed"));
        assert!(!is_pending("ready"));
        assert!(is_failed("failed"));
        assert!(!is_failed("retrying"));
        assert_eq!(progress(1), 33);
        assert_eq!(progress(3), 100);
        assert_eq!(progress(9), 100);
        assert_eq!(status_label("installing"), "Setting up Claude Code");
        assert_eq!(status_label("retrying"), "Retrying Claude Code setup");
        assert_eq!(status_label("failed"), "Claude Code setup failed");
        assert_eq!(status_label("ready"), "Claude Code ready");
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(&retrying).len(), 4);
    }
}
