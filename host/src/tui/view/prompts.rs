//! The image prompt catalog page: briefs grouped by category, the selected one's text under the
//! list. `c` copies the whole brief.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};

use super::super::app::App;
use super::super::l10n::tr;
use super::super::manage::Prompts;
use super::super::md::{self, truncate};
use super::buffer::{centered, frame_box, hline, put, put_line, restyle, rput, u};
use super::style::theme;

pub(super) fn prompts(buf: &mut Buffer, area: Rect, _app: &App, p: &Prompts) {
    let t = theme();
    let r = centered(area, 90, 30);
    let title = tr("Image prompts");
    let inner = frame_box(buf, r, t.text, t.panel, Some((title.as_ref(), t.text)));
    hline(buf, inner.x, inner.bottom() - 2, inner.width, t.dim.patch(t.panel));
    put(buf, inner.x, inner.bottom() - 1, inner.width, " c copy · ↑↓ move · esc close", t.dim.patch(t.panel));
    let body = Rect::new(inner.x, inner.y, inner.width, inner.height.saturating_sub(2));
    if let Some(error) = &p.error {
        put(buf, body.x, body.y, body.width, &format!(" {error}"), t.red.patch(t.panel));
        return;
    }
    let Some(items) = &p.items else {
        put(buf, body.x, body.y, body.width, " Loading…", t.dim.patch(t.panel));
        return;
    };
    if items.is_empty() {
        put(buf, body.x, body.y, body.width, " No prompts.", t.dim.patch(t.panel));
        return;
    }
    // Rows on top (a screenful at most), the selected brief wrapped under them.
    let list_h = usize::from(body.height).saturating_sub(8).max(3);
    let first = p.cursor.saturating_sub(list_h.saturating_sub(1));
    let mut y = body.y;
    for (i, prompt) in items.iter().enumerate().skip(first).take(list_h) {
        let sel = i == p.cursor;
        let base = if sel {
            restyle(buf, Rect::new(body.x - 1, y, body.width + 2, 1), t.sel);
            t.sel
        } else {
            t.panel
        };
        let name = prompt["name"].as_str().unwrap_or_default();
        let aspect = prompt["aspect"].as_str().unwrap_or_default();
        let category = prompt["category"].as_str().unwrap_or_default();
        put(buf, body.x, y, 2, if sel { "›" } else { " " }, t.dim.patch(base));
        let nx = put(buf, body.x + 2, y, 30, &truncate(name, 30), t.bold.patch(base)) + 1;
        rput(buf, body.right(), y, &format!("{category} · {aspect}"), t.dim.patch(base));
        let room = usize::from(body.right().saturating_sub(nx + 2));
        put(buf, nx, y, u(room), &truncate(&text_of(prompt), room), t.secondary.patch(base));
        y += 1;
    }
    let top = body.y + u(list_h) + 1;
    if top >= body.bottom() {
        return;
    }
    let detail = p.selected().map(text_of).unwrap_or_default();
    let lines: Vec<Line> =
        md::wrap(&[Span::styled(detail, t.text)], usize::from(body.width), &[Span::raw(" ")], &[Span::raw(" ")]);
    for (i, line) in lines.iter().take(usize::from(body.bottom() - top)).enumerate() {
        put_line(buf, body.x, top + u(i), body.width, line);
    }
}

/// The brief itself, one line for the list row.
fn text_of(prompt: &serde_json::Value) -> String {
    prompt["prompt"].as_str().unwrap_or_default().replace('\n', " ")
}
