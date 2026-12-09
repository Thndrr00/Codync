#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FileDropView.swift`: a dropped file is copied
//! into an inbox, and the inbox is swept so copies do not pile up forever.
//!
//! Two rules matter. The sweep keeps a file seven days and looks at hidden files too, because a dropped
//! `.env` is exactly the copy that must not stay. And a copy ages from when it landed in the inbox, not
//! from the original's own date: an old file would otherwise be swept the moment it arrived.
//!
//! `bdots_files` names the copy without overwriting an earlier one. Only `botInsights` uses this.

use serde_json::{Value, json};

/// A dropped copy is kept this long before the sweep removes it.
pub const KEEP_DAYS: u64 = 7;

/// The same, in milliseconds.
pub const KEEP_MS: u64 = KEEP_DAYS * 24 * 60 * 60 * 1_000;

/// The folder a dropped file is copied into, under the support folder.
pub const INBOX: &str = "inbox";

/// How long a drop's animation runs, in milliseconds.
pub const DROP_ANIMATION_MS: u64 = 2_400;

/// The time before the progress bar starts, and after it ends, in milliseconds (from the canvas).
pub const PRE_PROGRESS_MS: u64 = 1_300;
pub const GROW_BACK_MS: u64 = 700;

/// One entry of the inbox, as the sweep sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    /// When it last changed on disk (ms).
    pub modified: u64,
}

impl Entry {
    /// An entry with a name and when it was written.
    pub fn new(name: &str, modified: u64) -> Self {
        Entry { name: name.to_owned(), modified }
    }
}

/// Whether an entry is old enough for the sweep to remove.
pub fn is_stale(entry: &Entry, now: u64) -> bool {
    now.saturating_sub(entry.modified) > KEEP_MS
}

/// Whether a name belongs to a hidden file.
pub fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

/// The entries the sweep removes, in the order they came. Hidden files are swept like any other: they are
/// kept seven days and then gone.
pub fn swept(entries: &[Entry], now: u64) -> Vec<&Entry> {
    entries.iter().filter(|entry| is_stale(entry, now)).collect()
}

/// The entries the sweep keeps.
pub fn kept(entries: &[Entry], now: u64) -> Vec<&Entry> {
    entries.iter().filter(|entry| !is_stale(entry, now)).collect()
}

/// The age the copy is stamped with when it lands: now, not the original's own date. Without this an old
/// file would be swept at once.
pub fn landed_stamp(now: u64) -> u64 {
    now
}

/// Whether a copy may be skipped: the file already lives in the inbox, so it is used where it is.
pub fn is_already_in_inbox(source: &str, inbox_file: &str) -> bool {
    source == inbox_file
}

/// Whether a copy that failed leaves the drop pointing at the original.
pub fn keeps_original(copied: bool) -> bool {
    !copied
}

/// When the progress bar starts and ends, from the moment of the drop.
pub fn progress_start(dropped_at: u64) -> u64 {
    dropped_at.saturating_add(PRE_PROGRESS_MS)
}

/// When the mascot has grown back, ready to choose a place.
pub fn grow_back_at(dropped_at: u64) -> u64 {
    dropped_at.saturating_add(DROP_ANIMATION_MS + GROW_BACK_MS)
}

/// The line a card shows: how many copies the sweep would remove and how many stay.
pub fn sweep_line(entries: &[Entry], now: u64) -> String {
    let going = swept(entries, now).len();
    let stays = entries.len() - going;
    if entries.is_empty() {
        return "Inbox is empty".to_owned();
    }
    format!("{going} to remove · {stays} kept ({KEEP_DAYS} days)")
}

/// Summary rows for the card.
pub fn summary(entries: &[Entry], now: u64) -> Vec<(&'static str, String)> {
    vec![
        ("kept", kept(entries, now).len().to_string()),
        ("removing", swept(entries, now).len().to_string()),
        ("keep", format!("{KEEP_DAYS} days")),
        (
            "hidden",
            crate::bdots_desk::compact_count(entries.iter().filter(|entry| is_hidden(&entry.name)).count() as u64),
        ),
    ]
}

/// The state the card reads.
pub fn state(entries: &[Entry], now: u64) -> Value {
    json!({
        "entries": entries.len(),
        "kept": kept(entries, now).len(),
        "removing": swept(entries, now).len(),
        "hidden": entries.iter().filter(|entry| is_hidden(&entry.name)).count(),
        "keepMs": KEEP_MS,
        "animationMs": DROP_ANIMATION_MS,
        "line": sweep_line(entries, now),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 24 * 60 * 60 * 1_000;

    #[test]
    fn constants() {
        assert_eq!(KEEP_DAYS, 7);
        assert_eq!(KEEP_MS, 7 * DAY);
        assert_eq!(INBOX, "inbox");
        assert_eq!(DROP_ANIMATION_MS, 2_400);
        assert_eq!(PRE_PROGRESS_MS, 1_300);
        assert_eq!(GROW_BACK_MS, 700);
    }

    #[test]
    fn seven_days_and_no_more() {
        let entry = Entry::new("notes.txt", 0);
        assert!(!is_stale(&entry, KEEP_MS));
        assert!(is_stale(&entry, KEEP_MS + 1));
        // a file from the future is never stale
        assert!(!is_stale(&Entry::new("x", DAY * 100), 0));
    }

    #[test]
    fn hidden_files_are_swept_too() {
        assert!(is_hidden(".env"));
        assert!(is_hidden(".gitignore"));
        assert!(!is_hidden("env.txt"));
        // a hidden file old enough goes with the rest: a dropped .env must not stay
        let entries = vec![Entry::new(".env", 0), Entry::new("notes.txt", 0)];
        assert_eq!(swept(&entries, KEEP_MS + 1).len(), 2);
    }

    #[test]
    fn what_the_sweep_removes() {
        let entries = vec![Entry::new("old.txt", 0), Entry::new("fresh.txt", KEEP_MS), Entry::new("older.png", 0)];
        let going = swept(&entries, KEEP_MS + 1);
        assert_eq!(going.len(), 2);
        assert_eq!(going[0].name, "old.txt");
        assert_eq!(going[1].name, "older.png");
        // the fresh one stays
        let staying = kept(&entries, KEEP_MS + 1);
        assert_eq!(staying.len(), 1);
        assert_eq!(staying[0].name, "fresh.txt");
        // nothing is old yet
        assert!(swept(&entries, KEEP_MS).is_empty());
        assert_eq!(kept(&entries, KEEP_MS).len(), 3);
    }

    #[test]
    fn a_copy_ages_from_when_it_landed() {
        // the stamp is now, not the original's date: an old file is not swept at once
        let now = DAY * 100;
        let stamp = landed_stamp(now);
        let entry = Entry::new("old-but-just-dropped.txt", stamp);
        assert!(!is_stale(&entry, now));
        assert!(!is_stale(&entry, now + KEEP_MS));
    }

    #[test]
    fn a_file_already_in_the_inbox_is_used_where_it_is() {
        assert!(is_already_in_inbox("/inbox/a.txt", "/inbox/a.txt"));
        assert!(!is_already_in_inbox("/tmp/a.txt", "/inbox/a.txt"));
        // a failed copy leaves the drop on the original
        assert!(keeps_original(false));
        assert!(!keeps_original(true));
    }

    #[test]
    fn the_drop_timeline() {
        assert_eq!(progress_start(0), PRE_PROGRESS_MS);
        assert_eq!(grow_back_at(0), DROP_ANIMATION_MS + GROW_BACK_MS);
        // the bar starts before the animation ends, and the mascot grows back after it
        assert!(progress_start(0) < grow_back_at(0));
        assert_eq!(progress_start(u64::MAX), u64::MAX);
    }

    #[test]
    fn words_and_state() {
        let entries = vec![Entry::new("a.txt", 0), Entry::new(".env", 0), Entry::new("b.txt", KEEP_MS)];
        assert_eq!(sweep_line(&entries, KEEP_MS + 1), "2 to remove · 1 kept (7 days)");
        assert_eq!(sweep_line(&[], 0), "Inbox is empty");
        let state = state(&entries, KEEP_MS + 1);
        assert_eq!(state["entries"], 3);
        assert_eq!(state["kept"], 1);
        assert_eq!(state["removing"], 2);
        assert_eq!(state["hidden"], 1);
        assert_eq!(state["line"], "2 to remove · 1 kept (7 days)");
        assert_eq!(summary(&entries, KEEP_MS + 1).len(), 4);
        assert_eq!(summary(&entries, KEEP_MS + 1)[1].1, "2");
    }
}
