#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/grantsSeen.ts` (Apache 2.0): the pairing grants a person's
//! own server has taken. A grant is good once, so its nonce is kept until the grant runs out and
//! refused if it comes again, across restarts — and a nonce that can't be remembered is refused
//! too, since one forgotten could be used twice.
//!
//! `bdots_devices` describes the paired devices and `bdots_access` an access blob; neither keeps
//! this ledger. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The most nonces kept at once (each lasts minutes; past this a grant is refused rather than an
/// older one forgotten).
pub const GRANTS_SEEN_MAX: usize = 2_048;

/// The file beside `devices.json` the ledger lives in.
pub const GRANTS_FILE: &str = "grants-seen.json";

/// The permissions the file is written with (owner only).
pub const GRANTS_MODE: u32 = 0o600;

/// The shortest nonce worth taking (a short one is a typo, not a grant).
pub const NONCE_MIN: usize = 8;

/// The longest nonce kept.
pub const NONCE_MAX: usize = 256;

/// The keys the file's rows carry, short to keep it small.
pub const ROW_KEYS: [&str; 2] = ["n", "e"];

/// Whether a nonce has the shape a grant's nonce has: long enough, short enough, plain text.
pub fn is_nonce(nonce: &str) -> bool {
    let length = nonce.chars().count();
    (NONCE_MIN..=NONCE_MAX).contains(&length)
        && nonce.bytes().all(|byte| byte.is_ascii_graphic())
        && !nonce.contains('"')
        && !nonce.contains('\\')
}

/// The rows of a ledger file, dropping anything that isn't one.
pub fn parse_rows(file: &Value) -> Vec<(String, u64)> {
    let mut out: Vec<(String, u64)> = Vec::new();
    let Some(seen) = file["seen"].as_array() else {
        return out;
    };
    for row in seen {
        let (Some(nonce), Some(expires)) = (row["n"].as_str(), row["e"].as_u64()) else {
            continue;
        };
        if !is_nonce(nonce) || out.iter().any(|(seen, _)| seen == nonce) {
            continue;
        }
        out.push((nonce.to_owned(), expires));
    }
    out
}

/// The rows without the grants that already ran out.
pub fn prune(rows: &[(String, u64)], now: u64) -> Vec<(String, u64)> {
    rows.iter().filter(|(_, expires)| *expires > now).cloned().collect()
}

/// Whether a nonce was taken before (a grant that comes again is refused).
pub fn is_seen(rows: &[(String, u64)], nonce: &str, now: u64) -> bool {
    prune(rows, now).iter().any(|(seen, _)| seen == nonce)
}

/// Whether another nonce fits: the ledger has room after pruning what ran out.
pub fn has_room(rows: &[(String, u64)], now: u64) -> bool {
    prune(rows, now).len() < GRANTS_SEEN_MAX
}

/// The reason a grant is refused, or nothing when it may be taken.
pub fn refusal(rows: &[(String, u64)], nonce: &str, expires_at: u64, now: u64) -> Option<&'static str> {
    if !is_nonce(nonce) {
        return Some("This grant's nonce isn't one");
    }
    if expires_at <= now {
        return Some("This grant has already run out");
    }
    if is_seen(rows, nonce, now) {
        return Some("This grant was already taken");
    }
    if !has_room(rows, now) {
        return Some("Too many grants are waiting to run out");
    }
    None
}

/// The ledger after taking a grant, or nothing when it is refused.
pub fn take(rows: &[(String, u64)], nonce: &str, expires_at: u64, now: u64) -> Option<Vec<(String, u64)>> {
    refusal(rows, nonce, expires_at, now)?;
    let mut next = prune(rows, now);
    next.push((nonce.to_owned(), expires_at));
    Some(next)
}

/// The ledger as the file keeps it.
pub fn to_file(rows: &[(String, u64)]) -> Value {
    json!({
        "seen": rows.iter().map(|(nonce, expires)| json!({ "n": nonce, "e": expires })).collect::<Vec<_>>(),
    })
}

/// How long a grant still has, in the words a card shows.
pub fn time_left(expires_at: u64, now: u64) -> String {
    if expires_at <= now {
        return "Run out".to_owned();
    }
    let seconds = (expires_at - now) / 1_000;
    if seconds < 60 {
        return format!("{seconds} s");
    }
    let minutes = seconds / 60;
    if minutes < 60 {
        return format!("{minutes} min");
    }
    format!("{} h", minutes / 60)
}

/// How full the ledger is, as a whole percent.
pub fn fullness(rows: &[(String, u64)], now: u64) -> u32 {
    let used = prune(rows, now).len();
    u32::try_from(used.saturating_mul(100) / GRANTS_SEEN_MAX).unwrap_or(100).min(100)
}

/// Whether a ledger should be written back: something in it ran out.
pub fn needs_prune(rows: &[(String, u64)], now: u64) -> bool {
    rows.iter().any(|(_, expires)| *expires <= now)
}

/// The next grant to run out, when one is left.
pub fn soonest(rows: &[(String, u64)], now: u64) -> Option<(String, u64)> {
    prune(rows, now).into_iter().min_by_key(|(_, expires)| *expires)
}

/// Summary rows for the card.
pub fn summary(kept: usize, refused: usize, rows: &[(String, u64)], now: u64) -> Vec<(&'static str, String)> {
    vec![
        ("kept", crate::bdots_desk::compact_count(kept as u64)),
        ("refused", crate::bdots_desk::compact_count(refused as u64)),
        ("full", format!("{}%", fullness(rows, now))),
        ("cap", crate::bdots_desk::compact_count(GRANTS_SEEN_MAX as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(nonce: &str, expires: u64) -> (String, u64) {
        (nonce.to_owned(), expires)
    }

    #[test]
    fn constants() {
        assert_eq!(GRANTS_SEEN_MAX, 2_048);
        assert_eq!(GRANTS_FILE, "grants-seen.json");
        assert_eq!(GRANTS_MODE, 0o600);
        assert_eq!(ROW_KEYS, ["n", "e"]);
    }

    #[test]
    fn nonces() {
        assert!(is_nonce("abcdefgh"));
        assert!(is_nonce(&"a".repeat(NONCE_MAX)));
        assert!(!is_nonce("abc"));
        assert!(!is_nonce(&"a".repeat(NONCE_MAX + 1)));
        assert!(!is_nonce("has space here"));
        assert!(!is_nonce("has\"quote"));
        assert!(!is_nonce("has\\slash"));
        assert!(!is_nonce(""));
    }

    #[test]
    fn parsing() {
        let file = json!({"seen": [
            {"n": "abcdefgh", "e": 100},
            {"n": "abcdefgh", "e": 200},
            {"n": "ijklmnop", "e": 300},
            {"n": "short", "e": 400},
            {"n": "qrstuvwx"},
            {"e": 500},
            "junk",
        ]});
        let rows = parse_rows(&file);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], row("abcdefgh", 100));
        assert_eq!(rows[1], row("ijklmnop", 300));
        assert!(parse_rows(&json!({})).is_empty());
        assert!(parse_rows(&json!({"seen": "nope"})).is_empty());
        assert_eq!(parse_rows(&json!({"seen": []})).len(), 0);
    }

    #[test]
    fn pruning() {
        let rows = vec![row("abcdefgh", 100), row("ijklmnop", 300)];
        assert_eq!(prune(&rows, 50).len(), 2);
        assert_eq!(prune(&rows, 100).len(), 1);
        assert_eq!(prune(&rows, 400).len(), 0);
        assert!(needs_prune(&rows, 200));
        assert!(!needs_prune(&rows, 50));
        assert_eq!(soonest(&rows, 50).unwrap().0, "abcdefgh");
        assert!(soonest(&rows, 400).is_none());
    }

    #[test]
    fn taking() {
        let rows = vec![row("abcdefgh", 100)];
        assert!(is_seen(&rows, "abcdefgh", 50));
        // once run out, the same nonce may come again
        assert!(!is_seen(&rows, "abcdefgh", 200));
        assert_eq!(take(&rows, "ijklmnop", 300, 50).unwrap().len(), 2);
        assert_eq!(take(&rows, "abcdefgh", 300, 50), None);
        assert_eq!(take(&rows, "ijklmnop", 50, 50), None);
        assert_eq!(take(&rows, "bad", 300, 50), None);
        // the old one goes when the new one is taken after it ran out
        let taken = take(&rows, "abcdefgh", 300, 200).unwrap();
        assert!(taken.iter().any(|(nonce, expires)| nonce == "abcdefgh" && *expires == 300));
        assert_eq!(taken.len(), 1);
        assert_eq!(refusal(&rows, "abcdefgh", 300, 50), Some("This grant was already taken"));
        assert_eq!(refusal(&rows, "bad", 300, 50), Some("This grant's nonce isn't one"));
        assert_eq!(refusal(&rows, "ijklmnop", 40, 50), Some("This grant has already run out"));
        assert!(refusal(&rows, "ijklmnop", 300, 50).is_none());
    }

    #[test]
    fn room_and_files() {
        let full: Vec<(String, u64)> = (0..GRANTS_SEEN_MAX).map(|index| (format!("nonce{index:05}"), 10_000)).collect();
        assert!(!has_room(&full, 0));
        assert!(has_room(&full, 20_000));
        assert_eq!(refusal(&full, "freshnonce", 9_000, 0), Some("Too many grants are waiting to run out"));
        let file = to_file(&[row("abcdefgh", 100)]);
        assert_eq!(file["seen"][0]["n"], "abcdefgh");
        assert_eq!(file["seen"][0]["e"], 100);
        assert_eq!(parse_rows(&file)[0], row("abcdefgh", 100));
        assert_eq!(to_file(&[])["seen"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn words() {
        let now = 1_000_000;
        assert_eq!(time_left(now + 30_000, now), "30 s");
        assert_eq!(time_left(now + 300_000, now), "5 min");
        assert_eq!(time_left(now + 7_200_000, now), "2 h");
        assert_eq!(time_left(now, now), "Run out");
        let rows = vec![row("abcdefgh", 10_000)];
        assert_eq!(fullness(&rows, 0), 0);
        assert_eq!(fullness(&rows, 20_000), 0);
        assert_eq!(summary(1, 0, &rows, 0).len(), 4);
        assert_eq!(summary(1, 0, &rows, 0)[3].1, "2048");
    }
}
