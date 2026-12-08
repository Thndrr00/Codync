#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/TurnEndPolicy.swift`: how long a
//! spoken command waits before it is taken as finished, and the phrases that close the conversation.
//!
//! A command that ends in "and" or "for" is still mid-thought and gets more room; an answer Coucou
//! asked for in free text gets the most, because a two-second pause must not cut a person off. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// The silence that ends a plain command (milliseconds).
pub const BASE_SILENCE_MS: u64 = 1_600;

/// The silence when the last word suggests the sentence goes on.
pub const EXTENDED_SILENCE_MS: u64 = 2_600;

/// The silence for an answer the person is thinking through.
pub const ANSWER_SILENCE_MS: u64 = 3_200;

/// No turn lasts longer than this, however the words run on.
pub const MAX_TURN_MS: u64 = 15_000;

/// Phrases that end the conversation window.
pub const END_PHRASES: &[&str] = &[
    "merci",
    "c est bon",
    "c'est bon",
    "that s all",
    "that's all",
    "stop",
    "laisse tomber",
    "annule",
    "annuler",
    "cancel",
    "never mind",
    "bye",
    "au revoir",
    "au revoir coucou",
];

/// Words that suggest the utterance is mid-thought and should get extra silence.
pub const EXTENDING_WORDS: &[&str] = &[
    // French conjunctions and linkers
    "et", "puis", "ensuite", "mais", "ou", // English conjunctions
    "and", "then", "but", "or", // thinking out loud
    "euh", "heu", "hum", "hmm", "mmm", "bah", "ben", "bon", "genre", "enfin", "attends", "um", "uh", "uhm", "erm",
    "er", "like", "well", "wait", // French articles and prepositions
    "de", "du", "le", "la", "les", "des", "un", "une", "au", "aux", "sur", "dans", "avec", "pour",
    // English articles and prepositions
    "the", "to", "on", "of", "in", "at", "with", "for", // bare action verbs, French then English
    "ajoute", "enleve", "supprime", "active", "mets", "lance", "joue", "coupe", "arrete", "add", "remove", "enable",
    "play", "start", "set",
];

/// Whether a phrase closes the conversation (“merci”, “that's all”, “stop”).
pub fn ends_conversation(phrase: &str) -> bool {
    let folded = fold_phrase(phrase);
    END_PHRASES.contains(&folded.as_str())
}

/// A phrase folded for comparison: lowercase, apostrophes and trailing punctuation dropped, spaces
/// squeezed. "That’s all!" → "thats all"; "c'EST bon" → "cest bon".
pub fn fold_phrase(phrase: &str) -> String {
    let mut out = String::with_capacity(phrase.len());
    for ch in phrase.chars() {
        match ch {
            '\'' | '’' | '‘' | '`' => {}
            '.' | '!' | '?' | ',' | ';' | ':' => {}
            other => out.extend(other.to_lowercase()),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The last word of a transcript, folded, or nothing when it is empty.
pub fn last_word(transcript: &str) -> String {
    let folded = fold_phrase(transcript);
    folded.split(' ').next_back().unwrap_or("").to_owned()
}

/// Whether the transcript ends on a word that leaves the sentence open ("add … to", "… and").
pub fn extends_sentence(transcript: &str) -> bool {
    let last = last_word(transcript);
    !last.is_empty() && EXTENDING_WORDS.contains(&last.as_str())
}

/// How long to wait for silence before ending the turn.
pub fn silence_ms(transcript: &str, long_answer: bool) -> u64 {
    if long_answer {
        return ANSWER_SILENCE_MS;
    }
    if transcript.trim().is_empty() {
        return BASE_SILENCE_MS;
    }
    if extends_sentence(transcript) { EXTENDED_SILENCE_MS } else { BASE_SILENCE_MS }
}

/// How a wait reads: "1.6 s".
pub fn silence_label(ms: u64) -> String {
    format!("{}.{} s", ms / 1_000, (ms % 1_000) / 100)
}

/// Whether a turn that has run this long must end whatever the silence.
pub fn turn_is_over(elapsed_ms: u64) -> bool {
    elapsed_ms >= MAX_TURN_MS
}

/// What still fits before the turn's ceiling.
pub fn turn_left(elapsed_ms: u64) -> u64 {
    MAX_TURN_MS.saturating_sub(elapsed_ms)
}

/// The shorter of the silence and what is left of the turn.
pub fn wait_for(transcript: &str, long_answer: bool, elapsed_ms: u64) -> u64 {
    silence_ms(transcript, long_answer).min(turn_left(elapsed_ms))
}

/// Whether the phrase closes the window, and what it says about it.
pub fn end_line(phrase: &str) -> String {
    if ends_conversation(phrase) {
        format!("ends the conversation: {}", fold_phrase(phrase))
    } else {
        format!("keeps it open: {}", fold_phrase(phrase))
    }
}

/// Whether a transcript needs the extra room: it ends open, whatever the mode.
pub fn needs_room(transcript: &str) -> bool {
    extends_sentence(transcript)
}

/// How many words an open-ended transcript has, so the card can show how far the thought goes.
pub fn word_count(transcript: &str) -> usize {
    fold_phrase(transcript).split(' ').filter(|word| !word.is_empty()).count()
}

/// The phrase that opens a turn, for a card that lists the most common closers.
pub fn closer_at(index: usize) -> Option<&'static str> {
    END_PHRASES.get(index).copied()
}

/// Summary rows for the card.
pub fn summary(long_answer: bool, extending: bool) -> Vec<(&'static str, String)> {
    vec![
        ("silence", silence_label(silence_ms(if extending { "and" } else { "done" }, long_answer))),
        ("ceiling", silence_label(MAX_TURN_MS)),
        ("phrases", END_PHRASES.len().to_string()),
        ("words", EXTENDING_WORDS.len().to_string()),
    ]
}

/// The state the card reads.
pub fn state(transcript: &str, long_answer: bool, elapsed_ms: u64) -> Value {
    json!({
        "silence": silence_ms(transcript, long_answer),
        "label": silence_label(wait_for(transcript, long_answer, elapsed_ms)),
        "extending": extends_sentence(transcript),
        "over": turn_is_over(elapsed_ms),
        "left": turn_left(elapsed_ms),
        "ends": ends_conversation(transcript),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!((BASE_SILENCE_MS, EXTENDED_SILENCE_MS), (1_600, 2_600));
        assert_eq!((ANSWER_SILENCE_MS, MAX_TURN_MS), (3_200, 15_000));
        assert_eq!(END_PHRASES.len(), 14);
        // the word list is long by nature; only its shape matters, not a hand-kept count
        assert!(EXTENDING_WORDS.len() >= 60);
        assert!(EXTENDING_WORDS.len() < 100);
        assert!(END_PHRASES.contains(&"au revoir"));
        assert!(EXTENDING_WORDS.contains(&"ensuite"));
        assert!(EXTENDING_WORDS.contains(&"to"));
    }

    #[test]
    fn folding_a_phrase() {
        assert_eq!(fold_phrase("That’s all!"), "thats all");
        assert_eq!(fold_phrase("c'EST bon"), "cest bon");
        assert_eq!(fold_phrase("  Merci.  "), "merci");
        assert_eq!(fold_phrase("never   mind"), "never mind");
        assert_eq!(fold_phrase(""), "");
    }

    #[test]
    fn closing_words() {
        assert!(ends_conversation("merci"));
        assert!(ends_conversation("Merci !"));
        assert!(ends_conversation("that's all"));
        assert!(ends_conversation("That’s all."));
        assert!(ends_conversation("laisse tomber"));
        assert!(ends_conversation("C'est bon"));
        assert!(ends_conversation("au revoir"));
        // a full sentence is not a closing phrase
        assert!(!ends_conversation("merci de me montrer"));
        assert!(!ends_conversation("play"));
        assert!(!ends_conversation(""));
    }

    #[test]
    fn the_last_word_and_open_sentences() {
        assert_eq!(last_word("add milk and"), "and");
        assert_eq!(last_word("Play. The"), "the");
        assert_eq!(last_word(""), "");
        assert!(extends_sentence("remind me to"));
        assert!(extends_sentence("... and"));
        assert!(extends_sentence("ajoute"));
        assert!(!extends_sentence("done"));
        assert!(!extends_sentence(""));
    }

    #[test]
    fn how_long_to_wait() {
        // a finished command waits the base
        assert_eq!(silence_ms("open the mail", false), BASE_SILENCE_MS);
        // an open one waits longer
        assert_eq!(silence_ms("open the mail and", false), EXTENDED_SILENCE_MS);
        assert_eq!(silence_ms("send it to", false), EXTENDED_SILENCE_MS);
        // an answer to a free-text question gets the most room, whatever the words
        assert_eq!(silence_ms("open the mail and", true), ANSWER_SILENCE_MS);
        assert_eq!(silence_ms("", true), ANSWER_SILENCE_MS);
        // nothing said yet: the base
        assert_eq!(silence_ms("   ", false), BASE_SILENCE_MS);
    }

    #[test]
    fn the_turns_ceiling() {
        assert!(!turn_is_over(14_999));
        assert!(turn_is_over(15_000));
        assert_eq!(turn_left(4_000), 11_000);
        assert_eq!(turn_left(20_000), 0);
        // the wait never runs past the ceiling
        assert_eq!(wait_for("and", false, 14_000), 1_000);
        assert_eq!(wait_for("done", false, 0), BASE_SILENCE_MS);
        assert_eq!(wait_for("", true, 20_000), 0);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(silence_label(1_600), "1.6 s");
        assert_eq!(silence_label(3_200), "3.2 s");
        assert_eq!(silence_label(15_000), "15.0 s");
        assert_eq!(end_line("merci"), "ends the conversation: merci");
        assert_eq!(end_line("play"), "keeps it open: play");
        let state = state("add it to", false, 2_000);
        assert_eq!(state["silence"], EXTENDED_SILENCE_MS);
        assert_eq!(state["extending"], true);
        assert_eq!(state["over"], false);
        assert_eq!(state["left"], 13_000);
        assert_eq!(state["ends"], false);
        assert_eq!(state_of_end(), true);
        assert_eq!(summary(false, true).len(), 4);
        assert_eq!(summary(true, false)[0].1, "3.2 s");
    }

    fn state_of_end() -> bool {
        state("merci", false, 100)["ends"].as_bool().unwrap()
    }

    #[test]
    fn counts_and_closers() {
        assert_eq!(word_count("add milk and"), 3);
        assert_eq!(word_count("  "), 0);
        assert!(needs_room("send it to"));
        assert!(!needs_room("send it now"));
        assert_eq!(closer_at(0), Some("merci"));
        assert_eq!(closer_at(END_PHRASES.len() - 1), END_PHRASES.last().copied());
        assert_eq!(closer_at(END_PHRASES.len()), None);
    }
}
