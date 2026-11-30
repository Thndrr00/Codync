//! An artifact's collections: each row adds it or takes it out (`space`), `n` names a new one holding it.

use super::{Buffer, Rect, centered, footer, frame_box, put, row, rput, theme, truncate, u, window};
use crate::tui::l10n::tr;
use crate::tui::manage::CollectionPicker;
use crate::tui::view::input_line;

pub fn draw(buf: &mut Buffer, area: Rect, _app: &crate::tui::app::App, p: &CollectionPicker) {
    let t = theme();
    let r = centered(area, 74, 24);
    let title = format!("{} · {}", tr("Collections"), p.title);
    let inner = frame_box(buf, r, t.text, t.panel, Some((&title, t.text)));
    let list_h = usize::from(inner.height.saturating_sub(7));
    if p.items.is_empty() {
        let note = tr("No collections yet. Name one below to keep this artifact in it.");
        put(buf, inner.x, inner.y, inner.width, &note, t.secondary.patch(t.panel));
    } else {
        for (y, (i, collection)) in
            (inner.y..).zip(p.items.iter().enumerate().skip(window(p.cursor, list_h)).take(list_h))
        {
            let base = row(buf, inner, y, i == p.cursor);
            let included = collection.artifact_ids.contains(&p.artifact);
            let mark = if included { "☑" } else { "☐" };
            put(buf, inner.x, y, 2, mark, if included { t.bold } else { t.dim }.patch(base));
            let label = format!("{} · {} {}", collection.name, collection.artifact_ids.len(), tr("artifacts"));
            let room = usize::from(inner.width.saturating_sub(12));
            put(buf, inner.x + 2, y, u(room), &truncate(&label, room), t.text.patch(base));
            let action = if collection.rules.is_some() {
                tr("delete live")
            } else if included {
                tr("in it")
            } else {
                tr("add")
            };
            rput(buf, inner.right(), y, action.as_ref(), t.dim.patch(base));
        }
    }
    if p.busy {
        put(buf, inner.x, inner.bottom() - 4, inner.width, &tr("Saving…"), t.amber.patch(t.panel));
    }
    let y = inner.bottom() - 3;
    put(buf, inner.x, y, 14, &tr("New collection"), if p.editing { t.bold } else { t.secondary }.patch(t.panel));
    input_line(
        buf,
        Rect::new(inner.x + 14, y, inner.width.saturating_sub(14), 1),
        y,
        &p.name,
        "Name | state:in_review kind:page",
        p.editing,
        false,
    );
    if let Some(error) = &p.error {
        put(buf, inner.x, inner.bottom() - 2, inner.width, error, t.red.patch(t.panel));
    }
    let keys = if p.editing { "↵ create · esc back" } else { "↑↓ move · space add or remove · n new · esc" };
    footer(buf, inner, None, keys);
}
