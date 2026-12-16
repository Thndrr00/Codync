#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/promo.ts`
//! (Apache 2.0): the free day's state machine (offered, on, over), when it is offered again, the
//! timer for its end, and where a bot goes back to once it is over. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The first look after launch.
pub const FIRST_CHECK_MS: u64 = 8_000;

/// How often it is looked at while a day is on.
pub const CHECK_OPEN_MS: u64 = 30 * 60_000;

/// And while none is.
pub const CHECK_IDLE_MS: u64 = 3_600_000;

/// While the day is on here: the account's place read again this often.
pub const REFRESH_MS: u64 = 10 * 60_000;

/// A day that ended here is offered again only with this much of it left.
pub const REOPEN_MIN_LEFT_MS: u64 = 5 * 60_000;

/// The agent the day runs.
pub const CLAUDE: &str = "claude-code";

/// The largest delay a timer holds.
pub const TIMER_MAX: u64 = 2_147_483_647;

/// Longest installer line kept.
pub const ERROR_MAX: usize = 160;

/// The states the card shows.
pub const STATES: [&str; 4] = ["offer", "on", "over", "starting"];

/// Whether a day is on here: started and not finished.
pub fn is_active(started_at: Option<u64>, finished_at: Option<u64>) -> bool {
    started_at.is_some() && finished_at.is_none()
}

/// Whether a day has ended here.
pub fn is_finished(finished_at: Option<u64>) -> bool {
    finished_at.is_some()
}

/// The state a stored day shows now; "none" when there is nothing to show.
pub fn state_of(stored: &Value, now: u64) -> &'static str {
    if stored.is_null() || !stored.is_object() {
        return "none";
    }
    let started = stored["startedAt"].as_u64();
    let finished = stored["finishedAt"].as_u64();
    if is_active(started, finished) {
        return "on";
    }
    if is_finished(finished) {
        return if stored["overSeen"].as_bool() == Some(true) { "none" } else { "over" };
    }
    let open = stored["open"].as_bool() == Some(true);
    let dismissed = stored["dismissed"].as_bool() == Some(true);
    let ended = stored["endsAt"].as_u64().is_some_and(|ends| now >= ends);
    if !open || dismissed || ended { "none" } else { "offer" }
}

/// Whether a state is one the card knows.
pub fn state_ok(state: &str) -> bool {
    STATES.contains(&state)
}

/// A short label for a state.
pub fn state_label(state: &str) -> &'static str {
    match state {
        "offer" => "Free day offered",
        "on" => "Free day on",
        "over" => "Free day over",
        "starting" => "Starting",
        _ => "Nothing",
    }
}

/// Whether a day that ended here is offered again: it ended, its pool came back or its end moved, and enough of it is left.
pub fn should_reopen(finished_at: Option<u64>, why: Option<&str>, open: bool, ends_at: Option<u64>, now: u64) -> bool {
    finished_at.is_some()
        && why != Some("used-up")
        && open
        && ends_at.is_none_or(|ends| ends.saturating_sub(now) > REOPEN_MIN_LEFT_MS)
}

/// How long until the next look: often while a day is on, rarely otherwise.
pub fn next_check_ms(open: bool, active: bool) -> u64 {
    if open || active { CHECK_OPEN_MS } else { CHECK_IDLE_MS }
}

/// The timer for the day's end, capped to what a timer holds.
pub fn end_timer_ms(ends_at: Option<u64>, now: u64) -> Option<u64> {
    ends_at.map(|ends| ends.saturating_sub(now).min(TIMER_MAX))
}

/// Whether the day's end has passed.
pub fn end_passed(ends_at: Option<u64>, now: u64) -> bool {
    ends_at.is_some_and(|ends| now >= ends)
}

/// Whether a bot runs on the free day's agent.
pub fn on_gift(provider_id: &str, gift: &str) -> bool {
    provider_id == gift
}

/// How many bots run on the gift.
pub fn gift_bots(bots: &[Value], gift: &str) -> usize {
    bots.iter().filter(|bot| bot["providerId"].as_str() == Some(gift)).count()
}

/// What is written down when a bot moves onto the gift (nothing when it already was, or it isn't a move).
pub fn record_move(
    previous_provider: &str,
    next_provider: &str,
    gift: &str,
    already_recorded: bool,
    model: Option<&str>,
    fast: bool,
) -> Option<Value> {
    if previous_provider == next_provider || next_provider != gift || already_recorded {
        return None;
    }
    let mut was = json!({"providerId": previous_provider});
    if let Some(model) = model.filter(|model| !model.is_empty()) {
        was["modelId"] = Value::String(model.to_owned());
    }
    if fast {
        was["fast"] = Value::Bool(true);
    }
    Some(was)
}

/// Whether a bot leaving the gift by hand forgets what it used.
pub fn forget_move(previous_provider: &str, next_provider: &str, gift: &str, recorded: bool) -> bool {
    previous_provider != next_provider && previous_provider == gift && recorded
}

/// Where a bot on the gift goes back to: what it used when that agent is still here, else the agent for new bots, else Claude Code.
pub fn back_to(
    known: &[String],
    gift: &str,
    default_now: (&str, &str),
    default_saved: (&str, &str),
    was: Option<&Value>,
) -> (String, String, bool) {
    let usable = |provider: &str| !provider.is_empty() && provider != gift && known.iter().any(|id| id == provider);
    let fallback = if usable(default_now.0) {
        (default_now.0.to_owned(), default_now.1.to_owned())
    } else if usable(default_saved.0) {
        (default_saved.0.to_owned(), default_saved.1.to_owned())
    } else {
        (CLAUDE.to_owned(), String::new())
    };
    if let Some(was) = was {
        let provider = was["providerId"].as_str().unwrap_or("");
        if usable(provider) {
            return (
                provider.to_owned(),
                was["modelId"].as_str().unwrap_or("").to_owned(),
                was["fast"].as_bool() == Some(true),
            );
        }
    }
    (fallback.0, fallback.1, false)
}

/// Whether a day that ended leaves the stored day open (an early end closes it, a spent limit does not).
pub fn open_after_end(why: &str, open: bool) -> bool {
    if why == "ended" { false } else { open }
}

/// Whether dismissing marks the "over" note as seen rather than the offer as passed.
pub fn dismiss_marks_over(finished_at: Option<u64>) -> bool {
    finished_at.is_some()
}

/// The installer's last words, short.
pub fn last_line(output: &str) -> Option<String> {
    let line = output.lines().map(str::trim).filter(|line| !line.is_empty()).next_back()?;
    Some(crate::bdots_agent_input::clip(line, ERROR_MAX))
}

/// A day row for the card.
pub fn promo_row(stored: &Value, now: u64) -> Value {
    let state = state_of(stored, now);
    json!({
        "state": state,
        "label": state_label(state),
        "model": stored["model"].as_str().unwrap_or(""),
        "endsAt": stored["endsAt"].as_u64(),
        "bots": stored["bots"].as_u64().unwrap_or(0),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(state: &str, bots: usize, minutes_left: u64) -> Vec<(&'static str, String)> {
    vec![
        ("state", state_label(state).to_owned()),
        ("bots", count_label(bots)),
        ("left", count_label(usize::try_from(minutes_left).unwrap_or(usize::MAX))),
        ("refresh", count_label((REFRESH_MS / 60_000) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(FIRST_CHECK_MS, 8_000);
        assert_eq!(CHECK_OPEN_MS, 1_800_000);
        assert_eq!(CHECK_IDLE_MS, 3_600_000);
        assert_eq!(REFRESH_MS, 600_000);
        assert_eq!(REOPEN_MIN_LEFT_MS, 300_000);
        assert_eq!(CLAUDE, "claude-code");
        assert_eq!(TIMER_MAX, 2_147_483_647);
        assert_eq!(STATES.len(), 4);
        assert!(state_ok("offer"));
        assert!(!state_ok("none"));
        assert_eq!(state_label("on"), "Free day on");
        assert_eq!(state_label("none"), "Nothing");
    }

    #[test]
    fn states() {
        let now = 1_000_000;
        assert_eq!(state_of(&json!(null), now), "none");
        assert_eq!(state_of(&json!({"open": true}), now), "offer");
        assert_eq!(state_of(&json!({"open": false}), now), "none");
        assert_eq!(state_of(&json!({"open": true, "dismissed": true}), now), "none");
        assert_eq!(state_of(&json!({"open": true, "endsAt": now}), now), "none");
        assert_eq!(state_of(&json!({"open": true, "endsAt": now + 1}), now), "offer");
        assert_eq!(state_of(&json!({"open": true, "startedAt": 5}), now), "on");
        assert_eq!(state_of(&json!({"open": true, "startedAt": 5, "finishedAt": 6}), now), "over");
        assert_eq!(state_of(&json!({"startedAt": 5, "finishedAt": 6, "overSeen": true}), now), "none");
        assert!(is_active(Some(1), None));
        assert!(!is_active(None, None));
        assert!(!is_active(Some(1), Some(2)));
        assert!(is_finished(Some(2)));
        assert!(!is_finished(None));
    }

    #[test]
    fn reopening() {
        let now = 1_000_000;
        assert!(should_reopen(Some(1), Some("ended"), true, Some(now + REOPEN_MIN_LEFT_MS + 1), now));
        assert!(!should_reopen(Some(1), Some("used-up"), true, None, now));
        assert!(!should_reopen(Some(1), Some("ended"), false, None, now));
        assert!(!should_reopen(Some(1), Some("ended"), true, Some(now + REOPEN_MIN_LEFT_MS), now));
        assert!(should_reopen(Some(1), Some("ended"), true, None, now));
        assert!(!should_reopen(None, Some("ended"), true, None, now));
        assert_eq!(next_check_ms(true, false), CHECK_OPEN_MS);
        assert_eq!(next_check_ms(false, true), CHECK_OPEN_MS);
        assert_eq!(next_check_ms(false, false), CHECK_IDLE_MS);
        assert_eq!(end_timer_ms(Some(now + 500), now), Some(500));
        assert_eq!(end_timer_ms(Some(0), now), Some(0));
        assert_eq!(end_timer_ms(None, now), None);
        assert_eq!(end_timer_ms(Some(u64::MAX), now), Some(TIMER_MAX));
        assert!(end_passed(Some(now), now));
        assert!(!end_passed(Some(now + 1), now));
        assert!(!end_passed(None, now));
        assert!(on_gift("appubot-ai", "appubot-ai"));
        assert!(!on_gift("codex", "appubot-ai"));
        assert_eq!(gift_bots(&[json!({"providerId": "appubot-ai"}), json!({"providerId": "codex"})], "appubot-ai"), 1);
    }

    #[test]
    fn moves() {
        let gift = "appubot-ai";
        assert_eq!(
            record_move("codex", gift, gift, false, Some("gpt"), true),
            Some(json!({"providerId": "codex", "modelId": "gpt", "fast": true}))
        );
        assert_eq!(record_move("codex", gift, gift, false, None, false), Some(json!({"providerId": "codex"})));
        assert!(record_move(gift, gift, gift, false, None, false).is_none());
        assert!(record_move("codex", "other", gift, false, None, false).is_none());
        assert!(record_move("codex", gift, gift, true, None, false).is_none());
        assert!(forget_move(gift, "codex", gift, true));
        assert!(!forget_move(gift, "codex", gift, false));
        assert!(!forget_move("codex", gift, gift, true));
    }

    #[test]
    fn going_back() {
        let known = vec!["codex".to_owned(), "claude-code".to_owned(), "appubot-ai".to_owned()];
        let gift = "appubot-ai";
        let (provider, model, fast) = back_to(
            &known,
            gift,
            ("codex", "gpt"),
            ("claude-code", "opus"),
            Some(&json!({"providerId": "codex", "modelId": "gpt", "fast": true})),
        );
        assert_eq!((provider.as_str(), model.as_str(), fast), ("codex", "gpt", true));
        let (provider, model, _) = back_to(&known, gift, (gift, ""), ("claude-code", "opus"), None);
        assert_eq!((provider.as_str(), model.as_str()), ("claude-code", "opus"));
        let (provider, model, _) = back_to(&known, gift, ("", ""), ("gone", ""), None);
        assert_eq!((provider.as_str(), model.as_str()), (CLAUDE, ""));
        let (provider, _, _) =
            back_to(&known, gift, ("codex", "gpt"), ("claude-code", ""), Some(&json!({"providerId": "gone"})));
        assert_eq!(provider, "codex");
        let (provider, _, _) =
            back_to(&known, gift, ("codex", "gpt"), ("claude-code", ""), Some(&json!({"providerId": gift})));
        assert_eq!(provider, "codex");
        assert!(open_after_end("ended", true) == false);
        assert!(open_after_end("used-up", true));
        assert!(dismiss_marks_over(Some(1)));
        assert!(!dismiss_marks_over(None));
        assert_eq!(last_line("a\n  b  \n\n").as_deref(), Some("b"));
        assert!(last_line("   ").is_none());
        assert_eq!(last_line(&"x".repeat(400)).map(|line| line.chars().count()), Some(ERROR_MAX));
        let row = promo_row(&json!({"open": true, "model": "opus", "bots": 2}), 0);
        assert_eq!(row["state"], "offer");
        assert_eq!(row["label"], "Free day offered");
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary("on", 2, 30).len(), 4);
    }
}
