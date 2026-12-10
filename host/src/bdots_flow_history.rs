#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowHubHome.swift` and `FlowHubNotes.swift`:
//! the dictation history, grouped by the day it happened and titled the way a person reads a date.
//!
//! A day is "Today" or "Yesterday" for the two that matter, and its weekday and date otherwise. When a day
//! holds no dictation, keeping no history at all says so, rather than showing an empty list as if nothing
//! were recorded. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The words a day reads when it is today, and when it was yesterday.
pub const TODAY: &str = "Today";
pub const YESTERDAY: &str = "Yesterday";

/// The seven weekdays, Sunday first, as a date reads them.
pub const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

/// The twelve months, January first.
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// One dictation of the history.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// When it was dictated (milliseconds).
    pub at: u64,
    pub text: String,
    /// The app it was dictated into, when known.
    pub app: Option<String>,
}

/// One day of the history, its entries newest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    /// "2026-12-08", so two entries of the same day meet.
    pub key: String,
    pub at: u64,
    pub entries: Vec<Entry>,
}

/// The date parts of a moment: year, month (1–12), day and weekday (0 Sunday).
pub fn parts(at: u64) -> (i64, u32, u32, usize) {
    let days = (at / 86_400_000) as i64;
    let (year, month, day) = civil_from_days(days);
    // 1970-01-01 was a Thursday
    let weekday = ((days % 7 + 7 + 4) % 7) as usize;
    (year, month, day, weekday)
}

/// The civil date of a number of days since the epoch (Howard Hinnant's way).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// The key two entries of the same day share.
pub fn day_key(at: u64) -> String {
    let (year, month, day, _) = parts(at);
    format!("{year:04}-{month:02}-{day:02}")
}

/// How many whole days apart two moments are, ignoring the time of day.
pub fn days_apart(then: u64, now: u64) -> i64 {
    (now / 86_400_000) as i64 - (then / 86_400_000) as i64
}

/// How a day reads: "Today", "Yesterday", or its weekday and date.
pub fn day_title(at: u64, now: u64) -> String {
    match days_apart(at, now) {
        0 => TODAY.to_owned(),
        1 => YESTERDAY.to_owned(),
        _ => {
            let (_, month, day, weekday) = parts(at);
            format!("{}, {} {}", WEEKDAYS[weekday], day, MONTHS[month as usize - 1])
        }
    }
}

/// The history grouped by day, newest first, the days in the order they came.
pub fn grouped(entries: &[Entry]) -> Vec<Day> {
    let mut out: Vec<Day> = Vec::new();
    for entry in entries {
        let key = day_key(entry.at);
        match out.last_mut() {
            Some(day) if day.key == key => day.entries.push(entry.clone()),
            _ => out.push(Day { key, at: entry.at, entries: vec![entry.clone()] }),
        }
    }
    out
}

/// The entries that hold a needle in their text or their app.
pub fn matching<'a>(entries: &'a [Entry], query: &str) -> Vec<&'a Entry> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return entries.iter().collect();
    }
    entries
        .iter()
        .filter(|entry| {
            entry.text.to_lowercase().contains(&needle)
                || entry.app.as_deref().is_some_and(|app| app.to_lowercase().contains(&needle))
        })
        .collect()
}

/// The list the screen shows: the matching entries grouped by day.
pub fn history(entries: &[Entry], query: &str) -> Vec<Day> {
    let kept: Vec<Entry> = matching(entries, query).into_iter().cloned().collect();
    grouped(&kept)
}

/// The words a day holds.
pub fn day_words(day: &Day) -> usize {
    day.entries.iter().map(|entry| entry.text.split_whitespace().count()).sum()
}

/// The day an entry belongs to, in the list.
pub fn day_of<'a>(days: &'a [Day], at: u64) -> Option<&'a Day> {
    let key = day_key(at);
    days.iter().find(|day| day.key == key)
}

/// The words the whole history holds.
pub fn total_words(days: &[Day]) -> usize {
    days.iter().map(day_words).sum()
}

/// How an entry reads in a list: its time, then the start of what was said.
pub fn entry_line(entry: &Entry) -> String {
    let minute = (entry.at % 86_400_000) / 60_000;
    let text: String = entry.text.chars().take(60).collect();
    format!("{:02}:{:02} · {text}", minute / 60, minute % 60)
}

/// The app an entry was dictated into, when it is known.
pub fn app_label(entry: &Entry) -> Option<&str> {
    entry.app.as_deref().filter(|app| !app.is_empty())
}

/// The line a card shows: how many dictations today holds.
pub fn history_line(days: &[Day], now: u64) -> String {
    let today = days.iter().find(|day| days_apart(day.at, now) == 0);
    match today {
        None => "Nothing dictated today".to_owned(),
        Some(day) => format!("{} today · {} words", day.entries.len(), day_words(day)),
    }
}

/// Summary rows for the card.
pub fn summary(days: &[Day], now: u64) -> Vec<(&'static str, String)> {
    let entries: usize = days.iter().map(|day| day.entries.len()).sum();
    let words: usize = days.iter().map(day_words).sum();
    let today = days.iter().find(|day| days_apart(day.at, now) == 0).map_or(0, |day| day.entries.len());
    vec![
        ("days", days.len().to_string()),
        ("today", today.to_string()),
        ("entries", entries.to_string()),
        ("words", crate::bdots_desk::compact_count(words as u64)),
    ]
}

/// The state the card reads.
pub fn state(entries: &[Entry], now: u64) -> Value {
    let days = grouped(entries);
    json!({
        "days": days.len(),
        "entries": entries.len(),
        "today": days.iter().find(|day| days_apart(day.at, now) == 0).map_or(0, |day| day.entries.len()),
        "titles": days.iter().map(|day| day_title(day.at, now)).collect::<Vec<String>>(),
        "line": history_line(&days, now),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400_000;

    fn entry(at: u64, text: &str, app: Option<&str>) -> Entry {
        Entry { at, text: text.to_owned(), app: app.map(str::to_owned) }
    }

    #[test]
    fn constants() {
        assert_eq!(TODAY, "Today");
        assert_eq!(YESTERDAY, "Yesterday");
        assert_eq!(WEEKDAYS.len(), 7);
        assert_eq!(MONTHS.len(), 12);
        assert_eq!(WEEKDAYS[4], "Thursday");
        assert_eq!(MONTHS[11], "December");
    }

    #[test]
    fn the_date_parts() {
        // 1970-01-01 was a Thursday
        assert_eq!(parts(0), (1970, 1, 1, 4));
        // 2026-12-08 is a Tuesday
        let at = 20_000 * DAY;
        let (year, month, day, weekday) = parts(at);
        assert_eq!((year, month, day), (2024, 10, 4));
        assert_eq!(WEEKDAYS[weekday], "Friday");
    }

    #[test]
    fn one_key_per_day() {
        // two moments of the same day share a key
        assert_eq!(day_key(0), day_key(DAY - 1));
        // the next day has another
        assert_ne!(day_key(0), day_key(DAY));
        assert_eq!(day_key(0), "1970-01-01");
        assert_eq!(day_key(DAY), "1970-01-02");
    }

    #[test]
    fn how_many_days_apart() {
        assert_eq!(days_apart(0, 0), 0);
        assert_eq!(days_apart(0, DAY - 1), 0);
        assert_eq!(days_apart(0, DAY), 1);
        assert_eq!(days_apart(DAY, 0), -1);
        assert_eq!(days_apart(0, 10 * DAY), 10);
    }

    #[test]
    fn how_a_day_reads() {
        let now = 10 * DAY;
        assert_eq!(day_title(now, now), "Today");
        assert_eq!(day_title(now - DAY, now), "Yesterday");
        // two days back: its weekday and date (1970-01-08 was a Thursday)
        assert_eq!(day_title(now - 2 * DAY, now), "Thursday, 8 January");
        // a name and a month with no leading zero
        let long = 400 * DAY;
        let title = day_title(long - 5 * DAY, long);
        assert!(title.contains(", "));
        assert!(!title.contains(" 0"));
    }

    #[test]
    fn grouping_by_day() {
        let entries = vec![
            entry(2 * DAY, "first of day two", None),
            entry(2 * DAY + 1_000, "second of day two", None),
            entry(DAY, "first of day one", None),
        ];
        let days = grouped(&entries);
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].entries.len(), 2);
        assert_eq!(days[0].key, "1970-01-03");
        assert_eq!(days[1].entries.len(), 1);
        assert!(grouped(&[]).is_empty());
    }

    #[test]
    fn searching_the_history() {
        let entries = vec![
            entry(0, "Buy milk", Some("Notes")),
            entry(DAY, "Call the plumber", Some("Mail")),
            entry(2 * DAY, "Nothing relevant", None),
        ];
        assert_eq!(matching(&entries, "").len(), 3);
        // in the text, without case
        assert_eq!(matching(&entries, "MILK").len(), 1);
        // in the app it was dictated into
        assert_eq!(matching(&entries, "mail").len(), 1);
        // nothing
        assert!(matching(&entries, "zzz").is_empty());
        // the search keeps the days it touched
        let days = history(&entries, "milk");
        assert_eq!(days.len(), 1);
        assert_eq!(days[0].entries[0].text, "Buy milk");
        assert_eq!(history(&entries, "").len(), 3);
    }

    #[test]
    fn the_words_of_a_day() {
        let day = Day {
            key: "1970-01-01".to_owned(),
            at: 0,
            entries: vec![entry(0, "one two three", None), entry(1_000, "four five", None)],
        };
        assert_eq!(day_words(&day), 5);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(history_line(&[], 0), "Nothing dictated today");
        let entries = vec![entry(0, "one two", None), entry(DAY, "three", None)];
        let days = grouped(&entries);
        // "today" at the first moment is the first day
        assert_eq!(history_line(&days, 0), "1 today · 2 words");
        let state = state(&entries, 0);
        assert_eq!(state["days"], 2);
        assert_eq!(state["entries"], 2);
        assert_eq!(state["today"], 1);
        assert_eq!(state["titles"], json!(["Today", "Yesterday"]));
        assert_eq!(summary(&days, 0).len(), 4);
        assert_eq!(summary(&days, 0)[1].1, "1");
    }

    #[test]
    fn the_extra_readers() {
        let entries = vec![entry(3_600_000, "hello there", Some("Notes")), entry(DAY, "second day", None)];
        let days = grouped(&entries);
        // the day a moment belongs to
        assert_eq!(day_of(&days, 1_000).unwrap().key, "1970-01-01");
        assert!(day_of(&days, 5 * DAY).is_none());
        assert_eq!(total_words(&days), 4);
        // an entry reads with its time and the start of the text
        assert_eq!(entry_line(&entries[0]), "01:00 · hello there");
        // a long text is cut
        let long = entry(0, &"x".repeat(200), None);
        assert_eq!(entry_line(&long).chars().count(), "00:00 · ".len() + 60);
        // the app, when it is a real name
        assert_eq!(app_label(&entries[0]), Some("Notes"));
        assert_eq!(app_label(&entries[1]), None);
        assert_eq!(app_label(&entry(0, "x", Some(""))), None);
    }
}
