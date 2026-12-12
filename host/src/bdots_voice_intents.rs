#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/VoiceIntent.swift`: the small
//! vocabulary a spoken command becomes — play, pause, add a pill, ask a question, open an app — plus
//! what its result card says and the follow-up question Mochi asks when the command left something out.
//!
//! The vocabulary is a plain list of words with an arity ("add a pill", "add several"), so a command can
//! be described without any of the macOS code. Only `botInsights` uses this.

use serde_json::{Value, json};

/// Every intent kind, in the order the app defines them.
pub const INTENTS: [&str; 22] = [
    "music_play",
    "music_pause",
    "music_next",
    "music_previous",
    "music_search",
    "music_playlist",
    "volume_up",
    "volume_down",
    "volume_set",
    "pill_add",
    "pill_add_multiple",
    "pill_remove",
    "pill_remove_multiple",
    "pill_set_main",
    "pill_replace",
    "pill_only",
    "query",
    "mail",
    "open_app",
    "web_search",
    "switch_language",
    "unknown",
];

/// The music apps a play command may name.
pub const MUSIC_TARGETS: [&str; 2] = ["apple_music", "spotify"];

/// What a result card shows.
pub const OUTCOMES: [&str; 3] = ["success", "failure", "question"];

/// How a follow-up question is answered.
pub const QUESTION_KINDS: [&str; 6] =
    ["remove_which", "which_pill", "which_playlist", "switch_language", "mail_step", "web_query"];

/// The steps of a guided email.
pub const MAIL_FIELDS: [&str; 4] = ["recipient", "subject", "body", "attachment"];

/// A command turned into a word and, when it carries anything, its arguments.
#[derive(Clone, Debug, PartialEq)]
pub struct Intent {
    /// One of `INTENTS`.
    pub kind: String,
    /// The arguments, in the order the app reads them (a pill id, a track name, a number).
    pub args: Vec<String>,
}

impl Intent {
    /// A command with no arguments.
    pub fn bare(kind: &str) -> Self {
        Intent { kind: normalize_intent(kind).to_owned(), args: Vec::new() }
    }

    /// A command with arguments.
    pub fn with(kind: &str, args: &[&str]) -> Self {
        Intent { kind: normalize_intent(kind).to_owned(), args: args.iter().map(|arg| (*arg).to_owned()).collect() }
    }

    /// The first argument, when the command carries one.
    pub fn first(&self) -> Option<&str> {
        self.args.first().map(String::as_str)
    }
}

/// Whether a word is one of the intents.
pub fn is_intent(kind: &str) -> bool {
    INTENTS.contains(&kind)
}

/// An intent that exists, or "unknown" for one that does not.
pub fn normalize_intent(kind: &str) -> &str {
    let folded = kind.trim().to_lowercase();
    INTENTS.iter().find(|known| **known == folded).copied().unwrap_or("unknown")
}

/// How many arguments an intent carries: 0, 1, 2, or "any" for the ones that take a list.
/// -1 means "any number".
pub fn arity(kind: &str) -> i32 {
    match normalize_intent(kind) {
        // a play with no target is valid: whichever is playing, or Apple Music
        "music_pause" | "music_next" | "music_previous" | "volume_up" | "volume_down" | "music_play" | "unknown" => 0,
        "music_search" | "music_playlist" | "volume_set" | "pill_add" | "pill_remove" | "pill_set_main"
        | "open_app" | "web_search" | "switch_language" => 1,
        "pill_replace" => 2,
        "pill_add_multiple" | "pill_remove_multiple" | "pill_only" => -1,
        // a query, a mail request and the unknown kind take whatever they were given
        "query" | "mail" => -1,
        _ => 0,
    }
}

/// Whether an intent takes a list of pills instead of one.
pub fn takes_list(kind: &str) -> bool {
    matches!(normalize_intent(kind), "pill_add_multiple" | "pill_remove_multiple" | "pill_only")
}

/// Whether an intent is one a person may undo with "undo that".
pub fn is_reversible(kind: &str) -> bool {
    matches!(
        normalize_intent(kind),
        "pill_add"
            | "pill_add_multiple"
            | "pill_remove"
            | "pill_remove_multiple"
            | "music_play"
            | "music_pause"
            | "volume_up"
            | "volume_down"
    )
}

/// What undoes an intent, when anything does.
pub fn inverse(kind: &str) -> Option<&'static str> {
    match normalize_intent(kind) {
        "pill_add" | "pill_add_multiple" => Some("pill_remove_multiple"),
        "pill_remove" | "pill_remove_multiple" => Some("pill_add_multiple"),
        "music_play" => Some("music_pause"),
        "music_pause" => Some("music_play"),
        "volume_up" => Some("volume_down"),
        "volume_down" => Some("volume_up"),
        _ => None,
    }
}

/// Whether a command carries as many arguments as its intent wants.
pub fn is_complete(intent: &Intent) -> bool {
    let wanted = arity(&intent.kind);
    if wanted < 0 {
        return !intent.args.is_empty();
    }
    intent.args.len() == wanted as usize
}

/// The question a command leaves open: a pill to add with none named, a playlist with none named, a
/// web search with nothing after it, or the four-pill limit forcing a choice.
pub fn missing_question(kind: &str) -> Option<&'static str> {
    match normalize_intent(kind) {
        "pill_add" | "pill_remove" => Some("which_pill"),
        "music_playlist" => Some("which_playlist"),
        "web_search" => Some("web_query"),
        "mail" => Some("mail_step"),
        _ => None,
    }
}

/// How a result reads: what happened and in one line.
pub fn result_line(outcome: &str, message: &str) -> String {
    let folded = if OUTCOMES.contains(&outcome) { outcome } else { "failure" };
    format!("{folded}: {message}")
}

/// Whether the app may ask the same follow-up question once more (it never asks a third time).
pub fn may_ask_again(asked_again: bool) -> bool {
    !asked_again
}

/// How a guided-email step reads.
pub fn mail_label(field: &str) -> &'static str {
    match field {
        "recipient" => "Who to",
        "subject" => "Subject",
        "body" => "What to say",
        "attachment" => "What to attach",
        _ => "Step",
    }
}

/// The first step of a guided email nobody answered yet.
pub fn first_mail_field() -> &'static str {
    MAIL_FIELDS[0]
}

/// The step after one, or nothing at the end.
pub fn next_mail_field(field: &str) -> Option<&'static str> {
    let at = MAIL_FIELDS.iter().position(|known| *known == field)?;
    MAIL_FIELDS.get(at + 1).copied()
}

/// How a command reads in a list: "pill_add(gemini)".
pub fn intent_label(intent: &Intent) -> String {
    if intent.args.is_empty() { intent.kind.clone() } else { format!("{}({})", intent.kind, intent.args.join(", ")) }
}

/// Summary rows for the card.
pub fn summary(intent: &Intent) -> Vec<(&'static str, String)> {
    vec![
        ("intent", intent.kind.clone()),
        ("args", intent.args.len().to_string()),
        ("complete", if is_complete(intent) { "yes" } else { "no" }.to_owned()),
        ("undo", inverse(&intent.kind).unwrap_or("-").to_owned()),
    ]
}

/// The state the card reads.
pub fn state(intent: &Intent) -> Value {
    json!({
        "kind": intent.kind,
        "label": intent_label(intent),
        "args": intent.args,
        "arity": arity(&intent.kind),
        "complete": is_complete(intent),
        "reversible": is_reversible(&intent.kind),
        "inverse": inverse(&intent.kind),
        "missing": missing_question(&intent.kind),
        "list": takes_list(&intent.kind),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(INTENTS.len(), 22);
        assert_eq!(MUSIC_TARGETS.len(), 2);
        assert_eq!(OUTCOMES.len(), 3);
        assert_eq!(QUESTION_KINDS.len(), 6);
        assert_eq!(MAIL_FIELDS.len(), 4);
        assert!(INTENTS.contains(&"pill_only"));
        assert_eq!(MUSIC_TARGETS, ["apple_music", "spotify"]);
    }

    #[test]
    fn unknown_words_become_unknown() {
        assert_eq!(normalize_intent("music_play"), "music_play");
        assert_eq!(normalize_intent("  PILL_ADD  "), "pill_add");
        assert_eq!(normalize_intent("teleport"), "unknown");
        assert!(is_intent("query"));
        assert!(!is_intent("Query"));
        assert_eq!(Intent::bare("nope").kind, "unknown");
    }

    #[test]
    fn how_many_arguments() {
        assert_eq!(arity("music_pause"), 0);
        assert_eq!(arity("music_play"), 0);
        assert_eq!(arity("pill_add"), 1);
        assert_eq!(arity("pill_replace"), 2);
        assert_eq!(arity("pill_only"), -1);
        assert_eq!(arity("nonsense"), 0);
        assert!(takes_list("pill_add_multiple"));
        assert!(!takes_list("pill_add"));
        // a play with no target is still a complete command
        assert!(is_complete(&Intent::bare("music_play")));
        assert!(is_complete(&Intent::with("music_play", &["spotify"])));
    }

    #[test]
    fn a_command_is_complete_when_it_carries_what_it_needs() {
        assert!(is_complete(&Intent::bare("music_pause")));
        assert!(!is_complete(&Intent::bare("pill_add")));
        assert!(is_complete(&Intent::with("pill_add", &["gemini"])));
        // a replace wants two
        assert!(!is_complete(&Intent::with("pill_replace", &["n8n"])));
        assert!(is_complete(&Intent::with("pill_replace", &["n8n", "github"])));
        // a list wants at least one
        assert!(!is_complete(&Intent::bare("pill_only")));
        assert!(is_complete(&Intent::with("pill_only", &["github", "vercel"])));
    }

    #[test]
    fn undoing_a_command() {
        assert!(is_reversible("pill_add"));
        assert!(is_reversible("music_play"));
        assert!(!is_reversible("query"));
        assert_eq!(inverse("pill_add"), Some("pill_remove_multiple"));
        assert_eq!(inverse("pill_remove"), Some("pill_add_multiple"));
        assert_eq!(inverse("music_play"), Some("music_pause"));
        assert_eq!(inverse("volume_up"), Some("volume_down"));
        assert_eq!(inverse("query"), None);
        // undoing twice gets back where it started
        let there = inverse("pill_add").unwrap();
        assert_eq!(inverse(there), Some("pill_add_multiple"));
    }

    #[test]
    fn the_question_a_command_leaves_open() {
        assert_eq!(missing_question("pill_add"), Some("which_pill"));
        assert_eq!(missing_question("music_playlist"), Some("which_playlist"));
        assert_eq!(missing_question("web_search"), Some("web_query"));
        assert_eq!(missing_question("mail"), Some("mail_step"));
        assert_eq!(missing_question("music_pause"), None);
        // a question is asked once more, never a third time
        assert!(may_ask_again(false));
        assert!(!may_ask_again(true));
    }

    #[test]
    fn the_guided_email() {
        assert_eq!(first_mail_field(), "recipient");
        assert_eq!(next_mail_field("recipient"), Some("subject"));
        assert_eq!(next_mail_field("subject"), Some("body"));
        assert_eq!(next_mail_field("body"), Some("attachment"));
        assert_eq!(next_mail_field("attachment"), None);
        assert_eq!(next_mail_field("nope"), None);
        assert_eq!(mail_label("body"), "What to say");
        assert_eq!(mail_label("nope"), "Step");
        // every step names itself
        for field in MAIL_FIELDS {
            assert_ne!(mail_label(field), "Step");
        }
    }

    #[test]
    fn results_and_labels() {
        assert_eq!(result_line("success", "Gemini CLI added"), "success: Gemini CLI added");
        assert_eq!(result_line("failure", "Not understood"), "failure: Not understood");
        assert_eq!(result_line("question", "Which one?"), "question: Which one?");
        // an outcome that is not one reads as a failure
        assert_eq!(result_line("weird", "hmm"), "failure: hmm");
        assert_eq!(intent_label(&Intent::bare("music_pause")), "music_pause");
        assert_eq!(intent_label(&Intent::with("pill_add", &["gemini"])), "pill_add(gemini)");
        assert_eq!(intent_label(&Intent::with("pill_only", &["a", "b"])), "pill_only(a, b)");
        assert_eq!(Intent::with("pill_add", &["x"]).first(), Some("x"));
        assert_eq!(Intent::bare("unknown").first(), None);
    }

    #[test]
    fn words_and_state() {
        let intent = Intent::with("pill_add", &["gemini"]);
        let state = state(&intent);
        assert_eq!(state["kind"], "pill_add");
        assert_eq!(state["label"], "pill_add(gemini)");
        assert_eq!(state["arity"], 1);
        assert_eq!(state["complete"], true);
        assert_eq!(state["reversible"], true);
        assert_eq!(state["inverse"], "pill_remove_multiple");
        assert_eq!(state["list"], false);
        let list = state(&Intent::with("pill_only", &["a", "b"]));
        assert_eq!(list["list"], true);
        assert_eq!(summary(&intent).len(), 4);
        assert_eq!(summary(&intent)[2].1, "yes");
        assert_eq!(summary(&intent)[3].1, "pill_remove_multiple");
    }
}
