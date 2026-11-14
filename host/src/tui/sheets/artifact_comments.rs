//! An artifact's anchored comments, newest first, with a box to add one: the text, and an optional selector naming the
//! node it points at.

use super::{App, Buffer, Rect, centered, footer, frame_box, put, theme, truncate, u};
use crate::tui::l10n::tr;
use crate::tui::manage::{CommentField, Comments};
use crate::tui::view::{input_line, when};

pub fn draw(buf: &mut Buffer, area: Rect, _app: &App, c: &Comments) {
    let t = theme();
    let r = centered(area, 86, 26);
    let title = format!("{} · {}", tr("Comments"), c.title);
    let inner = frame_box(buf, r, t.text, t.panel, Some((&title, t.text)));
    let list_bottom = inner.bottom().saturating_sub(8);
    let row_h = usize::from(list_bottom.saturating_sub(inner.y)) / 2;
    let room = usize::from(inner.width.saturating_sub(1));
    match c.items.as_deref() {
        None => {
            put(buf, inner.x, inner.y, inner.width, &tr("Loading…"), t.dim.patch(t.panel));
        }
        Some([]) => {
            put(
                buf,
                inner.x,
                inner.y,
                inner.width,
                &tr("No comments yet. Point at a node and say what to change."),
                t.bold.patch(t.panel),
            );
        }
        Some(items) => {
            for (i, comment) in items.iter().take(row_h).enumerate() {
                let y = inner.y + u(i * 2);
                let text = comment.text.replace('\n', " ");
                put(buf, inner.x, y, inner.width, &truncate(&text, room), t.text.patch(t.panel));
                let meta = match comment.selector.trim() {
                    "" => when(comment.at),
                    selector => format!("{selector} · {}", when(comment.at)),
                };
                put(buf, inner.x, y + 1, inner.width, &truncate(&meta, room), t.dim.patch(t.panel));
            }
        }
    }
    let label_w = 10u16;
    let vx = inner.x + label_w;
    let vw = inner.width.saturating_sub(label_w);
    let text_y = inner.bottom().saturating_sub(4);
    let selector_y = inner.bottom().saturating_sub(3);
    let active = |field: CommentField| c.field == field;
    put(
        buf,
        inner.x,
        text_y,
        label_w,
        &tr("Comment"),
        if active(CommentField::Text) { t.bold } else { t.secondary }.patch(t.panel),
    );
    input_line(
        buf,
        Rect::new(vx, text_y, vw, 1),
        text_y,
        &c.text,
        "What to change here",
        active(CommentField::Text),
        false,
    );
    put(
        buf,
        inner.x,
        selector_y,
        label_w,
        &tr("Selector"),
        if active(CommentField::Selector) { t.bold } else { t.secondary }.patch(t.panel),
    );
    input_line(
        buf,
        Rect::new(vx, selector_y, vw, 1),
        selector_y,
        &c.selector,
        "#pricing .card (optional)",
        active(CommentField::Selector),
        false,
    );
    if c.saving {
        put(buf, inner.x, selector_y + 1, inner.width, &tr("Adding…"), t.dim.patch(t.panel));
    }
    footer(buf, inner, c.error.as_deref(), "tab field · ↵ add · esc close");
}
