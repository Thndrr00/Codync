#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/SessionDrop.swift`: dropping a file on a
//! session types its path into that session's prompt, as a drag onto the terminal would.
//!
//! Pasting means borrowing the clipboard: save what was on it, put the paths there, press ⌘V, and give the
//! clipboard back — but only if nothing else put something new on it meanwhile, because then that is what
//! the person copied. Without the Accessibility permission nothing is typed and the text stays on the
//! clipboard, which is the fallback the app tells the person about. Only `botInsights` uses this.
//!
//! `bdots_launch_script` writes the dropped paths, `bdots_launch` picks the targets.

use serde_json::{Value, json};

/// How long the paste is given to land before the clipboard is given back, in milliseconds.
pub const RESTORE_AFTER_MS: u64 = 800;

/// How long between bringing the terminal forward and typing, in milliseconds.
pub const ACTIVATE_WAIT_MS: u64 = 250;

/// The fallback the app shows when it cannot type: the text stays copied.
pub const COPY_FALLBACK: &str = "The paths are copied — paste them yourself";

/// What happened to the drop.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// The path was typed and a sound plays.
    Typed,
    /// The path could not be typed; it stays on the clipboard.
    Copied,
    /// There was nothing to send.
    Nothing,
}

impl Outcome {
    /// The word a card reads.
    pub fn kind(&self) -> &'static str {
        match self {
            Outcome::Typed => "typed",
            Outcome::Copied => "copied",
            Outcome::Nothing => "nothing",
        }
    }

    /// Whether a sound should play for it.
    pub fn plays_sound(&self) -> bool {
        matches!(self, Outcome::Typed)
    }
}

/// What was on the clipboard before the paste, and when.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    /// The clipboard's own change counter when it was saved.
    pub change_count: u64,
    /// The text, when the clipboard held text.
    pub text: Option<String>,
}

/// Why the paste cannot go ahead.
pub fn refusal(file_count: usize, target: Option<&str>, trusted: bool) -> Option<&'static str> {
    if file_count == 0 {
        return Some("no files");
    }
    if target.is_none() {
        return Some("no session");
    }
    if !trusted {
        return Some("no accessibility");
    }
    None
}

/// What happened, from the three facts that decide it.
pub fn outcome(file_count: usize, target: Option<&str>, trusted: bool, typed: bool) -> Outcome {
    if refusal(file_count, target, trusted).is_some() {
        return Outcome::Nothing;
    }
    if typed { Outcome::Typed } else { Outcome::Copied }
}

/// Whether the clipboard may be given back: only when nobody changed it since the paste put the paths
/// there. A person copying something else while the paste runs must keep what they copied.
pub fn may_restore(current_change_count: u64, pasted_change_count: u64) -> bool {
    current_change_count == pasted_change_count
}

/// When the clipboard comes back, from the moment the paste was pressed.
pub fn restore_at(pressed_at: u64) -> u64 {
    pressed_at.saturating_add(RESTORE_AFTER_MS)
}

/// How long the app waits after bringing the terminal forward before it types.
pub fn activate_wait() -> u64 {
    ACTIVATE_WAIT_MS
}

/// How a drop reads: which session and how many files.
pub fn drop_line(target: &str, files: usize) -> String {
    let noun = if files == 1 { "file" } else { "files" };
    format!("{files} {noun} → {target}")
}

/// The message the card shows for an outcome.
pub fn outcome_line(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Typed => "Typed into the session".to_owned(),
        Outcome::Copied => COPY_FALLBACK.to_owned(),
        Outcome::Nothing => "Nothing to send".to_owned(),
    }
}

/// Whether a drop should also collapse the island and clear the drag state.
pub fn closes_after_drop(outcome: &Outcome) -> bool {
    !matches!(outcome, Outcome::Nothing)
}

/// How many files one drop may carry, at most, so the prompt stays readable.
pub const MAX_FILES: usize = 10;

/// The files a drop keeps: the first ten, ignoring empty paths.
pub fn kept_files(files: &[String]) -> Vec<String> {
    files.iter().filter(|path| !path.is_empty()).take(MAX_FILES).cloned().collect()
}

/// Whether a drop would carry more than ten files and be cut down.
pub fn is_truncated(files: &[String]) -> bool {
    files.iter().filter(|path| !path.is_empty()).count() > MAX_FILES
}

/// The text a drop types, from the paths it keeps.
pub fn paste_text(files: &[String]) -> String {
    crate::bdots_launch_script::drop_text(&kept_files(files))
}

/// Summary rows for the card.
pub fn summary(outcome: &Outcome, files: usize) -> Vec<(&'static str, String)> {
    vec![
        ("outcome", outcome.kind().to_owned()),
        ("files", crate::bdots_desk::compact_count(files as u64)),
        ("restore", format!("{} ms", RESTORE_AFTER_MS)),
        ("wait", format!("{ACTIVATE_WAIT_MS} ms")),
    ]
}

/// The state the card reads.
pub fn state(files: &[String], target: Option<&str>, trusted: bool, typed: bool) -> Value {
    let outcome = outcome(files.len(), target, trusted, typed);
    let refusal = refusal(files.len(), target, trusted);
    json!({
        "files": files.len(),
        "target": target,
        "trusted": trusted,
        "outcome": outcome.kind(),
        "playsSound": outcome.plays_sound(),
        "refusal": refusal,
        "text": crate::bdots_launch_script::drop_text(files),
        "line": target.map_or_else(|| "No session under the pointer".to_owned(), |target| drop_line(target, files.len())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(RESTORE_AFTER_MS, 800);
        assert_eq!(ACTIVATE_WAIT_MS, 250);
        assert!(COPY_FALLBACK.contains("copied"));
        assert_eq!(Outcome::Typed.kind(), "typed");
        assert_eq!(Outcome::Copied.kind(), "copied");
        assert_eq!(Outcome::Nothing.kind(), "nothing");
        assert!(Outcome::Typed.plays_sound());
        assert!(!Outcome::Copied.plays_sound());
        assert!(!Outcome::Nothing.plays_sound());
    }

    #[test]
    fn why_a_drop_is_refused() {
        assert_eq!(refusal(1, Some("session"), true), None);
        // nothing dropped
        assert_eq!(refusal(0, Some("session"), true), Some("no files"));
        // dropped outside a session
        assert_eq!(refusal(1, None, true), Some("no session"));
        // no permission to type into another app
        assert_eq!(refusal(1, Some("session"), false), Some("no accessibility"));
        // the first reason wins
        assert_eq!(refusal(0, None, false), Some("no files"));
    }

    #[test]
    fn what_a_drop_did() {
        assert_eq!(outcome(2, Some("a"), true, true), Outcome::Typed);
        // no permission: the text stays copied
        assert_eq!(outcome(2, Some("a"), false, false), Outcome::Copied);
        // permitted but the keystroke did not land
        assert_eq!(outcome(1, Some("a"), true, false), Outcome::Copied);
        // nothing to send
        assert_eq!(outcome(0, Some("a"), true, true), Outcome::Nothing);
        assert_eq!(outcome(1, None, true, true), Outcome::Nothing);
    }

    #[test]
    fn the_clipboard_comes_back_only_if_untouched() {
        // the paths are still on it: give the old text back
        assert!(may_restore(7, 7));
        // someone copied something else meanwhile: keep theirs
        assert!(!may_restore(8, 7));
        // and then the counter went back down after another clear
        assert!(!may_restore(6, 7));
    }

    #[test]
    fn the_two_waits() {
        assert_eq!(restore_at(1_000), 1_800);
        assert_eq!(restore_at(u64::MAX), u64::MAX);
        assert_eq!(activate_wait(), ACTIVATE_WAIT_MS);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(drop_line("Claude", 1), "1 file → Claude");
        assert_eq!(drop_line("Claude", 3), "3 files → Claude");
        assert_eq!(outcome_line(&Outcome::Typed), "Typed into the session");
        assert_eq!(outcome_line(&Outcome::Copied), COPY_FALLBACK);
        assert_eq!(outcome_line(&Outcome::Nothing), "Nothing to send");
        let files = vec!["/tmp/a b.png".to_owned()];
        let state = state(&files, Some("Claude"), true, true);
        assert_eq!(state["files"], 1);
        assert_eq!(state["outcome"], "typed");
        assert_eq!(state["playsSound"], true);
        assert_eq!(state["refusal"], Value::Null);
        // the paths arrive escaped, as a terminal writes them
        assert_eq!(state["text"], "/tmp/a\\ b.png ");
        assert_eq!(state["line"], "1 file → Claude");
        // no permission
        let refused = state(&files, Some("Claude"), false, false);
        assert_eq!(refused["outcome"], "copied");
        assert_eq!(refused["refusal"], "no accessibility");
        // outside a session
        let nowhere = state(&files, None, true, true);
        assert_eq!(nowhere["line"], "No session under the pointer");
        assert_eq!(summary(&Outcome::Typed, 2).len(), 4);
        assert_eq!(summary(&Outcome::Typed, 2)[1].1, "2");
    }

    #[test]
    fn the_size_of_a_drop() {
        assert!(closes_after_drop(&Outcome::Typed));
        assert!(closes_after_drop(&Outcome::Copied));
        assert!(!closes_after_drop(&Outcome::Nothing));
        // ten files at most, empty paths ignored
        let many: Vec<String> = (0..14).map(|index| format!("/tmp/{index}")).collect();
        assert_eq!(kept_files(&many).len(), MAX_FILES);
        assert!(is_truncated(&many));
        assert!(!is_truncated(&["/a".to_owned(), "/b".to_owned()]));
        // empty paths do not count toward the cut
        let mut with_empty = many[..8].to_vec();
        with_empty.push(String::new());
        assert_eq!(kept_files(&with_empty).len(), 8);
        assert!(!is_truncated(&with_empty));
        // the text comes from the kept paths only
        assert_eq!(paste_text(&["/tmp/a".to_owned()]), "/tmp/a ");
        let many: Vec<String> = (0..14).map(|index| format!("/tmp/{index}")).collect();
        assert!(!paste_text(&many).contains("/tmp/13"));
    }
}
