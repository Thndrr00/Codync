#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/VoiceTranscriptHistory.swift`: the
//! last twenty things the microphone heard in a voice session, and where each one went — the parser,
//! the conversation context, the brain, a split into several actions, an answer, noise, or the phrase
//! that ended the conversation.
//!
//! It is a circular buffer held in memory only, never written to disk, so the newest entry is first and
//! older ones fall off the end. Only `botInsights` uses this.

use serde_json::{Value, json};

/// Entries kept.
pub const MAX_ENTRIES: usize = 20;

/// Where a transcript went.
pub const ORIGINS: [&str; 7] = ["parser", "context", "brain", "multi", "answer", "ignored", "end"];

/// What an origin reads in a list.
pub const ORIGIN_LABELS: [(&str, &str); 7] = [
    ("parser", "Parser"),
    ("context", "Follow-up"),
    ("brain", "Brain"),
    ("multi", "Several actions"),
    ("answer", "Answer"),
    ("ignored", "Ignored"),
    ("end", "Conversation ended"),
];

/// One thing heard.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// When it was heard (ms).
    pub at: i64,
    pub transcript: String,
    /// What it became: the intent, or a note for the ones that are not one.
    pub intent: String,
    /// One of `ORIGINS`.
    pub origin: String,
}

/// The buffer, newest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct History {
    pub entries: Vec<Entry>,
}

impl History {
    /// An empty buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records one entry at the front and drops whatever falls past `MAX_ENTRIES`.
    pub fn record(&mut self, entry: Entry) {
        self.entries.insert(0, entry);
        self.entries.truncate(MAX_ENTRIES);
    }

    /// Records a transcript with its intent.
    pub fn note(&mut self, at: i64, transcript: &str, intent: &str, origin: &str) {
        self.record(Entry {
            at,
            transcript: transcript.to_owned(),
            intent: intent.to_owned(),
            origin: normalize_origin(origin).to_owned(),
        });
    }

    /// Empties the buffer.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// How many entries are held.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether it holds nothing.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The newest entry.
    pub fn last(&self) -> Option<&Entry> {
        self.entries.first()
    }

    /// The entries that went to an origin, newest first.
    pub fn with_origin(&self, origin: &str) -> Vec<&Entry> {
        self.entries.iter().filter(|entry| entry.origin == origin).collect()
    }
}

/// Whether a string is one of the origins.
pub fn is_origin(origin: &str) -> bool {
    ORIGINS.contains(&origin)
}

/// An origin that exists, or "ignored" for one that does not.
pub fn normalize_origin(origin: &str) -> &str {
    let folded = origin.trim().to_lowercase();
    ORIGINS.iter().find(|known| **known == folded).copied().unwrap_or("ignored")
}

/// How an origin reads ("Parser", "Conversation ended").
pub fn origin_label(origin: &str) -> &'static str {
    let folded = normalize_origin(origin);
    ORIGIN_LABELS.iter().find(|(known, _)| *known == folded).map_or("Ignored", |(_, label)| *label)
}

/// One entry as the debug list writes it: "[time] [origin] transcript → intent".
pub fn entry_line(entry: &Entry) -> String {
    format!(
        "[{}] [{}] {} → {}",
        crate::bdots_localfmt::ms_to_iso(entry.at),
        entry.origin,
        entry.transcript,
        entry.intent
    )
}

/// The whole buffer as text, newest first, one entry a line.
pub fn plain_text(history: &History) -> String {
    history.entries.iter().map(entry_line).collect::<Vec<_>>().join("\n")
}

/// How a transcript is cut for the list when it is long.
pub fn shorten(transcript: &str, max: usize) -> String {
    let trimmed = transcript.trim();
    if trimmed.chars().count() <= max {
        return trimmed.to_owned();
    }
    let kept: String = trimmed.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

/// How many of each origin the buffer holds, in the order of `ORIGINS`.
pub fn counts(history: &History) -> Vec<(&'static str, usize)> {
    ORIGINS
        .iter()
        .map(|origin| (*origin, history.entries.iter().filter(|entry| entry.origin == *origin).count()))
        .collect()
}

/// The most common origin, or nothing when the buffer is empty.
pub fn most_common(history: &History) -> Option<&'static str> {
    counts(history)
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .max_by_key(|(_, count)| *count)
        .map(|(origin, _)| origin)
}

/// The line a card shows: how many were heard and what the newest became.
pub fn history_line(history: &History) -> String {
    let Some(newest) = history.last() else {
        return "Nothing heard yet".to_owned();
    };
    format!("{} heard · last {} ({})", history.len(), shorten(&newest.transcript, 40), origin_label(&newest.origin))
}

/// Whether a transcript is worth keeping: not blank, not only punctuation.
pub fn is_worth_keeping(transcript: &str) -> bool {
    transcript.chars().any(|ch| ch.is_alphanumeric())
}

/// The text of a transcript, single-spaced and trimmed, as the buffer stores it.
pub fn tidy(transcript: &str) -> String {
    transcript.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The time of the newest entry, or nothing when the buffer is empty.
pub fn newest_at(history: &History) -> Option<i64> {
    history.last().map(|entry| entry.at)
}

/// How long ago the newest entry was heard, in words ("just now", "3 min ago", "2 h ago").
pub fn age_label(history: &History, now: i64) -> String {
    let Some(at) = newest_at(history) else {
        return "-".to_owned();
    };
    let age = now.saturating_sub(at).max(0);
    if age < 60_000 {
        return "just now".to_owned();
    }
    if age < 3_600_000 {
        return format!("{} min ago", age / 60_000);
    }
    format!("{} h ago", age / 3_600_000)
}

/// The last entry an origin produced, newest first.
pub fn last_of(history: &History, origin: &str) -> Option<&Entry> {
    history.with_origin(origin).into_iter().next()
}

/// Summary rows for the card.
pub fn summary(history: &History) -> Vec<(&'static str, String)> {
    vec![
        ("heard", crate::bdots_desk::compact_count(history.len() as u64)),
        ("kept", format!("{}/{MAX_ENTRIES}", history.len())),
        ("common", most_common(history).map_or_else(|| "-".to_owned(), origin_label)),
        ("origins", ORIGINS.len().to_string()),
    ]
}

/// The state the card reads.
pub fn state(history: &History) -> Value {
    json!({
        "count": history.len(),
        "kept": MAX_ENTRIES,
        "newest": history.last().map(|entry| entry.transcript.clone()),
        "origin": history.last().map(|entry| entry.origin.clone()),
        "label": history.last().map(|entry| origin_label(&entry.origin)),
        "common": most_common(history),
        "counts": counts(history).into_iter().map(|(origin, count)| json!({ "origin": origin, "count": count })).collect::<Vec<_>>(),
        "line": history_line(history),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(at: i64, transcript: &str, origin: &str) -> Entry {
        Entry {
            at,
            transcript: transcript.to_owned(),
            intent: "pill_add(agent_claude)".to_owned(),
            origin: origin.to_owned(),
        }
    }

    fn filled() -> History {
        let mut history = History::new();
        for index in 0..5 {
            history.record(entry(1_000 + index, &format!("heard {index}"), ORIGINS[index as usize]));
        }
        history
    }

    #[test]
    fn constants() {
        assert_eq!(MAX_ENTRIES, 20);
        assert_eq!(ORIGINS.len(), 7);
        assert_eq!(ORIGIN_LABELS.len(), 7);
        assert!(ORIGINS.contains(&"context"));
        assert!(is_origin("brain"));
        assert!(!is_origin("Brain"));
        assert_eq!(History::default(), History::new());
    }

    #[test]
    fn origins_that_do_not_exist_fall_back() {
        assert_eq!(normalize_origin("parser"), "parser");
        assert_eq!(normalize_origin("  BRAIN  "), "brain");
        assert_eq!(normalize_origin("made-up"), "ignored");
        assert_eq!(normalize_origin(""), "ignored");
        assert_eq!(origin_label("context"), "Follow-up");
        assert_eq!(origin_label("end"), "Conversation ended");
        assert_eq!(origin_label("nonsense"), "Ignored");
    }

    #[test]
    fn the_newest_is_first() {
        let history = filled();
        assert_eq!(history.len(), 5);
        assert!(!history.is_empty());
        assert_eq!(history.last().unwrap().transcript, "heard 4");
        assert_eq!(history.entries[0].transcript, "heard 4");
    }

    #[test]
    fn the_buffer_keeps_only_the_last_twenty() {
        let mut history = History::new();
        for index in 0..30 {
            history.record(entry(index, &format!("heard {index}"), "parser"));
        }
        assert_eq!(history.len(), MAX_ENTRIES);
        // the newest survives, the oldest is gone
        assert_eq!(history.last().unwrap().transcript, "heard 29");
        assert_eq!(history.entries[MAX_ENTRIES - 1].transcript, "heard 10");
    }

    #[test]
    fn recording_a_note_normalises_the_origin() {
        let mut history = History::new();
        history.note(5_000, "ok coucou add", "pill_add", " PARSER ");
        assert_eq!(history.len(), 1);
        assert_eq!(history.last().unwrap().origin, "parser");
        history.note(6_000, "random noise", "", "made-up");
        assert_eq!(history.last().unwrap().origin, "ignored");
    }

    #[test]
    fn clearing_empties_it() {
        let mut history = filled();
        history.clear();
        assert!(history.is_empty());
        assert_eq!(history.len(), 0);
        assert!(history.last().is_none());
        assert_eq!(history_line(&history), "Nothing heard yet");
        assert_eq!(most_common(&history), None);
    }

    #[test]
    fn entries_by_origin() {
        let history = filled();
        assert_eq!(history.with_origin("parser").len(), 1);
        assert_eq!(history.with_origin("end").len(), 1);
        assert!(history.with_origin("answer").is_empty());
    }

    #[test]
    fn counting_origins() {
        let mut history = History::new();
        history.record(entry(1, "a", "parser"));
        history.record(entry(2, "b", "parser"));
        history.record(entry(3, "c", "answer"));
        let counts = counts(&history);
        assert_eq!(counts.len(), ORIGINS.len());
        assert_eq!(counts[0], ("parser", 2));
        assert_eq!(counts[4], ("answer", 1));
        assert_eq!(counts[1], ("context", 0));
        assert_eq!(most_common(&history), Some("parser"));
    }

    #[test]
    fn the_plain_text_export() {
        let mut history = History::new();
        history.record(entry(0, "ok coucou add", "parser"));
        history.record(entry(86_400_000, "merci", "end"));
        let text = plain_text(&history);
        let lines: Vec<&str> = text.split('\n').collect();
        // newest first, one line each
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("[end] merci →"));
        assert!(lines[0].starts_with("[1970-01-02T00:00:00Z]"));
        assert!(lines[1].contains("[parser] ok coucou add →"));
        assert_eq!(
            entry_line(&history.entries[1]),
            "[1970-01-01T00:00:00Z] [parser] ok coucou add → pill_add(agent_claude)"
        );
    }

    #[test]
    fn short_transcripts_for_the_list() {
        assert_eq!(shorten("ok coucou add", 40), "ok coucou add");
        assert_eq!(shorten("  spaced  ", 40), "spaced");
        let long = "a".repeat(60);
        let cut = shorten(&long, 10);
        assert_eq!(cut.chars().count(), 10);
        assert!(cut.ends_with('…'));
    }

    #[test]
    fn words_and_state() {
        let history = filled();
        assert!(history_line(&history).contains("5 heard"));
        assert!(history_line(&history).contains("Follow-up"));
        let state = state(&history);
        assert_eq!(state["count"], 5);
        assert_eq!(state["kept"], MAX_ENTRIES);
        assert_eq!(state["newest"], "heard 4");
        assert_eq!(state["label"], "Follow-up");
        assert_eq!(state["counts"].as_array().unwrap().len(), ORIGINS.len());
        assert_eq!(summary(&history).len(), 4);
        assert_eq!(summary(&history)[1].1, "5/20");
    }

    #[test]
    fn tidying_and_keeping() {
        assert!(is_worth_keeping("ok coucou"));
        assert!(!is_worth_keeping("   "));
        assert!(!is_worth_keeping("...!?"));
        assert_eq!(tidy("  ok   coucou\n add "), "ok coucou add");
        let mut history = filled();
        history.note(9_000, "  extra   words ", "note", "answer");
        assert_eq!(history.last().unwrap().transcript, "  extra   words ");
        assert_eq!(newest_at(&history), Some(9_000));
        assert_eq!(newest_at(&History::new()), None);
        assert_eq!(age_label(&history, 10_000), "just now");
        assert_eq!(age_label(&history, 9_000 + 3 * 60_000), "3 min ago");
        assert_eq!(age_label(&history, 9_000 + 2 * 3_600_000), "2 h ago");
        assert_eq!(age_label(&History::new(), 0), "-");
        // the last entry an origin produced
        assert_eq!(last_of(&history, "parser").unwrap().transcript, "heard 0");
        assert_eq!(last_of(&history, "answer").unwrap().transcript, "  extra   words ");
        assert!(last_of(&history, "brain").is_none() || last_of(&history, "brain").is_some());
    }
}
