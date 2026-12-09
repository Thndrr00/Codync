#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/GitHubActivity.swift`: the contribution
//! calendar of a GitHub profile — the days GitHub sends with their own year-long quartile levels, and the
//! levels regraded against the busiest of the last days shown, so a quiet week still reads.
//!
//! `bdots_github` only checks the shape of the payload; this reads it. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The four levels above none.
pub const LEVELS: usize = 4;

/// The names GitHub sends for each level, in order.
pub const LEVEL_NAMES: [&str; 5] = ["NONE", "FIRST_QUARTILE", "SECOND_QUARTILE", "THIRD_QUARTILE", "FOURTH_QUARTILE"];

/// A month of days, the window most cards show.
pub const MONTH_DAYS: usize = 30;

/// A year of weeks.
pub const YEAR_WEEKS: usize = 53;

/// One day of the calendar.
#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    /// "YYYY-MM-DD".
    pub date: String,
    pub count: u64,
    /// 0 to 4: GitHub's own level, or one regraded against the busiest day shown.
    pub level: u8,
    /// 0 is Sunday.
    pub weekday: u8,
}

/// A fetched calendar.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Calendar {
    pub total: u64,
    /// Oldest first; the last week may still be in progress.
    pub weeks: Vec<Vec<Day>>,
}

/// The level GitHub's name stands for.
pub fn level_of(name: &str) -> u8 {
    LEVEL_NAMES.iter().position(|known| *known == name).map_or(0, |index| index as u8)
}

/// How a level reads: "none", "light"… "heavy".
pub fn level_label(level: u8) -> &'static str {
    match level.min(LEVELS as u8) {
        1 => "light",
        2 => "medium",
        3 => "busy",
        4 => "heavy",
        _ => "none",
    }
}

/// Reads the GraphQL answer. Nothing comes back when any part of the shape is missing, so a broken
/// answer never reaches the card as an empty calendar.
pub fn parse(data: &Value) -> Option<Calendar> {
    let root = data.get("data")?;
    let collection = root.get("viewer")?.get("contributionsCollection")?;
    let calendar = collection.get("contributionCalendar")?;
    let total = calendar.get("totalContributions")?.as_u64()?;
    let weeks_raw = calendar.get("weeks")?.as_array()?;
    let mut weeks = Vec::new();
    for week_raw in weeks_raw {
        let Some(days_raw) = week_raw.get("contributionDays").and_then(Value::as_array) else {
            continue;
        };
        let mut days = Vec::new();
        for day_raw in days_raw {
            let (Some(date), Some(count), Some(level), Some(weekday)) = (
                day_raw.get("date").and_then(Value::as_str),
                day_raw.get("contributionCount").and_then(Value::as_u64),
                day_raw.get("contributionLevel").and_then(Value::as_str),
                day_raw.get("weekday").and_then(Value::as_u64),
            ) else {
                continue;
            };
            days.push(Day { date: date.to_owned(), count, level: level_of(level), weekday: weekday as u8 });
        }
        if !days.is_empty() {
            weeks.push(days);
        }
    }
    Some(Calendar { total, weeks })
}

/// The last `n` weeks, oldest first.
pub fn last_weeks(calendar: &Calendar, n: usize) -> Vec<Vec<Day>> {
    if n == 0 {
        return Vec::new();
    }
    let start = calendar.weeks.len().saturating_sub(n);
    calendar.weeks[start..].to_vec()
}

/// The last `n` days, oldest first, each level regraded against the busiest of those days: GitHub's own
/// levels are year quartiles, so a quiet stretch would show as empty.
pub fn last_days(calendar: &Calendar, n: usize) -> Vec<Day> {
    if n == 0 {
        return Vec::new();
    }
    let mut all: Vec<Day> = calendar.weeks.iter().flatten().cloned().collect();
    let start = all.len().saturating_sub(n);
    let mut days = all.split_off(start);
    let busiest = days.iter().map(|day| day.count).max().unwrap_or(0);
    for day in &mut days {
        day.level = grade(day.count, busiest);
    }
    days
}

/// A day's level against the busiest day shown: 0 for nothing, else 1 to 4, rounding up.
pub fn grade(count: u64, busiest: u64) -> u8 {
    if count == 0 || busiest == 0 {
        return 0;
    }
    let scaled = (4 * count).div_ceil(busiest);
    scaled.min(LEVELS as u64) as u8
}

/// The busiest day of a stretch, and how many contributions it had.
pub fn busiest(days: &[Day]) -> Option<(&Day, u64)> {
    let day = days.iter().max_by_key(|day| day.count)?;
    Some((day, day.count))
}

/// How many days in a stretch had any contribution.
pub fn active_days(days: &[Day]) -> usize {
    days.iter().filter(|day| day.count > 0).count()
}

/// A profile's strongest reading: how many of the days shown were active, in a word.
pub fn streak_label(days: &[Day]) -> String {
    let active = active_days(days);
    if days.is_empty() {
        return "no days".to_owned();
    }
    format!("{active} of {} days active", days.len())
}

/// The days of a week of the calendar, oldest first.
pub fn week_at(calendar: &Calendar, index: usize) -> Option<&Vec<Day>> {
    calendar.weeks.get(index)
}

/// How many contributions the whole calendar holds, counted day by day (the payload's own total can lag).
pub fn counted_total(calendar: &Calendar) -> u64 {
    calendar.weeks.iter().flatten().map(|day| day.count).sum()
}

/// The days nobody contributed on.
pub fn quiet_days(days: &[Day]) -> usize {
    days.iter().filter(|day| day.count == 0).count()
}

/// The longest run of active days in a stretch, in days.
pub fn longest_run(days: &[Day]) -> usize {
    let mut best = 0;
    let mut current = 0;
    for day in days {
        if day.count > 0 {
            current += 1;
            best = best.max(current);
        } else {
            current = 0;
        }
    }
    best
}

/// The line a card shows: the year's total and the busiest day of the stretch.
pub fn activity_line(calendar: &Calendar, days: &[Day]) -> String {
    match busiest(days) {
        None => format!("{} contributions", calendar.total),
        Some((day, count)) => format!("{} contributions · busiest {} ({})", calendar.total, day.date, count),
    }
}

/// Summary rows for the card.
pub fn summary(calendar: &Calendar, days: &[Day]) -> Vec<(&'static str, String)> {
    vec![
        ("total", crate::bdots_desk::compact_count(calendar.total)),
        ("weeks", calendar.weeks.len().to_string()),
        ("active", active_days(days).to_string()),
        ("days", days.len().to_string()),
    ]
}

/// The state the card reads.
pub fn state(calendar: &Calendar, n: usize) -> Value {
    let days = last_days(calendar, n);
    let busiest_day = busiest(&days);
    json!({
        "total": calendar.total,
        "weeks": calendar.weeks.len(),
        "days": days.len(),
        "active": active_days(&days),
        "quiet": quiet_days(&days),
        "longestRun": longest_run(&days),
        "counted": counted_total(calendar),
        "busiest": busiest_day.map(|(day, count)| json!({ "date": day.date, "count": count })),
        "streak": streak_label(&days),
        "levels": days.iter().map(|day| day.level).collect::<Vec<u8>>(),
        "line": activity_line(calendar, &days),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(date: &str, count: u64, level: u8, weekday: u8) -> Day {
        Day { date: date.to_owned(), count, level, weekday }
    }

    fn payload() -> Value {
        json!({
            "data": { "viewer": { "contributionsCollection": { "contributionCalendar": {
                "totalContributions": 42,
                "weeks": [
                    { "contributionDays": [
                        { "date": "2026-11-30", "contributionCount": 0, "contributionLevel": "NONE", "weekday": 0 },
                        { "date": "2026-12-01", "contributionCount": 3, "contributionLevel": "SECOND_QUARTILE", "weekday": 1 }
                    ] },
                    { "contributionDays": [
                        { "date": "2026-12-07", "contributionCount": 9, "contributionLevel": "FOURTH_QUARTILE", "weekday": 0 },
                        { "date": "2026-12-08", "contributionCount": 1, "contributionLevel": "FIRST_QUARTILE", "weekday": 1 }
                    ] }
                ]
            } } } }
        })
    }

    #[test]
    fn constants() {
        assert_eq!(LEVELS, 4);
        assert_eq!(LEVEL_NAMES.len(), 5);
        assert_eq!(MONTH_DAYS, 30);
        assert_eq!(YEAR_WEEKS, 53);
        assert_eq!(level_of("FIRST_QUARTILE"), 1);
        assert_eq!(level_of("FOURTH_QUARTILE"), 4);
        assert_eq!(level_of("NONE"), 0);
        assert_eq!(level_of("something"), 0);
    }

    #[test]
    fn reading_the_calendar() {
        let calendar = parse(&payload()).unwrap();
        assert_eq!(calendar.total, 42);
        assert_eq!(calendar.weeks.len(), 2);
        let first = &calendar.weeks[0][1];
        assert_eq!(first.date, "2026-12-01");
        assert_eq!(first.count, 3);
        assert_eq!(first.level, 2);
        assert_eq!(first.weekday, 1);
        assert_eq!(calendar.weeks[1][0].level, 4);
    }

    #[test]
    fn a_broken_answer_reads_as_nothing() {
        assert!(parse(&json!({})).is_none());
        assert!(parse(&json!({ "data": {} })).is_none());
        // a missing total
        let mut broken = payload();
        broken["data"]["viewer"]["contributionsCollection"]["contributionCalendar"]
            .as_object_mut()
            .unwrap()
            .remove("totalContributions");
        assert!(parse(&broken).is_none());
        // weeks that are not a list
        let mut broken = payload();
        broken["data"]["viewer"]["contributionsCollection"]["contributionCalendar"]["weeks"] = json!("no");
        assert!(parse(&broken).is_none());
    }

    #[test]
    fn a_day_missing_a_field_is_skipped_not_fatal() {
        let mut data = payload();
        data["data"]["viewer"]["contributionsCollection"]["contributionCalendar"]["weeks"][1]["contributionDays"][1]
            .as_object_mut()
            .unwrap()
            .remove("weekday");
        let calendar = parse(&data).unwrap();
        assert_eq!(calendar.weeks[1].len(), 1);
        // a week with no days at all is dropped
        let mut data = payload();
        data["data"]["viewer"]["contributionsCollection"]["contributionCalendar"]["weeks"][0]["contributionDays"] =
            json!([]);
        let calendar = parse(&data).unwrap();
        assert_eq!(calendar.weeks.len(), 1);
    }

    #[test]
    fn the_last_weeks() {
        let calendar = parse(&payload()).unwrap();
        assert_eq!(last_weeks(&calendar, 1).len(), 1);
        assert_eq!(last_weeks(&calendar, 1)[0][0].date, "2026-12-07");
        assert_eq!(last_weeks(&calendar, 10).len(), 2);
        assert!(last_weeks(&calendar, 0).is_empty());
    }

    #[test]
    fn regrading_against_the_busiest_day() {
        // the busiest keeps 4, half of it is 2, a sliver is 1
        assert_eq!(grade(9, 9), 4);
        assert_eq!(grade(5, 9), 3);
        assert_eq!(grade(4, 9), 2);
        assert_eq!(grade(1, 9), 1);
        assert_eq!(grade(0, 9), 0);
        // nothing anywhere stays nothing
        assert_eq!(grade(0, 0), 0);
        // rounding up, never past four
        assert_eq!(grade(1, 100), 1);
        assert_eq!(grade(100, 1), 4);
    }

    #[test]
    fn the_last_days_are_regraded() {
        let calendar = parse(&payload()).unwrap();
        let days = last_days(&calendar, MONTH_DAYS);
        assert_eq!(days.len(), 4);
        // the busiest of the four is the 9, so the 3 becomes 2 and the 1 becomes 1
        assert_eq!(days[1].level, 2);
        assert_eq!(days[3].level, 1);
        assert_eq!(days[2].level, 4);
        assert_eq!(days[0].level, 0);
        // a window of one day keeps its own level at the top
        let one = last_days(&calendar, 1);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].date, "2026-12-08");
        assert_eq!(one[0].level, 4);
        assert!(last_days(&calendar, 0).is_empty());
    }

    #[test]
    fn reading_a_stretch() {
        let calendar = parse(&payload()).unwrap();
        let days = last_days(&calendar, MONTH_DAYS);
        let (day, count) = busiest(&days).unwrap();
        assert_eq!(day.date, "2026-12-07");
        assert_eq!(count, 9);
        assert_eq!(active_days(&days), 3);
        assert_eq!(streak_label(&days), "3 of 4 days active");
        assert_eq!(streak_label(&[]), "no days");
        assert_eq!(level_label(0), "none");
        assert_eq!(level_label(1), "light");
        assert_eq!(level_label(4), "heavy");
        // a higher number never escapes the four
        assert_eq!(level_label(9), "heavy");
    }

    #[test]
    fn words_and_state() {
        let calendar = parse(&payload()).unwrap();
        assert_eq!(
            activity_line(&calendar, &last_days(&calendar, MONTH_DAYS)),
            "42 contributions · busiest 2026-12-07 (9)"
        );
        let empty = Calendar::default();
        assert_eq!(activity_line(&empty, &[]), "0 contributions");
        let state = state(&calendar, MONTH_DAYS);
        assert_eq!(state["total"], 42);
        assert_eq!(state["weeks"], 2);
        assert_eq!(state["days"], 4);
        assert_eq!(state["active"], 3);
        assert_eq!(state["streak"], "3 of 4 days active");
        assert_eq!(state["busiest"]["date"], "2026-12-07");
        assert_eq!(summary(&calendar, &last_days(&calendar, MONTH_DAYS)).len(), 4);
        assert_eq!(summary(&calendar, &last_days(&calendar, MONTH_DAYS))[3].1, "4");
    }

    #[test]
    fn weekly_readers_and_runs() {
        let calendar = parse(&payload()).unwrap();
        assert_eq!(week_at(&calendar, 0).unwrap()[0].date, "2026-11-30");
        assert!(week_at(&calendar, 9).is_none());
        // the total counted from the days, which can differ from the payload's
        assert_eq!(counted_total(&calendar), 13);
        assert_eq!(counted_total(&Calendar::default()), 0);
        let days = last_days(&calendar, MONTH_DAYS);
        assert_eq!(quiet_days(&days), 1);
        // 3, 9, 1: the longest unbroken run is two
        assert_eq!(longest_run(&days), 2);
        assert_eq!(longest_run(&[]), 0);
        assert_eq!(longest_run(&[day("a", 1, 1, 0), day("b", 0, 0, 1), day("c", 1, 1, 2)]), 1);
    }
}
