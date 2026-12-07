//! Short-lived, single-use sign-in for a phone or browser hand-off (agentes.chat ADR 0060 §6).
//! The code is hashed and guessed at a bounded rate; a token or code spends both.

pub const TTL_MS: i64 = 180_000;
pub const TRIES_PER_CODE: u64 = 5;
pub const TRIES_PER_NETWORK: u64 = 10;
pub const WINDOW_MS: i64 = 900_000;

pub fn verdict(
    hashed: Option<&str>,
    supplied: &str,
    tries_code: u64,
    tries_network: u64,
    now: i64,
    issued_at: i64,
) -> &'static str {
    if hashed.is_none() {
        "SIGN_IN_CODE_INVALID"
    } else if tries_code >= TRIES_PER_CODE || tries_network >= TRIES_PER_NETWORK {
        "TOO_MANY_CODE_TRIES"
    } else if now - issued_at > TTL_MS {
        "SIGN_IN_CODE_INVALID"
    } else if hashed == Some(supplied) {
        "ok"
    } else {
        "SIGN_IN_CODE_INVALID"
    }
}

pub fn spent(used: bool, expires_at: i64, now: i64) -> bool {
    used || expires_at <= now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_right_unexpired_code_signs_in() {
        assert_eq!(verdict(Some("h"), "h", 0, 0, 0, 0), "ok");
    }

    #[test]
    fn too_many_guesses_are_checked_before_expiry() {
        assert_eq!(verdict(Some("h"), "h", TRIES_PER_CODE, 0, TTL_MS + 1, 0), "TOO_MANY_CODE_TRIES");
        assert_eq!(verdict(Some("h"), "x", 0, TRIES_PER_NETWORK, 0, 0), "TOO_MANY_CODE_TRIES");
    }

    #[test]
    fn an_expired_or_missing_code_is_invalid() {
        assert_eq!(verdict(None, "h", 0, 0, 0, 0), "SIGN_IN_CODE_INVALID");
        assert_eq!(verdict(Some("h"), "h", 0, 0, TTL_MS + 1, 0), "SIGN_IN_CODE_INVALID");
    }

    #[test]
    fn a_spent_token_is_not_offered_again() {
        assert!(spent(true, 1_000, 0));
        assert!(spent(false, 1_000, 1_000));
        assert!(!spent(false, 1_000, 0));
    }
}
