//! A simple line diff of two versions of an artifact's HTML, for the versions sheet: the rows compare the
//! documents line by line, and a long document is compared by its unchanged ends so the table stays small.

/// How a row's line changed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiffKind {
    Same,
    Add,
    Remove,
    Change,
}

/// One row of the comparison: a line on the left and/or the right. A side that is `None` is the gap opposite an
/// added or removed line.
#[derive(Clone, Debug)]
pub struct DiffRow {
    pub left: Option<usize>,
    pub right: Option<usize>,
    pub left_text: Option<String>,
    pub right_text: Option<String>,
    pub kind: DiffKind,
}

/// The rows comparing two documents, and whether the changed middle was compared as one block.
#[derive(Clone, Debug, Default)]
pub struct Diff {
    pub rows: Vec<DiffRow>,
    pub truncated: bool,
}

/// The most lines one side may have for a full comparison.
const MAX_LINES: usize = 1200;
/// The most cells a full table may hold (lines × lines); past it, blocks.
const MAX_CELLS: usize = 400_000;

/// The rows comparing `before` with `after`.
pub fn line_diff(before: &str, after: &str) -> Diff {
    let a: Vec<&str> = before.split('\n').collect();
    let b: Vec<&str> = after.split('\n').collect();
    if a.len() > MAX_LINES || b.len() > MAX_LINES || a.len() * b.len() > MAX_CELLS {
        return blocks(&a, &b);
    }
    // One table cell per pair: the length of the common run from there on.
    let mut table = vec![vec![0u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            table[i][j] = if a[i] == b[j] { table[i + 1][j + 1] + 1 } else { table[i + 1][j].max(table[i][j + 1]) };
        }
    }
    let mut rows = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            rows.push(same(i, j, a[i]));
            i += 1;
            j += 1;
        } else if j < b.len() && (i >= a.len() || table[i][j + 1] >= table[i + 1][j]) {
            rows.push(DiffRow {
                left: None,
                right: Some(j + 1),
                left_text: None,
                right_text: Some(b[j].to_owned()),
                kind: DiffKind::Add,
            });
            j += 1;
        } else {
            rows.push(DiffRow {
                left: Some(i + 1),
                right: None,
                left_text: Some(a[i].to_owned()),
                right_text: None,
                kind: DiffKind::Remove,
            });
            i += 1;
        }
    }
    Diff { rows: pair(rows), truncated: false }
}

/// What both documents start and end with is kept; the changed middle is one removed and one added block.
fn blocks(a: &[&str], b: &[&str]) -> Diff {
    let mut start = 0;
    while start < a.len() && start < b.len() && a[start] == b[start] {
        start += 1;
    }
    let mut end = 0;
    while end < a.len() - start && end < b.len() - start && a[a.len() - 1 - end] == b[b.len() - 1 - end] {
        end += 1;
    }
    let mut rows = Vec::new();
    for i in 0..start {
        rows.push(same(i, i, a[i]));
    }
    let left_end = a.len() - end;
    let right_end = b.len() - end;
    let middle = (left_end - start).max(right_end - start);
    let shown = middle.min(MAX_LINES);
    for k in 0..shown {
        let left = start + k < left_end;
        let right = start + k < right_end;
        rows.push(DiffRow {
            left: left.then_some(start + k + 1),
            right: right.then_some(start + k + 1),
            left_text: left.then(|| a[start + k].to_owned()),
            right_text: right.then(|| b[start + k].to_owned()),
            kind: DiffKind::Change,
        });
    }
    if middle > shown {
        let note = format!("{} more changed lines", middle - shown);
        rows.push(DiffRow {
            left: None,
            right: None,
            left_text: Some(note.clone()),
            right_text: Some(note),
            kind: DiffKind::Change,
        });
    }
    for k in 0..end {
        rows.push(same(a.len() - end + k, b.len() - end + k, a[a.len() - end + k]));
    }
    Diff { rows, truncated: true }
}

fn same(left: usize, right: usize, text: &str) -> DiffRow {
    DiffRow {
        left: Some(left + 1),
        right: Some(right + 1),
        left_text: Some(text.to_owned()),
        right_text: Some(text.to_owned()),
        kind: DiffKind::Same,
    }
}

/// A removed line next to an added one reads as a changed line: one row with both sides, either order.
fn pair(rows: Vec<DiffRow>) -> Vec<DiffRow> {
    let mut paired = Vec::with_capacity(rows.len());
    let mut i = 0;
    while i < rows.len() {
        let next = rows.get(i + 1);
        let removed_then_added =
            rows[i].kind == DiffKind::Remove && next.is_some_and(|next| next.kind == DiffKind::Add);
        let added_then_removed =
            rows[i].kind == DiffKind::Add && next.is_some_and(|next| next.kind == DiffKind::Remove);
        if removed_then_added || added_then_removed {
            let other = &rows[i + 1];
            let (removed, added) = if removed_then_added { (&rows[i], other) } else { (other, &rows[i]) };
            paired.push(DiffRow {
                left: removed.left,
                right: added.right,
                left_text: removed.left_text.clone(),
                right_text: added.right_text.clone(),
                kind: DiffKind::Change,
            });
            i += 2;
        } else {
            paired.push(rows[i].clone());
            i += 1;
        }
    }
    paired
}

/// How many lines the two versions add, remove and change, for the sheet's summary line.
pub fn counts(diff: &Diff) -> (usize, usize, usize) {
    let mut added = 0;
    let mut removed = 0;
    let mut changed = 0;
    for row in &diff.rows {
        match row.kind {
            DiffKind::Add => added += 1,
            DiffKind::Remove => removed += 1,
            DiffKind::Change => changed += 1,
            DiffKind::Same => {}
        }
    }
    (added, removed, changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(diff: &Diff) -> Vec<String> {
        diff.rows
            .iter()
            .map(|row| {
                let side = |number: Option<usize>, text: &Option<String>| match (number, text) {
                    (Some(n), Some(text)) => format!("{n}:{text}"),
                    _ => String::new(),
                };
                format!("{}|{}", side(row.left, &row.left_text), side(row.right, &row.right_text))
            })
            .collect()
    }

    #[test]
    fn unchanged_lines_are_paired_and_a_changed_line_keeps_both_sides() {
        let diff = line_diff("one\ntwo\nthree", "one\nTWO\nthree");
        assert_eq!(drawn(&diff), ["1:one|1:one", "2:two|2:TWO", "3:three|3:three"]);
        assert_eq!(diff.rows[1].kind, DiffKind::Change);
        assert_eq!(counts(&diff), (0, 0, 1));
    }

    #[test]
    fn added_and_removed_lines_say_which_side_they_are_on() {
        let added = line_diff("a\nb", "a\nb\nc");
        assert_eq!(drawn(&added), ["1:a|1:a", "2:b|2:b", "|3:c"]);
        assert_eq!(added.rows[2].kind, DiffKind::Add);
        let removed = line_diff("a\nb\nc", "a\nc");
        assert_eq!(drawn(&removed), ["1:a|1:a", "2:b|", "3:c|2:c"]);
        assert_eq!(removed.rows[1].kind, DiffKind::Remove);
        assert_eq!(counts(&added), (1, 0, 0));
        assert_eq!(counts(&removed), (0, 1, 0));
    }

    #[test]
    fn equal_documents_are_all_unchanged() {
        let diff = line_diff("<h1>Hi</h1>\n<p>Same</p>", "<h1>Hi</h1>\n<p>Same</p>");
        assert!(!diff.truncated);
        assert_eq!(diff.rows.len(), 2);
        assert_eq!(counts(&diff), (0, 0, 0));
    }
}
