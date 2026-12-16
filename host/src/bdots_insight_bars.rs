#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowHubInsights.swift` (the chart half): the
//! words-per-day bars of a dictation statistics page.
//!
//! Seven days are drawn wide, with the weekday's first letter under each bar; thirty are drawn narrow, with
//! a day number every fifth bar, and today stands out. A bar always has a visible head, so a day with a
//! word does not look like a day with none. Only `botInsights` uses this.
//!
//! `bdots_dictation_stats` owns the periods, the totals, the duration line and the per-app bars;
//! `bdots_plan` owns `weekday_short`; `bdots_flow_history` owns the calendar parts. This reuses all three.

use serde_json::{Value, json};

/// Above this many days the chart is drawn narrow: small gaps, day numbers, a label every fifth bar.
pub const WIDE_ABOVE: usize = 10;

/// How many bars go between two labels when the chart is narrow.
pub const LABEL_EVERY: usize = 5;

/// The shortest head an active bar may have, and a quiet one.
pub const BAR_MIN_ACTIVE: f64 = 4.0;
pub const BAR_MIN_QUIET: f64 = 2.0;

/// The room the labels take at the foot of the chart.
pub const CHART_FOOT: f64 = 24.0;

/// The gap between bars, wide and narrow.
pub const SPACING_WIDE: f64 = 10.0;
pub const SPACING_NARROW: f64 = 4.0;

/// The most apps the bars list.
pub const APPS_SHOWN: usize = 6;

/// Whether a chart of this many days is drawn narrow.
pub fn is_wide(days: usize) -> bool {
    days <= WIDE_ABOVE
}

/// How many bars go between two labels.
pub fn label_every(days: usize) -> usize {
    if is_wide(days) { 1 } else { LABEL_EVERY }
}

/// Whether the bar at an index is today's: the last one.
pub fn is_today(index: usize, days: usize) -> bool {
    days > 0 && index + 1 == days
}

/// Whether the bar at an index shows its label: every fifth, and today always.
pub fn shows_label(index: usize, days: usize) -> bool {
    is_today(index, days) || index % label_every(days) == 0
}

/// How a bar's label reads: the weekday's first letter on a wide chart, the day of the month on a narrow one.
pub fn day_label(at: u64, short: bool) -> String {
    if short {
        crate::bdots_flow_history::parts(at).2.to_string()
    } else {
        crate::bdots_plan::weekday_short(at as i64).chars().take(1).collect()
    }
}

/// The gap between bars.
pub fn spacing(days: usize) -> f64 {
    if is_wide(days) { SPACING_WIDE } else { SPACING_NARROW }
}

/// The tallest value the chart scales against, never zero.
pub fn bar_top(series: &[(u64, usize)]) -> usize {
    series.iter().map(|(_, words)| *words).max().unwrap_or(0).max(1)
}

/// The height of a bar, leaving room for the labels and keeping a visible head.
pub fn bar_height(words: usize, top: usize, height: f64) -> f64 {
    let top = top.max(1);
    let room = (height - CHART_FOOT).max(0.0);
    let scaled = room * words as f64 / top as f64;
    scaled.max(if words > 0 { BAR_MIN_ACTIVE } else { BAR_MIN_QUIET })
}

/// The tone of a bar: today's stands out.
pub fn bar_tone(index: usize, days: usize) -> &'static str {
    if is_today(index, days) { "accent" } else { "muted" }
}

/// The index of the day with the most words, the first one on a tie.
pub fn peak_index(series: &[(u64, usize)]) -> Option<usize> {
    let top = bar_top(series);
    if series.iter().all(|(_, words)| *words == 0) {
        return None;
    }
    series.iter().position(|(_, words)| *words == top)
}

/// How many days of the chart hold nothing.
pub fn quiet_bars(series: &[(u64, usize)]) -> usize {
    series.iter().filter(|(_, words)| *words == 0).count()
}

/// The apps with the most words, biggest first, cut to what the chart lists.
pub fn top_apps(apps: &[(String, u64)]) -> Vec<Value> {
    let mut bars = crate::bdots_dictation_stats::app_bars(apps);
    bars.truncate(APPS_SHOWN);
    bars
}

/// Whether the app list has anything to draw.
pub fn has_apps(apps: &[(String, u64)]) -> bool {
    crate::bdots_dictation_stats::app_count(apps) > 0
}

/// How the two biggest apps read: "Mail 75% · Notes 25%".
pub fn apps_line(apps: &[(String, u64)]) -> String {
    let bars = top_apps(apps);
    if bars.is_empty() {
        return "No app yet".to_owned();
    }
    bars.iter()
        .take(2)
        .map(|bar| format!("{} {}%", bar["name"].as_str().unwrap_or(""), bar["share"].as_u64().unwrap_or(0)))
        .collect::<Vec<String>>()
        .join(" · ")
}

/// The line above the chart: how many days it spans and how many words.
pub fn chart_line(series: &[(u64, usize)]) -> String {
    let words: usize = series.iter().map(|(_, words)| *words).sum();
    format!("{} days · {}", series.len(), crate::bdots_desk::compact_count(words as u64))
}

/// Summary rows for the card.
pub fn summary(series: &[(u64, usize)]) -> Vec<(&'static str, String)> {
    vec![
        ("days", series.len().to_string()),
        ("bar", if is_wide(series.len()) { "wide".to_owned() } else { "narrow".to_owned() }),
        ("quiet", quiet_bars(series).to_string()),
        ("labels", label_every(series.len()).to_string()),
        ("gap", format!("{} px", spacing(series.len()) as u64)),
    ]
}

/// The state the card reads.
pub fn state(series: &[(u64, usize)], apps: &[(String, u64)]) -> Value {
    let top = bar_top(series);
    let days = series.len();
    json!({
        "days": days,
        "wide": is_wide(days),
        "spacing": spacing(days),
        "labelEvery": label_every(days),
        "labels": (0..days).map(|index| if shows_label(index, days) { day_label(series[index].0, !is_wide(days)) } else { String::new() }).collect::<Vec<String>>(),
        "heights": series.iter().map(|(_, words)| bar_height(*words, top, 200.0)).collect::<Vec<f64>>(),
        "peak": peak_index(series),
        "quiet": quiet_bars(series),
        "apps": top_apps(apps),
        "hasApps": has_apps(apps),
        "line": chart_line(series),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400_000;

    fn week() -> Vec<(u64, usize)> {
        (0..7).map(|index| (index as u64 * DAY, index as usize * 10)).collect()
    }

    #[test]
    fn constants() {
        assert_eq!(WIDE_ABOVE, 10);
        assert_eq!(LABEL_EVERY, 5);
        assert_eq!((BAR_MIN_ACTIVE, BAR_MIN_QUIET), (4.0, 2.0));
        assert_eq!(CHART_FOOT, 24.0);
        assert_eq!((SPACING_WIDE, SPACING_NARROW), (10.0, 4.0));
        assert_eq!(APPS_SHOWN, 6);
    }

    #[test]
    fn a_week_is_wide_and_a_month_narrow() {
        assert!(is_wide(7));
        assert!(is_wide(10));
        assert!(!is_wide(11));
        assert_eq!(label_every(7), 1);
        assert_eq!(label_every(30), 5);
        assert_eq!(spacing(7), 10.0);
        assert_eq!(spacing(30), 4.0);
    }

    #[test]
    fn today_is_the_last_bar() {
        assert!(is_today(6, 7));
        assert!(!is_today(5, 7));
        assert!(!is_today(0, 0));
        assert_eq!(bar_tone(6, 7), "accent");
        assert_eq!(bar_tone(0, 7), "muted");
    }

    #[test]
    fn which_bars_show_a_label() {
        // a week labels every bar
        assert!((0..7).all(|index| shows_label(index, 7)));
        // a month labels every fifth, and always the last
        assert!(shows_label(0, 30));
        assert!(shows_label(5, 30));
        assert!(!shows_label(6, 30));
        assert!(shows_label(29, 30));
    }

    #[test]
    fn the_labels_a_bar_shows() {
        // 1970-01-01 was a Thursday, so its first letter is T
        assert_eq!(day_label(0, false), "T");
        assert_eq!(day_label(0, true), "1");
        // the eighth is a Thursday too, and its day number has no leading zero
        assert_eq!(day_label(7 * DAY, true), "8");
        assert_eq!(day_label(31 * DAY, true), "1");
    }

    #[test]
    fn the_heights_of_the_bars() {
        let series = week();
        assert_eq!(bar_top(&series), 60);
        assert_eq!(bar_top(&[]), 1);
        // the tallest fills the room left after the labels
        assert_eq!(bar_height(60, 60, 200.0), 176.0);
        assert_eq!(bar_height(30, 60, 200.0), 88.0);
        // a day with a word keeps a head, and an empty day a smaller one
        assert_eq!(bar_height(0, 60, 200.0), BAR_MIN_QUIET);
        assert_eq!(bar_height(1, 1_000, 200.0), BAR_MIN_ACTIVE);
        // a chart shorter than its labels still draws the minimum, never a negative height
        assert_eq!(bar_height(1, 1, 10.0), BAR_MIN_ACTIVE);
        assert_eq!(bar_height(1, 0, 200.0), 200.0 - CHART_FOOT);
    }

    #[test]
    fn the_peak_and_the_quiet_days() {
        assert_eq!(peak_index(&week()), Some(6));
        assert_eq!(peak_index(&[]), None);
        assert_eq!(peak_index(&[(0, 0), (DAY, 0)]), None);
        // a tie keeps the first
        assert_eq!(peak_index(&[(0, 5), (DAY, 5)]), Some(0));
        assert_eq!(quiet_bars(&[(0, 0), (DAY, 3), (2 * DAY, 0)]), 2);
        assert_eq!(quiet_bars(&week()), 1);
    }

    #[test]
    fn the_app_bars_are_cut() {
        let apps: Vec<(String, u64)> = (0..10).map(|index| (format!("App{index}"), (10 - index) as u64)).collect();
        let bars = top_apps(&apps);
        assert_eq!(bars.len(), APPS_SHOWN);
        assert_eq!(bars[0]["name"], "App0");
        assert_eq!(bars[5]["name"], "App5");
        assert!(top_apps(&[]).is_empty());
        assert!(has_apps(&apps));
        assert!(!has_apps(&[("x".to_owned(), 0)]));
        assert_eq!(apps_line(&[("Mail".to_owned(), 300), ("Notes".to_owned(), 100)]), "Mail 75% · Notes 25%");
        assert_eq!(apps_line(&[]), "No app yet");
    }

    #[test]
    fn the_words_and_the_state() {
        let series = week();
        assert_eq!(chart_line(&series), "7 days · 210");
        assert_eq!(chart_line(&[]), "0 days · 0");
        let state = state(&series, &[("Mail".to_owned(), 300)]);
        assert_eq!(state["days"], 7);
        assert_eq!(state["wide"], true);
        assert_eq!(state["spacing"], 10.0);
        assert_eq!(state["labelEvery"], 1);
        // a week labels every bar, so no label is empty
        assert_eq!(state["labels"].as_array().unwrap().len(), 7);
        assert_eq!(state["labels"][0], "T");
        assert_eq!(state["heights"].as_array().unwrap().len(), 7);
        assert_eq!(state["peak"], 6);
        assert_eq!(state["quiet"], 1);
        assert_eq!(state["hasApps"], true);
        assert_eq!(summary(&series).len(), 5);
        assert_eq!(summary(&series)[1].1, "wide");
    }
}
