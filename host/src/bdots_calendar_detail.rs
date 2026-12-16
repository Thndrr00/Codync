#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/views/calendar.ts`: the month/day/booking detail
//! navigation and its grid. Date and booking work comes from `bdots_calendar`. Only `botInsights`
//! calls this.

use serde_json::{Value, json};

/// Levels of the detail card, from broadest to narrowest.
pub const DETAIL_LEVELS: [&str; 3] = ["month", "day", "booking"];

/// Short weekday names, Monday first (the grid's weekday row).
pub const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Background of a day with bookings.
pub const DAY_HIGHLIGHT: &str = "#C9956A25";

/// A day key from milliseconds since the epoch.
pub fn ms_to_day_key(ms: i64) -> String {
    let (year, month, day) = crate::bdots_calendar::civil_from_days(ms.div_euclid(86_400_000));
    format!("{year}-{month:02}-{day:02}")
}

/// Detail state from a raw response, or `None` when it is unexpected.
pub fn read_detail(data: &Value) -> Option<Value> {
    let bookings = crate::bdots_calendar::read_bookings(&data["bookings"])?;
    let from_ms = data["rangeStart"].as_i64()?;
    let until_ms = data["rangeEnd"].as_i64()?;
    if until_ms < from_ms {
        return None;
    }
    let (year, month, _) = crate::bdots_calendar::civil_from_days(from_ms.div_euclid(86_400_000));
    Some(json!({
        "bookings": bookings,
        "firstDay": ms_to_day_key(from_ms),
        "lastDay": ms_to_day_key(until_ms),
        "fromIndex": crate::bdots_calendar::month_index(year, month),
        "untilIndex": crate::bdots_calendar::month_index(
            crate::bdots_calendar::civil_from_days(until_ms.div_euclid(86_400_000)).0,
            crate::bdots_calendar::civil_from_days(until_ms.div_euclid(86_400_000)).1,
        ),
    }))
}

/// The level shown after Back, or `None` when Back closes the card.
pub fn back_level(level: &str) -> Option<&'static str> {
    match level {
        "booking" => Some("day"),
        "day" => Some("month"),
        _ => None,
    }
}

/// Bookings on a local day.
pub fn bookings_on_day(bookings: &[Value], day: &str) -> Vec<Value> {
    bookings
        .iter()
        .filter(|booking| crate::bdots_calendar::booking_day_key(booking["start"].as_str().unwrap_or("")) == day)
        .cloned()
        .collect()
}

/// Number of bookings on a day.
pub fn day_count(bookings: &[Value], day: &str) -> usize {
    bookings_on_day(bookings, day).len()
}

/// Title of the detail card at a level.
pub fn detail_title(level: &str, month: &str, day: &str, booking: &Value) -> String {
    match level {
        "booking" => {
            let title = booking["title"].as_str().unwrap_or("");
            if title.is_empty() { "Meeting".to_owned() } else { title.to_owned() }
        }
        "day" => day.to_owned(),
        _ => month.to_owned(),
    }
}

/// Time range line of a booking, with the end date for multi-day events.
pub fn time_range_line(booking: &Value, time_only: bool) -> String {
    let start = booking["start"].as_str().unwrap_or("");
    let end = booking["end"].as_str().unwrap_or("");
    let start_time = start.get(11..16).unwrap_or("");
    let end_time = end.get(11..16).unwrap_or("");
    let same_day = crate::bdots_calendar::booking_day_key(start) == crate::bdots_calendar::booking_day_key(end);
    if time_only || same_day {
        format!("{start_time} – {end_time}")
    } else {
        format!("{start_time} – {} {end_time}", crate::bdots_calendar::booking_day_key(end))
    }
}

/// Whether a grid day is disabled (outside the month or the response range).
pub fn day_disabled(day: &str, year: i64, month: i64, first: &str, last: &str) -> bool {
    day < first || day > last || {
        let (_, day_month, _) = crate::bdots_calendar::civil_from_days(crate::bdots_calendar::days_from_civil(
            day.get(0..4).and_then(|part| part.parse().ok()).unwrap_or(year),
            day.get(5..7).and_then(|part| part.parse().ok()).unwrap_or(month),
            day.get(8..10).and_then(|part| part.parse().ok()).unwrap_or(1),
        ));
        day_month != month
    }
}

/// Label of a grid day, with its count.
pub fn day_label(day: &str, count: usize) -> String {
    let number = day.get(8..10).unwrap_or("");
    if count == 0 { number.to_owned() } else { format!("{number} ·") }
}

/// Whether the Previous button is enabled.
pub fn can_go_previous(month_index_current: i64, from_index: i64) -> bool {
    month_index_current > from_index
}

/// Whether the Next button is enabled.
pub fn can_go_next(month_index_current: i64, until_index: i64) -> bool {
    month_index_current < until_index
}

/// A month index after navigation, kept inside the response range.
pub fn month_step(current: i64, delta: i64, from: i64, until: i64) -> i64 {
    (current + delta).clamp(from, until)
}

/// Short weekday labels for the grid's header.
pub fn weekday_labels() -> Vec<&'static str> {
    WEEKDAYS.to_vec()
}

/// Non-empty attendee lines of a booking.
pub fn attendee_lines(booking: &Value) -> Vec<String> {
    ["attendeeName", "attendeeEmail", "attendeeNotes"]
        .iter()
        .filter_map(|field| booking[*field].as_str())
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .collect()
}

/// A row of the day list.
pub fn booking_row(booking: &Value) -> Value {
    let title = detail_title("booking", "", "", booking);
    json!({"id": booking["id"], "time": time_range_line(booking, true), "title": title})
}

/// One cell of the month grid.
pub fn grid_cell(day: &str, count: usize, disabled: bool) -> Value {
    json!({"day": day, "count": count, "disabled": disabled, "label": day_label(day, count)})
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(bookings: &[Value], days: usize, level: &str) -> Vec<(&'static str, String)> {
    vec![
        ("bookings", count_label(bookings.len())),
        ("days", count_label(days)),
        ("level", level.to_owned()),
        ("weekdays", count_label(WEEKDAYS.len())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detail() -> Value {
        let from = crate::bdots_calendar::days_from_civil(2026, 11, 1) * 86_400_000;
        let until = crate::bdots_calendar::days_from_civil(2026, 11, 30) * 86_400_000;
        json!({
            "rangeStart": from,
            "rangeEnd": until,
            "bookings": [
                {"id":"a","title":"Standup","start":"2026-11-23T09:00:00Z","end":"2026-11-23T09:30:00Z","attendeeName":"Ada"}
            ]
        })
    }

    #[test]
    fn parsing() {
        assert_eq!(DETAIL_LEVELS.len(), 3);
        assert_eq!(WEEKDAYS.len(), 7);
        assert_eq!(DAY_HIGHLIGHT, "#C9956A25");
        assert_eq!(ms_to_day_key(0), "1970-01-01");
        let state = read_detail(&detail()).unwrap();
        assert_eq!(state["firstDay"], "2026-11-01");
        assert_eq!(state["lastDay"], "2026-11-30");
        assert_eq!(state["bookings"].as_array().map_or(0, Vec::len), 1);
        assert!(read_detail(&json!({})).is_none());
        assert!(read_detail(&json!({"rangeStart":10,"rangeEnd":0,"bookings":[]})).is_none());
    }

    #[test]
    fn navigation_and_days() {
        assert_eq!(back_level("booking"), Some("day"));
        assert_eq!(back_level("day"), Some("month"));
        assert_eq!(back_level("month"), None);
        assert_eq!(
            day_count(&read_detail(&detail()).unwrap()["bookings"].as_array().unwrap().to_vec(), "2026-11-23"),
            1
        );
        assert_eq!(day_label("2026-11-23", 0), "23");
        assert_eq!(day_label("2026-11-23", 1), "23 ·");
        assert!(day_disabled("2026-10-31", 2026, 11, "2026-11-01", "2026-11-30"));
        assert!(!day_disabled("2026-11-23", 2026, 11, "2026-11-01", "2026-11-30"));
        assert!(can_go_previous(2026 * 12 + 10, 2026 * 12 + 9));
        assert!(!can_go_previous(2026 * 12 + 10, 2026 * 12 + 10));
        assert!(can_go_next(2026 * 12 + 10, 2026 * 12 + 11));
        assert_eq!(month_step(2026 * 12 + 10, -1, 2026 * 12 + 9, 2026 * 12 + 11), 2026 * 12 + 9);
        assert_eq!(weekday_labels(), ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]);
    }

    #[test]
    fn presentation() {
        let bookings = read_detail(&detail()).unwrap()["bookings"].clone();
        let booking = &bookings[0];
        assert_eq!(detail_title("booking", "", "", booking), "Standup");
        assert_eq!(detail_title("day", "", "2026-11-23", booking), "2026-11-23");
        assert_eq!(detail_title("month", "November 2026", "", booking), "November 2026");
        assert_eq!(time_range_line(booking, true), "09:00 – 09:30");
        assert_eq!(attendee_lines(booking), ["Ada"]);
        assert_eq!(booking_row(booking)["title"], "Standup");
        assert_eq!(grid_cell("2026-11-23", 1, false)["count"], json!(1));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&[booking.clone()], 30, "month").len(), 4);
    }
}
