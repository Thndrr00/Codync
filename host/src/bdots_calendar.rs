#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/core/calendar.ts`: booking validation, local day
//! keys and the 42-cell month grid. Only `botInsights` calls this.

use serde_json::{Map, Value, json};

/// Optional text fields copied from a raw booking (the `text` helper in readBookings).
pub const TEXT_FIELDS: [&str; 4] = ["title", "attendeeName", "attendeeEmail", "attendeeNotes"];

/// Cells in the month grid (monthDays).
pub const GRID_DAYS: usize = 42;

/// Days from the civil epoch for a Y/M/D date.
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// Civil date for a number of days from the epoch.
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    (year + i64::from(month <= 2), month, day)
}

/// Whether a year is a leap year.
pub fn is_leap_year(year: i64) -> bool {
    year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0)
}

/// Number of days in a month.
pub fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Zero-based month index (monthIndex).
pub fn month_index(year: i64, month: i64) -> i64 {
    year * 12 + month - 1
}

/// Monday-first offset of a month's first day.
pub fn grid_offset(year: i64, month: i64) -> usize {
    (days_from_civil(year, month, 1) + 3).rem_euclid(7) as usize
}

/// The 42 dates of a month's calendar grid (monthDays), as (year, month, day).
pub fn month_days(year: i64, month: i64) -> Vec<(i64, i64, i64)> {
    let first = days_from_civil(year, month, 1);
    let offset = i64::try_from(grid_offset(year, month)).unwrap_or(0);
    (0..i64::try_from(GRID_DAYS).unwrap_or(0)).map(|index| civil_from_days(first + index - offset)).collect()
}

/// A booking's date/time as sortable minutes from the epoch; `None` for invalid input.
pub fn parse_instant(raw: &str) -> Option<i64> {
    let date = raw.get(..10)?;
    if date.as_bytes().get(4) != Some(&b'-') || date.as_bytes().get(7) != Some(&b'-') {
        return None;
    }
    let year = date.get(0..4)?.parse::<i64>().ok()?;
    let month = date.get(5..7)?.parse::<i64>().ok()?;
    let day = date.get(8..10)?.parse::<i64>().ok()?;
    if !(1..=12).contains(&month) || !(1..=days_in_month(year, month)).contains(&day) {
        return None;
    }
    let mut minutes = days_from_civil(year, month, day) * 1440;
    if raw.len() > 10 {
        let time = raw.get(11..16)?;
        if raw.as_bytes().get(10) != Some(&b'T') || time.as_bytes().get(2) != Some(&b':') {
            return None;
        }
        let hour = time.get(0..2)?.parse::<i64>().ok()?;
        let minute = time.get(3..5)?.parse::<i64>().ok()?;
        if hour > 23 || minute > 59 {
            return None;
        }
        minutes += hour * 60 + minute;
    }
    Some(minutes)
}

/// Whether a raw value is a usable booking date.
pub fn is_valid_instant(raw: &str) -> bool {
    parse_instant(raw).is_some()
}

/// Valid bookings sorted by start time, or `None` if any entry is invalid (readBookings).
pub fn read_bookings(value: &Value) -> Option<Vec<Value>> {
    let array = value.as_array()?;
    let mut out = Vec::with_capacity(array.len());
    for raw in array {
        let object = raw.as_object()?;
        let id = object.get("id")?.as_str()?.to_owned();
        let start = object.get("start")?.as_str()?;
        let end = object.get("end")?.as_str()?;
        if parse_instant(start)? > parse_instant(end)? {
            return None;
        }
        let mut booking = Map::new();
        booking.insert("id".to_owned(), Value::String(id));
        booking.insert("start".to_owned(), Value::String(start.to_owned()));
        booking.insert("end".to_owned(), Value::String(end.to_owned()));
        for field in TEXT_FIELDS {
            let text = object.get(field).and_then(Value::as_str).unwrap_or("");
            booking.insert((*field).to_owned(), Value::String(text.to_owned()));
        }
        out.push(Value::Object(booking));
    }
    out.sort_by_key(booking_sort_key);
    Some(out)
}

/// Sort key of a booking: its start time.
pub fn booking_sort_key(booking: &Value) -> i64 {
    booking["start"].as_str().and_then(parse_instant).unwrap_or(i64::MAX)
}

/// Local day key of a date string, reusing the recap day key (dayKey).
pub fn booking_day_key(raw: &str) -> String {
    let key = raw.get(..10).filter(|key| is_valid_instant(key)).unwrap_or("");
    crate::bdots_recap::day_key(key).to_owned()
}

/// Bookings already in a raw response, or an empty list when it is invalid.
pub fn bookings_or_empty(value: &Value) -> Vec<Value> {
    read_bookings(value).unwrap_or_default()
}

/// Number of valid bookings in a raw response.
pub fn booking_count(value: &Value) -> usize {
    bookings_or_empty(value).len()
}

/// Bookings on a local day.
pub fn bookings_on(bookings: &[Value], day: &str) -> Vec<Value> {
    bookings.iter().filter(|booking| booking_day_key(booking["start"].as_str().unwrap_or("")) == day).cloned().collect()
}

/// Earliest booking in a list.
pub fn next_booking(bookings: &[Value]) -> Option<Value> {
    bookings.iter().min_by_key(|booking| booking_sort_key(booking)).cloned()
}

/// Title of a booking, with a fallback for missing text.
pub fn booking_title(booking: &Value) -> &str {
    match booking["title"].as_str() {
        Some(title) if !title.is_empty() => title,
        _ => "Untitled",
    }
}

/// One line describing a booking (bookingLine).
pub fn booking_line(booking: &Value) -> String {
    format!("{} · {}", booking_day_key(booking["start"].as_str().unwrap_or("")), booking_title(booking))
}

/// Label of a month.
pub fn month_label(year: i64, month: i64) -> String {
    format!("{year}-{month:02}")
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(bookings: &[Value], year: i64, month: i64) -> Vec<(&'static str, String)> {
    let upcoming = next_booking(bookings).is_some();
    vec![
        ("bookings", count_label(bookings.len())),
        ("month", month_label(year, month)),
        ("grid", count_label(GRID_DAYS)),
        ("upcoming", if upcoming { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(days_from_civil(2026, 11, 29)), (2026, 11, 29));
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2100));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(month_index(2026, 11), 2026 * 12 + 10);
        assert_eq!(grid_offset(2026, 11), 6);
        assert_eq!(month_days(2026, 11).len(), 42);
        assert_eq!(month_days(2026, 11)[0], (2026, 10, 26));
    }

    #[test]
    fn validation() {
        assert_eq!(parse_instant("2026-11-29T10:30:00Z"), days_from_civil(2026, 11, 29) * 1440 + 630);
        assert_eq!(parse_instant("2026-11-29"), days_from_civil(2026, 11, 29) * 1440);
        assert!(!is_valid_instant("2026-13-01"));
        assert!(!is_valid_instant("2026-02-30"));
        assert!(!is_valid_instant("2026-11-29T25:00:00Z"));
        assert_eq!(booking_day_key("2026-11-29T10:30:00Z"), "2026-11-29");
        assert_eq!(booking_day_key("bad"), "");
    }

    #[test]
    fn bookings() {
        let raw = json!([
            {"id":"b","title":"Late","start":"2026-11-29T15:00:00Z","end":"2026-11-29T16:00:00Z"},
            {"id":"a","start":"2026-11-29T09:00:00Z","end":"2026-11-29T10:00:00Z","attendeeName":"Ada"}
        ]);
        let bookings = read_bookings(&raw).expect("valid bookings");
        assert_eq!(bookings.len(), 2);
        assert_eq!(bookings[0]["id"], "a");
        assert_eq!(bookings[0]["title"], "");
        assert_eq!(booking_title(&bookings[0]), "Untitled");
        assert_eq!(booking_count(&raw), 2);
        assert_eq!(bookings_on(&bookings, "2026-11-29").len(), 2);
        assert_eq!(next_booking(&bookings).map(|b| b["id"].as_str().unwrap_or("")), Some("a"));
        assert!(booking_line(&bookings[1]).contains("Late"));
        assert_eq!(read_bookings(&json!([{"id":"x","start":"bad","end":"worse"}]), None));
        assert_eq!(read_bookings(&json!({"id":"x"}), None));
        assert!(bookings_or_empty(&json!(null)).is_empty());
    }

    #[test]
    fn presentation() {
        assert_eq!(month_label(2026, 11), "2026-11");
        assert_eq!(count_label(1500), "1.5K");
        let bookings = read_bookings(&json!([{"id":"a","start":"2026-11-29","end":"2026-11-30"}])).unwrap();
        assert_eq!(summary(&bookings, 2026, 11).len(), 4);
    }
}
