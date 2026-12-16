#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/dashboards/kinds.ts` (Apache 2.0): the newer widget
//! kinds on the phone without React — the board's mosaic (cards that nearly match end on one line), a ranking's bars, a
//! funnel's steps, the parts of a whole (whole percents that add to 100), a calendar of days, a service's ticks and how
//! many numbers fit side by side.
//!
//! A funnel's shares are of its first step; a part's percent rounds up by the largest remainders, so a legend never reads
//! 99 or 101. The calendar marks the last day and where each month starts, with room for its word. Only `botInsights`
//! uses this.
//!
//! `bdots_reminders` turns days since the epoch into a civil date.

use serde_json::{Value, json};

/// The board's step: cards that nearly match stand side by side with their feet on one line.
pub const MOSAIC_STEP: f64 = 24.0;

/// The dither's density for the parts of a whole, the largest densest.
pub const PART_DENSITY: &[f64] = &[0.9, 0.55, 0.3, 0.16, 0.07];

/// A calendar's levels, faint to full.
pub const DAY_DENSITY: &[f64] = &[0.16, 0.3, 0.55, 0.9];

const DAY_MS: i64 = 86_400_000;

/// A widget's note, trimmed; empty when there is none.
pub fn note_of(note: Option<&str>) -> String {
    note.unwrap_or("").trim().to_owned()
}

/// A card's height on the board, up to the next step (the gap counted in), so neighbors end on one line.
pub fn snap_height(natural: f64, gap: f64, step: f64) -> f64 {
    if natural <= 0.0 {
        return 0.0;
    }
    ((natural + gap) / step).ceil() * step - gap
}

/// A board item that knows how many columns it takes.
pub trait MosaicItem {
    fn width(&self) -> i64;
}

/// A run of the board's mosaic: a wide card, or a pair of columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MosaicRun<T> {
    Wide(T),
    Pair { left: Vec<T>, right: Vec<T> },
}

/// Half-width widgets in two columns, in order: a 2-wide widget closes the run and takes the row.
pub fn mosaic_runs<T: MosaicItem + Clone>(items: &[T]) -> Vec<MosaicRun<T>> {
    let mut runs = Vec::new();
    let mut pair: Option<(Vec<T>, Vec<T>)> = None;
    for item in items {
        if item.width() >= 2 {
            if let Some((left, right)) = pair.take() {
                runs.push(MosaicRun::Pair { left, right });
            }
            runs.push(MosaicRun::Wide(item.clone()));
            continue;
        }
        let (left, right) = pair.get_or_insert_with(|| (Vec::new(), Vec::new()));
        if left.len() <= right.len() {
            left.push(item.clone());
        } else {
            right.push(item.clone());
        }
    }
    if let Some((left, right)) = pair {
        runs.push(MosaicRun::Pair { left, right });
    }
    runs
}

/// Each row's bar as a share of the largest value.
pub fn rank_shares(values: &[f64]) -> Vec<f64> {
    let max = values.iter().copied().fold(0.0, f64::max).max(0.0);
    if max <= 0.0 {
        return values.iter().map(|_| 0.0).collect();
    }
    values.iter().map(|value| value.max(0.0) / max).collect()
}

/// A step's label and value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Series {
    pub label: String,
    pub value: f64,
}

/// A funnel's step, its shares of the first, and how many of the previous went on.
#[derive(Clone, Debug, PartialEq)]
pub struct FunnelStep {
    pub label: String,
    pub value: f64,
    pub kept: f64,
    pub lost: f64,
    pub went: Option<i64>,
}

/// A funnel's steps on one track the first step wide.
pub fn funnel_steps(steps: &[Series]) -> Vec<FunnelStep> {
    let first = steps.first().map_or(0.0, |step| step.value.max(0.0));
    steps
        .iter()
        .enumerate()
        .map(|(index, step)| {
            let value = step.value.max(0.0);
            let previous = if index > 0 { steps[index - 1].value.max(0.0) } else { value };
            let kept = if first > 0.0 { (value / first).min(1.0) } else { 0.0 };
            let lost = if first > 0.0 { (1.0 - kept).min((previous - value) / first).max(0.0) } else { 0.0 };
            let went = if index == 0 {
                None
            } else if previous > 0.0 {
                Some((value / previous * 100.0).round() as i64)
            } else {
                Some(0)
            };
            FunnelStep { label: step.label.clone(), value, kept, lost, went }
        })
        .collect()
}

/// A part's share of the whole and its percent, the percents adding to 100.
#[derive(Clone, Debug, PartialEq)]
pub struct SharePart {
    pub label: String,
    pub value: f64,
    pub share: f64,
    pub pct: i64,
}

/// The parts' shares of their sum and whole percents, the largest remainders rounding up.
pub fn share_parts(parts: &[Series]) -> Vec<SharePart> {
    let values: Vec<f64> = parts.iter().map(|part| part.value.max(0.0)).collect();
    let total: f64 = values.iter().sum();
    if total <= 0.0 {
        return parts
            .iter()
            .map(|part| SharePart { label: part.label.clone(), value: part.value.max(0.0), share: 0.0, pct: 0 })
            .collect();
    }
    let exact: Vec<f64> = values.iter().map(|value| value / total * 100.0).collect();
    let mut pct: Vec<i64> = exact.iter().map(|value| value.floor() as i64).collect();
    let mut left = 100 - pct.iter().sum::<i64>();
    let mut order: Vec<(usize, f64)> =
        exact.iter().enumerate().map(|(index, value)| (index, value - value.floor())).collect();
    order.sort_by(|(left_index, left_rest), (right_index, right_rest)| {
        right_rest.partial_cmp(left_rest).unwrap_or(std::cmp::Ordering::Equal).then_with(|| left_index.cmp(right_index))
    });
    for (index, _) in order {
        if left <= 0 {
            break;
        }
        pct[index] += 1;
        left -= 1;
    }
    parts
        .iter()
        .enumerate()
        .map(|(index, part)| SharePart {
            label: part.label.clone(),
            value: values[index],
            share: values[index] / total,
            pct: pct[index],
        })
        .collect()
}

/// A `YYYY-MM-DD` day at noon UTC (no time zone moves it to another day), as milliseconds since the epoch.
pub fn parse_day(day: &str) -> Option<i64> {
    let parts: Vec<&str> = day.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return None;
    }
    let year: i64 = parts[0].parse().ok()?;
    let month: i64 = parts[1].parse().ok()?;
    let day_of_month: i64 = parts[2].parse().ok()?;
    Some(days_from_civil(year, month, day_of_month) * DAY_MS + DAY_MS / 2)
}

/// Whole days since the epoch of a civil date (Howard Hinnant's inverse calendar).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = (if year >= 0 { year } else { year - 399 }) / 400;
    let year_of_era = year - era * 400;
    let month_part = (month + 9) % 12;
    let day_of_year = (153 * month_part + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// A day of the calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayCell {
    /// Its column (the week, oldest first) and row (Monday first).
    pub week: usize,
    pub day: usize,
    /// 0: nothing that day; 1 to 4: how much, against the busiest day.
    pub level: u8,
    pub value: i64,
    pub today: bool,
}

/// Where a month's word goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonthMark {
    pub week: usize,
    pub month: usize,
}

/// A calendar of days as the widget draws it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DaysGrid {
    pub weeks: usize,
    pub cells: Vec<DayCell>,
    pub months: Vec<MonthMark>,
}

/// A calendar of days: a column a week (Monday on top), the last `weeks` weeks that fit, with each month's start.
pub fn days_grid(values: &[i64], end: &str, weeks: Option<usize>) -> DaysGrid {
    let Some(last) = parse_day(end) else {
        return DaysGrid::default();
    };
    if values.is_empty() {
        return DaysGrid::default();
    }
    let last_days = last.div_euclid(DAY_MS);
    let weekday = (last_days + 4).rem_euclid(7);
    let last_day = (weekday + 6) % 7;
    let total = ((values.len() as i64 + (6 - last_day)) as f64 / 7.0).ceil() as usize;
    let shown = 1.max(total.min(weeks.unwrap_or(total)));
    let first_monday = last_days - (last_day + (shown as i64 - 1) * 7);
    let max = values.iter().copied().max().unwrap_or(0).max(0);
    let mut cells = Vec::new();
    for (index, raw) in values.iter().enumerate() {
        let at = last_days - (values.len() - 1 - index) as i64;
        if at < first_monday {
            continue;
        }
        let slot = at - first_monday;
        let value = (*raw).max(0);
        let share = if max > 0 { value as f64 / max as f64 } else { 0.0 };
        let level = if value <= 0 {
            0
        } else if share >= 0.75 {
            4
        } else if share >= 0.5 {
            3
        } else if share >= 0.25 {
            2
        } else {
            1
        };
        cells.push(DayCell {
            week: (slot / 7) as usize,
            day: (slot % 7) as usize,
            level,
            value,
            today: index + 1 == values.len(),
        });
    }
    let mut months = Vec::new();
    for week in 0..shown {
        let monday = first_monday + week as i64 * 7;
        let (_, month, day_of_month) = crate::bdots_reminders::civil_from_days(monday);
        if week == 0 || day_of_month <= 7 {
            months.push(MonthMark { week, month: (month - 1) as usize });
        }
    }
    let spaced: Vec<MonthMark> = months
        .iter()
        .enumerate()
        .filter(|(index, mark)| *index == 0 || mark.week - months[index - 1].week >= 3)
        .map(|(_, mark)| *mark)
        .collect();
    DaysGrid { weeks: shown, cells, months: spaced }
}

/// How many weeks fit `width` points with cells at least `min_cell` wide, `gap` apart, after the weekdays' column.
pub fn weeks_that_fit(width: f64, min_cell: f64, gap: f64, labels: f64) -> usize {
    (((width - labels + gap) / (min_cell + gap)).floor() as i64).max(1) as usize
}

/// A check as a tick: passed, slow (part failed), or down.
pub fn tick_of(check: f64) -> &'static str {
    if check >= 1.0 {
        "ok"
    } else if check > 0.0 {
        "slow"
    } else {
        "down"
    }
}

/// The numbers' size by how many stand in a row.
pub fn stat_size(columns: usize) -> i64 {
    if columns <= 2 {
        28
    } else if columns == 3 {
        24
    } else {
        20
    }
}

/// On a half-width card three or four numbers go two by two; a wide card keeps them in one row.
pub fn stat_columns(count: usize, wide: bool) -> usize {
    if wide || count <= 2 { count } else { 2 }
}

/// A day cell for the card.
fn cell_json(cell: &DayCell) -> Value {
    json!({ "week": cell.week, "day": cell.day, "level": cell.level, "value": cell.value, "today": cell.today })
}

/// A step for the card.
fn funnel_json(step: &FunnelStep) -> Value {
    json!({ "label": step.label, "value": step.value, "kept": step.kept, "lost": step.lost, "went": step.went })
}

/// A part for the card.
fn part_json(part: &SharePart) -> Value {
    json!({ "label": part.label, "value": part.value, "share": part.share, "pct": part.pct })
}

/// A mosaic item for the card.
struct Tile {
    label: String,
    width: i64,
}

impl MosaicItem for Tile {
    fn width(&self) -> i64 {
        self.width
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let grid = days_grid(&[0, 2, 5, 1, 0, 3, 8], "2026-10-17", None);
    let narrow = days_grid(&[0, 2, 5, 1, 0, 3, 8], "2026-10-17", Some(1));
    let funnel = funnel_steps(&[
        Series { label: "Visitou".to_owned(), value: 100.0 },
        Series { label: "Testou".to_owned(), value: 50.0 },
        Series { label: "Pagou".to_owned(), value: 0.0 },
    ]);
    let parts = share_parts(&[
        Series { label: "A".to_owned(), value: 1.0 },
        Series { label: "B".to_owned(), value: 1.0 },
        Series { label: "C".to_owned(), value: 1.0 },
    ]);
    let tiles = [
        Tile { label: "A".to_owned(), width: 1 },
        Tile { label: "B".to_owned(), width: 1 },
        Tile { label: "C".to_owned(), width: 2 },
        Tile { label: "D".to_owned(), width: 1 },
        Tile { label: "E".to_owned(), width: 1 },
        Tile { label: "F".to_owned(), width: 1 },
    ];
    let runs: Vec<Value> = mosaic_runs(&tiles)
        .iter()
        .map(|run| match run {
            MosaicRun::Wide(tile) => json!({ "wide": tile.label }),
            MosaicRun::Pair { left, right } => json!({
                "left": left.iter().map(|tile| tile.label.as_str()).collect::<Vec<_>>(),
                "right": right.iter().map(|tile| tile.label.as_str()).collect::<Vec<_>>(),
            }),
        })
        .collect();
    json!({
        "headline": format!("{} cells · {} weeks", grid.cells.len(), grid.weeks),
        "tone": "accent",
        "icon": "square.grid.2x2",
        "note": { "text": note_of(Some("  mira el embudo  ")), "none": note_of(None) },
        "snap": {
            "tall": snap_height(100.0, 8.0, MOSAIC_STEP),
            "short": snap_height(10.0, 8.0, MOSAIC_STEP),
            "none": snap_height(0.0, 8.0, MOSAIC_STEP),
        },
        "mosaic": runs,
        "rank": rank_shares(&[0.0, 4.0, 8.0]),
        "funnel": funnel.iter().map(funnel_json).collect::<Vec<_>>(),
        "parts": parts.iter().map(part_json).collect::<Vec<_>>(),
        "densities": { "parts": PART_DENSITY, "days": DAY_DENSITY },
        "grid": {
            "weeks": grid.weeks,
            "cells": grid.cells.iter().map(cell_json).collect::<Vec<_>>(),
            "months": grid.months.iter().map(|mark| json!({ "week": mark.week, "month": mark.month })).collect::<Vec<_>>(),
        },
        "narrow": { "weeks": narrow.weeks, "cells": narrow.cells.len() },
        "fit": weeks_that_fit(100.0, 9.0, 2.0, 14.0),
        "ticks": {
            "ok": tick_of(1.0),
            "slow": tick_of(0.5),
            "down": tick_of(0.0),
        },
        "sizes": {
            "two": stat_size(2),
            "three": stat_size(3),
            "four": stat_size(4),
            "half": stat_columns(4, false),
            "wide": stat_columns(4, true),
        },
        "parsed": {
            "day": parse_day("2026-10-17"),
            "bad": parse_day("17/10/2026"),
        },
        "line": format!("{} parts · {} funnel steps", parts.len(), funnel.len()),
        "summary": [
            { "key": "cells", "value": grid.cells.len().to_string() },
            { "key": "parts", "value": parts.len().to_string() },
            { "key": "weeks", "value": grid.weeks.to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn series(label: &str, value: f64) -> Series {
        Series { label: label.to_owned(), value }
    }

    #[test]
    fn the_note_and_the_snap() {
        assert_eq!(note_of(Some("  mira  ")), "mira");
        assert_eq!(note_of(None), "");
        // the next step, the gap counted in
        assert_eq!(snap_height(100.0, 8.0, 24.0), 112.0);
        assert_eq!(snap_height(10.0, 8.0, 24.0), 16.0);
        assert_eq!(snap_height(0.0, 8.0, 24.0), 0.0);
        assert_eq!(snap_height(-5.0, 8.0, 24.0), 0.0);
    }

    #[test]
    fn the_mosaic() {
        let tiles = [
            Tile { label: "A".to_owned(), width: 1 },
            Tile { label: "B".to_owned(), width: 1 },
            Tile { label: "C".to_owned(), width: 2 },
            Tile { label: "D".to_owned(), width: 1 },
            Tile { label: "E".to_owned(), width: 1 },
            Tile { label: "F".to_owned(), width: 1 },
        ];
        let labels = |run: &MosaicRun<Tile>| match run {
            MosaicRun::Wide(tile) => (vec![tile.label.clone()], Vec::new()),
            MosaicRun::Pair { left, right } => (
                left.iter().map(|tile| tile.label.clone()).collect(),
                right.iter().map(|tile| tile.label.clone()).collect(),
            ),
        };
        let runs = mosaic_runs(&tiles);
        assert_eq!(runs.len(), 3);
        assert_eq!(labels(&runs[0]), (vec!["A".to_owned()], vec!["B".to_owned()]));
        assert_eq!(labels(&runs[1]).0, ["C"]);
        // the second pair fills the left first
        assert_eq!(labels(&runs[2]), (vec!["D".to_owned(), "F".to_owned()], vec!["E".to_owned()]));
        // a wide first, and nothing else
        assert_eq!(mosaic_runs(&tiles[2..3]).len(), 1);
        assert!(mosaic_runs::<Tile>(&[]).is_empty());
    }

    #[test]
    fn the_bars_the_funnel_and_the_parts() {
        assert_eq!(rank_shares(&[0.0, 4.0, 8.0]), [0.0, 0.5, 1.0]);
        assert_eq!(rank_shares(&[0.0, 0.0]), [0.0, 0.0]);
        assert!(rank_shares(&[]).is_empty());
        // shares of the first step, and what each lost
        let funnel = funnel_steps(&[series("A", 100.0), series("B", 50.0), series("C", 0.0)]);
        assert_eq!(funnel[0].kept, 1.0);
        assert_eq!(funnel[0].lost, 0.0);
        assert_eq!(funnel[0].went, None);
        assert_eq!(funnel[1].kept, 0.5);
        assert_eq!(funnel[1].lost, 0.5);
        assert_eq!(funnel[1].went, Some(50));
        assert_eq!(funnel[2].kept, 0.0);
        assert_eq!(funnel[2].lost, 0.5);
        assert_eq!(funnel[2].went, Some(0));
        // a first step of nothing, and one alone
        assert_eq!(funnel_steps(&[series("A", 0.0)])[0].kept, 0.0);
        assert!(funnel_steps(&[]).is_empty());
        // the percents add to 100, the largest remainders up
        let thirds = share_parts(&[series("A", 1.0), series("B", 1.0), series("C", 1.0)]);
        assert_eq!(thirds.iter().map(|part| part.pct).sum::<i64>(), 100);
        assert_eq!(thirds[0].pct, 34);
        assert_eq!(thirds[1].pct, 33);
        assert!((thirds[0].share - 1.0 / 3.0).abs() < 1e-9);
        let two = share_parts(&[series("A", 1.0), series("B", 2.0)]);
        assert_eq!(two.iter().map(|part| part.pct).collect::<Vec<_>>(), [33, 67]);
        // nothing at all
        let none = share_parts(&[series("A", 0.0)]);
        assert_eq!(none[0].pct, 0);
        assert_eq!(none[0].share, 0.0);
    }

    #[test]
    fn the_days() {
        assert!(parse_day("2026-10-17").is_some());
        assert_eq!(parse_day("17/10/2026"), None);
        assert_eq!(parse_day("2026-1-17"), None);
        assert_eq!(parse_day("nope"), None);
        // a week and its start, the last day marked
        let grid = days_grid(&[0, 2, 5, 1, 0, 3, 8], "2026-10-17", None);
        assert_eq!(grid.weeks, 2);
        assert_eq!(grid.cells.len(), 7);
        let today = grid.cells.last().unwrap();
        assert!(today.today);
        assert_eq!((today.week, today.day, today.level, today.value), (1, 5, 4, 8));
        // the busiest day is full, a quarter of it the second level
        assert_eq!(grid.cells[1].level, 2);
        assert_eq!(grid.cells[2].level, 3);
        assert_eq!(grid.cells[3].level, 1);
        assert_eq!(grid.cells[0].level, 0);
        // one week only: the last days, no month word twice
        let narrow = days_grid(&[0, 2, 5, 1, 0, 3, 8], "2026-10-17", Some(1));
        assert_eq!(narrow.weeks, 1);
        assert!(narrow.cells.len() <= 7);
        assert_eq!(narrow.cells.last().unwrap().value, 8);
        // a month starts where the calendar begins
        assert_eq!(grid.months, [MonthMark { week: 0, month: 9 }]);
        // nothing, and nowhere
        assert_eq!(days_grid(&[], "2026-10-17", None), DaysGrid::default());
        assert_eq!(days_grid(&[1], "nope", None), DaysGrid::default());
        // the weeks that fit
        assert_eq!(weeks_that_fit(100.0, 9.0, 2.0, 14.0), 8);
        assert_eq!(weeks_that_fit(10.0, 9.0, 2.0, 14.0), 1);
    }

    #[test]
    fn the_ticks_and_the_sizes() {
        assert_eq!(tick_of(1.0), "ok");
        assert_eq!(tick_of(0.5), "slow");
        assert_eq!(tick_of(0.0), "down");
        assert_eq!((stat_size(1), stat_size(2), stat_size(3), stat_size(4)), (28, 28, 24, 20));
        assert_eq!((stat_columns(4, false), stat_columns(4, true), stat_columns(2, false)), (2, 4, 2));
        assert_eq!(PART_DENSITY.len(), 5);
        assert_eq!(DAY_DENSITY.len(), 4);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["note"]["text"], "mira el embudo");
        assert_eq!(state["snap"]["tall"], 112.0);
        assert_eq!(state["mosaic"].as_array().unwrap().len(), 3);
        assert_eq!(state["rank"], json!([0.0, 0.5, 1.0]));
        assert_eq!(state["funnel"][1]["went"], 50);
        assert_eq!(state["parts"][0]["pct"], 34);
        assert_eq!(state["grid"]["weeks"], 2);
        assert_eq!(state["grid"]["cells"].as_array().unwrap().len(), 7);
        assert_eq!(state["grid"]["months"][0]["month"], 9);
        assert_eq!(state["fit"], 8);
        assert_eq!(state["ticks"]["slow"], "slow");
        assert_eq!(state["sizes"]["three"], 24);
        assert!(state["parsed"]["day"].as_i64().unwrap() > 0);
        assert_eq!(state["summary"][0]["key"], "cells");
    }
}
