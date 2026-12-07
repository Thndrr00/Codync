//! A read-only list page shared by the studio overview and the shared design projects: a title,
//! label/detail rows, a loading or error line, and a footer. A list whose rows can be acted on
//! passes its own style per row.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use super::super::l10n::tr;
use super::buffer::{centered, frame_box, hline, put};
use super::style::theme;

pub(super) struct InfoPage<'a> {
    pub title: &'a str,
    pub rows: &'a [(String, String)],
    pub error: Option<&'a str>,
    pub loading: bool,
    pub scroll: usize,
    pub footer: &'a str,
}

pub(super) fn info_page(buf: &mut Buffer, area: Rect, page: InfoPage<'_>) {
    page_with_styles(buf, area, page, &[]);
}

pub(super) fn page_with_styles(buf: &mut Buffer, area: Rect, page: InfoPage<'_>, styles: &[Option<Style>]) {
    let t = theme();
    let r = centered(area, 90, 30);
    let title = tr(page.title);
    let inner = frame_box(buf, r, t.text, t.panel, Some((title.as_ref(), t.text)));
    hline(buf, inner.x, inner.bottom() - 2, inner.width, t.dim.patch(t.panel));
    put(buf, inner.x, inner.bottom() - 1, inner.width, page.footer, t.dim.patch(t.panel));
    let body = Rect::new(inner.x, inner.y, inner.width, inner.height.saturating_sub(2));
    if let Some(error) = page.error {
        put(buf, body.x, body.y, body.width, &format!(" {error}"), t.red.patch(t.panel));
        return;
    }
    if page.loading {
        put(buf, body.x, body.y, body.width, " Loading…", t.dim.patch(t.panel));
        return;
    }
    if page.rows.is_empty() {
        put(buf, body.x, body.y, body.width, " Nothing to show.", t.dim.patch(t.panel));
        return;
    }
    let room = usize::from(body.height);
    let first = page.scroll.min(page.rows.len().saturating_sub(room));
    for (offset, (label, detail)) in page.rows.iter().enumerate().skip(first).take(room) {
        let y = body.y + (offset - first) as u16;
        if let Some(style) = styles.get(offset).copied().flatten() {
            put(buf, body.x, y, body.width, &format!(" {}", tr(label)), style);
            if !detail.is_empty() {
                put(buf, body.x + 30, y, body.width.saturating_sub(30), detail, style);
            }
        } else if detail.is_empty() {
            put(buf, body.x, y, body.width, &format!(" {}", tr(label)), t.bold.patch(t.panel));
        } else {
            put(buf, body.x, y, 30, &format!(" {}", tr(label)), t.secondary.patch(t.panel));
            put(buf, body.x + 30, y, body.width.saturating_sub(30), detail, t.text.patch(t.panel));
        }
    }
}
