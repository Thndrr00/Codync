#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/backoff.ts`, `lib/busy-retry.ts` and `lib/pace.ts` (Apache 2.0): how long
//! to wait before trying again.
//!
//! Reconnect waits shared by every long-lived socket to the server: exponential steps with full jitter, so clients a
//! restart dropped together spread over the whole step instead of coming back in a wave; how long a connection must stay up
//! before its next drop starts the waits over; the wait after a server asked for one at least (never sooner, and spread over
//! another as long); a close reason that asks for a wait, read back and capped; an overloaded server's refusal (503
//! `server_busy`) and a restart's own answer (a network error, or a proxy's 502, 503 or 504 with no code of ours), and how
//! many tries each allows; the wait before a read comes back (the server's `Retry-After`, else doubling up to half a
//! minute); and a per-key pacer: run at once, then at most once per gap, calls inside a gap becoming one more run when it
//! ends.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// The first reconnect step.
pub const RECONNECT_BASE_MS: i64 = 1_000;

/// The longest reconnect step.
pub const RECONNECT_CAP_MS: i64 = 60_000;

/// How long a connection must stay up before its next drop starts the waits over.
pub const RECONNECT_HEALTHY_MS: i64 = 30_000;

/// Tries of a read an overloaded server turned away.
pub const BUSY_RETRIES: i64 = 6;

/// Tries of a read that got no answer, or a proxy's own overload answer.
pub const RESTART_RETRIES: i64 = 8;

/// The longest wait between tries of a read.
pub const DELAY_CAP_MS: i64 = 30_000;

/// The most an attempt counts for: past it the step is already the cap.
const ATTEMPT_CAP: i64 = 30;

/// Why a read failed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// The server was too busy.
    Busy,
    /// It didn't answer, or a proxy did.
    Restart,
    #[default]
    Other,
}

impl Kind {
    /// The word the kind is read by.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Busy => "busy",
            Kind::Restart => "restart",
            Kind::Other => "other",
        }
    }
}

/// An error as the retries read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ErrorFacts {
    pub status: Option<i64>,
    /// The server's own error code, when it sent one.
    pub code: Option<String>,
    /// It got no answer at all.
    pub network: bool,
    /// What the server asked to wait.
    pub retry_after_ms: Option<i64>,
}

/// The gaps a pacer holds: each key, and whether a call came inside its gap.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pacer {
    pub gaps: Vec<(String, bool)>,
}

/// The step for an attempt (0-based): 1 s, 2 s, 4 s… up to the cap.
pub fn reconnect_step(attempt: i64) -> i64 {
    let exponent = attempt.clamp(0, ATTEMPT_CAP) as u32;
    RECONNECT_BASE_MS.saturating_mul(1_i64 << exponent).min(RECONNECT_CAP_MS)
}

/// The steps of the first `attempts` attempts.
pub fn reconnect_plan(attempts: usize) -> Vec<i64> {
    (0..attempts as i64).map(reconnect_step).collect()
}

/// A random wait in `[0, step)` ("full jitter"); `random` in `[0, 1)`.
pub fn reconnect_delay(attempt: i64, random: f64) -> i64 {
    (random.clamp(0.0, 1.0) * reconnect_step(attempt) as f64).floor().min(reconnect_step(attempt) as f64) as i64
}

/// The wait after a server asked for `retry_after_ms` at least: never sooner, and spread over another as long (or the step,
/// if longer), so the clients it turned away don't all come back at its first allowed moment.
pub fn wait_after_hint(retry_after_ms: i64, step: i64, random: f64) -> i64 {
    let spread = step.max(retry_after_ms) as f64;
    retry_after_ms + (random.clamp(0.0, 1.0) * spread).floor() as i64
}

/// A close reason that asks the client to wait `seconds` before it dials again.
pub fn retry_after_reason(seconds: f64, why: &str) -> String {
    format!("{why}; retry-after={}", seconds.round() as i64)
}

/// The wait a close reason asks for, in ms, at most the longest reconnect step; none without one.
pub fn retry_after_from_reason(reason: Option<&str>) -> Option<i64> {
    let reason = reason?;
    let at = reason.find("retry-after=")? + "retry-after=".len();
    let digits: String = reason.get(at..)?.chars().take_while(char::is_ascii_digit).take(5).collect();
    let seconds: i64 = digits.parse().ok()?;
    Some((seconds * 1_000).min(RECONNECT_CAP_MS))
}

/// Whether the server was too busy for the read.
pub fn is_busy(status: Option<i64>, code: Option<&str>) -> bool {
    status == Some(503) && code == Some("server_busy")
}

/// Whether the server didn't answer, or a proxy answered with its own overload.
pub fn is_restarting(facts: &ErrorFacts) -> bool {
    if facts.network {
        return true;
    }
    matches!(facts.status, Some(502 | 503 | 504))
        && facts.code.as_deref() == facts.status.map(|status| format!("http_{status}")).as_deref()
}

/// Why a read failed.
pub fn kind_of(facts: &ErrorFacts) -> Kind {
    if is_busy(facts.status, facts.code.as_deref()) {
        return Kind::Busy;
    }
    if is_restarting(facts) {
        return Kind::Restart;
    }
    Kind::Other
}

/// Whether a failure is tried again: an overloaded server's up to its tries, a restart's up to its own; none when anything
/// else decides.
pub fn should_retry(failure_count: i64, facts: &ErrorFacts) -> Option<bool> {
    match kind_of(facts) {
        Kind::Busy => Some(failure_count < BUSY_RETRIES),
        Kind::Restart => Some(failure_count < RESTART_RETRIES),
        Kind::Other => None,
    }
}

/// The wait before a read comes back: the server's `Retry-After` when it gave one, else doubling up to half a minute.
pub fn busy_retry_delay(failure_count: i64, facts: &ErrorFacts) -> i64 {
    if kind_of(facts) == Kind::Busy {
        if let Some(retry_after) = facts.retry_after_ms {
            return retry_after;
        }
    }
    1_000_i64.saturating_mul(1_i64 << failure_count.clamp(0, ATTEMPT_CAP) as u32).min(DELAY_CAP_MS)
}

/// Whether a connection that stayed up this long starts the waits over when it drops.
pub fn healthy(uptime_ms: i64) -> bool {
    uptime_ms >= RECONNECT_HEALTHY_MS
}

/// A call on `key`: true to run it now, false when it lands inside a gap (one more run when the gap ends).
pub fn pace(pacer: &mut Pacer, key: &str) -> bool {
    if let Some((_, again)) = pacer.gaps.iter_mut().find(|(known, _)| known == key) {
        *again = true;
        return false;
    }
    pacer.gaps.push((key.to_owned(), false));
    true
}

/// The gap of `key` ended: whether a call landed inside it, which runs once more.
pub fn release(pacer: &mut Pacer, key: &str) -> bool {
    let Some(index) = pacer.gaps.iter().position(|(known, _)| known == key) else {
        return false;
    };
    pacer.gaps.remove(index).1
}

/// Whether `key` is inside a gap.
pub fn queued(pacer: &Pacer, key: &str) -> bool {
    pacer.gaps.iter().any(|(known, _)| known == key)
}

/// The state the card reads.
pub fn view() -> Value {
    let busy = ErrorFacts {
        status: Some(503),
        code: Some("server_busy".to_owned()),
        retry_after_ms: Some(4_000),
        ..ErrorFacts::default()
    };
    let restart = ErrorFacts { status: Some(502), code: Some("http_502".to_owned()), ..ErrorFacts::default() };
    let other = ErrorFacts { status: Some(400), code: Some("bad_request".to_owned()), ..ErrorFacts::default() };
    let network = ErrorFacts { network: true, ..ErrorFacts::default() };
    let mut pacer = Pacer::default();
    let first = pace(&mut pacer, "search");
    let second = pace(&mut pacer, "search");
    let queued_now = queued(&pacer, "search");
    let released = release(&mut pacer, "search");
    let queued_after = queued(&pacer, "search");
    json!({
        "headline": format!("{} steps · {} tries", ATTEMPT_CAP, BUSY_RETRIES),
        "tone": "accent",
        "icon": "arrow.clockwise",
        "limits": {
            "base": RECONNECT_BASE_MS,
            "cap": RECONNECT_CAP_MS,
            "healthy": RECONNECT_HEALTHY_MS,
            "busy": BUSY_RETRIES,
            "restart": RESTART_RETRIES,
            "delayCap": DELAY_CAP_MS,
        },
        "steps": reconnect_plan(8),
        "delays": [
            reconnect_delay(3, 0.0),
            reconnect_delay(3, 0.5),
            reconnect_delay(3, 0.999),
            reconnect_delay(10, 1.0),
        ],
        "hints": [wait_after_hint(5_000, 2_000, 0.5), wait_after_hint(1_000, 8_000, 0.0)],
        "reasons": {
            "reason": retry_after_reason(7.4, "try again"),
            "from": retry_after_from_reason(Some("try again; retry-after=7")),
            "cap": retry_after_from_reason(Some("x; retry-after=99999")),
            "none": retry_after_from_reason(Some("x")),
            "missing": retry_after_from_reason(None),
        },
        "kinds": [kind_of(&busy).as_str(), kind_of(&restart).as_str(), kind_of(&network).as_str(), kind_of(&other).as_str()],
        "retry": [
            should_retry(5, &busy),
            should_retry(6, &busy),
            should_retry(7, &restart),
            should_retry(8, &restart),
            should_retry(1, &other),
        ],
        "waits": [
            busy_retry_delay(0, &busy),
            busy_retry_delay(5, &ErrorFacts { status: Some(503), code: Some("server_busy".to_owned()), ..ErrorFacts::default() }),
            busy_retry_delay(0, &restart),
            busy_retry_delay(6, &restart),
        ],
        "healthy": [healthy(RECONNECT_HEALTHY_MS), healthy(RECONNECT_HEALTHY_MS - 1)],
        "pacer": {
            "first": first,
            "second": second,
            "queued": queued_now,
            "released": released,
            "after": queued_after,
            "unknown": release(&mut Pacer::default(), "nope"),
        },
        "line": format!("{} · {}", RECONNECT_CAP_MS, BUSY_RETRIES),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn busy(retry_after: Option<i64>) -> ErrorFacts {
        ErrorFacts {
            status: Some(503),
            code: Some("server_busy".to_owned()),
            retry_after_ms: retry_after,
            ..ErrorFacts::default()
        }
    }

    fn proxy(status: i64) -> ErrorFacts {
        ErrorFacts { status: Some(status), code: Some(format!("http_{status}")), ..ErrorFacts::default() }
    }

    #[test]
    fn the_reconnect() {
        // exponential steps with a cap
        assert_eq!(reconnect_step(0), 1_000);
        assert_eq!(reconnect_step(1), 2_000);
        assert_eq!(reconnect_step(5), 32_000);
        assert_eq!(reconnect_step(6), 60_000);
        assert_eq!(reconnect_step(30), 60_000);
        assert_eq!(reconnect_step(-3), 1_000);
        assert_eq!(reconnect_plan(4), [1_000, 2_000, 4_000, 8_000]);
        assert!(reconnect_plan(0).is_empty());
        // a random wait in [0, step), spread over the whole step
        assert_eq!(reconnect_delay(3, 0.0), 0);
        assert_eq!(reconnect_delay(3, 0.5), 4_000);
        assert_eq!(reconnect_delay(3, 0.999), 7_992);
        assert_eq!(reconnect_delay(3, 1.0), 8_000);
        assert_eq!(reconnect_delay(30, 0.5), 30_000);
        // the wait after a server asked for one
        assert_eq!(wait_after_hint(5_000, 2_000, 0.5), 7_500);
        assert_eq!(wait_after_hint(1_000, 8_000, 0.0), 1_000);
        assert_eq!(wait_after_hint(4_000, 1_000, 0.999), 7_996);
        // a connection that stayed up long enough starts over
        assert!(healthy(RECONNECT_HEALTHY_MS));
        assert!(!healthy(RECONNECT_HEALTHY_MS - 1));
    }

    #[test]
    fn the_reasons() {
        assert_eq!(retry_after_reason(7.4, "try again"), "try again; retry-after=7");
        assert_eq!(retry_after_reason(0.0, "wait"), "wait; retry-after=0");
        assert_eq!(retry_after_from_reason(Some("try again; retry-after=7")), Some(7_000));
        assert_eq!(retry_after_from_reason(Some("x; retry-after=99999")), Some(60_000));
        assert_eq!(retry_after_from_reason(Some("retry-after=0")), Some(0));
        assert_eq!(retry_after_from_reason(Some("x")), None);
        assert_eq!(retry_after_from_reason(Some("retry-after=x")), None);
        assert_eq!(retry_after_from_reason(None), None);
    }

    #[test]
    fn the_busy_and_the_restart() {
        // an overloaded server's refusal and a restart's own answer
        assert!(is_busy(Some(503), Some("server_busy")));
        assert!(!is_busy(Some(503), Some("http_503")));
        assert!(!is_busy(Some(500), Some("server_busy")));
        assert!(is_restarting(&proxy(502)));
        assert!(is_restarting(&proxy(503)));
        assert!(is_restarting(&proxy(504)));
        assert!(is_restarting(&ErrorFacts { network: true, ..ErrorFacts::default() }));
        assert!(!is_restarting(&busy(None)));
        assert!(!is_restarting(&ErrorFacts {
            status: Some(500),
            code: Some("http_500".to_owned()),
            ..ErrorFacts::default()
        }));
        assert_eq!(kind_of(&busy(None)), Kind::Busy);
        assert_eq!(kind_of(&proxy(502)), Kind::Restart);
        assert_eq!(kind_of(&ErrorFacts { network: true, ..ErrorFacts::default() }), Kind::Restart);
        assert_eq!(kind_of(&ErrorFacts::default()), Kind::Other);
        assert_eq!(Kind::Busy.as_str(), "busy");
        // how many tries each allows
        assert_eq!(should_retry(5, &busy(None)), Some(true));
        assert_eq!(should_retry(6, &busy(None)), Some(false));
        assert_eq!(should_retry(7, &proxy(502)), Some(true));
        assert_eq!(should_retry(8, &proxy(502)), Some(false));
        assert_eq!(should_retry(0, &ErrorFacts::default()), None);
        // the wait before a read comes back
        assert_eq!(busy_retry_delay(0, &busy(Some(4_000))), 4_000);
        assert_eq!(busy_retry_delay(0, &busy(None)), 1_000);
        assert_eq!(busy_retry_delay(3, &busy(None)), 8_000);
        assert_eq!(busy_retry_delay(5, &busy(None)), 30_000);
        assert_eq!(busy_retry_delay(0, &proxy(502)), 1_000);
        assert_eq!(busy_retry_delay(6, &proxy(502)), 30_000);
    }

    #[test]
    fn the_pacer() {
        // run at once, then at most once per gap; a call inside it runs once more when the gap ends
        let mut pacer = Pacer::default();
        assert!(pace(&mut pacer, "search"));
        assert!(!queued(&pacer, "search"));
        assert!(!pace(&mut pacer, "search"));
        assert!(queued(&pacer, "search"));
        assert!(pace(&mut pacer, "other"));
        assert!(release(&mut pacer, "search"));
        assert!(!queued(&pacer, "search"));
        assert!(!release(&mut pacer, "search"));
        assert!(!release(&mut Pacer::default(), "nope"));
        // a gap nobody called inside ends without another run
        let mut quiet = Pacer::default();
        assert!(pace(&mut quiet, "x"));
        assert!(!release(&mut quiet, "x"));
        assert!(!queued(&quiet, "x"));
        // different keys have their own gaps
        let mut keys = Pacer::default();
        assert!(pace(&mut keys, "a"));
        assert!(pace(&mut keys, "b"));
        assert_eq!(keys.gaps.len(), 2);
        assert!(!release(&mut keys, "a"));
        assert!(queued(&keys, "b"));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["base"], 1_000);
        assert_eq!(state["limits"]["cap"], 60_000);
        assert_eq!(state["limits"]["healthy"], 30_000);
        assert_eq!(state["limits"]["busy"], 6);
        assert_eq!(state["limits"]["restart"], 8);
        assert_eq!(state["limits"]["delayCap"], 30_000);
        assert_eq!(state["steps"], json!([1000, 2000, 4000, 8000, 16000, 32000, 60000, 60000]));
        assert_eq!(state["delays"], json!([0, 4000, 7992, 60000]));
        assert_eq!(state["hints"], json!([7500, 1000]));
        assert_eq!(state["reasons"]["reason"], "try again; retry-after=7");
        assert_eq!(state["reasons"]["from"], 7000);
        assert_eq!(state["reasons"]["cap"], 60000);
        assert_eq!(state["reasons"]["none"], null);
        assert_eq!(state["reasons"]["missing"], null);
        assert_eq!(state["kinds"], json!(["busy", "restart", "restart", "other"]));
        assert_eq!(state["retry"], json!([true, false, true, false, null]));
        assert_eq!(state["waits"], json!([4000, 30000, 1000, 30000]));
        assert_eq!(state["healthy"], json!([true, false]));
        assert_eq!(state["pacer"]["first"], true);
        assert_eq!(state["pacer"]["second"], false);
        assert_eq!(state["pacer"]["queued"], true);
        assert_eq!(state["pacer"]["released"], true);
        assert_eq!(state["pacer"]["after"], false);
        assert_eq!(state["pacer"]["unknown"], false);
        assert_eq!(state["line"], "60000 · 6");
    }
}
