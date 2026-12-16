#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/WakePhrase.swift`: finding the wake
//! phrase in a transcript and handing back the command that follows it.
//!
//! Speech-to-text writes the same wake phrase many ways ("ok coucou", "okay cuckoo", "ok cou
//! cou"), and the command keeps its original casing and punctuation, because it is what the person
//! said. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The two words that open the phrase.
pub const HEADS: [&str; 2] = ["ok", "hey"];

/// The wake word, as it should be written.
pub const WAKE_WORD: &str = "coucou";

/// The spellings speech-to-text produces instead of "coucou".
pub const WAKE_ALIASES: [&str; 4] = ["cuckoo", "kuku", "kucou", "coucou"];

/// The spellings "ok" arrives as.
pub const HEAD_ALIASES: [&str; 3] = ["ok", "okay", "o.k"];

/// The phrases that wake the assistant, normalised.
pub const PATTERNS: [&[&str]; 4] =
    [&["ok", "coucou"], &["ok", "cou", "cou"], &["hey", "coucou"], &["hey", "cou", "cou"]];

/// What a transcript held.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Split {
    /// Whether a wake phrase was found.
    pub matched: bool,
    /// The words after the last one, with their original casing and punctuation.
    pub command: String,
    /// Where the phrase ended, counted in words.
    pub end: usize,
}

/// A word normalised for matching: lowercase, punctuation gone, the aliases folded into the wake word.
pub fn norm_word(word: &str) -> String {
    let lowered = word.to_lowercase();
    let stripped: String = lowered.chars().filter(|ch| ch.is_alphanumeric()).collect();
    if stripped.is_empty() {
        return stripped;
    }
    if WAKE_ALIASES.contains(&stripped.as_str()) {
        return WAKE_WORD.to_owned();
    }
    if HEAD_ALIASES.contains(&stripped.as_str()) {
        return "ok".to_owned();
    }
    stripped
}

/// A whole transcript normalised: lowercase, punctuation gone, spaces squeezed. (Unlike
/// `bdots_voice_followup::normalise`, which keeps apostrophes and returns the words.)
pub fn normalised_text(text: &str) -> String {
    text.split_whitespace().map(norm_word).filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The first word without its leading punctuation ("…add" → "add").
pub fn without_leading_punctuation(word: &str) -> &str {
    word.trim_start_matches(|ch: char| !ch.is_alphanumeric())
}

/// Finds the wake phrase anywhere in the transcript and returns what follows its **last** occurrence,
/// with the original casing and punctuation. Standalone "coucou" never matches: it needs its "ok" or
/// "hey" before it.
pub fn split(raw: &str) -> Split {
    let words: Vec<&str> = raw.split_whitespace().collect();
    if words.is_empty() {
        return Split::default();
    }
    let normalised: Vec<String> = words.iter().map(|word| norm_word(word)).collect();
    let mut last_end: Option<usize> = None;
    for pattern in PATTERNS {
        if normalised.len() < pattern.len() {
            continue;
        }
        let mut index = 0;
        while index + pattern.len() <= normalised.len() {
            let candidate: Vec<&str> = normalised[index..index + pattern.len()].iter().map(String::as_str).collect();
            if candidate == pattern {
                let end = index + pattern.len();
                last_end = Some(last_end.map_or(end, |seen: usize| seen.max(end)));
                index = end;
            } else {
                index += 1;
            }
        }
    }
    let Some(end) = last_end else {
        return Split::default();
    };
    let tail = &words[end..];
    if tail.is_empty() {
        return Split { matched: true, command: String::new(), end };
    }
    let mut parts: Vec<&str> = Vec::with_capacity(tail.len());
    parts.push(without_leading_punctuation(tail[0]));
    parts.extend(tail[1..].iter().copied());
    let command = parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
    Split { matched: true, command, end }
}

/// Whether a transcript holds the wake phrase at all.
pub fn has_wake(raw: &str) -> bool {
    split(raw).matched
}

/// The command after the wake phrase, or the whole transcript when there was none.
pub fn command_of(raw: &str) -> String {
    let split = split(raw);
    if split.matched { split.command } else { raw.trim().to_owned() }
}

/// How many words the phrase took, for a card that shows where the command starts.
pub fn phrase_words(raw: &str) -> usize {
    split(raw).end
}

/// The line a card shows: whether the phrase was found and what it left.
pub fn wake_line(raw: &str) -> String {
    let split = split(raw);
    if !split.matched {
        return format!("No wake phrase in «{}»", raw.trim());
    }
    if split.command.is_empty() {
        return "Wake phrase, no command".to_owned();
    }
    format!("Wake phrase · {}", split.command)
}

/// Whether a word is one of the wake words (after normalising).
pub fn is_wake_word(word: &str) -> bool {
    norm_word(word) == WAKE_WORD
}

/// Whether a word is one of the heads ("ok"/"hey") after normalising.
pub fn is_head(word: &str) -> bool {
    HEADS.contains(&norm_word(word).as_str())
}

/// Every place the phrase starts, in word indexes, in order.
pub fn phrase_starts(raw: &str) -> Vec<usize> {
    let normalised: Vec<String> = raw.split_whitespace().map(norm_word).collect();
    let mut starts = Vec::new();
    let mut index = 0;
    while index < normalised.len() {
        if let Some(pattern) = PATTERNS.iter().find(|pattern| {
            index + pattern.len() <= normalised.len()
                && normalised[index..index + pattern.len()].iter().map(String::as_str).eq(pattern.iter().copied())
        }) {
            starts.push(index);
            index += pattern.len();
        } else {
            index += 1;
        }
    }
    starts
}

/// How many times the phrase is heard in one transcript.
pub fn phrase_count(raw: &str) -> usize {
    phrase_starts(raw).len()
}

/// Where the command starts, in words, or nothing when there was no phrase.
pub fn command_start(raw: &str) -> Option<usize> {
    let split = split(raw);
    split.matched.then_some(split.end)
}

/// Summary rows for the card.
pub fn summary(matched: bool, words: usize, command: &str) -> Vec<(&'static str, String)> {
    vec![
        ("phrase", if matched { "found" } else { "none" }.to_owned()),
        ("words", crate::bdots_desk::compact_count(words as u64)),
        ("command", crate::bdots_desk::compact_count(command.split_whitespace().count() as u64)),
        ("patterns", PATTERNS.len().to_string()),
    ]
}

/// The state the card reads.
pub fn state(raw: &str) -> Value {
    let split = split(raw);
    json!({
        "matched": split.matched,
        "command": split.command,
        "end": split.end,
        "normalised": normalised_text(raw),
        "line": wake_line(raw),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(HEADS.len(), 2);
        assert_eq!(WAKE_WORD, "coucou");
        assert_eq!(WAKE_ALIASES.len(), 4);
        assert_eq!(PATTERNS.len(), 4);
        assert_eq!(PATTERNS[0], &["ok", "coucou"]);
        assert_eq!(PATTERNS[1], &["ok", "cou", "cou"]);
    }

    #[test]
    fn normalising_words() {
        assert_eq!(norm_word("Coucou,"), "coucou");
        assert_eq!(norm_word("cuckoo"), "coucou");
        assert_eq!(norm_word("KUKU!"), "coucou");
        assert_eq!(norm_word("kucou"), "coucou");
        assert_eq!(norm_word("Okay"), "ok");
        assert_eq!(norm_word("o.k."), "ok");
        assert_eq!(norm_word("add"), "add");
        assert_eq!(norm_word("..."), "");
        assert_eq!(norm_word("Café"), "café");
    }

    #[test]
    fn normalising_a_transcript() {
        assert_eq!(normalised_text("Okay, Cuckoo! Add milk."), "ok coucou add milk");
        assert_eq!(normalised_text("  hey   coucou  "), "hey coucou");
        assert_eq!(normalised_text(""), "");
    }

    #[test]
    fn finding_the_phrase() {
        // the usual shape
        let split = split("ok coucou add milk");
        assert!(split.matched);
        assert_eq!(split.command, "add milk");
        assert_eq!(split.end, 2);
        // the aliases speech-to-text produces
        assert_eq!(split("okay cuckoo add milk").command, "add milk");
        assert_eq!(split("hey coucou add milk").command, "add milk");
        // "cou cou" split into two words
        assert_eq!(split("ok cou cou add milk").command, "add milk");
        assert_eq!(split("hey cou cou add milk").command, "add milk");
        // a word before the phrase does not hide it
        assert_eq!(split("euh ok coucou add").command, "add");
        // the original casing and punctuation survive in the command
        assert_eq!(split("OK Coucou, Add Milk!").command, "Add Milk!");
        // leading punctuation on the first command word goes
        assert_eq!(split("ok coucou ...add milk").command, "add milk");
        // the last occurrence wins
        assert_eq!(split("ok coucou add ok coucou remove").command, "remove");
    }

    #[test]
    fn what_is_not_a_phrase() {
        // "coucou" alone never wakes
        assert!(!split("coucou add milk").matched);
        assert!(!split("coucou").matched);
        // "ok" alone is not enough either
        assert!(!split("ok add milk").matched);
        assert!(!split("").matched);
        assert!(!split("   ").matched);
        // a phrase with nothing after it still counts, with no command
        let bare = split("ok coucou");
        assert!(bare.matched);
        assert_eq!(bare.command, "");
    }

    #[test]
    fn helpers_read_the_split() {
        assert!(has_wake("ok coucou add"));
        assert!(!has_wake("add milk"));
        assert_eq!(command_of("ok coucou add milk"), "add milk");
        // with no phrase, the whole transcript is the command
        assert_eq!(command_of("  add milk  "), "add milk");
        assert_eq!(phrase_words("hey coucou play jazz"), 2);
        assert_eq!(phrase_words("ok cou cou play jazz"), 3);
        assert_eq!(phrase_words("play jazz"), 0);
        assert_eq!(without_leading_punctuation("...add"), "add");
        assert_eq!(without_leading_punctuation("add"), "add");
    }

    #[test]
    fn words_and_state() {
        assert_eq!(wake_line("ok coucou add milk"), "Wake phrase · add milk");
        assert_eq!(wake_line("ok coucou"), "Wake phrase, no command");
        assert_eq!(wake_line("add milk"), "No wake phrase in «add milk»");
        let state = state("Okay, Cuckoo! Add milk.");
        assert_eq!(state["matched"], true);
        assert_eq!(state["command"], "Add milk.");
        assert_eq!(state["normalised"], "ok coucou add milk");
        assert_eq!(summary(true, 2, "add milk").len(), 4);
        assert_eq!(summary(false, 0, "")[0].1, "none");
    }

    #[test]
    fn words_and_repeats() {
        assert!(is_wake_word("Cuckoo,"));
        assert!(is_wake_word("coucou"));
        assert!(!is_wake_word("ok"));
        assert!(is_head("Okay"));
        assert!(is_head("hey"));
        assert!(!is_head("coucou"));
        // a transcript may hold the phrase twice; the last one wins
        assert_eq!(phrase_starts("ok coucou add ok coucou remove"), [0, 3]);
        assert_eq!(phrase_count("ok coucou add ok coucou remove"), 2);
        assert_eq!(phrase_count("add milk"), 0);
        assert_eq!(command_start("hey coucou play"), Some(2));
        assert_eq!(command_start("ok cou cou play"), Some(3));
        assert_eq!(command_start("play"), None);
    }
}
