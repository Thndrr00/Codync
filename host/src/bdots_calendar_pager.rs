#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/calendar/logic.ts` (Apache 2.0): the phone's
//! calendar — the week strip and the month pager around today, the month's grid with its blank cells, what the screen
//! reads as one range, and which items are on now or already over.
//!
//! A week starts on Sunday. The strip holds half a year back and a year ahead; the pager a year back and two ahead.
//! A month's grid has four to six weeks and leaves the cells outside the month blank, as the system's calendar does.
//! A reminder (a moment) is over once its time came; anything else once it ended. Only `botInsights` uses this.
//!
//! `bdots_calendar` owns the civil arithmetic (`days_from_civil`, `civil_from_days`) and the 42-cell booking grid;
//! this pages the calendar the phone shows.

use serde_json::{Value, json};

/// The days a week strip shows: Sunday first.
pub const WEEK_DAYS: usize = 7;

/// The strip's weeks back: half a year.
pub const WEEKS_BACK: usize = 26;

/// The strip's weeks ahead: a year.
pub const WEEKS_AHEAD: usize = 52;

/// The month pager's months back: a year.
pub const MONTHS_BACK: usize = 12;

/// The month pager's months ahead: two years.
pub const MONTHS_AHEAD: usize = 24;

/// How far past the chosen day the screen reads, so an empty day can say what comes next.
pub const NEXT_DAYS: i64 = 31;

/// A local day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    pub y: i64,
    pub m: i64,
    pub d: i64,
}

/// A day's place in the civil calendar.
fn days(day: Day) -> i64 {
    crate::bdots_calendar::days_from_civil(day.y, day.m, day.d)
}

/// A day from its civil place.
fn from_days(days: i64) -> Day {
    let (y, m, d) = crate::bdots_calendar::civil_from_days(days);
    Day { y, m, d }
}

/// A day's weekday, Sunday first (0).
pub fn weekday_index(day: Day) -> usize {
    (days(day) + 4).rem_euclid(7) as usize
}

/// The Sunday of the week `day` falls in.
pub fn week_start(day: Day) -> Day {
    from_days(days(day) - weekday_index(day) as i64)
}

/// The first day of the month `day` falls in.
pub fn month_start(day: Day) -> Day {
    Day { y: day.y, m: day.m, d: 1 }
}

/// `day` moved `n` days.
pub fn add_days(day: Day, n: i64) -> Day {
    from_days(days(day) + n)
}

/// The first day of the month `n` months after `day`'s.
pub fn add_months(day: Day, n: i64) -> Day {
    let total = day.y * 12 + (day.m - 1) + n;
    Day { y: total.div_euclid(12), m: total.rem_euclid(12) + 1, d: 1 }
}

/// Whether two days are the same day.
pub fn same_day(a: Day, b: Day) -> bool {
    a == b
}

/// A day as `YYYY-MM-DD`.
pub fn ymd(day: Day) -> String {
    format!("{:04}-{:02}-{:02}", day.y, day.m, day.d)
}

/// The strip's pages, oldest first: the weeks back, this week, then the weeks ahead.
pub fn strip_weeks(today: Day) -> Vec<Day> {
    let here = week_start(today);
    (0..WEEKS_BACK + 1 + WEEKS_AHEAD)
        .map(|index| add_days(here, (index as i64 - WEEKS_BACK as i64) * WEEK_DAYS as i64))
        .collect()
}

/// The pager's months, oldest first: the months back, this month, then the months ahead.
pub fn pager_months(today: Day) -> Vec<Day> {
    let here = month_start(today);
    (0..MONTHS_BACK + 1 + MONTHS_AHEAD).map(|index| add_months(here, index as i64 - MONTHS_BACK as i64)).collect()
}

/// The seven days of a week, from its Sunday.
pub fn week_days(start: Day) -> Vec<Day> {
    (0..WEEK_DAYS as i64).map(|index| add_days(start, index)).collect()
}

/// A month's grid: its weeks, Sunday first, each seven cells; a cell outside the month is none.
pub fn month_weeks(month: Day) -> Vec<Vec<Option<Day>>> {
    let first = month_start(month);
    let next = add_months(first, 1);
    let mut weeks = Vec::new();
    let mut start = week_start(first);
    while start < next {
        let cells = week_days(start)
            .into_iter()
            .map(|day| if day.y == first.y && day.m == first.m { Some(day) } else { None })
            .collect();
        weeks.push(cells);
        start = add_days(start, WEEK_DAYS as i64);
    }
    weeks
}

/// What the screen reads: the shown month, the chosen day's week, and a month past it, as one range.
pub fn read_range(month: Day, selected: Day) -> (Day, Day) {
    let month_from = month_start(month);
    let week_from = week_start(selected);
    let from = if week_from < month_from { week_from } else { month_from };
    let ends = [add_months(month_from, 1), add_days(week_from, WEEK_DAYS as i64), add_days(selected, NEXT_DAYS)];
    let mut to = ends[0];
    for end in ends {
        if end > to {
            to = end;
        }
    }
    (from, to)
}

/// A `YYYY-MM-DD` back to its day; none when it isn't one.
pub fn day_of_ymd(ymd: &str) -> Option<Day> {
    let bytes = ymd.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let digits = |range: std::ops::Range<usize>| -> Option<i64> {
        let part = ymd.get(range)?;
        if part.chars().all(|ch| ch.is_ascii_digit()) { part.parse().ok() } else { None }
    };
    let y = digits(0..4)?;
    let m = digits(5..7)?;
    let d = digits(8..10)?;
    if !(1..=12).contains(&m) || !(0..=31).contains(&d) {
        return None;
    }
    // A day past the month's end rolls into the next, as the system's calendar does.
    Some(from_days(crate::bdots_calendar::days_from_civil(y, m, 1) + d - 1))
}

/// A reminder (a moment) is over once its time came; anything else once it ended.
pub fn is_over(kind: &str, start: i64, end: i64, now: i64) -> bool {
    if kind == "reminder" { start <= now } else { end <= now }
}

/// On now: started and not ended yet (a reminder is a moment, never on).
pub fn is_on(kind: &str, start: i64, end: i64, now: i64) -> bool {
    kind != "reminder" && start <= now && end > now
}

/// An all-day row of a day (a task due, an all-day event).
pub fn is_all_day(all_day: bool) -> bool {
    all_day
}

/// Whether an event's rule repeats: a frequency other than `once`.
pub fn is_series(freq: Option<&str>) -> bool {
    freq.is_some_and(|freq| freq != "once")
}

/// The people of a list other than me.
pub fn others_in(ids: &[String], me: Option<&str>) -> Vec<String> {
    ids.iter().filter(|id| Some(id.as_str()) != me).cloned().collect()
}

/// The state the card reads.
pub fn view() -> Value {
    let today = Day { y: 2026, m: 12, d: 11 };
    let strip = strip_weeks(today);
    let pager = pager_months(today);
    let weeks = month_weeks(today);
    let (from, to) = read_range(today, today);
    let week: Vec<String> = week_days(week_start(today)).into_iter().map(ymd).collect();
    let parsed = day_of_ymd("2026-02-31");
    let people = vec!["me".to_owned(), "ada".to_owned(), "bo".to_owned()];
    json!({
        "headline": format!("{} weeks · {} months", strip.len(), pager.len()),
        "tone": "accent",
        "icon": "calendar",
        "today": ymd(today),
        "weekday": weekday_index(today),
        "weekStart": ymd(week_start(today)),
        "monthStart": ymd(month_start(today)),
        "nextMonth": ymd(add_months(today, 1)),
        "strip": { "len": strip.len(), "first": ymd(strip[0]), "last": ymd(strip[strip.len() - 1]) },
        "pager": { "len": pager.len(), "now": ymd(pager[MONTHS_BACK]) },
        "week": week,
        "weeks": weeks.iter().map(|cells| json!({
            "cells": cells.iter().map(|day| day.map(ymd)).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "range": { "from": ymd(from), "to": ymd(to) },
        "parsed": parsed.map(ymd),
        "over": is_over("reminder", 60, 60, 60),
        "on": is_on("event", 10, 70, 60),
        "allDay": is_all_day(true),
        "series": is_series(Some("daily")),
        "once": is_series(Some("once")),
        "others": others_in(&people, Some("me")).len(),
        "line": format!("{} · {} weeks", ymd(today), weeks.len()),
        "summary": [
            { "key": "today", "value": ymd(today) },
            { "key": "weeks", "value": weeks.len().to_string() },
            { "key": "strip", "value": strip.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i64, m: i64, d: i64) -> Day {
        Day { y, m, d }
    }

    #[test]
    fn constants() {
        assert_eq!(WEEK_DAYS, 7);
        assert_eq!((WEEKS_BACK, WEEKS_AHEAD), (26, 52));
        assert_eq!((MONTHS_BACK, MONTHS_AHEAD), (12, 24));
        assert_eq!(NEXT_DAYS, 31);
    }

    #[test]
    fn the_weekdays() {
        // 1970's first day was a Thursday
        assert_eq!(weekday_index(day(1970, 1, 1)), 4);
        // a Friday
        assert_eq!(weekday_index(day(2026, 12, 11)), 5);
        // its week starts on the Sunday before
        assert_eq!(week_start(day(2026, 12, 11)), day(2026, 12, 6));
        assert_eq!(week_start(day(2026, 12, 6)), day(2026, 12, 6));
        assert_eq!(ymd(day(2026, 1, 5)), "2026-01-05");
        assert!(same_day(day(2026, 1, 5), day(2026, 1, 5)));
        assert!(!same_day(day(2026, 1, 5), day(2026, 1, 6)));
    }

    #[test]
    fn moving_days_and_months() {
        assert_eq!(add_days(day(2026, 12, 31), 1), day(2027, 1, 1));
        assert_eq!(add_days(day(2026, 3, 1), -1), day(2026, 2, 28));
        assert_eq!(month_start(day(2026, 12, 11)), day(2026, 12, 1));
        assert_eq!(add_months(day(2026, 12, 1), 1), day(2027, 1, 1));
        assert_eq!(add_months(day(2026, 12, 1), 2), day(2027, 2, 1));
        assert_eq!(add_months(day(2026, 1, 1), -1), day(2025, 12, 1));
        assert_eq!(add_months(day(2026, 1, 1), -13), day(2024, 12, 1));
    }

    #[test]
    fn the_strip_and_the_pager() {
        let strip = strip_weeks(day(2026, 12, 11));
        assert_eq!(strip.len(), WEEKS_BACK + 1 + WEEKS_AHEAD);
        assert_eq!(strip[WEEKS_BACK], day(2026, 12, 6));
        assert_eq!(strip[0], add_days(day(2026, 12, 6), -26 * 7));
        // every one is a Sunday
        assert!(strip.iter().all(|week| weekday_index(*week) == 0));
        let pager = pager_months(day(2026, 12, 11));
        assert_eq!(pager.len(), MONTHS_BACK + 1 + MONTHS_AHEAD);
        assert_eq!(pager[MONTHS_BACK], day(2026, 12, 1));
        assert_eq!(pager[0], day(2025, 12, 1));
        assert!(pager.iter().all(|month| month.d == 1));
        let week = week_days(day(2026, 12, 6));
        assert_eq!(week.len(), 7);
        assert_eq!(week[6], day(2026, 12, 12));
    }

    #[test]
    fn a_months_grid() {
        let weeks = month_weeks(day(2026, 12, 11));
        // December 2026 starts on a Tuesday and takes five weeks
        assert_eq!(weeks.len(), 5);
        assert_eq!(weeks[0][2], Some(day(2026, 12, 1)));
        assert_eq!(weeks[0][0], None);
        assert_eq!(weeks[0][6], Some(day(2026, 12, 5)));
        // every row is seven cells, and only its own month shows
        assert!(weeks.iter().all(|row| row.len() == 7));
        assert!(weeks[1].iter().all(|cell| cell.is_some()));
        assert_eq!(weeks[4][6], None);
        // a month of February in a common year, starting on a Sunday, takes four
        let february = month_weeks(day(2026, 2, 10));
        assert_eq!(february.len(), 4);
        assert_eq!(february[0][0], Some(day(2026, 2, 1)));
    }

    #[test]
    fn what_the_screen_reads() {
        // December's grid, the week of the 11th, and a month past it
        let (from, to) = read_range(day(2026, 12, 11), day(2026, 12, 11));
        assert_eq!(from, day(2026, 12, 1));
        assert_eq!(to, day(2027, 1, 11));
        // the week before the month wins when the chosen day is in it
        let (from, _) = read_range(day(2026, 12, 20), day(2026, 12, 2));
        assert_eq!(from, day(2026, 11, 29));
        // and a day early in the month reads its week's end over the next month's start
        let (_, to) = read_range(day(2026, 12, 20), day(2026, 12, 2));
        assert_eq!(to, day(2027, 1, 2));
    }

    #[test]
    fn a_written_day() {
        assert_eq!(day_of_ymd("2026-12-11"), Some(day(2026, 12, 11)));
        // a day past the month's end rolls into the next
        assert_eq!(day_of_ymd("2026-02-31"), Some(day(2026, 3, 3)));
        assert_eq!(day_of_ymd("2026-01-00"), Some(day(2025, 12, 31)));
        // nothing that isn't one
        assert_eq!(day_of_ymd("2026-13-01"), None);
        assert_eq!(day_of_ymd("2026-1-1"), None);
        assert_eq!(day_of_ymd("2026/12/11"), None);
        assert_eq!(day_of_ymd("2026-12-32"), None);
        assert_eq!(day_of_ymd(""), None);
    }

    #[test]
    fn what_is_over_and_what_is_on() {
        // a reminder is a moment
        assert!(is_over("reminder", 60, 60, 60));
        assert!(is_over("reminder", 50, 50, 60));
        assert!(!is_over("reminder", 70, 70, 60));
        // anything else ends
        assert!(is_over("event", 10, 60, 60));
        assert!(!is_over("event", 10, 61, 60));
        assert!(is_on("event", 10, 70, 60));
        assert!(is_on("event", 60, 70, 60));
        assert!(!is_on("event", 61, 70, 60));
        // a reminder is never on
        assert!(!is_on("reminder", 10, 70, 60));
        assert!(is_all_day(true));
        assert!(!is_all_day(false));
    }

    #[test]
    fn the_series_and_the_others() {
        assert!(is_series(Some("daily")));
        assert!(is_series(Some("weekly")));
        assert!(!is_series(Some("once")));
        assert!(!is_series(None));
        let ids = vec!["me".to_owned(), "ada".to_owned(), "bo".to_owned()];
        assert_eq!(others_in(&ids, Some("me")), ["ada", "bo"]);
        assert_eq!(others_in(&ids, None).len(), 3);
        assert!(others_in(&[], Some("me")).is_empty());
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["today"], "2026-12-11");
        assert_eq!(state["weekday"], 5);
        assert_eq!(state["weekStart"], "2026-12-06");
        assert_eq!(state["monthStart"], "2026-12-01");
        assert_eq!(state["nextMonth"], "2027-01-01");
        assert_eq!(state["strip"]["len"], 79);
        assert_eq!(state["pager"]["len"], 37);
        assert_eq!(state["week"].as_array().unwrap().len(), 7);
        assert_eq!(state["weeks"].as_array().unwrap().len(), 5);
        assert_eq!(state["range"]["from"], "2026-12-01");
        assert_eq!(state["range"]["to"], "2027-01-11");
        assert_eq!(state["parsed"], "2026-03-03");
        assert_eq!(state["over"], true);
        assert_eq!(state["on"], true);
        assert_eq!(state["series"], true);
        assert_eq!(state["others"], 2);
        assert_eq!(state["summary"][0]["key"], "today");
    }
}
