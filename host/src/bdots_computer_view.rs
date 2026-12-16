#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/computerView.ts` (Apache 2.0): what a bot has read of a
//! window's elements — the list a first look gives, the numbers it keeps across later looks, and the
//! `+` / `~` / `-` lines a later look sends instead of the whole list again.
//!
//! `bdots_computer_rules` decides what an action needs and `bdots_diff` diffs a file; neither keeps
//! a window's rows. Only `botInsights` uses this.

use serde_json::{Value, json};

/// How many elements a look lists at most when no one says otherwise.
pub const MAX_ELEMENTS: usize = 300;

/// A label is cut here in a row's line.
pub const LABEL_MAX: usize = 80;

/// A value is cut here in a row's line.
pub const VALUE_MAX: usize = 60;

/// The marks a changed list carries: new, changed, gone.
pub const MARKS: [&str; 3] = ["+", "~", "-"];

/// How many changed lines are always worth sending instead of the whole list.
pub const ALWAYS_FEW: usize = 20;

/// What a look's row carries.
pub const ROW_FIELDS: [&str; 4] = ["role", "label", "value", "token"];

/// The empty state a window starts with: no rows read, no numbers known.
pub fn new_view() -> Value {
    json!({ "rows": Value::Null, "shown": "", "maxElements": MAX_ELEMENTS, "next": 0 })
}

/// A row's line: `[12] Button "Save" = "…"`, its role without the `AX` prefix.
pub fn row_line(id: &str, role: &str, label: &str, value: &str) -> String {
    let role = role.strip_prefix("AX").unwrap_or(role);
    let mut out = format!("[{id}] {role}");
    if !label.is_empty() {
        out.push_str(&format!(" \"{}\"", crate::bdots_agent_input::clip(label, LABEL_MAX)));
    }
    if !value.is_empty() {
        out.push_str(&format!(" = \"{}\"", crate::bdots_agent_input::clip(value, VALUE_MAX)));
    }
    out
}

/// The whole list a first look gives: one line per row, under the number the driver gave it.
pub fn list_text(rows: &[Value]) -> String {
    rows.iter()
        .map(|row| {
            row_line(
                &row["index"].as_u64().unwrap_or(0).to_string(),
                row["role"].as_str().unwrap_or(""),
                row["label"].as_str().unwrap_or(""),
                row["value"].as_str().unwrap_or(""),
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The key rows are told apart by: their role and their label.
pub fn group_key(role: &str, label: &str) -> String {
    format!("{role}\u{0}{label}")
}

/// The rows of a look, by the key that tells them apart, in the walk's order.
pub fn groups(rows: &[Value]) -> Vec<(String, Vec<usize>)> {
    let mut out: Vec<(String, Vec<usize>)> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let key = group_key(row["role"].as_str().unwrap_or(""), row["label"].as_str().unwrap_or(""));
        match out.iter_mut().find(|(seen, _)| *seen == key) {
            Some((_, list)) => list.push(index),
            None => out.push((key, vec![index])),
        }
    }
    out
}

/// The numbers a whole read gives: the driver's own, and where the next new one starts.
pub fn whole_ids(rows: &[Value]) -> (Vec<String>, u64) {
    let mut ids: Vec<String> = Vec::with_capacity(rows.len());
    let mut next = 0;
    for row in rows {
        let index = row["index"].as_u64().unwrap_or(0);
        ids.push(index.to_string());
        next = next.max(index.saturating_add(1));
    }
    (ids, next)
}

/// The numbers a bot knows after a newer walk it wasn't shown: a row that is gone, or whose
/// look-alikes changed in number, loses its number.
pub fn follow(known: &[Value], ids: &[String], newer: &[Value]) -> Vec<(String, String)> {
    let before = groups(known);
    let now = groups(newer);
    let mut out: Vec<(String, String)> = Vec::new();
    for (key, same) in before {
        let Some(found) = now.iter().find(|(seen, _)| *seen == key).map(|(_, list)| list) else {
            continue;
        };
        if found.len() != same.len() {
            continue;
        }
        for (at, index) in same.iter().enumerate() {
            let id = ids.get(*index).cloned().unwrap_or_default();
            let token = newer[found[at]]["token"].as_str().unwrap_or("").to_owned();
            out.push((id, token));
        }
    }
    out
}

/// What changed between the list the bot read and this one, as lines for it to read. `None` when so
/// much changed that the whole list is the shorter read.
pub fn read_changes(
    known: &[Value],
    ids: &[String],
    next: u64,
    shown: &str,
    list: &[Value],
    list_shown: &str,
) -> Option<Value> {
    let before = groups(known);
    let now = groups(list);
    let mut added: Vec<String> = Vec::new();
    let mut changed: Vec<String> = Vec::new();
    let mut gone: Vec<String> = Vec::new();
    let mut rows: Vec<(usize, String)> = Vec::new();
    let mut counter = next;
    for (key, same) in &now {
        let prior = before.iter().find(|(seen, _)| seen == key).map(|(_, list)| list);
        match prior {
            Some(prior) if prior.len() == same.len() => {
                for (at, index) in same.iter().enumerate() {
                    let row = &list[*index];
                    let id = ids.get(prior[at]).cloned().unwrap_or_default();
                    let line = row_line(
                        &id,
                        row["role"].as_str().unwrap_or(""),
                        row["label"].as_str().unwrap_or(""),
                        row["value"].as_str().unwrap_or(""),
                    );
                    if row["value"].as_str().unwrap_or("") != known[prior[at]]["value"].as_str().unwrap_or("") {
                        changed.push(format!("~ {line}"));
                    }
                    rows.push((*index, id));
                }
            }
            _ => {
                for index in same {
                    let row = &list[*index];
                    let id = counter.to_string();
                    counter = counter.saturating_add(1);
                    let line = row_line(
                        &id,
                        row["role"].as_str().unwrap_or(""),
                        row["label"].as_str().unwrap_or(""),
                        row["value"].as_str().unwrap_or(""),
                    );
                    added.push(format!("+ {line}"));
                    rows.push((*index, id));
                }
            }
        }
    }
    for (key, prior) in &before {
        if now.iter().any(|(seen, list)| seen == key && list.len() == prior.len()) {
            continue;
        }
        for index in prior {
            let row = &known[*index];
            let id = ids.get(*index).cloned().unwrap_or_default();
            gone.push(format!(
                "- {}",
                row_line(
                    &id,
                    row["role"].as_str().unwrap_or(""),
                    row["label"].as_str().unwrap_or(""),
                    row["value"].as_str().unwrap_or("")
                )
            ));
        }
    }
    let mut lines: Vec<String> = Vec::new();
    lines.extend(added);
    lines.extend(changed);
    lines.extend(gone);
    if lines.len() > ALWAYS_FEW.max(list.len() / 2) {
        return None;
    }
    if list_shown != shown {
        lines.push(if list_shown.is_empty() {
            "It shows no text now.".to_owned()
        } else {
            format!("Text shown now: {list_shown}")
        });
    }
    let mut sorted = rows.clone();
    sorted.sort_by_key(|(index, _)| *index);
    Some(json!({
        "lines": lines,
        "rows": sorted.iter().map(|(_, id)| id).collect::<Vec<_>>(),
        "next": counter,
    }))
}

/// Whether the window shows this text anywhere (a row's label or value, or its static text), case aside.
pub fn shows_text(shown: &str, rows: &[Value], text: &str) -> bool {
    let want = text.trim().to_lowercase();
    if want.is_empty() {
        return false;
    }
    shown.to_lowercase().contains(&want)
        || rows.iter().any(|row| {
            row["label"].as_str().unwrap_or("").to_lowercase().contains(&want)
                || row["value"].as_str().unwrap_or("").to_lowercase().contains(&want)
        })
}

/// How many lines a change sends.
pub fn change_count(lines: &[String]) -> usize {
    lines.iter().filter(|line| MARKS.iter().any(|mark| line.starts_with(mark))).count()
}

/// The mark a line carries, when it carries one.
pub fn mark_of(line: &str) -> Option<&'static str> {
    MARKS.iter().copied().find(|mark| line.starts_with(&format!("{mark} ")))
}

/// How a view reads for a card: how many rows it knows and whether a list was ever read.
pub fn view_state(rows: Option<usize>, known: usize) -> Value {
    match rows {
        Some(rows) => json!({ "read": true, "rows": rows, "known": known }),
        None => json!({ "read": false, "rows": 0, "known": known }),
    }
}

/// Summary rows for the card.
pub fn summary(rows: usize, known: usize, changes: usize) -> Vec<(&'static str, String)> {
    vec![
        ("rows", crate::bdots_desk::compact_count(rows as u64)),
        ("known", crate::bdots_desk::compact_count(known as u64)),
        ("changes", crate::bdots_desk::compact_count(changes as u64)),
        ("max", crate::bdots_desk::compact_count(MAX_ELEMENTS as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(index: u64, role: &str, label: &str, value: &str, token: &str) -> Value {
        json!({ "index": index, "role": role, "label": label, "value": value, "token": token })
    }

    fn ids(rows: &[Value]) -> Vec<String> {
        whole_ids(rows).0
    }

    #[test]
    fn constants() {
        assert_eq!(MAX_ELEMENTS, 300);
        assert_eq!(LABEL_MAX, 80);
        assert_eq!(VALUE_MAX, 60);
        assert_eq!(MARKS.len(), 3);
        assert_eq!(ALWAYS_FEW, 20);
        assert_eq!(ROW_FIELDS.len(), 4);
        assert_eq!(new_view()["rows"], Value::Null);
        assert_eq!(new_view()["maxElements"], 300);
    }

    #[test]
    fn lines() {
        assert_eq!(row_line("12", "AXButton", "Save", ""), "[12] Button \"Save\"");
        assert_eq!(row_line("3", "AXTextField", "", "hello"), "[3] TextField = \"hello\"");
        assert_eq!(row_line("1", "AXGroup", "", ""), "[1] Group");
        assert_eq!(
            row_line("1", "AXGroup", &"x".repeat(200), &"y".repeat(200)).chars().count(),
            "[1] Group \"\" = \"\"".chars().count() + LABEL_MAX + VALUE_MAX
        );
        let rows = vec![row(0, "AXButton", "Save", "", "t0"), row(1, "AXStaticText", "", "hi", "t1")];
        assert_eq!(list_text(&rows), "[0] Button \"Save\"\n[1] StaticText = \"hi\"");
        assert_eq!(list_text(&[]), "");
    }

    #[test]
    fn grouping_and_ids() {
        let rows = vec![
            row(0, "AXButton", "Save", "", "t0"),
            row(1, "AXButton", "Save", "", "t1"),
            row(2, "AXButton", "Cancel", "", "t2"),
        ];
        let grouped = groups(&rows);
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0].1, vec![0, 1]);
        assert_eq!(grouped[1].1, vec![2]);
        let (ids, next) = whole_ids(&rows);
        assert_eq!(ids, ["0", "1", "2"]);
        assert_eq!(next, 3);
        assert_eq!(whole_ids(&[]).1, 0);
        assert_eq!(group_key("AXCell", ""), "AXCell\u{0}");
    }

    #[test]
    fn following() {
        let known = vec![row(0, "AXButton", "Save", "", "a"), row(1, "AXButton", "Cancel", "", "b")];
        let known_ids = ids(&known);
        // the driver renumbered them: the numbers follow their rows
        let newer = vec![row(7, "AXButton", "Cancel", "", "b2"), row(9, "AXButton", "Save", "", "a2")];
        let follow = follow(&known, &known_ids, &newer);
        assert_eq!(follow.len(), 2);
        assert!(follow.contains(&("0".to_owned(), "a2".to_owned())));
        assert!(follow.contains(&("1".to_owned(), "b2".to_owned())));
        // a look-alike gone: both lose their numbers
        let fewer = vec![row(0, "AXButton", "Save", "", "a")];
        assert!(follow(&known, &known_ids, &fewer).is_empty());
    }

    #[test]
    fn reading_changes() {
        let known = vec![row(0, "AXButton", "Save", "", "a"), row(1, "AXStaticText", "", "old", "b")];
        let known_ids = ids(&known);
        let (_, next) = whole_ids(&known);
        // one value changed, one row added
        let list = vec![
            row(0, "AXButton", "Save", "", "a"),
            row(1, "AXStaticText", "", "new", "b"),
            row(2, "AXButton", "Cancel", "", "c"),
        ];
        let changes = read_changes(&known, &known_ids, next, "", &list, "").unwrap();
        let lines = changes["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().any(|line| line.as_str().unwrap().starts_with("+ [2] Button \"Cancel\"")));
        assert!(lines.iter().any(|line| line.as_str().unwrap().starts_with("~ [1] StaticText")));
        assert_eq!(changes["next"], 3);
        assert_eq!(
            change_count(
                &changes["lines"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|l| l.as_str().unwrap_or("").to_owned())
                    .collect::<Vec<_>>()
            ),
            2
        );
    }

    #[test]
    fn changes_that_are_too_many() {
        let known: Vec<Value> =
            (0..100).map(|index| row(index, "AXStaticText", &format!("row {index}"), "", "t")).collect();
        let known_ids = ids(&known);
        let (_, next) = whole_ids(&known);
        // every row replaced: the whole list is shorter
        let list: Vec<Value> = (0..100).map(|index| row(index, "AXButton", &format!("new {index}"), "", "n")).collect();
        assert!(read_changes(&known, &known_ids, next, "", &list, "").is_none());
        // a few changed: the lines are sent
        let mut list = known.clone();
        list[0] = row(0, "AXStaticText", "row 0", "touched", "t");
        assert!(read_changes(&known, &known_ids, next, "", &list, "").is_some());
    }

    #[test]
    fn shown_text() {
        let rows = vec![row(0, "AXButton", "Save", "", "a")];
        assert!(shows_text("hello", &rows, "save"));
        assert!(shows_text("HELLO", &rows, "hello"));
        assert!(shows_text("", &rows, "SAVE"));
        assert!(!shows_text("", &rows, "cancel"));
        assert!(!shows_text("", &rows, "  "));
        let with_text = vec![row(0, "AXTextField", "", "typed", "a")];
        assert!(shows_text("", &with_text, "typed"));
    }

    #[test]
    fn marks_and_state() {
        assert_eq!(mark_of("+ [1] Button"), Some("+"));
        assert_eq!(mark_of("~ [1] Button"), Some("~"));
        assert_eq!(mark_of("- [1] Button"), Some("-"));
        assert!(mark_of("Text shown now: hi").is_none());
        assert!(mark_of("+no space").is_none());
        assert_eq!(view_state(None, 0)["read"], false);
        assert_eq!(view_state(Some(4), 5)["rows"], 4);
        assert_eq!(view_state(Some(4), 5)["known"], 5);
        assert_eq!(summary(4, 5, 2).len(), 4);
    }
}
