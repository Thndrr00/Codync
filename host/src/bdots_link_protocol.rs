#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/AndroidLink/AndroidLinkProtocol.swift`:
//! the pairing side of a phone link — the token that is the shared secret, the link a QR code carries,
//! the short id a discovery record publishes, and the limits every line respects.
//!
//! `bdots_link_admission` holds the slots before a caller says hello; this holds what the hello is
//! allowed to carry. The bytes here must stay identical to the Rust and Kotlin ones, because the phone
//! cannot tell one computer from another. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The protocol version, in the pairing link and in discovery.
pub const VERSION: u32 = 1;

/// A line over this is a protocol error and the connection closes.
pub const MAX_LINE: usize = 64 * 1024;

/// A pairing token is 16 to 128 characters of `[A-Za-z0-9_-]`.
pub const TOKEN_MIN: usize = 16;
pub const TOKEN_MAX: usize = 128;

/// How many symbols a fresh token has (192 bits), from a 64-symbol alphabet.
pub const TOKEN_LENGTH: usize = 32;

/// How many hex characters of the certificate fingerprint a discovery record publishes.
pub const FINGERPRINT_ID: usize = 16;

/// A computer's discovery name is at most this long, "Coucou" when it has none.
pub const INSTANCE_MAX: usize = 48;

/// The most a project name may keep, and the most a step or a text may.
pub const PROJECT_MAX: usize = 64;
pub const TEXT_MAX: usize = 200;

/// At most this many steps per session, and this many sessions.
pub const STEPS_MAX: usize = 20;
pub const SESSIONS_MAX: usize = 16;

/// The DNS-SD service type the phone browses for.
pub const SERVICE_TYPE: &str = "_coucou._tcp";

/// The discovery record's keys, and the protocol version it names.
pub const TXT_KEYS: [&str; 2] = ["v", "fp"];
pub const TXT_VERSION: &str = "1";

/// Whether a string is a valid pairing token.
pub fn is_token(token: &str) -> bool {
    let bytes = token.as_bytes();
    (TOKEN_MIN..=TOKEN_MAX).contains(&bytes.len())
        && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_' || *byte == b'-')
}

/// A fresh token from the given random bytes: one symbol per byte, `% 64` of the alphabet.
pub fn token_from(random: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    random.iter().take(TOKEN_LENGTH).map(|byte| ALPHABET[*byte as usize % ALPHABET.len()] as char).collect()
}

/// RFC 3986 unreserved characters and `:` stay; everything else becomes `%XX` (uppercase hex).
pub fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.as_bytes() {
        let keep = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~' | b':');
        if keep {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `coucou://pair?v=1&host=…&port=…&fp=…&token=…&name=…`, the link a QR code carries.
pub fn pairing_link(host: &str, port: u16, fingerprint: &str, token: &str, name: &str) -> String {
    format!(
        "coucou://pair?v={VERSION}&host={}&port={port}&fp={}&token={token}&name={}",
        percent_encode(host),
        percent_encode(fingerprint),
        percent_encode(name)
    )
}

/// The short, non-secret id of a fingerprint: its first 16 lowercase hex characters, or nothing if it
/// is not hex.
pub fn fingerprint_id(fingerprint: &str) -> Option<String> {
    let folded = fingerprint.trim().to_lowercase();
    let bytes = folded.as_bytes();
    if bytes.len() < FINGERPRINT_ID || !bytes.iter().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some(folded[..FINGERPRINT_ID].to_owned())
}

/// The discovery record (`v` and `fp`, nothing else: never the token, never a path).
pub fn txt_record(fingerprint: &str) -> Option<Value> {
    let id = fingerprint_id(fingerprint)?;
    Some(json!({ "v": TXT_VERSION, "fp": id }))
}

/// The service's instance name: the computer's name cut to 48 characters, "Coucou" when empty.
pub fn instance_name(name: &str) -> String {
    let trimmed: String = name.trim().chars().take(INSTANCE_MAX).collect();
    let trimmed = trimmed.trim();
    if trimmed.is_empty() { "Coucou".to_owned() } else { trimmed.to_owned() }
}

/// Whether an IPv4 address is private, loopback or link-local (the link only serves the local network).
pub fn is_local_ipv4(bytes: &[u8]) -> bool {
    if bytes.len() != 4 {
        return false;
    }
    bytes[0] == 10
        || (bytes[0] == 172 && (16..=31).contains(&bytes[1]))
        || (bytes[0] == 192 && bytes[1] == 168)
        || bytes[0] == 127
        || (bytes[0] == 169 && bytes[1] == 254)
}

/// Whether an IPv6 address is loopback, unique-local, link-local, or an IPv4-mapped local address.
pub fn is_local_ipv6(bytes: &[u8]) -> bool {
    if bytes.len() != 16 {
        return false;
    }
    if bytes[..10].iter().all(|byte| *byte == 0) && bytes[10] == 0xFF && bytes[11] == 0xFF {
        return is_local_ipv4(&bytes[12..16]);
    }
    if bytes[..15].iter().all(|byte| *byte == 0) && bytes[15] == 1 {
        return true;
    }
    (bytes[0] & 0xFE) == 0xFC || (bytes[0] == 0xFE && (bytes[1] & 0xC0) == 0x80)
}

/// Only the last segment of a folder path, cut to `PROJECT_MAX`; nothing when nothing usable is left.
pub fn project_segment(path: &str) -> Option<String> {
    let cleaned = crate::bdots_launch::project_name(path);
    let kept: String = cleaned.chars().take(PROJECT_MAX).collect();
    let kept = kept.trim();
    if kept.is_empty() || kept == "." || kept == ".." { None } else { Some(kept.to_owned()) }
}

/// The first `max` characters, a plain cut (unlike `bdots_agent_input::clip`, which closes the cut
/// with a period: a phone line carries the exact text the agent sent, never a rewritten one).
pub fn cut_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// Whether a string is exactly a `#RRGGBB` color (stricter than `bdots_avatar::is_hex_color`, which
/// also takes a bare `RGB`/`RRGGBB` without the `#`; a phone line requires the full form).
pub fn is_rgb_hex(color: &str) -> bool {
    let bytes = color.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|byte| byte.is_ascii_hexdigit())
}

/// The last `STEPS_MAX` non-empty steps, each cut to `TEXT_MAX`.
pub fn clip_steps(steps: &[String]) -> Vec<String> {
    let kept: Vec<String> =
        steps.iter().filter(|step| !step.trim().is_empty()).map(|step| cut_chars(step, TEXT_MAX)).collect();
    let start = kept.len().saturating_sub(STEPS_MAX);
    kept[start..].to_vec()
}

/// The line a card shows: what a pairing link carries and how much room a line has.
pub fn protocol_line(port: u16, token_ok: bool) -> String {
    format!("v{VERSION} · port {port} · {} · {MAX_LINE} bytes a line", if token_ok { "token ok" } else { "no token" })
}

/// Summary rows for the card.
pub fn summary(port: u16, sessions: usize, steps: usize) -> Vec<(&'static str, String)> {
    vec![
        ("version", format!("v{VERSION}")),
        ("port", port.to_string()),
        ("sessions", format!("{}/{SESSIONS_MAX}", sessions.min(SESSIONS_MAX))),
        ("steps", format!("{}/{STEPS_MAX}", steps.min(STEPS_MAX))),
    ]
}

/// The state the card reads.
pub fn state(port: u16, fingerprint: &str, name: &str, token: &str) -> Value {
    json!({
        "version": VERSION,
        "port": port,
        "service": SERVICE_TYPE,
        "txtKeys": TXT_KEYS,
        "fingerprint": fingerprint_id(fingerprint),
        "instance": instance_name(name),
        "tokenOk": is_token(token),
        "line": protocol_line(port, is_token(token)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(VERSION, 1);
        assert_eq!(MAX_LINE, 65_536);
        assert_eq!((TOKEN_MIN, TOKEN_MAX), (16, 128));
        assert_eq!(TOKEN_LENGTH, 32);
        assert_eq!(FINGERPRINT_ID, 16);
        assert_eq!(SERVICE_TYPE, "_coucou._tcp");
        assert_eq!(TXT_KEYS, ["v", "fp"]);
        assert_eq!((STEPS_MAX, TEXT_MAX, SESSIONS_MAX), (20, 200, 16));
    }

    #[test]
    fn tokens() {
        assert!(is_token("abcdefghijklmnop"));
        assert!(is_token("A-Z_09abcdefghijklmnop"));
        // too short
        assert!(!is_token("abcdefghijklmno"));
        // too long
        assert!(!is_token(&"a".repeat(TOKEN_MAX + 1)));
        assert!(is_token(&"a".repeat(TOKEN_MAX)));
        // a character outside the alphabet
        assert!(!is_token("abcdefghijklmnop!"));
        assert!(!is_token("abcdefghijklmnop q"));
        // a token made from random bytes is always valid and the right length
        let random: Vec<u8> = (0..64).collect();
        let token = token_from(&random);
        assert_eq!(token.chars().count(), TOKEN_LENGTH);
        assert!(is_token(&token));
        // the alphabet holds no look-alike that would break a link
        assert!(!token.contains('='));
        assert!(!token.contains('+'));
    }

    #[test]
    fn encoding_for_a_link() {
        assert_eq!(percent_encode("MacBook Pro"), "MacBook%20Pro");
        assert_eq!(percent_encode("abc-_.~:"), "abc-_.~:");
        assert_eq!(percent_encode("é"), "%C3%A9");
        assert_eq!(percent_encode("&="), "%26%3D");
        let link = pairing_link("192.168.1.7", 47_821, "ab12", "tok_abcdefghijklmnop", "Mac Mini");
        assert!(
            link.starts_with("coucou://pair?v=1&host=192.168.1.7&port=47821&fp=ab12&token=tok_abcdefghijklmnop&name=")
        );
        assert!(link.ends_with("Mac%20Mini"));
    }

    #[test]
    fn the_short_fingerprint() {
        let full = "AB12CD34EF56AB78CD90EF12AB34CD56EF78AB9012CD34EF56AB78CD90EF12AB";
        assert_eq!(fingerprint_id(full).as_deref(), Some("ab12cd34ef56ab78"));
        // trimmed first, then folded
        assert_eq!(fingerprint_id("  AB12CD34EF56AB78  ").as_deref(), Some("ab12cd34ef56ab78"));
        // too short, or not hex
        assert!(fingerprint_id("ab12").is_none());
        assert!(fingerprint_id("zz12cd34ef56ab78").is_none());
    }

    #[test]
    fn the_discovery_record() {
        let record = txt_record("AB12CD34EF56AB78CD90").unwrap();
        assert_eq!(record["v"], "1");
        assert_eq!(record["fp"], "ab12cd34ef56ab78");
        assert_eq!(record.as_object().unwrap().len(), 2);
        // nothing publishable from something that is not hex
        assert!(txt_record("nope").is_none());
    }

    #[test]
    fn instance_names() {
        assert_eq!(instance_name("Mac Mini"), "Mac Mini");
        assert_eq!(instance_name("   "), "Coucou");
        assert_eq!(instance_name(""), "Coucou");
        let long = "a".repeat(80);
        assert_eq!(instance_name(&long).chars().count(), INSTANCE_MAX);
    }

    #[test]
    fn local_networks_only() {
        for local in
            [[10u8, 0, 0, 1], [172, 16, 5, 4], [172, 31, 0, 1], [192, 168, 4, 2], [127, 0, 0, 1], [169, 254, 1, 1]]
        {
            assert!(is_local_ipv4(&local));
        }
        for public in [[172u8, 32, 0, 1], [8, 8, 8, 8], [192, 169, 1, 1], [11, 0, 0, 1]] {
            assert!(!is_local_ipv4(&public));
        }
        assert!(!is_local_ipv4(&[10, 0, 0]));
        // IPv6: loopback, unique-local, link-local, IPv4-mapped
        let mut loopback = [0u8; 16];
        loopback[15] = 1;
        assert!(is_local_ipv6(&loopback));
        let mut unique = [0u8; 16];
        unique[0] = 0xFD;
        assert!(is_local_ipv6(&unique));
        let mut link = [0u8; 16];
        link[0] = 0xFE;
        link[1] = 0x80;
        assert!(is_local_ipv6(&link));
        let mut mapped = [0u8; 16];
        mapped[10] = 0xFF;
        mapped[11] = 0xFF;
        mapped[12] = 192;
        mapped[13] = 168;
        mapped[14] = 0;
        mapped[15] = 1;
        assert!(is_local_ipv6(&mapped));
        // a global address is not local
        let mut global = [0u8; 16];
        global[0] = 0x20;
        global[1] = 0x01;
        assert!(!is_local_ipv6(&global));
        assert!(!is_local_ipv6(&[0u8; 8]));
    }

    #[test]
    fn folders_and_colors_and_lengths() {
        assert_eq!(project_segment("/Users/edwin/Codync/").as_deref(), Some("Codync"));
        assert_eq!(project_segment("Codync"), Some("Codync".to_owned()));
        assert_eq!(project_segment("/"), None);
        assert_eq!(project_segment(".."), None);
        let deep = format!("/tmp/{}", "a".repeat(90));
        assert_eq!(project_segment(&deep).unwrap().chars().count(), PROJECT_MAX);
        assert!(is_rgb_hex("#1A2B3C"));
        assert!(is_rgb_hex("#abcdef"));
        assert!(!is_rgb_hex("1A2B3C"));
        assert!(!is_rgb_hex("#1A2B3"));
        assert!(!is_rgb_hex("#GGGGGG"));
        assert_eq!(cut_chars("héllo wörld", 5), "héllo");
        assert_eq!(cut_chars("short", 20), "short");
    }

    #[test]
    fn steps_are_trimmed_and_cut() {
        let steps: Vec<String> = vec!["one".to_owned(), "   ".to_owned(), "two".to_owned()];
        assert_eq!(clip_steps(&steps), ["one", "two"]);
        // only the last twenty survive
        let many: Vec<String> = (0..30).map(|index| format!("step {index}")).collect();
        let kept = clip_steps(&many);
        assert_eq!(kept.len(), STEPS_MAX);
        assert_eq!(kept[0], "step 10");
        assert_eq!(kept[STEPS_MAX - 1], "step 29");
        // each step is cut to the text limit
        let long = vec!["x".repeat(500)];
        assert_eq!(clip_steps(&long)[0].chars().count(), TEXT_MAX);
    }

    #[test]
    fn the_protocols_limits() {
        assert!(MAX_LINE >= 56 * 1024);
        assert_eq!(TXT_VERSION, VERSION.to_string());
        assert_eq!(TXT_KEYS.len(), 2);
        assert_eq!(SESSIONS_MAX, 16);
        assert_eq!(STEPS_MAX, 20);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(protocol_line(47_821, true), "v1 · port 47821 · token ok · 65536 bytes a line");
        assert_eq!(protocol_line(47_821, false), "v1 · port 47821 · no token · 65536 bytes a line");
        let state = state(47_821, "AB12CD34EF56AB78", "Mac Mini", "abcdefghijklmnop");
        assert_eq!(state["service"], "_coucou._tcp");
        assert_eq!(state["fingerprint"], "ab12cd34ef56ab78");
        assert_eq!(state["instance"], "Mac Mini");
        assert_eq!(state["tokenOk"], true);
        assert_eq!(summary(47_821, 3, 4).len(), 4);
        assert_eq!(summary(47_821, 99, 99)[2].1, "16/16");
    }
}
