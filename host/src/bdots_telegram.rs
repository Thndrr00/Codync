#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/telegramShared.ts`
//! (Apache 2.0): Telegram tokens in errors, retry waits, the profile key, Telegram's text limits
//! and the pairing code. Only `botInsights` calls this.

/// The id of the first Telegram channel (from before there could be several).
pub const FIRST_TELEGRAM: &str = "telegram";

/// What a bot whose token another computer holds is told.
pub const TOKEN_ELSEWHERE: &str =
    "This Telegram bot is connected to another AppuBot computer. Disconnect it there first, then connect it here.";

/// The updates a webhook is asked for.
pub const WEBHOOK_UPDATES: [&str; 2] = ["message", "callback_query"];

/// Telegram not answering at all.
pub const TIMEOUT_TEXT: &str = "Telegram did not respond (timeout)";

/// Waits between a start that failed for a passing reason.
pub const START_RETRY_DELAYS_MS: [u64; 3] = [15_000, 60_000, 300_000];

/// Waits before trying `getMe` again at once when the network failed.
pub const GETME_RETRY_MS: [u64; 2] = [1_000, 3_000];

/// Telegram's limit for a bot's name.
pub const NAME_MAX: usize = 64;

/// Telegram's limit for a bot's description.
pub const DESCRIPTION_MAX: usize = 512;

/// Telegram's limit for a bot's short description.
pub const ABOUT_MAX: usize = 120;

/// Side of the profile photo Telegram gets.
pub const PHOTO_PX: u32 = 640;

/// Six digits, as a pairing code is.
pub fn code_ok(code: &str) -> bool {
    code.len() == 6 && code.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether a character is part of a token.
fn token_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

/// Whether a character is a word character for a token's start boundary.
fn word_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// Text with a Telegram token removed: `/bot…` and `<token>`.
pub fn scrub_token(text: &str) -> String {
    // the URL form: /bot<token> up to the next slash or space
    let mut pass = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("/bot") {
        pass.push_str(&rest[..at]);
        pass.push_str("/bot…");
        let after = &rest[at + 4..];
        let end = after.find(|c: char| c == '/' || c.is_whitespace()).unwrap_or(after.len());
        rest = &after[end..];
    }
    pass.push_str(rest);
    // the bare form: digits, colon, token
    let bytes = pass.as_bytes();
    let mut out = String::new();
    let mut last = 0;
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at].is_ascii_digit() && (at == 0 || !word_char(bytes[at - 1])) {
            let start = at;
            let mut digits = at;
            while digits < bytes.len() && bytes[digits].is_ascii_digit() {
                digits += 1;
            }
            if digits - start >= 5 && digits < bytes.len() && bytes[digits] == b':' {
                let mut end = digits + 1;
                while end < bytes.len() && token_char(bytes[end]) {
                    end += 1;
                }
                if end - digits - 1 >= 20 {
                    out.push_str(&pass[last..start]);
                    out.push_str("<token>");
                    last = end;
                    at = end;
                    continue;
                }
            }
        }
        at += 1;
    }
    out.push_str(&pass[last..]);
    out
}

/// What a failed Telegram call says, with its cause, never a token.
pub fn error_text(message: &str, detail: Option<&str>) -> String {
    let text = match detail.filter(|detail| !detail.trim().is_empty()) {
        Some(detail) => format!("{message} ({})", detail.trim()),
        None => message.to_owned(),
    };
    scrub_token(&text)
}

/// A failure that may pass by itself: the network, a non-JSON answer, Telegram's 5xx or 429, a timeout.
pub fn is_transient(is_http: bool, error_code: Option<u16>, is_timeout: bool) -> bool {
    is_http || is_timeout || error_code.is_some_and(|code| code == 429 || code >= 500)
}

/// Cut text to Telegram's limit, with an ellipsis, on character boundaries (cut).
pub fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        let kept: String = text.chars().take(max.saturating_sub(1)).collect();
        format!("{}…", kept.trim_end())
    }
}

/// What the bot's description says: its job, or a line naming it.
pub fn telegram_about(name: &str, job: &str) -> String {
    let job = job.split_whitespace().collect::<Vec<_>>().join(" ");
    if job.is_empty() { format!("About {name}") } else { job }
}

/// Changes when the avatar would look different (photoKey).
pub fn photo_key(shape: &str, color: &str, character: Option<(&str, bool, Option<&str>)>, chief: bool) -> String {
    let color = color.to_lowercase();
    let key = match character {
        Some((id, true, _)) => format!("v5p:{id}"),
        Some((id, false, hash)) => format!("v6c:{id}:{}:{color}", hash.unwrap_or("")),
        None => format!("v6:{shape}:{color}"),
    };
    if chief { format!("v4:chief:{key}") } else { key }
}

/// Whether a bot name fits Telegram.
pub fn name_ok(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= NAME_MAX
}

/// Whether a bot's job fits its description.
pub fn description_ok(text: &str) -> bool {
    text.chars().count() <= DESCRIPTION_MAX
}

/// Whether a text fits the short description ("about").
pub fn about_ok(text: &str) -> bool {
    text.chars().count() <= ABOUT_MAX
}

/// A Telegram token: digits, a colon, then at least 30 token characters.
pub fn token_ok(token: &str) -> bool {
    let bytes = token.as_bytes();
    let Some(colon) = token.find(':') else {
        return false;
    };
    colon >= 6
        && bytes[..colon].iter().all(u8::is_ascii_digit)
        && bytes.len() - colon - 1 >= 30
        && bytes[colon + 1..].iter().all(|byte| token_char(*byte))
}

/// Whether another channel already polls this token.
pub fn token_in_use<'a>(tokens: impl IntoIterator<Item = Option<&'a str>>, candidate: &str) -> bool {
    tokens.into_iter().flatten().any(|token| token == candidate)
}

/// The wait before a start try after a failure, with the last wait repeated.
pub fn start_retry_delay(attempt: usize) -> u64 {
    let index = attempt.saturating_sub(1).min(START_RETRY_DELAYS_MS.len() - 1);
    START_RETRY_DELAYS_MS[index]
}

/// The wait before an at-once `getMe` retry, if there is one.
pub fn getme_retry_delay(attempt: usize) -> Option<u64> {
    GETME_RETRY_MS.get(attempt.checked_sub(1)?).copied()
}

/// Whether a channel should listen: enabled, with a token, and not held back by cloud-only.
pub fn should_listen(enabled: bool, has_token: bool, cloud_only: bool) -> bool {
    enabled && has_token && !cloud_only
}

/// The bot a channel answers as: its own pick when it exists, else the first bot.
pub fn bot_for<'a>(channel_bot: Option<&'a str>, exists: bool, first: Option<&'a str>) -> Option<&'a str> {
    if channel_bot.is_some() && exists { channel_bot } else { first }
}

/// The allow list with someone added once.
pub fn allow_user(allowed: &[String], id: &str) -> Vec<String> {
    let mut out = allowed.to_vec();
    if !out.iter().any(|user| user == id) {
        out.push(id.to_owned());
    }
    out
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(channels: usize, allowed: usize, running: usize) -> Vec<(&'static str, String)> {
    vec![
        ("channels", count_label(channels)),
        ("allowed", count_label(allowed)),
        ("running", count_label(running)),
        ("updates", count_label(WEBHOOK_UPDATES.len())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_tokens() {
        assert_eq!(FIRST_TELEGRAM, "telegram");
        assert_eq!(WEBHOOK_UPDATES.len(), 2);
        assert_eq!(START_RETRY_DELAYS_MS, [15_000, 60_000, 300_000]);
        assert_eq!(GETME_RETRY_MS, [1_000, 3_000]);
        assert_eq!(NAME_MAX, 64);
        assert_eq!(DESCRIPTION_MAX, 512);
        assert_eq!(ABOUT_MAX, 120);
        assert_eq!(PHOTO_PX, 640);
        assert!(code_ok("012345"));
        assert!(!code_ok("12345"));
        assert!(!code_ok("12345a"));
        assert!(token_ok(&format!("123456:{}", "a".repeat(30))));
        assert!(!token_ok(&format!("12345:{}", "a".repeat(30))));
        assert!(!token_ok(&format!("123456:{}", "a".repeat(29))));
        assert!(!token_ok(&format!("123456:{}", "a".repeat(30) + "/x")));
        assert!(!token_ok("not a token"));
        assert!(token_in_use([Some("a"), None, Some("b")], "b"));
        assert!(!token_in_use([Some("a")], "b"));
        assert_eq!(start_retry_delay(1), 15_000);
        assert_eq!(start_retry_delay(2), 60_000);
        assert_eq!(start_retry_delay(3), 300_000);
        assert_eq!(start_retry_delay(9), 300_000);
        assert_eq!(getme_retry_delay(1), Some(1_000));
        assert_eq!(getme_retry_delay(2), Some(3_000));
        assert_eq!(getme_retry_delay(3), None);
    }

    #[test]
    fn scrubbing() {
        assert_eq!(
            scrub_token("https://api.telegram.org/bot123:abc/getMe failed"),
            "https://api.telegram.org/bot…/getMe failed"
        );
        assert_eq!(scrub_token("token 123456789:ABCdef_ghi-jklmnopqrstuvwxyz here"), "token <token> here");
        assert_eq!(scrub_token("nothing to hide"), "nothing to hide");
        assert_eq!(error_text("Network failed", Some("ENOTFOUND")), "Network failed (ENOTFOUND)");
        assert_eq!(error_text("Network failed", None), "Network failed");
        assert_eq!(error_text("bot123:secret", None), "bot123:secret");
        assert_eq!(error_text("see /bot123456:abcdefghijklmnopqrstuvwxyz/", None), "see /bot…/");
        assert!(is_transient(true, None, false));
        assert!(is_transient(false, Some(429), false));
        assert!(is_transient(false, Some(503), false));
        assert!(is_transient(false, None, true));
        assert!(!is_transient(false, Some(400), false));
        assert!(!is_transient(false, None, false));
    }

    #[test]
    fn profile_and_text() {
        assert_eq!(cut("short", 10), "short");
        assert_eq!(cut("abcdef", 4), "abc…");
        assert_eq!(telegram_about("Mochi", "  reads   email "), "reads email");
        assert_eq!(telegram_about("Mochi", "  "), "About Mochi");
        assert_eq!(photo_key("round", "Red", None, false), "v6:round:red");
        assert_eq!(photo_key("round", "Red", None, true), "v4:chief:v6:round:red");
        assert_eq!(photo_key("round", "Red", Some(("c1", true, None)), false), "v5p:c1");
        assert_eq!(photo_key("round", "Red", Some(("c1", false, Some("h1"))), true), "v4:chief:v6c:c1:h1:red");
        assert!(name_ok("Mochi"));
        assert!(!name_ok(""));
        assert!(!name_ok(&"x".repeat(NAME_MAX + 1)));
        assert!(description_ok(&"x".repeat(DESCRIPTION_MAX)));
        assert!(!description_ok(&"x".repeat(DESCRIPTION_MAX + 1)));
        assert!(about_ok(&"x".repeat(ABOUT_MAX)));
        assert!(!about_ok(&"x".repeat(ABOUT_MAX + 1)));
    }

    #[test]
    fn channels() {
        assert!(should_listen(true, true, false));
        assert!(!should_listen(false, true, false));
        assert!(!should_listen(true, false, false));
        assert!(!should_listen(true, true, true));
        assert_eq!(bot_for(Some("b1"), true, Some("b0")), Some("b1"));
        assert_eq!(bot_for(Some("b1"), false, Some("b0")), Some("b0"));
        assert_eq!(bot_for(None, false, Some("b0")), Some("b0"));
        assert_eq!(bot_for(None, false, None), None);
        assert_eq!(allow_user(&["a".to_owned()], "a"), ["a"]);
        assert_eq!(allow_user(&["a".to_owned()], "b"), ["a", "b"]);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1, 1).len(), 4);
    }
}
