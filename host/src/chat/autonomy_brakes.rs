//! Brakes on unrequested wakes (agentes.chat ADR 0131 §5/§7). The host owns the counters.

pub const LOOP_WINDOW_MS: i64 = 24 * 60 * 60 * 1000;
pub const LOOP_MAX: usize = 3;
pub const LATER_LOOK_MS: i64 = 120_000;
pub const LATER_LOOKS: usize = 30;
pub const LATER_SLOW_LOOK_MS: i64 = 900_000;
pub const LATER_MAX_LOOKS: usize = 30 + 23 * 4;
pub const DIGEST_AFTER_MS: i64 = 3_600_000;

pub fn loop_stopped(attempts: usize) -> bool {
    attempts >= LOOP_MAX
}

/// The first hour looks every two minutes, then every fifteen minutes.
pub fn later_delay(looks: usize) -> i64 {
    if looks < LATER_LOOKS { LATER_LOOK_MS } else { LATER_SLOW_LOOK_MS }
}

pub fn deferred_after_day(looks: usize) -> bool {
    looks >= LATER_MAX_LOOKS
}

pub fn triage(noise_probability: f64) -> &'static str {
    if noise_probability >= 0.6 { "digest" } else { "work" }
}

/// Quoted text must not wake anyone: strip `@` before a word character.
pub fn unmention(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (at, ch) in chars.iter().enumerate() {
        let next_is_word = chars.get(at + 1).is_some_and(|c| c.is_alphanumeric() || *c == '_');
        let part_of_email = at > 0 && chars[at - 1].is_alphanumeric();
        if *ch != '@' || !next_is_word || part_of_email {
            out.push(*ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_attempts_on_one_item_stop_the_loop() {
        assert!(!loop_stopped(2));
        assert!(loop_stopped(3));
    }

    #[test]
    fn deferral_slows_down_after_the_first_hour() {
        assert_eq!(later_delay(29), 120_000);
        assert_eq!(later_delay(30), 900_000);
        assert!(deferred_after_day(122));
    }

    #[test]
    fn a_likely_noise_item_becomes_a_digest() {
        assert_eq!(triage(0.6), "digest");
        assert_eq!(triage(0.2), "work");
    }

    #[test]
    fn a_quoted_mention_wakes_nobody() {
        assert_eq!(unmention("ask @bob now"), "ask bob now");
        assert_eq!(unmention("email a@b.com"), "email a@b.com");
    }
}
