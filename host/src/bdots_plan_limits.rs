#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/limits.ts`
//! (Apache 2.0): when a plan's limits are read again, how much is left per window, which agents
//! have limits, and how a failed or signed-out read is shown. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Limits older than this are read again when something opens.
pub const STALE_MS: u64 = 5 * 60_000;

/// Never two reads of an agent within this gap.
pub const MIN_GAP_MS: u64 = 60_000;

/// A forced read waits at least this long.
pub const FORCE_GAP_MS: u64 = 10_000;

/// A turn on an agent is followed by a read this much later.
pub const AFTER_TURN_MS: u64 = 2 * 60_000;

/// While the app is in use, every agent is read this often.
pub const POLL_MS: u64 = 15 * 60_000;

/// After a window resets, its numbers are read again this soon.
pub const AFTER_RESET_MS: u64 = 30_000;

/// A failed read backs off this long.
pub const BACKOFF_MS: u64 = 30 * 60_000;

/// The app counts as in use this long after a turn ended.
pub const IN_USE_MS: u64 = 15 * 60_000;

/// How often the scheduler looks.
pub const TICK_MS: u64 = 30_000;

/// How much of a Codex rollout's end is read.
pub const ROLLOUT_TAIL: u64 = 64 * 1024;

/// The first Antigravity whose `/usage` answers by itself.
pub const ANTIGRAVITY_USAGE_MIN: &str = "1.4.1";

/// Agents with plan limits.
pub const AGENTS: [&str; 7] = ["claude-code", "codex", "opencode", "grok", "cursor", "kimi", "antigravity-acp"];

/// The base id of a provider.
pub fn provider_base(id: &str) -> &str {
    id.split(':').next().unwrap_or(id)
}

/// The kind of an agent, by its base id or the registry id it was added under.
pub fn kind_of(id: &str, registry_id: Option<&str>) -> String {
    let base = provider_base(id);
    if AGENTS.contains(&base) {
        base.to_owned()
    } else {
        registry_id.map(str::to_owned).unwrap_or_else(|| base.to_owned())
    }
}

/// Whether an agent has plan limits.
pub fn has_limits(kind: &str) -> bool {
    AGENTS.contains(&kind)
}

/// The key a stored snapshot lives under.
pub fn limits_key(scope: &str, provider_id: &str) -> String {
    if scope.is_empty() { provider_id.to_owned() } else { format!("{scope}\u{0}{provider_id}") }
}

/// A stored key split back into scope and provider.
pub fn split_key(key: &str) -> (String, String) {
    match key.split_once('\u{0}') {
        Some((scope, provider)) => (scope.to_owned(), provider.to_owned()),
        None => (String::new(), key.to_owned()),
    }
}

/// Whether an agent is worth reading: installed, on, and of a kind with limits (or the app's own AI).
pub fn is_candidate(installed: bool, enabled: bool, kind: &str, is_own_ai: bool) -> bool {
    installed && enabled && (has_limits(kind) || is_own_ai)
}

/// Why a read happens, if it does.
pub fn read_reason(
    now: u64,
    fetched_at: Option<u64>,
    failed_at: Option<u64>,
    updated_at: Option<u64>,
    status: &str,
    force: bool,
    is_own_ai: bool,
) -> Option<&'static str> {
    if is_own_ai {
        return Some("credit");
    }
    let age = |at: u64| now.saturating_sub(at);
    if force {
        return match fetched_at {
            Some(at) if age(at) < FORCE_GAP_MS => None,
            _ => Some("force"),
        };
    }
    if let Some(at) = fetched_at.filter(|at| age(*at) < MIN_GAP_MS) {
        let _ = at;
        return None;
    }
    if failed_at.is_some_and(|at| age(at) < BACKOFF_MS) {
        return None;
    }
    match updated_at {
        Some(at) if age(at) < STALE_MS && status == "ok" => None,
        _ if fetched_at.is_none() => Some("first"),
        _ => Some("stale"),
    }
}

/// Whether a failure keeps the numbers it had.
pub fn keeps_numbers(window_count: usize) -> bool {
    window_count > 0
}

/// Percent left in a window, clamped to 0..100.
pub fn percent_left(used: f64, limit: f64) -> u64 {
    if limit <= 0.0 {
        return 0;
    }
    (((limit - used) / limit) * 100.0).clamp(0.0, 100.0).floor() as u64
}

/// The tone of a percent left: out, low, or fine.
pub fn percent_tone(percent: u64) -> &'static str {
    match percent {
        0 => "out",
        1..=20 => "low",
        _ => "ok",
    }
}

/// Whether a window's reset passed within the tick that follows it.
pub fn just_reset(resets_at: Option<u64>, now: u64) -> bool {
    resets_at.is_some_and(|at| {
        let at = at.saturating_add(AFTER_RESET_MS);
        at <= now && now < at.saturating_add(TICK_MS)
    })
}

/// Whether the app counts as in use.
pub fn in_use(focused: bool, now: u64, last_turn: u64) -> bool {
    focused || now.saturating_sub(last_turn) < IN_USE_MS
}

/// Whether a poll is due.
pub fn poll_due(now: u64, last_poll: u64) -> bool {
    now.saturating_sub(last_poll) >= POLL_MS
}

/// Dotted version comparison (-1, 0 or 1).
pub fn compare_versions(left: &str, right: &str) -> i32 {
    let parse = |text: &str| -> Vec<i64> { text.split('.').map(|part| part.parse::<i64>().unwrap_or(0)).collect() };
    let a = parse(left);
    let b = parse(right);
    for index in 0..a.len().max(b.len()) {
        let x = a.get(index).copied().unwrap_or(0);
        let y = b.get(index).copied().unwrap_or(0);
        if x != y {
            return if x > y { 1 } else { -1 };
        }
    }
    0
}

/// Whether Antigravity is new enough to answer `/usage` itself.
pub fn antigravity_ok(version: Option<&str>) -> Option<Result<(), String>> {
    let version = version?;
    if compare_versions(version, ANTIGRAVITY_USAGE_MIN) < 0 {
        Some(Err(format!("needs Antigravity {ANTIGRAVITY_USAGE_MIN} or later (this one is {version})")))
    } else {
        Some(Ok(()))
    }
}

/// The line a Codex rollout's tail is read for.
pub fn is_rate_limits_line(line: &str) -> bool {
    line.contains("\"rate_limits\"")
}

/// Whether a line can be the rollout's rate-limits tail (the last such line wins).
pub fn needs_tail(size: u64) -> u64 {
    size.saturating_sub(ROLLOUT_TAIL)
}

/// A window row for the card.
pub fn window_row(name: &str, percent: u64, resets_at: Option<u64>) -> Value {
    let mut row = json!({"name": name, "left": percent, "tone": percent_tone(percent)});
    if let Some(at) = resets_at {
        row["resetsAt"] = Value::from(at);
    }
    row
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(windows: usize, agents: usize, stale: bool) -> Vec<(&'static str, String)> {
    vec![
        ("windows", count_label(windows)),
        ("agents", count_label(agents)),
        ("stale", count_label((STALE_MS / 60_000) as usize)),
        ("state", if stale { "stale" } else { "fresh" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agents_and_keys() {
        assert_eq!(STALE_MS, 300_000);
        assert_eq!(MIN_GAP_MS, 60_000);
        assert_eq!(FORCE_GAP_MS, 10_000);
        assert_eq!(AFTER_TURN_MS, 120_000);
        assert_eq!(POLL_MS, 900_000);
        assert_eq!(AFTER_RESET_MS, 30_000);
        assert_eq!(BACKOFF_MS, 1_800_000);
        assert_eq!(IN_USE_MS, 900_000);
        assert_eq!(TICK_MS, 30_000);
        assert_eq!(ROLLOUT_TAIL, 65_536);
        assert_eq!(ANTIGRAVITY_USAGE_MIN, "1.4.1");
        assert_eq!(AGENTS.len(), 7);
        assert_eq!(provider_base("codex:work"), "codex");
        assert_eq!(kind_of("claude-code:work", None), "claude-code");
        assert_eq!(kind_of("my-agent", Some("grok")), "grok");
        assert_eq!(kind_of("my-agent", None), "my-agent");
        assert!(has_limits("kimi"));
        assert!(!has_limits("other"));
        assert_eq!(limits_key("", "codex"), "codex");
        assert_eq!(limits_key("team", "codex"), "team\u{0}codex");
        assert_eq!(split_key("codex"), ("".to_owned(), "codex".to_owned()));
        assert_eq!(split_key("team\u{0}codex"), ("team".to_owned(), "codex".to_owned()));
        assert!(is_candidate(true, true, "codex", false));
        assert!(is_candidate(true, true, "other", true));
        assert!(!is_candidate(false, true, "codex", false));
        assert!(!is_candidate(true, false, "codex", false));
        assert!(!is_candidate(true, true, "other", false));
    }

    #[test]
    fn when_to_read() {
        let now = 1_000_000;
        assert_eq!(read_reason(now, None, None, None, "none", false, false), Some("first"));
        assert_eq!(read_reason(now, Some(now - MIN_GAP_MS + 1), None, None, "ok", false, false), None);
        assert_eq!(read_reason(now, Some(now - MIN_GAP_MS), None, Some(now - 1), "ok", false, false), None);
        assert_eq!(
            read_reason(now, Some(now - STALE_MS), None, Some(now - STALE_MS), "ok", false, false),
            Some("stale")
        );
        assert_eq!(
            read_reason(now, Some(now - STALE_MS), Some(now - 1), Some(now - STALE_MS), "error", false, false),
            None
        );
        assert_eq!(
            read_reason(now, Some(now - STALE_MS), Some(now - BACKOFF_MS), Some(now - STALE_MS), "error", false, false),
            Some("stale")
        );
        assert_eq!(read_reason(now, Some(now - 1), None, None, "ok", true, false), None);
        assert_eq!(read_reason(now, Some(now - FORCE_GAP_MS), None, None, "ok", true, false), Some("force"));
        assert_eq!(read_reason(now, None, None, None, "none", false, true), Some("credit"));
        assert!(keeps_numbers(1));
        assert!(!keeps_numbers(0));
    }

    #[test]
    fn percents_and_resets() {
        assert_eq!(percent_left(0.0, 100.0), 100);
        assert_eq!(percent_left(999.0, 1000.0), 0);
        assert_eq!(percent_left(50.0, 100.0), 50);
        assert_eq!(percent_left(200.0, 100.0), 0);
        assert_eq!(percent_left(0.0, 0.0), 0);
        assert_eq!(percent_tone(0), "out");
        assert_eq!(percent_tone(1), "low");
        assert_eq!(percent_tone(20), "low");
        assert_eq!(percent_tone(21), "ok");
        assert!(just_reset(Some(1_000), 1_030));
        assert!(!just_reset(Some(1_000), 1_029));
        assert!(!just_reset(Some(1_000), 1_100));
        assert!(!just_reset(None, 1_030));
        assert!(in_use(true, 0, 0));
        assert!(in_use(false, 10, 9));
        assert!(!in_use(false, IN_USE_MS, 0));
        assert!(poll_due(POLL_MS, 0));
        assert!(!poll_due(POLL_MS - 1, 0));
    }

    #[test]
    fn versions_and_rows() {
        assert_eq!(compare_versions("1.4.1", "1.4.1"), 0);
        assert_eq!(compare_versions("1.10", "1.9"), 1);
        assert_eq!(compare_versions("1.3", "1.4.1"), -1);
        assert_eq!(antigravity_ok(None), None);
        assert_eq!(antigravity_ok(Some("1.4.1")), Some(Ok(())));
        assert!(matches!(antigravity_ok(Some("1.3.0")), Some(Err(_))));
        assert!(is_rate_limits_line("{\"rate_limits\":{}}"));
        assert!(!is_rate_limits_line("{\"x\":1}"));
        assert_eq!(needs_tail(10_000), 0);
        assert_eq!(needs_tail(ROLLOUT_TAIL + 10), 10);
        let row = window_row("session", 42, Some(9_000));
        assert_eq!(row["tone"], "ok");
        assert_eq!(row["resetsAt"], 9_000);
        assert!(window_row("session", 0, None).get("resetsAt").is_none());
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1, false).len(), 4);
    }
}
