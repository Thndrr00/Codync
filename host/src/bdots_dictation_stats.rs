#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowHubInsights.swift`: the periods of a
//! dictation statistics page — week, month or everything — and how its totals and per-app bars read.
//!
//! `bdots_week` already answers for a series of days (total, trend, streaks, bars, top days); this
//! adds the periods those days come from and the per-app breakdown. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The periods a person may pick.
pub const PERIODS: [&str; 3] = ["week", "month", "all"];

/// The days a week shows in the chart.
pub const WEEK_DAYS: usize = 7;

/// The days a month shows in the chart.
pub const MONTH_DAYS: usize = 30;

/// How many days a period covers back from today (`None`: everything).
pub fn period_days(period: &str) -> Option<usize> {
    match period {
        "week" => Some(WEEK_DAYS),
        "month" => Some(MONTH_DAYS),
        _ => None,
    }
}

/// The index of the first day of a period in a series that ends today (`None`: the whole series).
pub fn period_start(period: &str, days: usize) -> Option<usize> {
    period_days(period).map(|span| days.saturating_sub(span))
}

/// The days a period covers, from a series that ends today.
pub fn period_slice<'a, T>(period: &str, series: &'a [T]) -> &'a [T] {
    match period_start(period, series.len()) {
        Some(start) => &series[start..],
        None => series,
    }
}

/// How a period reads.
pub fn period_label(period: &str) -> &'static str {
    match period {
        "week" => "Last 7 days",
        "month" => "Last 30 days",
        _ => "All time",
    }
}

/// The next period, in the order the picker shows them.
pub fn next_period(period: &str) -> &'static str {
    match PERIODS.iter().position(|known| *known == period) {
        Some(at) => PERIODS[(at + 1) % PERIODS.len()],
        None => PERIODS[0],
    }
}

/// Whether a period is one of ours.
pub fn is_period(period: &str) -> bool {
    PERIODS.contains(&period)
}

/// The totals of a set of dictations: words, seconds and how many there were.
pub fn totals(rows: &[Value]) -> Value {
    let words: u64 = rows.iter().map(|row| row["words"].as_u64().unwrap_or(0)).sum();
    let seconds: f64 = rows.iter().map(|row| row["seconds"].as_f64().unwrap_or(0.0)).sum();
    json!({ "words": words, "seconds": seconds, "dictations": rows.len() })
}

/// A duration in words: "18 min", or "3 h 52" once it passes an hour.
pub fn duration_line(minutes: f64) -> String {
    if !minutes.is_finite() || minutes <= 0.0 {
        return "0 min".to_owned();
    }
    let total = minutes.round() as u64;
    if total < 60 {
        return format!("{total} min");
    }
    let hours = total / 60;
    let rest = total % 60;
    if rest == 0 { format!("{hours} h") } else { format!("{hours} h {rest}") }
}

/// The per-app bars: words per app, biggest first, each with its share of the whole.
pub fn app_bars(apps: &[(String, u64)]) -> Vec<Value> {
    let total: u64 = apps.iter().map(|(_, words)| *words).sum();
    let mut rows: Vec<(String, u64)> =
        apps.iter().filter(|(name, words)| !name.is_empty() && *words > 0).cloned().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    rows.into_iter()
        .map(|(name, words)| {
            let share = if total == 0 { 0 } else { words.saturating_mul(100) / total };
            json!({
                "name": crate::bdots_agent_input::clip(&name, 60),
                "words": words,
                "share": share,
            })
        })
        .collect()
}

/// The app with the most words, when any has some.
pub fn top_app(apps: &[(String, u64)]) -> Option<String> {
    apps.iter()
        .filter(|(name, words)| !name.is_empty() && *words > 0)
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
        .map(|(name, _)| name.clone())
}

/// How many apps were dictated into.
pub fn app_count(apps: &[(String, u64)]) -> usize {
    apps.iter().filter(|(name, words)| !name.is_empty() && *words > 0).count()
}

/// The line a card shows for a period: what it holds and how it reads.
pub fn period_line(period: &str, words: u64, dictations: usize) -> String {
    if dictations == 0 {
        return format!("{}: nothing yet", period_label(period));
    }
    format!("{}: {} in {dictations}", period_label(period), crate::bdots_desk::compact_count(words))
}

/// The whole card, from a series of days and the per-app words.
pub fn state(period: &str, rows: &[Value], apps: &[(String, u64)]) -> Value {
    let totals = totals(rows);
    let words = totals["words"].as_u64().unwrap_or(0);
    json!({
        "period": period,
        "label": period_label(period),
        "days": period_days(period),
        "words": words,
        "wordsText": crate::bdots_desk::compact_count(words),
        "dictations": totals["dictations"],
        "saved": duration_line(crate::bdots_flow_text::minutes_saved(words as usize, totals["seconds"].as_f64().unwrap_or(0.0))),
        "apps": app_count(apps),
        "topApp": top_app(apps),
        "line": period_line(period, words, totals["dictations"].as_u64().unwrap_or(0) as usize),
    })
}

/// Summary rows for the card.
pub fn summary(period: &str, words: u64, apps: usize) -> Vec<(&'static str, String)> {
    vec![
        ("period", period_label(period).to_owned()),
        ("words", crate::bdots_desk::compact_count(words)),
        ("apps", crate::bdots_desk::compact_count(apps as u64)),
        ("periods", crate::bdots_desk::compact_count(PERIODS.len() as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(words: u64, seconds: f64) -> Value {
        json!({ "words": words, "seconds": seconds })
    }

    #[test]
    fn constants() {
        assert_eq!(PERIODS, ["week", "month", "all"]);
        assert_eq!(WEEK_DAYS, 7);
        assert_eq!(MONTH_DAYS, 30);
        assert!(is_period("week"));
        assert!(!is_period("year"));
    }

    #[test]
    fn periods() {
        assert_eq!(period_days("week"), Some(7));
        assert_eq!(period_days("month"), Some(30));
        assert_eq!(period_days("all"), None);
        assert_eq!(period_days("nope"), None);
        assert_eq!(period_start("week", 10), Some(3));
        assert_eq!(period_start("month", 100), Some(70));
        assert_eq!(period_start("week", 2), Some(0));
        assert_eq!(period_start("all", 10), None);
        let series: Vec<u32> = (0..10).collect();
        assert_eq!(period_slice("week", &series), &[3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(period_slice("month", &series).len(), 10);
        assert_eq!(period_slice("all", &series).len(), 10);
        assert_eq!(period_label("week"), "Last 7 days");
        assert_eq!(period_label("all"), "All time");
        assert_eq!(next_period("week"), "month");
        assert_eq!(next_period("month"), "all");
        assert_eq!(next_period("all"), "week");
        assert_eq!(next_period("nope"), "week");
    }

    #[test]
    fn the_totals() {
        let rows = vec![row(100, 60.0), row(50, 30.0), row(0, 0.0)];
        let totals = totals(&rows);
        assert_eq!(totals["words"], 150);
        assert_eq!(totals["seconds"], 90.0);
        assert_eq!(totals["dictations"], 3);
        assert_eq!(totals(&[])["words"], 0);
        assert_eq!(totals(&[json!({})])["words"], 0);
    }

    #[test]
    fn durations() {
        assert_eq!(duration_line(0.0), "0 min");
        assert_eq!(duration_line(-5.0), "0 min");
        assert_eq!(duration_line(f64::NAN), "0 min");
        assert_eq!(duration_line(18.4), "18 min");
        assert_eq!(duration_line(59.6), "60 min");
        assert_eq!(duration_line(60.0), "1 h");
        assert_eq!(duration_line(232.0), "3 h 52");
        // 119.6 rounds to 120, which is two whole hours
        assert_eq!(duration_line(119.6), "2 h");
    }

    #[test]
    fn app_bars_order_and_shares() {
        let apps =
            vec![("Notes".to_owned(), 100), ("Mail".to_owned(), 300), ("Empty".to_owned(), 0), (String::new(), 50)];
        let bars = app_bars(&apps);
        assert_eq!(bars.len(), 2);
        assert_eq!(bars[0]["name"], "Mail");
        assert_eq!(bars[0]["share"], 75);
        assert_eq!(bars[1]["name"], "Notes");
        assert_eq!(bars[1]["share"], 25);
        assert!(app_bars(&[]).is_empty());
        // ties keep a stable order by name
        let tied = vec![("b".to_owned(), 10), ("a".to_owned(), 10)];
        assert_eq!(app_bars(&tied)[0]["name"], "a");
        assert_eq!(top_app(&apps).as_deref(), Some("Mail"));
        assert!(top_app(&[]).is_none());
        assert!(top_app(&[("x".to_owned(), 0)]).is_none());
        assert_eq!(app_count(&apps), 2);
    }

    #[test]
    fn lines_and_state() {
        assert_eq!(period_line("week", 0, 0), "Last 7 days: nothing yet");
        assert_eq!(period_line("week", 1_500, 3), "Last 7 days: 1k in 3");
        let rows = vec![row(900, 60.0)];
        let apps = vec![("Notes".to_owned(), 900)];
        let state = state("month", &rows, &apps);
        assert_eq!(state["period"], "month");
        assert_eq!(state["days"], 30);
        assert_eq!(state["words"], 900);
        assert_eq!(state["apps"], 1);
        assert_eq!(state["topApp"], "Notes");
        // 900 words at 45 wpm is 20 minutes of typing, less one speaking
        assert_eq!(state["saved"], "19 min");
        assert_eq!(summary("all", 900, 1).len(), 4);
        assert_eq!(summary("all", 900, 1)[0].1, "All time");
    }
}
