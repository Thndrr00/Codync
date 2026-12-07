//! RRULE-style recurrence, in UTC day numbers, for routines and reminders (agentes.chat engine `rrule.ts`).
//! It reuses the civil-date helpers in `cron.rs` instead of keeping a second calendar.

use serde_json::{Value, json};

pub const MAX_DAYS: i64 = 366 * 12;
const WEEKDAYS: [&str; 7] = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];

#[derive(Clone)]
pub struct Rule {
    freq: String,
    interval: i64,
    by_weekday: Vec<(Option<i32>, usize)>,
    by_month_day: Vec<i32>,
    by_month: Vec<u32>,
    by_set_pos: Vec<i32>,
    times: Vec<(u32, u32)>,
    start: i64,
    until: Option<i64>,
    count: Option<usize>,
}

fn date(s: &str) -> Option<i64> {
    let parts: Vec<i64> = s.split('-').map(str::parse).collect::<Result<_, _>>().ok()?;
    (parts.len() == 3).then(|| crate::chat::cron::days_from_civil(parts[0], parts[1], parts[2]))
}

fn weekday(day: i64) -> usize {
    usize::try_from((day + 4).rem_euclid(7)).unwrap_or(0)
}

fn ints(v: &Value) -> Vec<i64> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_i64()).collect()).unwrap_or_default()
}

fn times(v: &Value) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = v
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .filter_map(|s| {
                    let (h, m) = s.split_once(':')?;
                    Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?))
                })
                .filter(|(h, m)| *h <= 23 && *m <= 59)
                .collect()
        })
        .unwrap_or_default();
    if out.is_empty() {
        out.push((9, 0));
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn weekday_spec(raw: &str) -> Option<(Option<i32>, usize)> {
    let (position, name) = match raw.len() {
        2 => (None, raw),
        _ => (raw[..raw.len() - 2].parse::<i32>().ok()?, &raw[raw.len() - 2..]),
    };
    Some((position, WEEKDAYS.iter().position(|d| *d == name)?))
}

pub fn parse(body: &Value) -> Option<Rule> {
    let freq = body["freq"].as_str()?;
    if !matches!(freq, "hourly" | "daily" | "weekly" | "monthly" | "yearly") {
        return None;
    }
    let interval = body["interval"].as_i64().unwrap_or(1).clamp(1, 1_000);
    let by_weekday: Vec<(Option<i32>, usize)> = body["byWeekday"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).filter_map(weekday_spec).collect())
        .unwrap_or_default();
    let start = body["startDay"]
        .as_i64()
        .or_else(|| body["start"].as_str().and_then(date))
        .unwrap_or_else(|| crate::store::now_ms().div_euclid(86_400_000));
    let until = body["untilDay"].as_i64().or_else(|| body["until"].as_str().and_then(date));
    if until.is_some_and(|u| u < start) {
        return None;
    }
    Some(Rule {
        freq: freq.to_owned(),
        interval,
        by_weekday,
        by_month_day: ints(&body["byMonthDay"]).into_iter().map(|n| i32::try_from(n).unwrap_or(i32::MAX)).collect(),
        by_month: ints(&body["byMonth"]).into_iter().filter_map(|n| u32::try_from(n).ok()).collect(),
        by_set_pos: ints(&body["bySetPos"]).into_iter().map(|n| i32::try_from(n).unwrap_or(i32::MAX)).collect(),
        times: times(&body["times"]),
        start,
        until,
        count: body["count"].as_u64().and_then(|n| usize::try_from(n).ok()),
    })
}

fn days_in_month(year: i64, month: i64) -> i32 {
    let next = if month == 12 {
        crate::chat::cron::days_from_civil(year + 1, 1, 1)
    } else {
        crate::chat::cron::days_from_civil(year, month + 1, 1)
    };
    i32::try_from(next - crate::chat::cron::days_from_civil(year, month, 1)).unwrap_or(30)
}

fn month_days(rule: &Rule, day: i64, start_day: i32) -> Vec<i32> {
    let (year, month, _) = crate::chat::cron::civil_from_days(day);
    let dim = days_in_month(year, month);
    let mut days: Vec<i32> = rule
        .by_month_day
        .iter()
        .map(|v| if *v > 0 { *v } else { dim + 1 + *v })
        .filter(|d| (1..=dim).contains(d))
        .collect();
    if !rule.by_weekday.is_empty() {
        let mut matching: Vec<i32> = Vec::new();
        for (position, wanted) in &rule.by_weekday {
            let mut found: Vec<i32> = (1..=dim)
                .filter(|d| weekday(crate::chat::cron::days_from_civil(year, month, *d as i64)) == *wanted)
                .collect();
            if let Some(pos) = position {
                let index = if *pos > 0 {
                    usize::try_from(pos - 1).unwrap_or(0)
                } else {
                    found.len().saturating_sub(usize::try_from(-pos).unwrap_or(0))
                };
                if let Some(picked) = found.get(index).copied() {
                    found = vec![picked];
                }
            }
            matching.extend(found);
        }
        matching.sort_unstable();
        matching.dedup();
        days = if days.is_empty() {
            matching
        } else if matching.is_empty() {
            days
        } else {
            days.into_iter().filter(|d| matching.contains(d)).collect()
        };
    }
    if days.is_empty() && start_day <= dim {
        days.push(start_day);
    }
    if !rule.by_set_pos.is_empty() {
        days = rule
            .by_set_pos
            .iter()
            .filter_map(|p| {
                let index = if *p > 0 {
                    usize::try_from(p - 1).ok()
                } else {
                    days.len().checked_sub(usize::try_from(-p).unwrap_or(0))
                };
                index.and_then(|i| days.get(i).copied())
            })
            .collect();
    }
    days.sort_unstable();
    days.dedup();
    days
}

fn matches_day(rule: &Rule, day: i64) -> bool {
    if day < rule.start || rule.until.is_some_and(|u| day > u) {
        return false;
    }
    let (year, month, dom) = crate::chat::cron::civil_from_days(day);
    let month = u32::try_from(month).unwrap_or(0);
    let dom = i32::try_from(dom).unwrap_or(0);
    let wd = weekday(day);
    let plain: Vec<usize> = rule.by_weekday.iter().map(|(_, w)| *w).collect();
    match rule.freq.as_str() {
        "hourly" => true,
        "daily" => {
            (day - rule.start) % rule.interval == 0
                && (plain.is_empty() || plain.contains(&wd))
                && (rule.by_month_day.is_empty() || rule.by_month_day.contains(&dom))
        }
        "weekly" => {
            let monday = |d: i64| d - i64::from((weekday(d) + 6) % 7);
            (monday(day) - monday(rule.start)) / 7 % rule.interval == 0
                && (if plain.is_empty() { vec![weekday(rule.start)] } else { plain }).contains(&wd)
        }
        "monthly" => {
            (i64::from(year) * 12 + i64::from(month)
                - i64::from(crate::chat::cron::civil_from_days(rule.start).0) * 12
                - i64::from(crate::chat::cron::civil_from_days(rule.start).1))
                % rule.interval
                == 0
                && month_days(rule, day, i32::try_from(crate::chat::cron::civil_from_days(rule.start).2).unwrap_or(1))
                    .contains(&dom)
        }
        "yearly" => {
            (year - crate::chat::cron::civil_from_days(rule.start).0) % rule.interval == 0
                && (rule.by_month.is_empty() || rule.by_month.contains(&month))
                && month_days(rule, day, i32::try_from(crate::chat::cron::civil_from_days(rule.start).2).unwrap_or(1))
                    .contains(&dom)
        }
        _ => false,
    }
}

fn instants(rule: &Rule, day: i64) -> Vec<(u32, u32)> {
    if rule.freq == "hourly" {
        let (h0, mi0) = rule.times[0];
        return (0..24)
            .filter_map(|h| {
                let index = (day - rule.start) * 24 + i64::from(h) - i64::from(h0);
                (index >= 0 && index % rule.interval == 0).then_some((h, mi0))
            })
            .collect();
    }
    rule.times.clone()
}

/// First occurrence strictly after `after_minutes`, scanning at most `MAX_DAYS` days.
pub fn next(rule: &Rule, after_minutes: i64) -> Option<i64> {
    let after_day = after_minutes.div_euclid(1_440);
    let first = rule.start.max(after_day - 1);
    let last = first + MAX_DAYS;
    let mut seen = 0usize;
    for day in first..=last {
        if rule.until.is_some_and(|u| day > u) || !matches_day(rule, day) {
            continue;
        }
        for (hour, minute) in instants(rule, day) {
            seen += 1;
            if rule.count.is_some_and(|c| seen > c) {
                return None;
            }
            let at = day * 1_440 + i64::from(hour) * 60 + i64::from(minute);
            if at > after_minutes {
                return Some(at);
            }
        }
    }
    None
}

pub fn from_body(body: &Value) -> Value {
    let Some(rule) = parse(&body["rule"]) else {
        return json!({"next": Value::Null});
    };
    json!({"next": next(&rule, body["after"].as_i64().unwrap_or(0))})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_daily_rule_fires_at_its_time() {
        let rule = parse(&json!({"freq": "daily", "times": ["09:00"], "start": "2026-12-07"})).expect("valid");
        let at = next(&rule, 0).expect("next");
        assert_eq!(at.rem_euclid(1_440), 9 * 60);
    }

    #[test]
    fn an_interval_skips_days() {
        let rule = parse(&json!({"freq": "daily", "interval": 2, "start": "2026-12-07"})).expect("valid");
        let start = date("2026-12-07").unwrap() * 1_440 + 9 * 60;
        let at = next(&rule, start).expect("next");
        assert_eq!(at - start, 2 * 1_440);
    }

    #[test]
    fn a_weekday_rule_only_fires_on_those_days() {
        let rule = parse(&json!({"freq": "weekly", "byWeekday": ["MO", "WE"], "start": "2026-12-07"})).expect("valid");
        let at = next(&rule, 0).expect("next");
        assert_eq!(weekday(at.div_euclid(1_440)), 1);
    }

    #[test]
    fn a_count_ends_the_series() {
        let rule = parse(&json!({"freq": "daily", "count": 1, "start": "2026-12-07"})).expect("valid");
        let first = next(&rule, 0).expect("first");
        assert!(next(&rule, first).is_none());
    }

    #[test]
    fn a_bad_frequency_or_interval_is_refused() {
        assert!(parse(&json!({"freq": "sometimes"})).is_none());
        assert!(parse(&json!({"freq": "daily", "interval": 0})).is_some(), "out of range is clamped");
    }
}
