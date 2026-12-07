//! Five-field cron with one next-fire answer (agentes.chat ADR 0053, package engine `cron.ts`).
//! The host schedules routines; the civil-date math keeps it independent of any timezone crate.

use serde_json::{Value, json};

const DAY_MS: i64 = 86_400_000;

#[derive(Clone)]
pub struct Cron {
    minutes: Vec<u32>,
    hours: Vec<u32>,
    days: Vec<u32>,
    months: Vec<u32>,
    weekdays: Vec<u32>,
    day_any: bool,
    weekday_any: bool,
}

fn field(raw: &str, low: u32, high: u32) -> Option<Vec<u32>> {
    let mut out = Vec::new();
    for part in raw.split(',') {
        let (base, step) = match part.split_once('/') {
            Some((base, step)) => (base, step.parse::<u32>().ok()?),
            None => (part, 1),
        };
        if step == 0 {
            return None;
        }
        let (start, end) = if base == "*" {
            (low, high)
        } else if let Ok(value) = base.parse::<u32>() {
            (value, value)
        } else {
            let (start, end) = base.split_once('-')?;
            (start.parse::<u32>().ok()?, end.parse::<u32>().ok()?)
        };
        if start < low || end > high || start > end {
            return None;
        }
        let mut value = start;
        while value <= end {
            out.push(value);
            value += step;
        }
    }
    out.sort_unstable();
    out.dedup();
    Some(out)
}

pub fn parse(expression: &str) -> Option<Cron> {
    let parts: Vec<&str> = expression.split_whitespace().collect();
    if parts.len() != 5 {
        return None;
    }
    Some(Cron {
        minutes: field(parts[0], 0, 59)?,
        hours: field(parts[1], 0, 23)?,
        days: field(parts[2], 1, 31)?,
        months: field(parts[3], 1, 12)?,
        weekdays: field(parts[4], 0, 7)?.into_iter().map(|d| d % 7).collect(),
        day_any: parts[2] == "*",
        weekday_any: parts[4] == "*",
    })
}

pub(crate) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub(crate) fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    (year + i64::from(month <= 2), month, day)
}

/// First instant strictly after `after_ms`, looking at most 1500 days ahead.
pub fn next(spec: &Cron, after_ms: i64) -> Option<i64> {
    let first = after_ms.div_euclid(DAY_MS);
    for day in first..first + 1500 {
        let (_year, month, dom) = civil_from_days(day);
        let month = u32::try_from(month).unwrap_or(0);
        let dom = u32::try_from(dom).unwrap_or(0);
        let weekday = u32::try_from((day + 3).rem_euclid(7)).unwrap_or(0);
        let day_match = match (spec.day_any, spec.weekday_any) {
            (false, false) => spec.days.contains(&dom) || spec.weekdays.contains(&weekday),
            (false, true) => spec.days.contains(&dom),
            (true, false) => spec.weekdays.contains(&weekday),
            (true, true) => true,
        };
        if !day_match || !spec.months.contains(&month) {
            continue;
        }
        for hour in &spec.hours {
            for minute in &spec.minutes {
                let at = day * DAY_MS + i64::from(*hour) * 3_600_000 + i64::from(*minute) * 60_000;
                if at > after_ms {
                    return Some(at);
                }
            }
        }
    }
    None
}

pub fn from_body(body: &Value) -> Value {
    let Some(spec) = body["expression"].as_str().and_then(parse) else {
        return json!({"next": Value::Null});
    };
    json!({"next": next(&spec, body["after"].as_i64().unwrap_or(0))})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_five_field_expression_is_parsed() {
        let spec = parse("*/15 9 * * 1-5").expect("valid");
        assert_eq!(spec.minutes, [0, 15, 30, 45]);
        assert_eq!(spec.hours, [9]);
        assert_eq!(spec.weekdays, [1, 2, 3, 4, 5]);
        assert!(parse("* * * *").is_none());
    }

    #[test]
    fn a_bad_field_is_refused() {
        assert!(parse("60 * * * *").is_none());
        assert!(parse("*/0 * * * *").is_none());
    }

    #[test]
    fn the_next_fire_is_strictly_after_the_given_time() {
        let spec = parse("0 9 * * *").expect("valid");
        let at = next(&spec, 0).expect("a next fire");
        assert_eq!(at % DAY_MS, 9 * 3_600_000);
        assert!(next(&spec, at).expect("another") > at);
    }

    #[test]
    fn civil_dates_round_trip() {
        let days = days_from_civil(2026, 12, 6);
        assert_eq!(civil_from_days(days), (2026, 12, 6));
    }
}
