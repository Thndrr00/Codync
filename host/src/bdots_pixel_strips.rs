#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/browser/trail-pixels.ts` and `features/agents/month-pixels.ts`
//! (Apache 2.0): the pixels of an agent's trail (a browser or desktop strip, and a step's mark) and of its month on its
//! profile, as cell lists a canvas replays — the same grid, tones and Bayer order as the web so both apps draw the same
//! picture. A month's day with a failure wears a cap in the danger tone; a day without runs, and every day to come, is a
//! dot on the line.
//!
//! The agent's tones come from its color's gradient (the sky follows the workspace's accent). Cells group by color in the
//! order the colors first appear. Only `botInsights` uses this.
//!
//! `bdots_connector_gallery` mixes two hex colors; `bdots_reminders` turns days into a civil date.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// Top and bottom of each agent color.
pub const AGENT_GRADIENTS: &[(&str, &str, &str)] = &[
    ("sky", "#8cc3ff", "#0063d1"),
    ("indigo", "#7d8bff", "#3f4fd6"),
    ("violet", "#ae8cf7", "#6e45d1"),
    ("rose", "#f58aa6", "#c9406a"),
    ("amber", "#f3c25c", "#c07d0b"),
    ("green", "#5fcf8b", "#1f8a4c"),
    ("teal", "#4cd0c0", "#0f8f86"),
    ("graphite", "#9a9a95", "#4a4a47"),
];

/// Points per cell of the step columns.
pub const TRAIL_CELL: f64 = 2.0;

/// The strip's height in cells: seven sits on one line of text.
pub const STRIP_ROWS: i64 = 7;

/// Points per cell in the month's picture.
pub const MONTH_CELL: f64 = 2.0;

/// The month's picture height in cells.
pub const MONTH_ROWS: i64 = 20;

const COLUMN_W: i64 = 3;
const COLUMN_GAP: i64 = 1;
const BAYER: [f64; 16] = [
    0.03125, 0.53125, 0.15625, 0.65625, 0.78125, 0.28125, 0.90625, 0.40625, 0.21875, 0.71875, 0.09375, 0.59375,
    0.96875, 0.46875, 0.84375, 0.34375,
];

/// The cells of one color, in the order the colors first appear.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellGrid {
    order: Vec<String>,
    by_color: BTreeMap<String, Vec<(i64, i64)>>,
}

impl CellGrid {
    /// Adds a cell of `color`.
    pub fn put(&mut self, x: i64, y: i64, color: &str) {
        if !self.by_color.contains_key(color) {
            self.order.push(color.to_owned());
        }
        self.by_color.entry(color.to_owned()).or_default().push((x, y));
    }

    /// The cells grouped by color, in the order the colors first appear.
    pub fn runs(&self) -> Vec<CellRun> {
        self.order
            .iter()
            .map(|color| CellRun { color: color.clone(), cells: self.by_color.get(color).cloned().unwrap_or_default() })
            .collect()
    }
}

/// One color's cells.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellRun {
    pub color: String,
    pub cells: Vec<(i64, i64)>,
}

/// The surface the strip sits on and the danger tone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrailTones {
    pub raised: String,
    pub danger: String,
}

/// A day of the month with runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonthDay {
    pub day: i64,
    pub runs: i64,
    pub failed: i64,
}

/// The surface, the danger tone and the dots' tone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MonthTones {
    pub raised: String,
    pub danger: String,
    pub dot: String,
}

/// A kind of step in a trail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrailKind {
    Open,
    Read,
    Act,
    Shot,
    Failed,
}

impl TrailKind {
    pub fn as_str(self) -> &'static str {
        match self {
            TrailKind::Open => "open",
            TrailKind::Read => "read",
            TrailKind::Act => "act",
            TrailKind::Shot => "shot",
            TrailKind::Failed => "failed",
        }
    }

    pub fn of(kind: &str) -> Option<TrailKind> {
        match kind {
            "open" => Some(TrailKind::Open),
            "read" => Some(TrailKind::Read),
            "act" => Some(TrailKind::Act),
            "shot" => Some(TrailKind::Shot),
            "failed" => Some(TrailKind::Failed),
            _ => None,
        }
    }
}

/// A color's top and bottom, the sky by default.
pub fn gradient_of(color: Option<&str>) -> (&'static str, &'static str) {
    let name = color.unwrap_or("sky");
    AGENT_GRADIENTS
        .iter()
        .find(|(known, _, _)| *known == name)
        .map_or(("#8cc3ff", "#0063d1"), |(_, top, bottom)| (*top, *bottom))
}

/// The agent's body tones: five, deep enough for white eyes when `deep`.
pub fn body_tones(color: Option<&str>, deep: bool) -> Vec<String> {
    let (top, bottom) = gradient_of(color);
    let mix = |a: &str, b: &str, k: f64| crate::bdots_connector_gallery::mix_hex(a, b, k);
    if deep {
        vec![
            mix(bottom, "#000000", 0.5),
            mix(bottom, "#000000", 0.22),
            bottom.to_owned(),
            mix(bottom, top, 0.5),
            top.to_owned(),
        ]
    } else {
        vec![
            mix(bottom, "#000000", 0.38),
            bottom.to_owned(),
            mix(bottom, top, 0.5),
            top.to_owned(),
            mix(top, "#ffffff", 0.5),
        ]
    }
}

/// The small pixel agents' body: deep enough for white eyes (navy on the sky).
pub fn sprite_body(color: Option<&str>) -> String {
    match color.filter(|color| !color.is_empty() && *color != "sky") {
        None => "#04203f".to_owned(),
        Some(color) => crate::bdots_connector_gallery::mix_hex(gradient_of(Some(color)).1, "#000000", 0.45),
    }
}

/// One column, `h` cells up from `base`, dithered between its tones.
pub fn column(grid: &mut CellGrid, x0: i64, w: i64, h: i64, base: i64, palette: &[String]) {
    let last = palette.len().saturating_sub(1);
    for y in 0..h {
        for x in 0..w {
            let fraction = if h <= 1 { 0.5 } else { 1.0 - y as f64 / (h - 1) as f64 };
            let scaled = fraction * last as f64;
            let low = scaled.floor();
            let bayer = BAYER[((((y & 3) << 2) | ((x0 + x) & 3)) as usize) & 15];
            let index = if scaled - low > bayer { low + 1.0 } else { low };
            let color =
                palette.get((index as usize).min(last)).or_else(|| palette.first()).map_or("#888888", String::as_str);
            grid.put(x0 + x, base - y, color);
        }
    }
}

/// The strip's width in cells for that many steps.
pub fn strip_width(steps: i64) -> i64 {
    (steps * (COLUMN_W + COLUMN_GAP) - COLUMN_GAP).max(1)
}

/// The tones of each kind, from the agent's color.
fn trail_palette(kind: TrailKind, color: Option<&str>, tones: &TrailTones) -> Vec<String> {
    let t = body_tones(color, false);
    let at = |index: usize| t.get(index).cloned().unwrap_or_else(|| "#888888".to_owned());
    let mix = |a: &str, b: &str, k: f64| crate::bdots_connector_gallery::mix_hex(a, b, k);
    match kind {
        TrailKind::Open => vec![at(0), at(1), at(2)],
        TrailKind::Read => vec![at(1), at(2), at(3)],
        TrailKind::Act => vec![at(2), at(3), at(4)],
        TrailKind::Shot => vec![mix(&at(3), &tones.raised, 0.35), at(4)],
        TrailKind::Failed => vec![tones.danger.clone(), tones.danger.clone(), mix(&tones.danger, &tones.raised, 0.45)],
    }
}

/// How tall a kind's column is.
fn rows_of(kind: TrailKind, rows: i64) -> i64 {
    if kind == TrailKind::Shot {
        return 2;
    }
    let height = match kind {
        TrailKind::Open | TrailKind::Failed => 1.0,
        TrailKind::Read => 0.7,
        TrailKind::Act => 0.4,
        TrailKind::Shot => 0.0,
    };
    (height * rows as f64).round().max(3.0) as i64
}

/// The steps in order, oldest left: an open the whole column, a read most of it, an action a stub, a print two cells.
pub fn strip_cells(kinds: &[TrailKind], color: Option<&str>, tones: &TrailTones) -> Vec<CellRun> {
    let mut grid = CellGrid::default();
    for (index, kind) in kinds.iter().enumerate() {
        let palette = trail_palette(*kind, color, tones);
        column(
            &mut grid,
            index as i64 * (COLUMN_W + COLUMN_GAP),
            COLUMN_W,
            rows_of(*kind, STRIP_ROWS),
            STRIP_ROWS - 1,
            &palette,
        );
    }
    grid.runs()
}

/// One step's column, marking its line in the list.
pub fn mark_cells(kind: TrailKind, color: Option<&str>, tones: &TrailTones) -> Vec<CellRun> {
    let mut grid = CellGrid::default();
    let palette = trail_palette(kind, color, tones);
    column(&mut grid, 0, COLUMN_W, rows_of(kind, STRIP_ROWS), STRIP_ROWS - 1, &palette);
    grid.runs()
}

/// The month as the server counts it (UTC, like its days): how many days, and which one is today.
pub fn month_now(now_ms: i64) -> (i64, i64) {
    let days = now_ms.div_euclid(86_400_000);
    let (year, month, day) = crate::bdots_reminders::civil_from_days(days);
    (days_in_month(year, month), day)
}

/// How many days a month has.
fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The picture's width in cells for a box that wide: at least three cells a day.
pub fn month_width(width: f64, days: i64) -> i64 {
    ((width / MONTH_CELL).round() as i64).max(days * 3)
}

/// The month's picture: a dithered column per day, a failure's cap, a dot for a day without runs or to come.
pub fn month_cells(
    width: i64,
    days: i64,
    today: i64,
    per_day: &[MonthDay],
    color: Option<&str>,
    tones: &MonthTones,
) -> Vec<CellRun> {
    let t = body_tones(color, false);
    let at = |index: usize| t.get(index).cloned().unwrap_or_else(|| "#888888".to_owned());
    let ok = vec![at(1), at(1), at(2), at(3)];
    let failed = vec![
        tones.danger.clone(),
        tones.danger.clone(),
        crate::bdots_connector_gallery::mix_hex(&tones.danger, &tones.raised, 0.45),
    ];
    let by_day: BTreeMap<i64, MonthDay> = per_day.iter().map(|day| (day.day, *day)).collect();
    let max = per_day.iter().map(|day| day.runs).max().unwrap_or(0).max(1);
    let slot = width as f64 / days as f64;
    let col_w = ((slot * 0.62).floor() as i64).max(2);
    let base = MONTH_ROWS - 1;
    let mut grid = CellGrid::default();
    for day_number in 1..=days {
        let x0 = ((day_number - 1) as f64 * slot + (slot - col_w as f64) / 2.0).round() as i64;
        let day = by_day.get(&day_number);
        if day_number > today || day.map_or(true, |day| day.runs == 0) {
            grid.put(x0 + col_w / 2, base, &tones.dot);
            continue;
        }
        let day = day.copied().unwrap_or_default();
        let h = (((day.runs as f64 / max as f64) * (MONTH_ROWS - 5) as f64).round() as i64).max(2);
        column(&mut grid, x0, col_w, h, base, &ok);
        if day.failed > 0 {
            column(&mut grid, x0, col_w, 2, base - h - 1, &failed);
        }
    }
    grid.runs()
}

/// A run for the card.
fn run_json(run: &CellRun) -> Value {
    json!({
        "color": run.color,
        "cells": run.cells.iter().map(|(x, y)| json!([x, y])).collect::<Vec<_>>(),
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let strip_tones = TrailTones { raised: "#16181d".to_owned(), danger: "#e5484d".to_owned() };
    let kinds = [TrailKind::Open, TrailKind::Read, TrailKind::Act, TrailKind::Shot, TrailKind::Failed];
    let strip = strip_cells(&kinds, Some("rose"), &strip_tones);
    let mark = mark_cells(TrailKind::Act, Some("teal"), &strip_tones);
    let month_tones =
        MonthTones { raised: "#16181d".to_owned(), danger: "#e5484d".to_owned(), dot: "#4a4a47".to_owned() };
    let days = [MonthDay { day: 1, runs: 5, failed: 0 }, MonthDay { day: 2, runs: 10, failed: 1 }];
    let month = month_cells(120, 31, 17, &days, Some("green"), &month_tones);
    let now = 1_792_249_200_000_i64;
    let (days_month, today) = month_now(now);
    json!({
        "headline": format!("{} strip runs · {} month runs", strip.len(), month.len()),
        "tone": "accent",
        "icon": "chart.bar.xaxis",
        "consts": {
            "trailCell": TRAIL_CELL,
            "stripRows": STRIP_ROWS,
            "monthCell": MONTH_CELL,
            "monthRows": MONTH_ROWS,
        },
        "gradients": AGENT_GRADIENTS.iter().map(|(name, top, bottom)| json!({
            "name": name, "top": top, "bottom": bottom,
        })).collect::<Vec<_>>(),
        "tones": {
            "rose": body_tones(Some("rose"), false),
            "roseDeep": body_tones(Some("rose"), true),
            "sky": body_tones(None, false),
            "spriteSky": sprite_body(None),
            "spriteRose": sprite_body(Some("rose")),
        },
        "strip": {
            "width": strip_width(5),
            "runs": strip.iter().map(run_json).collect::<Vec<_>>(),
            "cells": strip.iter().map(|run| run.cells.len()).sum::<usize>(),
            "mark": mark.iter().map(run_json).collect::<Vec<_>>(),
            "markCells": mark.iter().map(|run| run.cells.len()).sum::<usize>(),
        },
        "month": {
            "now": { "days": days_month, "today": today },
            "width": month_width(120.0, days_month),
            "runs": month.iter().map(run_json).collect::<Vec<_>>(),
            "cells": month.iter().map(|run| run.cells.len()).sum::<usize>(),
        },
        "line": format!("{} · {}", strip_width(5), month_width(120.0, days_month)),
        "summary": [
            { "key": "strip", "value": strip_width(5).to_string() },
            { "key": "month", "value": month_width(120.0, days_month).to_string() },
            { "key": "days", "value": days_month.to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tones() -> TrailTones {
        TrailTones { raised: "#16181d".to_owned(), danger: "#e5484d".to_owned() }
    }

    fn month_tones() -> MonthTones {
        MonthTones { raised: "#16181d".to_owned(), danger: "#e5484d".to_owned(), dot: "#4a4a47".to_owned() }
    }

    #[test]
    fn the_tones() {
        assert_eq!(gradient_of(None), ("#8cc3ff", "#0063d1"));
        assert_eq!(gradient_of(Some("rose")), ("#f58aa6", "#c9406a"));
        assert_eq!(gradient_of(Some("nope")), ("#8cc3ff", "#0063d1"));
        assert_eq!(body_tones(Some("nope"), false), body_tones(None, false));
        let shallow = body_tones(Some("rose"), false);
        assert_eq!(shallow.len(), 5);
        assert_eq!(shallow[1], "#c9406a");
        assert_eq!(shallow[3], "#f58aa6");
        // the bottom darkened, then the top lightened
        assert_eq!(shallow[0], crate::bdots_connector_gallery::mix_hex("#c9406a", "#000000", 0.38));
        assert_eq!(shallow[4], crate::bdots_connector_gallery::mix_hex("#f58aa6", "#ffffff", 0.5));
        let deep = body_tones(Some("rose"), true);
        assert_eq!(deep.len(), 5);
        assert_eq!(deep[2], "#c9406a");
        assert_eq!(deep[4], "#f58aa6");
        // the small body: navy on the sky, dark on another color
        assert_eq!(sprite_body(None), "#04203f");
        assert_eq!(sprite_body(Some("sky")), "#04203f");
        assert_eq!(sprite_body(Some("rose")), crate::bdots_connector_gallery::mix_hex("#c9406a", "#000000", 0.45));
        // the grid groups by color in first-seen order
        let mut grid = CellGrid::default();
        grid.put(0, 0, "#a");
        grid.put(1, 0, "#b");
        grid.put(2, 0, "#a");
        let runs = grid.runs();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].color, "#a");
        assert_eq!(runs[0].cells, [(0, 0), (2, 0)]);
        assert_eq!(runs[1].color, "#b");
    }

    #[test]
    fn the_strips() {
        assert_eq!(strip_width(1), 3);
        assert_eq!(strip_width(5), 19);
        assert_eq!(strip_width(0), 1);
        // each step's height: open and failure full, read most, act a stub, shot two cells
        assert_eq!(rows_of(TrailKind::Open, STRIP_ROWS), 7);
        assert_eq!(rows_of(TrailKind::Read, STRIP_ROWS), 5);
        assert_eq!(rows_of(TrailKind::Act, STRIP_ROWS), 3);
        assert_eq!(rows_of(TrailKind::Shot, STRIP_ROWS), 2);
        assert_eq!(rows_of(TrailKind::Failed, STRIP_ROWS), 7);
        // five steps, each three cells wide
        let kinds = [TrailKind::Open, TrailKind::Read, TrailKind::Act, TrailKind::Shot, TrailKind::Failed];
        let strip = strip_cells(&kinds, Some("rose"), &tones());
        assert_eq!(strip.iter().map(|run| run.cells.len()).sum::<usize>(), (7 + 5 + 3 + 2 + 7) * 3);
        assert!(strip.iter().any(|run| run.color == tones().danger));
        // a mark is one column
        let mark = mark_cells(TrailKind::Act, Some("teal"), &tones());
        assert_eq!(mark.iter().map(|run| run.cells.len()).sum::<usize>(), 9);
        assert_eq!(TrailKind::Shot.as_str(), "shot");
        assert_eq!(TrailKind::of("failed"), Some(TrailKind::Failed));
        assert_eq!(TrailKind::of("nope"), None);
    }

    #[test]
    fn the_month() {
        // October 2026, the 17th
        assert_eq!(month_now(1_792_249_200_000), (31, 17));
        // February in a leap year and not
        assert_eq!(month_now(1_709_208_000_000), (29, 29));
        assert_eq!(days_in_month(2026, 4), 30);
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2025, 2), 28);
        assert_eq!(days_in_month(2026, 12), 31);
        // at least three cells a day
        assert_eq!(month_width(120.0, 31), 93);
        assert_eq!(month_width(1000.0, 10), 500);
        // a month: dots on the quiet days, columns with runs, a cap on a failure
        let days = [MonthDay { day: 1, runs: 5, failed: 0 }, MonthDay { day: 2, runs: 10, failed: 1 }];
        let runs = month_cells(120, 31, 17, &days, Some("green"), &month_tones());
        assert!(!runs.is_empty());
        let cells: usize = runs.iter().map(|run| run.cells.len()).sum();
        // 14 days to come (18..31) and 16 quiet days before, each a dot
        let dots = runs.iter().find(|run| run.color == "#4a4a47").map_or(0, |run| run.cells.len());
        assert_eq!(dots, 14 + 15);
        assert!(cells > dots);
        // a day with a failure has the danger tone
        assert!(runs.iter().any(|run| run.color == "#e5484d"));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["gradients"].as_array().unwrap().len(), 8);
        assert_eq!(state["tones"]["rose"][1], "#c9406a");
        assert_eq!(state["tones"]["spriteSky"], "#04203f");
        assert_eq!(state["strip"]["width"], 19);
        assert!(state["strip"]["cells"].as_u64().unwrap() > 0);
        assert_eq!(state["strip"]["markCells"], 9);
        assert_eq!(state["month"]["now"]["days"], 31);
        assert_eq!(state["month"]["now"]["today"], 17);
        assert_eq!(state["month"]["width"], 93);
        assert!(state["month"]["cells"].as_u64().unwrap() > 0);
        assert_eq!(state["summary"][0]["key"], "strip");
    }
}
