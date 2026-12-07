//! Consultations between local agents always end (agentes.chat ADR 0034, 0048).
//! One deadline per state and a stable note key stop a run from hanging or repeating itself.

pub const TTL_MS: i64 = 15 * 60_000;
pub const HUNG_MS: i64 = 2 * 60 * 60_000;
pub const KNOWN_WAIT_MS: i64 = 24 * 60 * 60_000;
pub const MAX_CHAIN: usize = 4;
pub const NOTE_DEDUPE_MS: i64 = 60 * 60_000;

/// Lowercase, collapse whitespace and drop trailing punctuation for a dedupe key.
pub fn note_key(text: &str) -> String {
    let mut key: String = text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    while matches!(key.chars().last(), Some('.' | '!' | '?' | '…')) {
        key.pop();
    }
    key
}

pub fn deadline(state: &str) -> i64 {
    match state {
        "answered" => 0,
        "working" => TTL_MS,
        "hung" => HUNG_MS,
        "known_wait" => KNOWN_WAIT_MS,
        _ => TTL_MS,
    }
}

pub fn chain_ok(depth: usize) -> bool {
    depth < MAX_CHAIN
}

pub fn expired(state: &str, since_ms: i64, now_ms: i64) -> bool {
    let limit = deadline(state);
    limit > 0 && now_ms.saturating_sub(since_ms) >= limit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fifteen_minute_silence_ends_an_unanswered_consultation() {
        assert!(!expired("working", 0, TTL_MS - 1));
        assert!(expired("working", 0, TTL_MS));
    }

    #[test]
    fn a_known_self_ending_wait_gets_a_day() {
        assert_eq!(deadline("known_wait"), KNOWN_WAIT_MS);
        assert!(!expired("known_wait", 0, TTL_MS));
    }

    #[test]
    fn a_chain_deeper_than_four_is_refused() {
        assert!(chain_ok(3));
        assert!(!chain_ok(4));
    }

    #[test]
    fn notes_with_the_same_words_have_one_key() {
        assert_eq!(note_key("Check the logs."), note_key("  check  the logs  "));
    }
}
