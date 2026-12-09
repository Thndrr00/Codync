#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/Phone/TurnArchive.swift`: the turns a phone saw
//! before the latest one — four per session — and today's tally, built as the turns arrive.
//!
//! A new turn pushes the previous one into the past, but only if it had something to say. The tally counts
//! each finished turn once, by its own key, and starts again at midnight, so a turn that arrives twice
//! (the same turn updated) never counts twice. Only `botInsights` uses this.

use serde_json::{Value, json};

/// How many past turns a session keeps.
pub const KEPT_PER_SESSION: usize = 4;

/// One file a turn touched.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct FileChange {
    pub path: String,
    pub added: u64,
    pub removed: u64,
}

/// One turn of a session.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Turn {
    pub pill_id: String,
    /// Seconds since the epoch.
    pub started_at: u64,
    /// When it finished, when it did.
    pub ended_at: Option<u64>,
    pub prompt: String,
    pub actions: Vec<String>,
    pub files: Vec<FileChange>,
}

impl Turn {
    /// A turn that just started.
    pub fn new(pill_id: &str, started_at: u64) -> Self {
        Turn { pill_id: pill_id.to_owned(), started_at, ..Turn::default() }
    }

    /// The key the tally counts it by: the pill and the second it started.
    pub fn key(&self) -> String {
        format!("{}|{}", self.pill_id, self.started_at)
    }

    /// Whether the turn had anything to say (a prompt or an action).
    pub fn has_content(&self) -> bool {
        !(self.prompt.is_empty() && self.actions.is_empty())
    }
}

/// Today's tally: turns, files, lines added and removed, and the turns already counted.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Tally {
    /// The day it belongs to (milliseconds since the epoch, at midnight).
    pub day: u64,
    pub turns: u64,
    pub files: u64,
    pub added: u64,
    pub removed: u64,
    /// The keys of the turns counted, so none counts twice.
    pub counted: Vec<String>,
}

impl Tally {
    /// Whether nothing happened today.
    pub fn is_empty(&self) -> bool {
        self.turns == 0
    }
}

/// The archive: the past turns of each session and today's tally.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Archive {
    /// Session → its past turns, newest first.
    pub past: Vec<(String, Vec<Turn>)>,
    pub today: Tally,
}

impl Archive {
    /// An archive with nothing in it.
    pub fn new() -> Self {
        Self::default()
    }

    /// The past turns of a session.
    pub fn of(&self, pill_id: &str) -> Vec<Turn> {
        self.past.iter().find(|(id, _)| id == pill_id).map(|(_, turns)| turns.clone()).unwrap_or_default()
    }

    /// A new version of a session's latest turn arrived: the previous one joins the past if it had
    /// something to say, and the new one is counted.
    pub fn update(&mut self, old: Option<&Turn>, new: &Turn, now: u64) {
        if let Some(old) = old {
            if old.started_at != new.started_at && old.has_content() {
                let mut list = self.of(&old.pill_id);
                list.retain(|turn| turn.started_at != old.started_at);
                list.insert(0, old.clone());
                list.truncate(KEPT_PER_SESSION);
                match self.past.iter_mut().find(|(id, _)| *id == old.pill_id) {
                    Some((_, turns)) => *turns = list,
                    None => self.past.push((old.pill_id.clone(), list)),
                }
            }
        }
        self.count(new, now);
    }

    /// Adds a finished turn to today's tally, once. A turn that did not finish today does not count.
    pub fn count(&mut self, turn: &Turn, now: u64) {
        let today = midnights(now);
        if self.today.day != today {
            self.today = Tally { day: today, ..Tally::default() };
        }
        let Some(ended) = turn.ended_at else {
            return;
        };
        if ended < today / 1_000 {
            return;
        }
        let key = turn.key();
        if self.today.counted.contains(&key) {
            return;
        }
        self.today.counted.push(key);
        self.today.turns += 1;
        // a file counted once even when two changes name it
        let mut paths: Vec<&str> = Vec::new();
        for file in &turn.files {
            if !paths.contains(&file.path.as_str()) {
                paths.push(&file.path);
            }
        }
        self.today.files += paths.len() as u64;
        self.today.added += turn.files.iter().map(|file| file.added).sum::<u64>();
        self.today.removed += turn.files.iter().map(|file| file.removed).sum::<u64>();
    }

    /// Today's tally, or an empty one after midnight.
    pub fn current_tally(&self, now: u64) -> Tally {
        if self.today.day == midnights(now) { self.today.clone() } else { Tally::default() }
    }
}

/// The midnight before a moment, in milliseconds. Days are counted in whole days since the epoch.
pub fn midnights(now: u64) -> u64 {
    let day = now / 86_400_000;
    day * 86_400_000
}

/// How long a day is in milliseconds, the unit the tally weighs a turn against.
pub const DAY_MS: u64 = 86_400_000;

/// The page a tally's turns are counted under, for the card's own reference.
pub const TALLY_PAGE: &str = "today";

/// Whether a turn finished inside a day.
pub fn finished_in(turn: &Turn, day_ms: u64) -> bool {
    turn.ended_at.is_some_and(|ended| ended >= day_ms / 1_000 && ended < (day_ms + DAY_MS) / 1_000)
}

/// The lines added and removed, as "12 + 3 −".
pub fn lines_label(added: u64, removed: u64) -> String {
    format!("+{added} −{removed}")
}

/// The line a card shows for today: turns, files and lines.
pub fn tally_line(tally: &Tally) -> String {
    if tally.is_empty() {
        return "Nothing today".to_owned();
    }
    format!("{} turns · {} files · {}", tally.turns, tally.files, lines_label(tally.added, tally.removed))
}

/// Summary rows for the card.
pub fn summary(archive: &Archive, now: u64) -> Vec<(&'static str, String)> {
    let tally = archive.current_tally(now);
    let sessions = archive.past.iter().filter(|(_, turns)| !turns.is_empty()).count();
    vec![
        ("turns", tally.turns.to_string()),
        ("files", tally.files.to_string()),
        ("sessions", sessions.to_string()),
        ("kept", KEPT_PER_SESSION.to_string()),
    ]
}

/// The state the card reads.
pub fn state(archive: &Archive, now: u64) -> Value {
    let tally = archive.current_tally(now);
    json!({
        "turns": tally.turns,
        "files": tally.files,
        "added": tally.added,
        "removed": tally.removed,
        "sessions": archive.past.iter().filter(|(_, turns)| !turns.is_empty()).count(),
        "kept": KEPT_PER_SESSION,
        "line": tally_line(&tally),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400_000;

    fn finished(pill: &str, started: u64, ended: u64, files: Vec<FileChange>) -> Turn {
        Turn {
            pill_id: pill.to_owned(),
            started_at: started,
            ended_at: Some(ended),
            prompt: "do it".to_owned(),
            actions: Vec::new(),
            files,
        }
    }

    fn change(path: &str, added: u64, removed: u64) -> FileChange {
        FileChange { path: path.to_owned(), added, removed }
    }

    #[test]
    fn constants() {
        assert_eq!(KEPT_PER_SESSION, 4);
        assert_eq!(Archive::default(), Archive::new());
        assert_eq!(Tally::default().day, 0);
        assert!(Tally::default().is_empty());
    }

    #[test]
    fn the_midnight_before() {
        assert_eq!(midnights(0), 0);
        assert_eq!(midnights(DAY - 1), 0);
        assert_eq!(midnights(DAY), DAY);
        assert_eq!(midnights(DAY + 5_000), DAY);
    }

    #[test]
    fn a_turn_has_something_to_say() {
        assert!(!Turn::new("p", 1).has_content());
        let mut turn = Turn::new("p", 1);
        turn.prompt = "do it".to_owned();
        assert!(turn.has_content());
        let mut acted = Turn::new("p", 1);
        acted.actions.push("edit".to_owned());
        assert!(acted.has_content());
        assert_eq!(Turn::new("p", 7).key(), "p|7");
    }

    #[test]
    fn a_new_turn_pushes_the_previous_into_the_past() {
        let mut archive = Archive::new();
        let first = finished("p", 1_000, 2_000, vec![]);
        archive.update(None, &first, 2_000);
        // nothing past yet: the first turn is the latest
        assert!(archive.of("p").is_empty());
        // a new turn arrives with a different start
        let second = finished("p", 5_000, 6_000, vec![]);
        archive.update(Some(&first), &second, 6_000);
        let past = archive.of("p");
        assert_eq!(past.len(), 1);
        assert_eq!(past[0].started_at, 1_000);
        // the same turn updated keeps nothing
        let same = Turn { ended_at: Some(3_000), ..first.clone() };
        archive.update(Some(&first), &same, 3_000);
        assert_eq!(archive.of("p").len(), 1);
    }

    #[test]
    fn an_empty_turn_is_not_kept() {
        let mut archive = Archive::new();
        let bare = Turn { ended_at: Some(2_000), ..Turn::new("p", 1_000) };
        let next = Turn { ended_at: Some(6_000), prompt: "go".to_owned(), ..Turn::new("p", 5_000) };
        archive.update(Some(&bare), &next, 6_000);
        assert!(archive.of("p").is_empty());
    }

    #[test]
    fn only_four_past_turns_are_kept() {
        let mut archive = Archive::new();
        let mut previous = finished("p", 1_000, 2_000, vec![]);
        archive.update(None, &previous, 2_000);
        for step in 1..=6u64 {
            let next = finished("p", step * 10_000, step * 10_000 + 1_000, vec![]);
            archive.update(Some(&previous), &next, step * 10_000 + 1_000);
            previous = next;
        }
        let past = archive.of("p");
        assert_eq!(past.len(), KEPT_PER_SESSION);
        // newest first
        assert_eq!(past[0].started_at, 50_000);
        assert_eq!(past[3].started_at, 20_000);
    }

    #[test]
    fn today_counts_each_turn_once() {
        let mut archive = Archive::new();
        let turn = finished("p", 1_000, 2_000, vec![change("a.rs", 10, 2), change("b.rs", 5, 1)]);
        archive.count(&turn, 3_000);
        assert_eq!(archive.today.turns, 1);
        assert_eq!(archive.today.files, 2);
        assert_eq!(archive.today.added, 15);
        assert_eq!(archive.today.removed, 3);
        // the same turn again changes nothing
        archive.count(&turn, 4_000);
        assert_eq!(archive.today.turns, 1);
        assert_eq!(archive.today.added, 15);
    }

    #[test]
    fn a_file_is_counted_once_within_a_turn() {
        let mut archive = Archive::new();
        // the same path twice, as two changes of one file
        let turn = finished("p", 1_000, 2_000, vec![change("a.rs", 1, 0), change("a.rs", 2, 0)]);
        archive.count(&turn, 2_000);
        assert_eq!(archive.today.files, 1);
        // both line counts still add up
        assert_eq!(archive.today.added, 3);
    }

    #[test]
    fn a_turn_that_did_not_finish_today_does_not_count() {
        let mut archive = Archive::new();
        let now = 2 * DAY;
        // still running
        let running = Turn { ended_at: None, prompt: "x".to_owned(), ..Turn::new("p", now - 1_000) };
        archive.count(&running, now);
        assert_eq!(archive.today.turns, 0);
        // finished yesterday
        let old = finished("p", DAY, DAY + 1_000, vec![]);
        archive.count(&old, now);
        assert_eq!(archive.today.turns, 0);
        // finished today
        let today = finished("p", now - 1_000, now - 500, vec![]);
        archive.count(&today, now);
        assert_eq!(archive.today.turns, 1);
    }

    #[test]
    fn the_tally_starts_again_after_midnight() {
        let mut archive = Archive::new();
        let turn = finished("p", 1_000, 2_000, vec![change("a.rs", 1, 0)]);
        archive.count(&turn, 3_000);
        assert_eq!(archive.today.turns, 1);
        // the same day still shows it
        assert_eq!(archive.current_tally(DAY - 1).turns, 1);
        // after midnight the tally is empty, even though the file still holds it
        let after = archive.current_tally(DAY + 1_000);
        assert!(after.is_empty());
    }

    #[test]
    fn words_and_state() {
        assert_eq!(lines_label(12, 3), "+12 −3");
        assert_eq!(tally_line(&Tally::default()), "Nothing today");
        let mut archive = Archive::new();
        let turn = finished("p", 1_000, 2_000, vec![change("a.rs", 10, 2)]);
        archive.count(&turn, 2_000);
        assert_eq!(tally_line(&archive.today), "1 turns · 1 files · +10 −2");
        let state = state(&archive, 2_000);
        assert_eq!(state["turns"], 1);
        assert_eq!(state["files"], 1);
        assert_eq!(state["added"], 10);
        assert_eq!(state["removed"], 2);
        assert_eq!(state["kept"], KEPT_PER_SESSION);
        assert_eq!(summary(&archive, 2_000).len(), 4);
        assert_eq!(summary(&archive, 2_000)[2].1, "0");
    }

    #[test]
    fn a_turn_inside_a_day() {
        assert_eq!(DAY_MS, 86_400_000);
        assert_eq!(TALLY_PAGE, "today");
        // finished today: a second past the first midnight, a second before the next
        let morning = finished("p", 1_000, 3_600, vec![]);
        assert!(finished_in(&morning, 0));
        // the same turn is yesterday once the day has passed
        assert!(!finished_in(&morning, DAY_MS));
        // still running
        let running = Turn { ended_at: None, ..morning.clone() };
        assert!(!finished_in(&running, 0));
        // the last second of the day still belongs to it
        let late = finished("p", 86_000, 86_399, vec![]);
        assert!(finished_in(&late, 0));
        // the first second of the next day does not
        let next = finished("p", 86_400, 86_400, vec![]);
        assert!(!finished_in(&next, 0));
        assert!(finished_in(&next, DAY_MS));
    }
}
