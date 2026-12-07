//! One call in flight per API key (agentes.chat, engine `key-line.ts`).
//! Parked runs are serialized by the host so they do not all re-trip the same 429.

pub const SPACING_MS: i64 = 5_000;
pub const PERSON_WAIT_MS: i64 = SPACING_MS;
pub const AGENT_WAIT_MS: i64 = 30_000;
pub const HOLDS_PLACE_MS: i64 = 300_000;

pub fn rate_limited(status: u16, retryable: bool) -> bool {
    status == 429 && retryable
}

/// A custom credential wins; otherwise the agent's credential, otherwise the provider default.
pub fn line_of(credential: Option<&str>, agent_credential: Option<&str>, provider: &str) -> String {
    credential.or(agent_credential).map(str::to_owned).unwrap_or_else(|| format!("default:{provider}"))
}

/// `None` means go now; otherwise the run waits until this instant.
pub fn retry_at(now: i64, ahead_at: Option<i64>, call_out: bool, person: bool) -> Option<i64> {
    if let Some(at) = ahead_at {
        return Some(now.max(at) + SPACING_MS);
    }
    if call_out {
        return Some(now + if person { PERSON_WAIT_MS } else { AGENT_WAIT_MS });
    }
    None
}

pub fn holds_place(at: i64, now: i64, waiting_for_brain: bool) -> bool {
    !waiting_for_brain && at > now - HOLDS_PLACE_MS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_retryable_429_counts() {
        assert!(rate_limited(429, true));
        assert!(!rate_limited(429, false));
        assert!(!rate_limited(500, true));
    }

    #[test]
    fn a_custom_credential_wins_over_the_provider_default() {
        assert_eq!(line_of(Some("k1"), Some("k2"), "go"), "k1");
        assert_eq!(line_of(None, Some("k2"), "go"), "k2");
        assert_eq!(line_of(None, None, "go"), "default:go");
    }

    #[test]
    fn a_run_behind_another_waits_five_seconds() {
        assert_eq!(retry_at(1_000, Some(900), false, false), Some(5_000 + 1_000));
        assert_eq!(retry_at(1_000, None, true, true), Some(5_000 + 1_000));
        assert_eq!(retry_at(1_000, None, true, false), Some(30_000 + 1_000));
        assert_eq!(retry_at(1_000, None, false, true), None);
    }

    #[test]
    fn a_stale_or_brain_waiting_run_holds_no_place() {
        assert!(holds_place(1_000, 1_000, false));
        assert!(holds_place(1_000 - HOLDS_PLACE_MS, 1_000, false));
        assert!(!holds_place(999 - HOLDS_PLACE_MS, 1_000, false));
        assert!(!holds_place(0, HOLDS_PLACE_MS, false));
        assert!(!holds_place(999, 1_000, true));
    }
}
