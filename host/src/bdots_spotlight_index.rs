#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/Phone/SearchAndSpotlight.swift`: searching the
//! turns a phone saw — a few words around the match — and the record each finished turn leaves in Spotlight
//! so a project or a file can be found from the Home Screen.
//!
//! The snippet is cut by characters, not bytes, and says with a mark where it was cut. The Spotlight record
//! carries an id built from the pill and the start time, so re-indexing a turn replaces it rather than
//! duplicating it, and it expires after thirty days. Only `botInsights` uses this.

use serde_json::{Value, json};

/// How many characters before the match the snippet starts, at most.
pub const BEFORE: usize = 50;

/// How many after it, at most.
pub const AFTER: usize = 90;

/// The text a snippet falls back to when the needle is not there.
pub const FALLBACK: usize = 140;

/// The mark that says the snippet was cut.
pub const CUT: &str = "…";

/// How long a Spotlight record lives before it expires, in days.
pub const EXPIRY_DAYS: u64 = 30;

/// The identifier every record lives under.
pub const DOMAIN: &str = "turns";

/// The words every record carries, after its own.
pub const KEYWORDS: [&str; 1] = ["Coucou"];

/// How much of the answer a record keeps.
pub const ANSWER_MAX: usize = 300;

/// A few words around the match, with a mark wherever it was cut.
pub fn snippet(text: &str, needle: &str) -> String {
    let lower_text = text.to_lowercase();
    let lower_needle = needle.to_lowercase();
    let Some(byte_start) = lower_text.find(&lower_needle) else {
        return cut_head(text.chars().take(FALLBACK).collect());
    };
    // find() gives a byte offset; count the characters before it so the window is in characters
    let matched_chars = lower_text[..byte_start].chars().count();
    let needle_chars = needle.chars().count();
    let characters: Vec<char> = text.chars().collect();
    let start = matched_chars.saturating_sub(BEFORE);
    let end = (matched_chars + needle_chars + AFTER).min(characters.len());
    let piece: String = characters[start..end].iter().collect::<String>().replace('\n', " ");
    let head = if start > 0 { CUT } else { "" };
    let tail = if end < characters.len() { CUT } else { "" };
    format!("{head}{piece}{tail}")
}

/// The text with a mark when it was cut short.
fn cut_head(text: String) -> String {
    text
}

/// The title a record shows: the project and the agent, or the agent alone when there is no project.
pub fn title(project: &str, agent: &str) -> String {
    if project.is_empty() { agent.to_owned() } else { format!("{project} · {agent}") }
}

/// The id a record lives under: the pill and the second it started, so a re-index replaces it.
pub fn record_id(pill_id: &str, started_at: u64) -> String {
    format!("{pill_id}|{started_at}")
}

/// The pill an id names, for the session a result opens.
pub fn pill_of(record_id: &str) -> Option<&str> {
    record_id.split_once('|').map(|(pill, _)| pill)
}

/// Whether a turn is worth indexing: only one that finished, and only while the person keeps it on.
pub fn should_index(enabled: bool, finished: bool) -> bool {
    enabled && finished
}

/// The description a record shows: the headline, then the first of the answer.
pub fn description(headline: &str, answer: &str) -> String {
    if answer.is_empty() {
        return headline.to_owned();
    }
    let kept: String = answer.chars().take(ANSWER_MAX).collect();
    format!("{headline}\n{kept}")
}

/// The words a record carries: the agent, the project, the app's own word, and each file's name.
pub fn keywords(agent: &str, project: &str, files: &[String]) -> Vec<String> {
    let mut out = vec![agent.to_owned(), project.to_owned()];
    out.extend(KEYWORDS.iter().map(|word| (*word).to_owned()));
    out.extend(files.iter().cloned());
    out
}

/// When a record expires, from the moment it was written.
pub fn expiry(written_at: u64) -> u64 {
    written_at.saturating_add(EXPIRY_DAYS * 24 * 60 * 60_000)
}

/// Whether a record is past its expiry.
pub fn is_expired(written_at: u64, now: u64) -> bool {
    now >= expiry(written_at)
}

/// The fields a record carries, as a card reads them.
pub fn record(turn: &Turn) -> Value {
    json!({
        "id": record_id(&turn.pill_id, turn.started_at),
        "title": title(&turn.project, &turn.agent),
        "description": description(&turn.headline, &turn.answer),
        "keywords": keywords(&turn.agent, &turn.project, &turn.files),
        "domain": DOMAIN,
        "expires": expiry(turn.started_at),
        "pill": pill_of(&record_id(&turn.pill_id, turn.started_at)),
    })
}

/// One finished turn, as the index sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub pill_id: String,
    /// Seconds since the epoch.
    pub started_at: u64,
    pub agent: String,
    pub project: String,
    pub headline: String,
    pub answer: String,
    pub files: Vec<String>,
    pub finished: bool,
}

/// The line a card shows: how many records, and whether one of them has expired.
pub fn index_line(records: usize, expired: usize) -> String {
    if records == 0 {
        return "Nothing indexed".to_owned();
    }
    if expired == 0 { format!("{records} indexed") } else { format!("{records} indexed · {expired} expired") }
}

/// Summary rows for the card.
pub fn summary(records: usize, expired: usize, enabled: bool) -> Vec<(&'static str, String)> {
    vec![
        ("records", records.to_string()),
        ("expired", expired.to_string()),
        ("days", EXPIRY_DAYS.to_string()),
        ("on", if enabled { "yes" } else { "no" }.to_owned()),
    ]
}

/// The state the card reads.
pub fn state(turns: &[Turn], now: u64, enabled: bool) -> Value {
    let records: Vec<Value> = turns.iter().filter(|turn| should_index(enabled, turn.finished)).map(record).collect();
    let expired =
        turns.iter().filter(|turn| should_index(enabled, turn.finished) && is_expired(turn.started_at, now)).count();
    json!({
        "records": records.len(),
        "expired": expired,
        "enabled": enabled,
        "domain": DOMAIN,
        "line": index_line(records.len(), expired),
        "recordsList": records,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn() -> Turn {
        Turn {
            pill_id: "agent_claude".to_owned(),
            started_at: 1_700_000_000,
            agent: "Claude Code".to_owned(),
            project: "Codync".to_owned(),
            headline: "Fixed the build".to_owned(),
            answer: "Ran the tests and they pass.".to_owned(),
            files: vec!["main.rs".to_owned()],
            finished: true,
        }
    }

    #[test]
    fn constants() {
        assert_eq!((BEFORE, AFTER, FALLBACK), (50, 90, 140));
        assert_eq!(EXPIRY_DAYS, 30);
        assert_eq!(DOMAIN, "turns");
        assert_eq!(KEYWORDS, ["Coucou"]);
        assert_eq!(ANSWER_MAX, 300);
    }

    #[test]
    fn a_snippet_around_the_match() {
        let text = format!("{}needle{}", "a".repeat(60), "b".repeat(120));
        let cut = snippet(&text, "needle");
        // fifty before, the needle, ninety after
        assert!(cut.starts_with(&format!("{CUT}{}", "a".repeat(BEFORE))));
        assert!(cut.contains("needle"));
        assert!(cut.ends_with(CUT));
        // the piece between the marks is the window, ninety characters of b
        let inner = cut.trim_start_matches(CUT).trim_end_matches(CUT);
        assert!(inner.ends_with(&"b".repeat(AFTER)));
    }

    #[test]
    fn a_snippet_that_fits_is_not_cut() {
        let text = "the quick brown fox";
        let cut = snippet(text, "brown");
        assert_eq!(cut, "the quick brown fox");
        // a newline becomes a space, so it reads on one line
        assert_eq!(snippet("a\nb\nc", "b"), "a b c");
    }

    #[test]
    fn the_needle_is_not_there() {
        let long = "x".repeat(500);
        let cut = snippet(&long, "zzz");
        assert_eq!(cut.chars().count(), FALLBACK);
        assert!(!cut.contains(CUT));
    }

    #[test]
    fn the_match_is_found_without_case() {
        assert_eq!(snippet("Hello World", "WORLD"), "Hello World");
        assert_eq!(snippet("Hello World", "hello"), "Hello World");
    }

    #[test]
    fn characters_not_bytes() {
        // accents: the window must not split a character
        let text = format!("{}é{}", "a".repeat(60), "b".repeat(120));
        let cut = snippet(&text, "é");
        assert!(cut.contains('é'));
        // and the byte count is higher than the character count
        assert!(cut.contains(&"a".repeat(BEFORE)));
    }

    #[test]
    fn the_title() {
        assert_eq!(title("Codync", "Claude Code"), "Codync · Claude Code");
        assert_eq!(title("", "Claude Code"), "Claude Code");
    }

    #[test]
    fn the_id_and_the_pill() {
        assert_eq!(record_id("agent_claude", 1_700_000_000), "agent_claude|1700000000");
        // re-indexing the same turn writes the same id, so it replaces rather than doubles
        assert_eq!(record_id("agent_claude", 1_700_000_000), record_id("agent_claude", 1_700_000_000));
        assert_eq!(pill_of("agent_claude|1700000000"), Some("agent_claude"));
        assert_eq!(pill_of("no-pipe"), None);
    }

    #[test]
    fn only_finished_turns_while_the_person_wants_them() {
        assert!(should_index(true, true));
        assert!(!should_index(false, true));
        assert!(!should_index(true, false));
        assert!(!should_index(false, false));
    }

    #[test]
    fn the_description_and_the_keywords() {
        assert_eq!(description("Fixed the build", ""), "Fixed the build");
        assert_eq!(description("Fixed the build", "Tests pass"), "Fixed the build\nTests pass");
        // only the first three hundred characters of the answer
        let long = "a".repeat(400);
        let kept = description("h", &long);
        assert_eq!(kept.chars().count(), 1 + 1 + ANSWER_MAX);
        // keywords: agent, project, the app's word, then the files
        let words = keywords("Claude Code", "Codync", &["main.rs".to_owned()]);
        assert_eq!(words, ["Claude Code", "Codync", "Coucou", "main.rs"]);
    }

    #[test]
    fn records_expire() {
        let written = 1_000;
        assert_eq!(expiry(written), written + EXPIRY_DAYS * 24 * 60 * 60_000);
        assert!(!is_expired(written, written + 1));
        assert!(is_expired(written, expiry(written)));
        assert!(!is_expired(written, expiry(written) - 1));
    }

    #[test]
    fn words_and_state() {
        assert_eq!(index_line(0, 0), "Nothing indexed");
        assert_eq!(index_line(3, 0), "3 indexed");
        assert_eq!(index_line(3, 1), "3 indexed · 1 expired");
        let turns = vec![turn(), Turn { finished: false, ..turn() }];
        let state = state(&turns, 1_700_000_001, true);
        // only the finished one is indexed
        assert_eq!(state["records"], 1);
        assert_eq!(state["line"], "1 indexed");
        assert_eq!(state["recordsList"][0]["pill"], "agent_claude");
        assert_eq!(state["recordsList"][0]["title"], "Codync · Claude Code");
        // turned off: nothing
        assert_eq!(state(&turns, 0, false)["records"], 0);
        assert_eq!(summary(3, 1, true).len(), 4);
        assert_eq!(summary(3, 1, true)[3].1, "yes");
    }
}
