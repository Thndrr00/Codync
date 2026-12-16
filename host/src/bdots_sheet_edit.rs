#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/live-files/spreadsheet/edit.ts`,
//! `grid-view.ts` and the live package's `a1.ts` (Apache 2.0): typing into a spreadsheet on the phone — the words a
//! formula's problem gets, where a cell reference goes while a formula is typed, a cell's and a block's address, and
//! what the grid's lines and a merge's box are drawn from.
//!
//! A reference just put at the caret is swapped for the one tapped next, so tapping around picks a cell. A block that
//! touches a merge grows to cover it whole. Only `botInsights` uses this.
//!
//! `bdots_sheet_camera` owns the camera, the axes and the visible and drawn boxes.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::bdots_sheet_camera::{Camera, Frame, GridAxes, GridBox, edge_x, edge_y, pane_origin, visible_box};

/// The workspace of column names the server takes (Excel's 16,384).
pub const MAX_A1_COLS: i64 = 16_384;

/// How many passes a block may take to cover every merge it touches.
pub const MERGE_PASSES: usize = 4;

/// A formula's problem code and the word it gets under `mobile.live.sheet.problem`.
pub const PROBLEM_CODES: &[(&str, &str)] = &[
    ("empty", "empty"),
    ("unexpected", "unexpected"),
    ("unclosed_paren", "paren"),
    ("unclosed_string", "quote"),
    ("unclosed_sheet", "sheetQuote"),
    ("missing_operand", "operand"),
    ("bad_array", "array"),
    ("bad_range", "range"),
    ("bad_sheet", "sheet"),
    ("args", "args"),
    ("too_long", "tooLong"),
    ("too_deep", "tooDeep"),
    ("too_far", "tooFar"),
];

/// Why a cell wasn't written: an i18n key and its parameters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellProblem {
    pub key: String,
    pub params: BTreeMap<String, String>,
}

impl CellProblem {
    fn plain(key: &str) -> CellProblem {
        CellProblem { key: key.to_owned(), params: BTreeMap::new() }
    }

    fn with(key: &str, params: &[(&str, String)]) -> CellProblem {
        CellProblem {
            key: key.to_owned(),
            params: params.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect(),
        }
    }
}

/// Where a reference was just put in a formula.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inserted {
    pub start: usize,
    pub end: usize,
}

/// A reference put into a formula: the text, where the caret goes, and where it sits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InsertRef {
    pub text: String,
    pub caret: usize,
    pub inserted: Inserted,
}

/// A formula's problem in words the bar shows.
pub fn formula_problem(
    code: &str,
    function: Option<&str>,
    min: Option<i64>,
    max: Option<i64>,
    text: Option<&str>,
) -> CellProblem {
    let key = PROBLEM_CODES.iter().find(|(known, _)| *known == code).map_or("unexpected", |(_, word)| *word);
    if code == "args" {
        let low = min.unwrap_or(0);
        return CellProblem::with(
            key,
            &[
                ("fn", function.unwrap_or("").to_owned()),
                ("min", low.to_string()),
                ("max", max.unwrap_or(low).to_string()),
            ],
        );
    }
    if code == "unexpected" || code == "bad_sheet" {
        return CellProblem::with(key, &[("text", text.unwrap_or("").to_owned())]);
    }
    CellProblem::plain(key)
}

/// An edit the sheet refused, in words.
pub fn sheet_problem(reason: Option<&str>) -> CellProblem {
    match reason {
        Some("text_too_long" | "formula_too_long") => CellProblem::plain("tooLong"),
        Some("limit") => CellProblem::plain("limit"),
        Some("merged") => CellProblem::plain("merged"),
        _ => CellProblem::plain("failed"),
    }
}

/// Whether a formula being typed takes a cell reference now: after "=", "(", an operator or the argument separator.
pub fn takes_reference(text: &str, caret: usize, arg_sep: &str) -> bool {
    if !text.starts_with('=') {
        return false;
    }
    let before: String = text.chars().take(caret).collect();
    let trimmed = before.trim_end();
    if trimmed.ends_with(arg_sep) {
        return true;
    }
    matches!(trimmed.chars().last(), Some('=' | '(' | '+' | '-' | '*' | '/' | '^' | '&' | '<' | '>' | ':'))
}

/// Where a byte index falls in `text` at a character index.
fn byte_at(text: &str, characters: usize) -> usize {
    text.char_indices().nth(characters).map_or(text.len(), |(index, _)| index)
}

/// A reference tapped while typing a formula, put where the caret is; one just put there is swapped for the new one.
pub fn insert_reference(text: &str, caret: usize, reference: &str, last: Option<Inserted>) -> InsertRef {
    let at = caret.min(text.chars().count());
    let start = match last {
        Some(inserted) if inserted.end == at => inserted.start,
        _ => at,
    };
    let next = format!("{}{}{}", &text[..byte_at(text, start)], reference, &text[byte_at(text, at)..]);
    let end = start + reference.chars().count();
    InsertRef { text: next, caret: end, inserted: Inserted { start, end } }
}

/// The keys over the keyboard while a formula is typed, in the person's language.
pub fn formula_keys(arg_sep: &str) -> Vec<String> {
    ["=", "(", ")", arg_sep, ":", "$", "+", "-", "*", "/"].into_iter().map(str::to_owned).collect()
}

/// A column's name: 0 to "A", 26 to "AA".
pub fn col_name(index: i64) -> String {
    let mut left = index.max(0).saturating_add(1);
    let mut name = String::new();
    while left > 0 {
        let rest = (left - 1) % 26;
        name.insert(0, char::from(b'A' + rest as u8));
        left = (left - 1) / 26;
    }
    name
}

/// The column a name is ("A" to 0, case-insensitive); none past Excel's columns.
pub fn col_index_of(name: &str) -> Option<i64> {
    let count = name.chars().count();
    if count == 0 || count > 3 {
        return None;
    }
    let mut value = 0;
    for ch in name.chars() {
        let upper = ch.to_ascii_uppercase();
        if !upper.is_ascii_uppercase() {
            return None;
        }
        value = value * 26 + (u32::from(upper) - 64);
    }
    (i64::from(value) <= MAX_A1_COLS).then_some(i64::from(value) - 1)
}

/// Whether a name can be a cell's ("A1").
fn cell_name(name: &str) -> bool {
    let mut chars = name.chars();
    let letters = chars.by_ref().take_while(char::is_ascii_alphabetic).count();
    (1..=3).contains(&letters)
        && name.chars().skip(letters).all(|ch| ch.is_ascii_digit())
        && name.chars().count() > letters
}

/// Whether a name is a row-and-column reference ("R1C1").
fn r1c1_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix('r') else {
        return false;
    };
    let Some((row, column)) = rest.split_once('c') else {
        return false;
    };
    row.chars().all(|ch| ch.is_ascii_digit()) && column.chars().all(|ch| ch.is_ascii_digit())
}

/// A sheet's name as a reference spells it: bare when it can be, else quoted with its quotes doubled.
pub fn quote_sheet_name(name: &str) -> String {
    let mut chars = name.chars();
    let plain = chars.next().is_some_and(|ch| ch.is_alphabetic() || ch == '_')
        && chars.all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.');
    if plain && !cell_name(name) && !r1c1_name(name) {
        name.to_owned()
    } else {
        format!("'{}'", name.replace('\'', "''"))
    }
}

/// A cell's address ("B4").
pub fn cell_label(row: i64, col: i64) -> String {
    format!("{}{}", col_name(col), row + 1)
}

/// A block as the bar and the person's selection say it: "B4", "B2:E9", "B:B", "3:3".
pub fn box_label(r1: i64, c1: i64, r2: i64, c2: i64, size: Option<(i64, i64)>) -> String {
    let top = r1.min(r2);
    let bottom = r1.max(r2);
    let left = c1.min(c2);
    let right = c1.max(c2);
    if let Some((rows, cols)) = size {
        if top == 0 && bottom >= rows - 1 && rows > 1 {
            return format!("{}:{}", col_name(left), col_name(right));
        }
        if left == 0 && right >= cols - 1 && cols > 1 {
            return format!("{}:{}", top + 1, bottom + 1);
        }
    }
    if top == bottom && left == right {
        cell_label(top, left)
    } else {
        format!("{}:{}", cell_label(top, left), cell_label(bottom, right))
    }
}

/// The merge whose top-left cell this is, or that covers it.
pub fn merge_at(row: i64, col: i64, merges: &[GridBox]) -> Option<GridBox> {
    merges.iter().copied().find(|b| row >= b.r1 && row <= b.r2 && col >= b.c1 && col <= b.c2)
}

/// A range from where a drag started to the cell it is over now, in order.
pub fn span_box(a_row: i64, a_col: i64, b_row: i64, b_col: i64) -> GridBox {
    GridBox { r1: a_row.min(b_row), c1: a_col.min(b_col), r2: a_row.max(b_row), c2: a_col.max(b_col) }
}

/// A block grown to cover every merge it touches (a merged block is selected whole).
pub fn with_merges(mut block: GridBox, merges: &[GridBox]) -> GridBox {
    for _ in 0..MERGE_PASSES {
        let mut grew = false;
        for merge in merges {
            if merge.r1 > block.r2 || merge.r2 < block.r1 || merge.c1 > block.c2 || merge.c2 < block.c1 {
                continue;
            }
            let next = GridBox {
                r1: block.r1.min(merge.r1),
                c1: block.c1.min(merge.c1),
                r2: block.r2.max(merge.r2),
                c2: block.c2.max(merge.c2),
            };
            if next != block {
                block = next;
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    block
}

/// The grid's lines on screen as segments (x1, y1, x2, y2, …): every row and column edge the view shows.
pub fn grid_segments(camera: Camera, frame: Frame, axes: &GridAxes) -> Vec<f64> {
    let mut out = Vec::new();
    let rows = axes.row_starts.len() as i64 - 1;
    let cols = axes.col_starts.len() as i64 - 1;
    if rows <= 0 || cols <= 0 {
        return out;
    }
    let seen = visible_box(camera, frame, axes);
    let right = frame.width.min(edge_x(axes.col_starts[cols as usize], cols <= axes.frozen_cols as i64, camera, axes));
    let bottom =
        frame.height.min(edge_y(axes.row_starts[rows as usize], rows <= axes.frozen_rows as i64, camera, axes));
    let origin = pane_origin(axes, camera.s);
    for column in 1..=axes.frozen_cols {
        let x = edge_x(axes.col_starts[column], true, camera, axes);
        out.extend([x, 0.0, x, bottom]);
    }
    for column in (seen.c1.max(axes.frozen_cols as i64) + 1)..=seen.c2.min(cols - 1) + 1 {
        let x = edge_x(axes.col_starts[column as usize], false, camera, axes);
        if x > origin.x && x <= frame.width {
            out.extend([x, 0.0, x, bottom]);
        }
    }
    for row in 1..=axes.frozen_rows {
        let y = edge_y(axes.row_starts[row], true, camera, axes);
        out.extend([0.0, y, right, y]);
    }
    for row in (seen.r1.max(axes.frozen_rows as i64) + 1)..=seen.r2.min(rows - 1) + 1 {
        let y = edge_y(axes.row_starts[row as usize], false, camera, axes);
        if y > origin.y && y <= frame.height {
            out.extend([0.0, y, right, y]);
        }
    }
    out
}

/// A block for the card.
fn box_json(block: GridBox) -> Value {
    json!({ "r1": block.r1, "c1": block.c1, "r2": block.r2, "c2": block.c2 })
}

/// A problem for the card.
fn problem_json(problem: &CellProblem) -> Value {
    json!({ "key": problem.key, "params": problem.params })
}

/// The state the card reads.
pub fn view() -> Value {
    let inserts = insert_reference("=SOMA()", 6, "B2", None);
    let swapped = insert_reference(&inserts.text, inserts.caret, "C3", Some(inserts.inserted));
    let merges = [GridBox { r1: 0, c1: 0, r2: 1, c2: 1 }];
    let axes = GridAxes {
        row_starts: vec![0.0, 10.0, 20.0],
        col_starts: vec![0.0, 10.0, 20.0],
        frozen_rows: 0,
        frozen_cols: 0,
        header_w: 36.0,
    };
    let camera = Camera { x: 0.0, y: 0.0, s: 1.0 };
    let frame = Frame { width: 200.0, height: 200.0 };
    let segments = grid_segments(camera, frame, &axes);
    json!({
        "headline": format!("{} keys · {} lines", formula_keys(";").len(), segments.len() / 4),
        "tone": "accent",
        "icon": "tablecells",
        "problems": {
            "args": problem_json(&formula_problem("args", Some("SOMA"), Some(1), Some(3), None)),
            "paren": problem_json(&formula_problem("unclosed_paren", None, None, None, None)),
            "sheet": problem_json(&formula_problem("bad_sheet", None, None, None, Some("Plan2"))),
            "unknown": problem_json(&formula_problem("weird", None, None, None, None)),
            "limit": problem_json(&sheet_problem(Some("limit"))),
            "merged": problem_json(&sheet_problem(Some("merged"))),
            "failed": problem_json(&sheet_problem(None)),
        },
        "reference": {
            "afterParen": takes_reference("=SOMA(", 6, ";"),
            "afterPlus": takes_reference("=1+", 3, ";"),
            "afterCell": takes_reference("=A1", 3, ";"),
            "notFormula": takes_reference("A1", 2, ";"),
        },
        "insert": {
            "text": inserts.text,
            "caret": inserts.caret,
            "swapped": swapped.text,
            "swappedCaret": swapped.caret,
        },
        "keys": formula_keys(";"),
        "labels": {
            "A": col_name(0),
            "Z": col_name(25),
            "AA": col_name(26),
            "AAA": col_name(702),
            "bad": col_name(-1),
            "index": col_index_of("AA"),
            "indexBad": col_index_of("1"),
            "cell": cell_label(0, 1),
            "cellFar": cell_label(9, 27),
            "box": box_label(0, 0, 9, 1, None),
            "column": box_label(0, 0, 9, 1, Some((10, 2))),
            "row": box_label(0, 0, 9, 1, Some((50, 2))),
        },
        "quotes": {
            "plain": quote_sheet_name("Sales"),
            "spaced": quote_sheet_name("Sheet 2"),
            "apostrophe": quote_sheet_name("It's"),
            "cell": quote_sheet_name("A1"),
            "r1c1": quote_sheet_name("R1C1"),
        },
        "merges": {
            "at": merge_at(1, 1, &merges).map(box_json),
            "none": merge_at(2, 2, &merges).map(box_json),
            "span": box_json(span_box(1, 1, 0, 0)),
            "grown": box_json(with_merges(GridBox { r1: 1, c1: 1, r2: 1, c2: 1 }, &merges)),
        },
        "segments": segments,
        "line": format!("{} · {} keys", inserts.text, formula_keys(";").len()),
        "summary": [
            { "key": "keys", "value": formula_keys(";").len().to_string() },
            { "key": "lines", "value": (segments.len() / 4).to_string() },
            { "key": "columns", "value": MAX_A1_COLS.to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_problems() {
        let args = formula_problem("args", Some("SOMA"), Some(1), Some(3), None);
        assert_eq!(args.key, "args");
        assert_eq!(args.params["fn"], "SOMA");
        assert_eq!(args.params["min"], "1");
        assert_eq!(args.params["max"], "3");
        // a missing max is the min
        let one = formula_problem("args", Some("HOJE"), None, None, None);
        assert_eq!(one.params["min"], "0");
        assert_eq!(one.params["max"], "0");
        assert_eq!(formula_problem("unclosed_paren", None, None, None, None).key, "paren");
        assert_eq!(formula_problem("too_far", None, None, None, None).key, "tooFar");
        let sheet = formula_problem("bad_sheet", None, None, None, Some("Plan2"));
        assert_eq!(sheet.key, "sheet");
        assert_eq!(sheet.params["text"], "Plan2");
        assert_eq!(formula_problem("weird", None, None, None, None).key, "unexpected");
        // the sheet's own refusals
        assert_eq!(sheet_problem(Some("text_too_long")).key, "tooLong");
        assert_eq!(sheet_problem(Some("formula_too_long")).key, "tooLong");
        assert_eq!(sheet_problem(Some("limit")).key, "limit");
        assert_eq!(sheet_problem(Some("merged")).key, "merged");
        assert_eq!(sheet_problem(None).key, "failed");
    }

    #[test]
    fn the_references() {
        assert!(takes_reference("=SOMA(", 6, ";"));
        assert!(takes_reference("=1+", 3, ";"));
        assert!(takes_reference("=SOMA(1;", 8, ";"));
        assert!(takes_reference("=A1:", 4, ";"));
        assert!(!takes_reference("=A1", 3, ";"));
        assert!(!takes_reference("A1", 2, ";"));
        // put where the caret is
        let first = insert_reference("=SOMA()", 6, "B2", None);
        assert_eq!(first.text, "=SOMA(B2)");
        assert_eq!(first.caret, 8);
        assert_eq!(first.inserted, Inserted { start: 6, end: 8 });
        // a reference just put there is swapped for the next
        let next = insert_reference(&first.text, first.caret, "C3", Some(first.inserted));
        assert_eq!(next.text, "=SOMA(C3)");
        assert_eq!(next.caret, 8);
        assert_eq!(next.inserted, Inserted { start: 6, end: 8 });
        // a caret elsewhere writes there
        let middle = insert_reference("=1+", 3, "A1", None);
        assert_eq!(middle.text, "=1+A1");
        assert_eq!(middle.caret, 5);
        assert_eq!(formula_keys(";"), ["=", "(", ")", ";", ":", "$", "+", "-", "*", "/"]);
    }

    #[test]
    fn the_addresses() {
        assert_eq!(col_name(0), "A");
        assert_eq!(col_name(25), "Z");
        assert_eq!(col_name(26), "AA");
        assert_eq!(col_name(701), "ZZ");
        assert_eq!(col_name(702), "AAA");
        assert_eq!(col_name(-1), "");
        assert_eq!(col_index_of("A"), Some(0));
        assert_eq!(col_index_of("a"), Some(0));
        assert_eq!(col_index_of("AA"), Some(26));
        assert_eq!(col_index_of(""), None);
        assert_eq!(col_index_of("AAAA"), None);
        assert_eq!(col_index_of("1"), None);
        assert_eq!(cell_label(0, 1), "B1");
        assert_eq!(cell_label(9, 27), "AB10");
        // a block, whole rows and whole columns
        assert_eq!(box_label(0, 0, 0, 0, None), "A1");
        assert_eq!(box_label(0, 0, 9, 1, None), "A1:B10");
        assert_eq!(box_label(0, 0, 9, 1, Some((10, 2))), "A:B");
        assert_eq!(box_label(0, 0, 9, 1, Some((50, 2))), "1:10");
        // a sheet's name, quoted when it has to be
        assert_eq!(quote_sheet_name("Sales"), "Sales");
        assert_eq!(quote_sheet_name("Plan_2.x"), "Plan_2.x");
        assert_eq!(quote_sheet_name("Sheet 2"), "'Sheet 2'");
        assert_eq!(quote_sheet_name("It's"), "'It''s'");
        assert_eq!(quote_sheet_name("A1"), "'A1'");
        assert_eq!(quote_sheet_name("R1C1"), "'R1C1'");
    }

    #[test]
    fn the_merges_and_the_lines() {
        let merges = [GridBox { r1: 0, c1: 0, r2: 1, c2: 1 }];
        assert_eq!(merge_at(0, 1, &merges), Some(merges[0]));
        assert_eq!(merge_at(2, 2, &merges), None);
        assert_eq!(span_box(1, 1, 0, 0), GridBox { r1: 0, c1: 0, r2: 1, c2: 1 });
        assert_eq!(
            with_merges(GridBox { r1: 1, c1: 1, r2: 1, c2: 1 }, &merges),
            GridBox { r1: 0, c1: 0, r2: 1, c2: 1 }
        );
        assert_eq!(
            with_merges(GridBox { r1: 5, c1: 5, r2: 5, c2: 5 }, &merges),
            GridBox { r1: 5, c1: 5, r2: 5, c2: 5 }
        );
        // the lines the camera shows
        let axes = GridAxes {
            row_starts: vec![0.0, 10.0, 20.0],
            col_starts: vec![0.0, 10.0, 20.0],
            frozen_rows: 0,
            frozen_cols: 0,
            header_w: 36.0,
        };
        let segments = grid_segments(Camera { x: 0.0, y: 0.0, s: 1.0 }, Frame { width: 200.0, height: 200.0 }, &axes);
        assert_eq!(segments.len(), 16);
        assert_eq!(&segments[0..4], [46.0, 0.0, 46.0, 44.0]);
        // an empty sheet draws nothing
        let empty = GridAxes::default();
        assert!(
            grid_segments(Camera { x: 0.0, y: 0.0, s: 1.0 }, Frame { width: 100.0, height: 100.0 }, &empty).is_empty()
        );
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["problems"]["args"]["key"], "args");
        assert_eq!(state["problems"]["args"]["params"]["fn"], "SOMA");
        assert_eq!(state["problems"]["limit"]["key"], "limit");
        assert_eq!(state["reference"]["afterParen"], true);
        assert_eq!(state["reference"]["notFormula"], false);
        assert_eq!(state["insert"]["text"], "=SOMA(B2)");
        assert_eq!(state["insert"]["swapped"], "=SOMA(C3)");
        assert_eq!(state["keys"].as_array().unwrap().len(), 10);
        assert_eq!(state["labels"]["AA"], "AA");
        assert_eq!(state["labels"]["cellFar"], "AB10");
        assert_eq!(state["labels"]["column"], "A:B");
        assert_eq!(state["quotes"]["apostrophe"], "'It''s'");
        assert_eq!(state["merges"]["at"]["r2"], 1);
        assert_eq!(state["merges"]["none"], null);
        assert_eq!(state["segments"].as_array().unwrap().len(), 16);
        assert_eq!(state["summary"][0]["key"], "keys");
    }
}
