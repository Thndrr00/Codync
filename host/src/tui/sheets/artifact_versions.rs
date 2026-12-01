//! An artifact's saved versions, newest first: the title each had, its size, and when it was published, so the user
//! can pick one to restore, or two to compare (`d`).

use super::{App, Buffer, Rect, centered, footer, frame_box, put, row, rput, theme, truncate, u, window};
use crate::tui::l10n::tr;
use crate::tui::manage::{Diff, DiffKind, Versions};
use crate::tui::view::{file_size, when};

pub fn draw(buf: &mut Buffer, area: Rect, _app: &App, v: &Versions) {
    if let Some(diff) = v.diff.as_ref() {
        return diff_view(buf, area, v, diff);
    }
    let t = theme();
    let r = centered(area, 78, 22);
    let title = format!("{} · {}", tr("Versions"), v.title);
    let inner = frame_box(buf, r, t.text, t.panel, Some((&title, t.text)));
    match v.items.as_deref() {
        None => {
            put(buf, inner.x, inner.y, inner.width, &tr("Loading…"), t.dim.patch(t.panel));
        }
        Some([]) => {
            put(buf, inner.x, inner.y, inner.width, &tr("No earlier versions yet"), t.bold.patch(t.panel));
            let note =
                tr("Each publish keeps the HTML it replaces, so this artifact has one once it is published again.");
            put(buf, inner.x, inner.y + 1, inner.width, &note, t.secondary.patch(t.panel));
        }
        Some(items) => {
            let h = usize::from(inner.height.saturating_sub(3));
            let room = usize::from(inner.width.saturating_sub(14));
            for (y, (i, version)) in (inner.y..).zip(items.iter().enumerate().skip(window(v.cursor, h)).take(h)) {
                let base = row(buf, inner, y, i == v.cursor);
                let mark = if v.marked.contains(&version.at) { "◆ " } else { "▤ " };
                let turn = version.turn.map(|turn| format!(" · turn {turn}")).unwrap_or_default();
                let label = format!("{mark}{} · {}{turn}", version.title, file_size(version.size));
                put(buf, inner.x, y, u(room) + 2, &truncate(&label, room + 2), t.text.patch(base));
                rput(buf, inner.right(), y, &when(version.at), t.dim.patch(base));
            }
            let hint = if v.loading {
                Some(tr("Reading the two marked versions…").into_owned())
            } else if v.marked.len() == 1 {
                Some(tr("d marks another to compare").into_owned())
            } else {
                None
            };
            if let Some(line) = hint {
                put(buf, inner.x, inner.bottom() - 2, inner.width, &line, t.amber.patch(t.panel));
            }
        }
    }
    footer(buf, inner, None, "↵ restore · d compare two · esc");
}

/// The two marked versions, line by line, scrolled with ↑↓.
fn diff_view(buf: &mut Buffer, area: Rect, v: &Versions, diff: &Diff) {
    let t = theme();
    let r = centered(area, 118, 32);
    let title = format!("{} · {}", tr("Compare versions"), v.title);
    let inner = frame_box(buf, r, t.text, t.panel, Some((&title, t.text)));
    let header = format!(
        "{}  →  {}",
        v.marked.first().map_or_else(String::new, |at| when(*at)),
        v.marked.get(1).map_or_else(String::new, |at| when(*at))
    );
    put(buf, inner.x, inner.y, inner.width / 2, &header, t.secondary.patch(t.panel));
    let (added, removed, changed) = crate::tui::manage::diff_counts(diff);
    let counts = if changed == 0 {
        format!("+{added} · −{removed}")
    } else {
        format!("+{added} · −{removed} · {changed} {}", tr("changed"))
    };
    rput(buf, inner.right(), inner.y, &counts, t.dim.patch(t.panel));
    let rows = usize::from(inner.height.saturating_sub(4));
    let max = diff.rows.len().saturating_sub(rows);
    v.max_scroll.set(max);
    let start = v.scroll.min(max);
    let half = (inner.width.saturating_sub(1)) / 2;
    let mid = inner.x + half;
    for (y, line) in (inner.y + 2..).zip(diff.rows.iter().skip(start).take(rows)) {
        let style = match line.kind {
            DiffKind::Add => t.green,
            DiffKind::Remove => t.red,
            DiffKind::Change => t.amber,
            DiffKind::Same => t.text,
        }
        .patch(t.panel);
        let number = |at: Option<usize>| at.map_or_else(|| "    ".to_owned(), |at| format!("{at:>4} "));
        let left_number = number(line.left);
        put(buf, inner.x, y, 5, &left_number, t.dim.patch(t.panel));
        if let Some(text) = &line.left_text {
            put(buf, inner.x + 5, y, half.saturating_sub(5), text, style);
        }
        put(buf, mid, y, 1, "│", t.line.patch(t.panel));
        let right_number = number(line.right);
        put(buf, mid + 1, y, 5, &right_number, t.dim.patch(t.panel));
        if let Some(text) = &line.right_text {
            put(buf, mid + 6, y, half.saturating_sub(6), text, style);
        }
    }
    if diff.truncated {
        let note = tr("Large documents: the two ends and the first changed lines are compared.");
        put(buf, inner.x, inner.bottom() - 2, inner.width, &note, t.dim.patch(t.panel));
    }
    footer(buf, inner, None, "↑↓ pgup pgdn scroll · esc back to versions");
}
