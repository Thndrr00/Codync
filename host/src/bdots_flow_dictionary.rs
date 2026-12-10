#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowStore.swift` and `FlowHubWords.swift` (the
//! dictionary): the words Coucou must always spell right, the replacements of what it misheard, and the
//! snippets — say the trigger, paste the whole text.
//!
//! A word is trimmed and never added twice, whatever its case. A replacement is trimmed on both sides, and
//! adding the same heard word again replaces the earlier one instead of piling up. A snippet needs both a
//! trigger and a text, and saving while editing changes that snippet in place. Only `botInsights` uses this.
//!
//! `bdots_flow_text` owns what these lists do to a dictation (snippets first, then replacements, then the
//! spelling); this owns the lists themselves.

use serde_json::{Value, json};

/// The folder the dictation lists live in.
pub const FOLDER: &str = "Flow";

/// The file holding the words and the replacements.
pub const WORDS_FILE: &str = "words.json";

/// The file holding the history, the numbers and the snippets.
pub const HISTORY_FILE: &str = "history.json";
pub const STATS_FILE: &str = "stats.json";

/// The file holding the snippets and the per-app styles.
pub const SNIPPETS_FILE: &str = "snippets.json";
pub const STYLES_FILE: &str = "styles.json";

/// How much of a snippet's text the card shows.
pub const PREVIEW_CHARS: usize = 90;

/// What was heard, and what should have been written.
#[derive(Clone, Debug, PartialEq)]
pub struct Replacement {
    pub from: String,
    pub to: String,
}

/// A spoken trigger and the text it pastes.
#[derive(Clone, Debug, PartialEq)]
pub struct Snippet {
    pub trigger: String,
    pub text: String,
}

/// Whether a word is already in the dictionary, whatever its case.
pub fn contains_word(words: &[String], word: &str) -> bool {
    let needle = word.trim();
    !needle.is_empty() && words.iter().any(|known| known.trim().eq_ignore_ascii_case(needle))
}

/// The dictionary with a word added, or `None` when it is blank or already there.
pub fn add_word(words: &[String], word: &str) -> Option<Vec<String>> {
    let word = word.trim();
    if word.is_empty() || contains_word(words, word) {
        return None;
    }
    let mut out = words.to_vec();
    out.push(word.to_owned());
    Some(out)
}

/// The dictionary without a word, whatever its case.
pub fn remove_word(words: &[String], word: &str) -> Vec<String> {
    let needle = word.trim();
    words.iter().filter(|known| !known.trim().eq_ignore_ascii_case(needle)).cloned().collect()
}

/// The replacement of a heard phrase, whatever its case.
pub fn replacement_for<'a>(replacements: &'a [Replacement], heard: &str) -> Option<&'a Replacement> {
    let needle = heard.trim();
    replacements.iter().find(|entry| entry.from.trim().eq_ignore_ascii_case(needle))
}

/// The replacements with one added, or `None` when either side is blank.
///
/// The same heard phrase keeps one entry: the new one replaces the old.
pub fn add_replacement(replacements: &[Replacement], from: &str, to: &str) -> Option<Vec<Replacement>> {
    let from = from.trim();
    let to = to.trim();
    if from.is_empty() || to.is_empty() {
        return None;
    }
    let mut out: Vec<Replacement> =
        replacements.iter().filter(|entry| !entry.from.trim().eq_ignore_ascii_case(from)).cloned().collect();
    out.push(Replacement { from: from.to_owned(), to: to.to_owned() });
    Some(out)
}

/// How a replacement reads: "heard → written".
pub fn replacement_line(replacement: &Replacement) -> String {
    format!("{} → {}", replacement.from, replacement.to)
}

/// The snippet a trigger names, whatever its case.
pub fn snippet_for<'a>(snippets: &'a [Snippet], trigger: &str) -> Option<&'a Snippet> {
    let needle = trigger.trim();
    snippets.iter().find(|entry| entry.trigger.trim().eq_ignore_ascii_case(needle))
}

/// The snippets with one added, or `None` when either side is blank.
pub fn add_snippet(snippets: &[Snippet], trigger: &str, text: &str) -> Option<Vec<Snippet>> {
    save_snippet(snippets, None, trigger, text)
}

/// The snippets with one saved: in place when editing, replacing a trigger already used, else appended.
pub fn save_snippet(snippets: &[Snippet], editing: Option<usize>, trigger: &str, text: &str) -> Option<Vec<Snippet>> {
    let trigger = trigger.trim();
    let text = text.trim();
    if trigger.is_empty() || text.is_empty() {
        return None;
    }
    let mut out = snippets.to_vec();
    let same = |entry: &Snippet| entry.trigger.trim().eq_ignore_ascii_case(trigger);
    if let Some(index) = editing.filter(|index| *index < out.len()) {
        out[index] = Snippet { trigger: trigger.to_owned(), text: text.to_owned() };
        return Some(out);
    }
    match out.iter().position(same) {
        Some(index) => out[index] = Snippet { trigger: trigger.to_owned(), text: text.to_owned() },
        None => out.push(Snippet { trigger: trigger.to_owned(), text: text.to_owned() }),
    }
    Some(out)
}

/// The snippets without the one at an index.
pub fn remove_snippet(snippets: &[Snippet], index: usize) -> Vec<Snippet> {
    snippets.iter().enumerate().filter(|(at, _)| *at != index).map(|(_, entry)| entry.clone()).collect()
}

/// The start of a snippet's text: its first line, cut by characters.
pub fn snippet_preview(text: &str) -> String {
    let first = text.lines().find(|line| !line.trim().is_empty()).unwrap_or("").trim();
    crate::bdots_agent_input::clip(first, PREVIEW_CHARS)
}

/// How a snippet reads: "«ma signature» → Belle journée…".
pub fn snippet_line(snippet: &Snippet) -> String {
    let preview = snippet_preview(&snippet.text);
    format!("«{}» → {}", snippet.trigger, preview)
}

/// How the dictionary reads as a whole: "12 words · 3 replacements · 2 snippets".
pub fn dictionary_line(words: usize, replacements: usize, snippets: usize) -> String {
    format!("{words} words · {replacements} replacements · {snippets} snippets")
}

/// Whether the dictionary would change a dictation at all.
pub fn is_useful(words: usize, replacements: usize, snippets: usize) -> bool {
    words + replacements + snippets > 0
}

/// The tone the card uses: good when there is something to apply, quiet otherwise.
pub fn dictionary_tone(words: usize, replacements: usize, snippets: usize) -> &'static str {
    if is_useful(words, replacements, snippets) { "good" } else { "secondary" }
}

/// Summary rows for the card.
pub fn summary(words: &[String], replacements: &[Replacement], snippets: &[Snippet]) -> Vec<(&'static str, String)> {
    vec![
        ("words", words.len().to_string()),
        ("replacements", replacements.len().to_string()),
        ("snippets", snippets.len().to_string()),
        ("folder", FOLDER.to_owned()),
    ]
}

/// The state the card reads.
pub fn state(words: &[String], replacements: &[Replacement], snippets: &[Snippet]) -> Value {
    json!({
        "words": words.len(),
        "replacements": replacements.len(),
        "snippets": snippets.len(),
        "useful": is_useful(words.len(), replacements.len(), snippets.len()),
        "tone": dictionary_tone(words.len(), replacements.len(), snippets.len()),
        "latestWord": words.last(),
        "lastReplacement": replacements.last().map(replacement_line),
        "lastSnippet": snippets.last().map(snippet_line),
        "line": dictionary_line(words.len(), replacements.len(), snippets.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Vec<String> {
        vec!["Codync".to_owned(), "Fernet".to_owned()]
    }

    fn replacements() -> Vec<Replacement> {
        vec![Replacement { from: "cloud code".to_owned(), to: "Claude Code".to_owned() }]
    }

    fn snippets() -> Vec<Snippet> {
        vec![Snippet { trigger: "ma signature".to_owned(), text: "Belle journée,\nLouis".to_owned() }]
    }

    #[test]
    fn constants() {
        assert_eq!(FOLDER, "Flow");
        assert_eq!(WORDS_FILE, "words.json");
        assert_eq!(HISTORY_FILE, "history.json");
        assert_eq!(STATS_FILE, "stats.json");
        assert_eq!(SNIPPETS_FILE, "snippets.json");
        assert_eq!(STYLES_FILE, "styles.json");
        assert_eq!(PREVIEW_CHARS, 90);
    }

    #[test]
    fn a_word_is_added_once() {
        let list = words();
        assert_eq!(add_word(&list, "Supabase").unwrap(), ["Codync", "Fernet", "Supabase"]);
        // the case does not matter, and the blanks are trimmed
        assert!(add_word(&list, "codync").is_none());
        assert!(add_word(&list, "  CODYNC  ").is_none());
        assert!(add_word(&list, "   ").is_none());
        // the trimmed form is what is stored
        assert_eq!(add_word(&list, "  Supabase  ").unwrap()[2], "Supabase");
        assert!(contains_word(&list, "fernet"));
        assert!(!contains_word(&list, ""));
    }

    #[test]
    fn a_word_is_removed_whatever_its_case() {
        let list = words();
        assert_eq!(remove_word(&list, "codync"), ["Fernet"]);
        assert_eq!(remove_word(&list, "missing"), ["Codync", "Fernet"]);
        assert!(remove_word(&list, "  ").len() == 2);
    }

    #[test]
    fn a_replacement_replaces_the_same_heard_word() {
        let list = replacements();
        let grown = add_replacement(&list, "vs code", "Visual Studio Code").unwrap();
        assert_eq!(grown.len(), 2);
        // the same heard word again keeps one entry, with the new text
        let changed = add_replacement(&grown, "CLOUD CODE", "Claude Code CLI").unwrap();
        assert_eq!(changed.len(), 2);
        assert_eq!(replacement_for(&changed, "cloud code").unwrap().to, "Claude Code CLI");
        // a blank side adds nothing
        assert!(add_replacement(&list, "", "x").is_none());
        assert!(add_replacement(&list, "x", "   ").is_none());
        assert_eq!(replacement_line(&list[0]), "cloud code → Claude Code");
    }

    #[test]
    fn a_snippet_needs_both_sides() {
        let list = snippets();
        assert!(add_snippet(&list, "", "text").is_none());
        assert!(add_snippet(&list, "trigger", "  ").is_none());
        let grown = add_snippet(&list, "  thanks  ", "  Thank you!  ").unwrap();
        assert_eq!(grown.len(), 2);
        // the trigger is trimmed, and found whatever its case
        assert_eq!(grown[1].trigger, "thanks");
        assert_eq!(snippet_for(&grown, "THANKS").unwrap().text, "Thank you!");
    }

    #[test]
    fn saving_a_snippet_in_place() {
        let list = snippets();
        // editing changes that snippet and nothing else
        let edited = save_snippet(&list, Some(0), "ma signature", "À bientôt").unwrap();
        assert_eq!(edited.len(), 1);
        assert_eq!(edited[0].text, "À bientôt");
        // an index past the end appends
        let appended = save_snippet(&list, Some(9), "thanks", "Thank you").unwrap();
        assert_eq!(appended.len(), 2);
        // the same trigger without an index replaces it
        let replaced = save_snippet(&list, None, "MA SIGNATURE", "Cordialement").unwrap();
        assert_eq!(replaced.len(), 1);
        assert_eq!(replaced[0].text, "Cordialement");
    }

    #[test]
    fn removing_and_reading_snippets() {
        let list = snippets();
        assert!(remove_snippet(&list, 0).is_empty());
        assert_eq!(remove_snippet(&list, 5).len(), 1);
        // the preview is the first non-empty line, cut by characters
        assert_eq!(snippet_preview("Belle journée,\nLouis"), "Belle journée,");
        assert_eq!(snippet_preview("\n\n  hi  "), "hi");
        let long = snippet_preview(&"x".repeat(PREVIEW_CHARS + 20));
        assert_eq!(long.chars().count(), PREVIEW_CHARS);
        assert_eq!(snippet_line(&list[0]), "«ma signature» → Belle journée,");
    }

    #[test]
    fn the_dictionary_as_a_whole() {
        assert_eq!(dictionary_line(12, 3, 2), "12 words · 3 replacements · 2 snippets");
        assert!(!is_useful(0, 0, 0));
        assert!(is_useful(0, 0, 1));
        assert_eq!(dictionary_tone(0, 0, 0), "secondary");
        assert_eq!(dictionary_tone(1, 0, 0), "good");
        let state = state(&words(), &replacements(), &snippets());
        assert_eq!(state["words"], 2);
        assert_eq!(state["replacements"], 1);
        assert_eq!(state["snippets"], 1);
        assert_eq!(state["useful"], true);
        assert_eq!(state["tone"], "good");
        assert_eq!(state["latestWord"], "Fernet");
        assert_eq!(state["lastReplacement"], "cloud code → Claude Code");
        assert_eq!(state["line"], "2 words · 1 replacements · 1 snippets");
        assert_eq!(summary(&words(), &replacements(), &snippets()).len(), 4);
        let empty = state(&[], &[], &[]);
        assert_eq!(empty["useful"], false);
        assert!(empty["latestWord"].is_null());
    }
}
