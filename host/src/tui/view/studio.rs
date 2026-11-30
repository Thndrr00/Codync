//! The read-only OpenDesign studio page (`studioOverview`): state, catalog, projects, render queue,
//! backups and update status in one scrolling list.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::super::app::App;
use super::super::l10n::tr;
use super::super::manage::Studio;
use super::buffer::{centered, frame_box, hline, put};
use super::style::theme;

pub(super) fn studio(buf: &mut Buffer, area: Rect, _app: &App, s: &Studio) {
    let t = theme();
    let r = centered(area, 90, 30);
    let title = tr("OpenDesign");
    let inner = frame_box(buf, r, t.text, t.panel, Some((title.as_ref(), t.text)));
    hline(buf, inner.x, inner.bottom() - 2, inner.width, t.dim.patch(t.panel));
    put(buf, inner.x, inner.bottom() - 1, inner.width, " ↑↓ scroll · r refresh · esc close", t.dim.patch(t.panel));
    let body = Rect::new(inner.x, inner.y, inner.width, inner.height.saturating_sub(2));
    if let Some(error) = &s.error {
        put(buf, body.x, body.y, body.width, &format!(" {error}"), t.red.patch(t.panel));
        return;
    }
    if s.overview.is_none() {
        put(buf, body.x, body.y, body.width, " Loading…", t.dim.patch(t.panel));
        return;
    }
    let rows = s.rows();
    if rows.is_empty() {
        put(buf, body.x, body.y, body.width, " Nothing to show.", t.dim.patch(t.panel));
        return;
    }
    let room = usize::from(body.height);
    let first = s.scroll.min(rows.len().saturating_sub(room));
    for (offset, (label, detail)) in rows.iter().enumerate().skip(first).take(room) {
        let y = body.y + (offset - first) as u16;
        if detail.is_empty() {
            put(buf, body.x, y, body.width, &format!(" {}", tr(label)), t.bold.patch(t.panel));
        } else {
            put(buf, body.x, y, 30, &format!(" {}", tr(label)), t.secondary.patch(t.panel));
            put(buf, body.x + 30, y, body.width.saturating_sub(30), detail, t.text.patch(t.panel));
        }
    }
}
