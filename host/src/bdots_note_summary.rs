#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/NoteTaker.swift`: who writes the summary of a
//! call, what the writer is told, and how a call too long for the small on-device model is noted in parts
//! and then summarised.
//!
//! The summary is JSON in one exact shape, written in the transcript's own language and inventing nothing.
//! The Apple model has a small context, so a long call is first noted in chunks of fifteen hundred words,
//! then those notes are summarised. Only `botInsights` uses this.
//!
//! `bdots_note_builder` builds the transcript; this decides how it is summarised.

use serde_json::{Value, json};

/// The engines that may write a summary, in the order the settings offer them.
pub const ENGINES: [&str; 3] = ["claude", "apple", "off"];

/// What each engine reads in the settings.
pub const ENGINE_LABELS: [(&str, &str); 3] = [("claude", "Claude"), ("apple", "Apple Intelligence"), ("off", "Off")];

/// The users key that holds the chosen engine.
pub const ENGINE_KEY: &str = "noteSummaryEngine";

/// The most characters of a transcript sent to Claude.
pub const TRANSCRIPT_MAX: usize = 400_000;

/// The most tokens Claude's answer may take.
pub const CLAUDE_TOKENS: u32 = 2_048;

/// Above this many words, the Apple model notes the call in parts first.
pub const APPLE_SPLIT_ABOVE: usize = 1_200;

/// How many words each part holds when it does.
pub const APPLE_PART: usize = 1_500;

/// The most key points a summary keeps.
pub const KEY_POINTS_MAX: usize = 6;

/// The most words a title may have.
pub const TITLE_WORDS: usize = 6;

/// What the writer is told, whatever the engine.
pub const SUMMARY_INSTRUCTIONS: &str = "You write the notes of a meeting from its transcript. Each line is \"Name: words\". Write in the language of the transcript. Invent nothing that was not said. The transcript comes from speech recognition: a word that makes no sense was probably misheard, understand it from the context. Reply ONLY with JSON, no code block, in this exact shape: {\"title\": \"a short title, 6 words at most\", \"summary\": \"2 to 4 sentences: what was decided and why\", \"key_points\": [\"up to 6 short points\"], \"todos\": [{\"text\": \"the task\", \"owner\": \"the person's name as written in the transcript, or null\", \"due\": \"the deadline as said, or null\"}]}";

/// What the small model is told for one part of a long call.
pub const PART_INSTRUCTIONS: &str = "Write short notes of this part of a meeting transcript: who said what, decisions, tasks. Keep the transcript's language and the people's names. Invent nothing.";

/// Whether an engine is one the settings offer.
pub fn is_engine(engine: &str) -> bool {
    ENGINES.contains(&engine)
}

/// What an engine reads in the settings.
pub fn engine_label(engine: &str) -> &'static str {
    ENGINE_LABELS.iter().find(|(known, _)| *known == engine).map_or("Off", |(_, label)| *label)
}

/// The engine a stored value names, falling back to Claude.
pub fn engine_of(stored: Option<&str>) -> &'static str {
    match stored {
        Some(value) if is_engine(value) => ENGINES.iter().find(|engine| **engine == value).copied().unwrap_or("claude"),
        _ => "claude",
    }
}

/// Whether a summary is written at all.
pub fn writes_summary(engine: &str) -> bool {
    engine != "off"
}

/// The speaker's name from their number: the person on the microphone is not numbered.
pub fn person_name(number: usize) -> String {
    format!("Person {number}")
}

/// The transcript as it is sent: cut to the limit, never past it.
pub fn transcript_for_model(transcript: &str) -> String {
    transcript.chars().take(TRANSCRIPT_MAX).collect()
}

/// How many words a transcript has, the way the split counts them.
pub fn word_count(transcript: &str) -> usize {
    transcript.split_whitespace().count()
}

/// Whether the Apple model must note the call in parts first.
pub fn needs_parts(transcript: &str) -> bool {
    word_count(transcript) > APPLE_SPLIT_ABOVE
}

/// The parts a long transcript is noted in, fifteen hundred words each; one part when it is short.
pub fn parts(transcript: &str) -> Vec<String> {
    let words: Vec<&str> = transcript.split_whitespace().collect();
    if words.len() <= APPLE_SPLIT_ABOVE {
        return vec![transcript.to_owned()];
    }
    let mut out = Vec::new();
    let mut index = 0;
    while index < words.len() {
        let end = (index + APPLE_PART).min(words.len());
        out.push(words[index..end].join(" "));
        index += APPLE_PART;
    }
    out
}

/// The prompt a transcript is sent with, wrapped so the model can tell where it starts and ends.
pub fn prompt(transcript: &str) -> String {
    format!("<transcript>\n{}\n</transcript>", transcript_for_model(transcript))
}

/// The shape a summary must come back in, as the card reads it.
pub fn summary_shape() -> Value {
    json!({
        "title": "",
        "summary": "",
        "key_points": [],
        "todos": [{ "text": "", "owner": null, "due": null }],
        "limits": { "titleWords": TITLE_WORDS, "keyPoints": KEY_POINTS_MAX },
    })
}

/// The line a card shows: who writes the summary.
pub fn engine_line(engine: &str) -> String {
    if writes_summary(engine) {
        format!("{} writes the summary", engine_label(engine))
    } else {
        "No summary is written".to_owned()
    }
}

/// Summary rows for the card.
pub fn summary(engine: &str, transcript: &str) -> Vec<(&'static str, String)> {
    vec![
        ("engine", engine_label(engine).to_owned()),
        ("words", crate::bdots_desk::compact_count(word_count(transcript) as u64)),
        ("parts", parts(transcript).len().to_string()),
        ("max", crate::bdots_desk::compact_count(TRANSCRIPT_MAX as u64)),
    ]
}

/// The state the card reads.
pub fn state(engine: &str, transcript: &str) -> Value {
    json!({
        "engine": engine,
        "label": engine_label(engine),
        "known": is_engine(engine),
        "writes": writes_summary(engine),
        "words": word_count(transcript),
        "parts": parts(transcript).len(),
        "split": needs_parts(transcript),
        "line": engine_line(engine),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(ENGINES.len(), 3);
        assert_eq!(ENGINE_LABELS.len(), 3);
        assert_eq!(ENGINE_KEY, "noteSummaryEngine");
        assert_eq!(TRANSCRIPT_MAX, 400_000);
        assert_eq!(CLAUDE_TOKENS, 2_048);
        assert_eq!((APPLE_SPLIT_ABOVE, APPLE_PART), (1_200, 1_500));
        assert_eq!((KEY_POINTS_MAX, TITLE_WORDS), (6, 6));
        assert!(SUMMARY_INSTRUCTIONS.contains("\"todos\""));
    }

    #[test]
    fn the_three_engines() {
        assert!(is_engine("claude"));
        assert!(is_engine("apple"));
        assert!(is_engine("off"));
        assert!(!is_engine("gpt"));
        assert_eq!(engine_label("claude"), "Claude");
        assert_eq!(engine_label("apple"), "Apple Intelligence");
        assert_eq!(engine_label("off"), "Off");
        assert_eq!(engine_label("gpt"), "Off");
    }

    #[test]
    fn a_stored_engine_that_is_not_one_falls_back() {
        assert_eq!(engine_of(None), "claude");
        assert_eq!(engine_of(Some("apple")), "apple");
        assert_eq!(engine_of(Some("off")), "off");
        // unknown, or empty: Claude, the default
        assert_eq!(engine_of(Some("gpt")), "claude");
        assert_eq!(engine_of(Some("")), "claude");
        assert!(writes_summary("claude"));
        assert!(writes_summary("apple"));
        assert!(!writes_summary("off"));
    }

    #[test]
    fn the_people_in_a_call() {
        // you are "me"; the others are numbered from two
        assert_eq!(person_name(2), "Person 2");
        assert_eq!(person_name(3), "Person 3");
        assert_eq!(person_name(10), "Person 10");
    }

    #[test]
    fn the_transcript_is_cut_to_the_limit() {
        let long = "a".repeat(TRANSCRIPT_MAX + 100);
        assert_eq!(transcript_for_model(&long).chars().count(), TRANSCRIPT_MAX);
        assert_eq!(transcript_for_model("short"), "short");
        // the prompt wraps what is sent, between the tags
        let prompt = prompt("Name: hello");
        assert!(prompt.starts_with("<transcript>\n"));
        assert!(prompt.ends_with("\n</transcript>"));
        assert!(prompt.contains("Name: hello"));
    }

    #[test]
    fn a_short_call_is_one_part() {
        let short = "word ".repeat(APPLE_SPLIT_ABOVE);
        assert_eq!(word_count(&short), APPLE_SPLIT_ABOVE);
        assert!(!needs_parts(&short));
        assert_eq!(parts(&short).len(), 1);
        // a long one is noted in parts of fifteen hundred words
        let long = "word ".repeat(APPLE_SPLIT_ABOVE + 1);
        assert!(needs_parts(&long));
        assert_eq!(parts(&long).len(), 2);
        let very_long = "word ".repeat(APPLE_PART * 3 + 10);
        assert_eq!(parts(&very_long).len(), 4);
        // every part holds fifteen hundred words at most
        assert!(parts(&very_long).iter().all(|part| word_count(part) <= APPLE_PART));
    }

    #[test]
    fn the_parts_cover_the_whole_transcript() {
        let words: Vec<String> = (0..3_000).map(|index| format!("w{index}")).collect();
        let transcript = words.join(" ");
        let parts = parts(&transcript);
        // joining the parts back gives every word, in order
        let rejoined: Vec<&str> = parts.iter().flat_map(|part| part.split_whitespace()).collect();
        assert_eq!(rejoined.len(), 3_000);
        assert_eq!(rejoined[0], "w0");
        assert_eq!(rejoined[2_999], "w2999");
    }

    #[test]
    fn words_and_state() {
        assert_eq!(engine_line("claude"), "Claude writes the summary");
        assert_eq!(engine_line("off"), "No summary is written");
        assert_eq!(summary_shape()["limits"]["keyPoints"], KEY_POINTS_MAX);
        assert_eq!(summary_shape()["todos"].as_array().unwrap().len(), 1);
        let state = state("apple", "one two three");
        assert_eq!(state["engine"], "apple");
        assert_eq!(state["label"], "Apple Intelligence");
        assert_eq!(state["writes"], true);
        assert_eq!(state["words"], 3);
        assert_eq!(state["parts"], 1);
        assert_eq!(state["split"], false);
        assert_eq!(state["line"], "Apple Intelligence writes the summary");
        assert_eq!(summary("off", "one two").len(), 4);
        assert_eq!(summary("off", "one two")[0].1, "Off");
    }
}
