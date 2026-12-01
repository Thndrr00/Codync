//! The command palette over the host's global search.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::Palette;
use super::super::md::truncate;
use super::buffer::{centered, frame_box, put, restyle};
use super::overlay::field_line;
use super::style::theme;

pub(super) fn palette(buf: &mut Buffer, area: Rect, p: &Palette) {
    let t = theme();
    let r = centered(area, 82, 26);
    let inner = frame_box(buf, r, t.text, t.panel, Some(("Search everything", t.text)));
    field_line(
        buf,
        Rect::new(inner.x, inner.y, inner.width.saturating_sub(12), 1),
        inner.y,
        &p.query,
        "bots, messages, artifacts, files, routines, settings",
        true,
    );
    let list_top = inner.y + 2;
    let list_h = usize::from(inner.bottom().saturating_sub(list_top + 2));
    if p.loading {
        put(buf, inner.x, list_top, inner.width, "Searching…", t.secondary.patch(t.panel));
    } else if p.results.is_empty() {
        put(buf, inner.x, list_top, inner.width, "Type to search everything.", t.secondary.patch(t.panel));
    }
    let off = p.cursor.saturating_sub(list_h.saturating_sub(1));
    for (i, row) in p.results.iter().enumerate().skip(off).take(list_h) {
        let y = list_top + u16::try_from(i - off).unwrap_or(0);
        let selected = i == p.cursor;
        let base = if selected { t.sel } else { t.panel };
        if selected {
            restyle(buf, Rect::new(inner.x - 1, y, inner.width + 2, 1), t.sel);
        }
        put(buf, inner.x, y, 2, "›", t.secondary.patch(base));
        put(buf, inner.x + 3, y, 24, row["title"].as_str().unwrap_or_default(), t.bold.patch(base));
        let subtitle = row["subtitle"].as_str().unwrap_or_default();
        if !subtitle.is_empty() {
            let room = inner.width.saturating_sub(29);
            put(buf, inner.x + 28, y, room, &truncate(subtitle, usize::from(room)), t.secondary.patch(base));
        }
    }
    let hint = format!("{} result(s) · ↵ opens · esc closes", p.results.len());
    put(buf, inner.x, inner.bottom().saturating_sub(1), inner.width, &hint, t.dim.patch(t.panel));
}
