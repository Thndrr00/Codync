//! An artifact's saved versions, newest first: the title each had, its size, and when it was published, so the user
//! can pick one to restore.

use super::{App, Buffer, Rect, centered, footer, frame_box, put, row, rput, theme, truncate, u, window};
use crate::tui::l10n::tr;
use crate::tui::manage::Versions;
use crate::tui::view::{file_size, when};

pub fn draw(buf: &mut Buffer, area: Rect, _app: &App, v: &Versions) {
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
            let room = usize::from(inner.width.saturating_sub(12));
            for (y, (i, version)) in (inner.y..).zip(items.iter().enumerate().skip(window(v.cursor, h)).take(h)) {
                let base = row(buf, inner, y, i == v.cursor);
                let label = format!("▤ {} · {}", version.title, file_size(version.size));
                put(buf, inner.x, y, u(room) + 2, &truncate(&label, room + 2), t.text.patch(base));
                rput(buf, inner.right(), y, &when(version.at), t.dim.patch(base));
            }
        }
    }
    footer(buf, inner, None, "↵ restore this version · esc");
}
