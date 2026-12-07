//! Human-readable codes that avoid look-alike characters, and one verdict order for all of them
//! (agentes.chat ADR 0072 §3–4, 0088 §2). The host hashes and checks; a client never sees the digest.

pub const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub const CODE_LEN: usize = 8;
pub const TTL_MS: i64 = 600_000;
pub const RESEND_MS: i64 = 60_000;
pub const MAX_TRIES: u64 = 5;

/// Display a code with a dash in the middle: `KQ7M-3XPF`. Non-ASCII input is returned untouched.
pub fn display(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    if chars.len() == CODE_LEN && chars.iter().all(|c| c.is_ascii_alphanumeric()) {
        let left: String = chars[..CODE_LEN / 2].iter().collect();
        let right: String = chars[CODE_LEN / 2..].iter().collect();
        format!("{left}-{right}")
    } else {
        code.to_owned()
    }
}

/// Checked in this order so an expired code never counts as a wrong try.
pub fn verdict(hashed: Option<&str>, supplied_hash: &str, tries: u64, now: i64, sent_at: i64) -> &'static str {
    if hashed.is_none() {
        "none"
    } else if tries >= MAX_TRIES {
        "tries"
    } else if now - sent_at > TTL_MS {
        "expired"
    } else if hashed == Some(supplied_hash) {
        "right"
    } else {
        "miss"
    }
}

pub fn wait_ms(sent_at: i64, now: i64) -> i64 {
    (sent_at + RESEND_MS - now).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_displayed_code_has_a_dash_after_four_characters() {
        assert_eq!(display("KQ7M3XPF"), "KQ7M-3XPF");
    }

    #[test]
    fn an_expired_right_code_is_expired_not_right() {
        assert_eq!(verdict(Some("h"), "h", 0, 0, 0), "right");
        assert_eq!(verdict(Some("h"), "h", 0, TTL_MS + 1, 0), "expired");
    }

    #[test]
    fn too_many_tries_and_missing_codes_are_reported_first() {
        assert_eq!(verdict(None, "h", 0, 0, 0), "none");
        assert_eq!(verdict(Some("h"), "h", MAX_TRIES, 0, 0), "tries");
        assert_eq!(verdict(Some("a"), "b", 0, 0, 0), "miss");
    }

    #[test]
    fn resend_waits_until_the_minute_has_passed() {
        assert_eq!(wait_ms(0, 0), RESEND_MS);
        assert_eq!(wait_ms(0, RESEND_MS + 1), 0);
    }
}
