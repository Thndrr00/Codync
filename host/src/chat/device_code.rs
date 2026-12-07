//! Bounded device-code pairing (agentes.chat ADR 0036 §5). The host polls at a fixed pace and
//! issues a token once; a code alone never proves identity.

pub const TTL_MS: i64 = 600_000;
pub const POLL_INTERVAL_MS: i64 = 3_000;
pub const POLL_SLACK_MS: i64 = 750;

pub fn normalize(code: &str) -> String {
    code.chars().filter(|c| c.is_ascii_alphanumeric()).flat_map(char::to_uppercase).collect()
}

pub fn poll_state(elapsed_ms: i64, denied: bool, confirmed: bool) -> &'static str {
    if denied {
        "access_denied"
    } else if confirmed {
        "ok"
    } else if elapsed_ms >= TTL_MS {
        "expired_token"
    } else if elapsed_ms < POLL_INTERVAL_MS - POLL_SLACK_MS {
        "slow_down"
    } else {
        "authorization_pending"
    }
}

pub fn reconnect_ok(previous_known: bool, token_matches: bool) -> bool {
    previous_known && token_matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_displayed_code_normalizes_to_uppercase_alphanumerics() {
        assert_eq!(normalize("k7q-4zp"), "K7Q4ZP");
    }

    #[test]
    fn a_too_fast_poll_is_slowed_down() {
        assert_eq!(poll_state(0, false, false), "slow_down");
        assert_eq!(poll_state(3_000, false, false), "authorization_pending");
        assert_eq!(poll_state(TTL_MS, false, false), "expired_token");
    }

    #[test]
    fn denial_wins_over_everything() {
        assert_eq!(poll_state(TTL_MS, true, true), "access_denied");
        assert_eq!(poll_state(3_000, false, true), "ok");
    }

    #[test]
    fn reconnect_needs_an_id_and_a_matching_token() {
        assert!(reconnect_ok(true, true));
        assert!(!reconnect_ok(true, false));
        assert!(!reconnect_ok(false, true));
    }
}
