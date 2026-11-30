//! The Review page: every artifact waiting for the user's look, newest first, with the bot that made it, its approval
//! and its age. `↵` or `a` approves the one selected.

use super::{App, Buffer, Rect, centered, footer, frame_box, page_tabs, put, row, rput, theme, u, window};
use crate::tui::l10n::tr;
use crate::tui::manage::Page;
use crate::tui::md::truncate;
use crate::tui::view::when;

pub fn draw(buf: &mut Buffer, area: Rect, _app: &App, r: &crate::tui::manage::Review) {
    let t = theme();
    let rect = centered(area, 90, 26);
    let inner = frame_box(buf, rect, t.text, t.panel, Some((&tr("Review"), t.text)));
    let inner = page_tabs(buf, inner, Page::Review);
    if let Some(error) = &r.error {
        put(buf, inner.x, inner.y, inner.width, error, t.red.patch(t.panel));
    }
    match r.items.as_deref() {
        None => {
            put(buf, inner.x, inner.y, inner.width, &tr("Loading…"), t.dim.patch(t.panel));
        }
        Some([]) => {
            put(buf, inner.x, inner.y, inner.width, &tr("Nothing is waiting for your review"), t.bold.patch(t.panel));
            put(
                buf,
                inner.x,
                inner.y + 1,
                inner.width,
                &tr("Artifacts a bot drafts or sends to review show here until you approve them."),
                t.secondary.patch(t.panel),
            );
        }
        Some(items) => {
            let h = usize::from(inner.height.saturating_sub(3));
            let room = usize::from(inner.width.saturating_sub(12));
            for (y, (i, item)) in (inner.y..).zip(items.iter().enumerate().skip(window(r.cursor, h)).take(h)) {
                let base = row(buf, inner, y, i == r.cursor);
                let title = item["title"].as_str().unwrap_or_default();
                let author = item["author"].as_str().unwrap_or_default();
                let label = format!("▤ {title} · {author}");
                put(buf, inner.x, y, u(room) + 2, &truncate(&label, room + 2), t.text.patch(base));
                let approval = match item["approval"].as_str().unwrap_or_default() {
                    "draft" => tr("Draft"),
                    "in_review" => tr("In review"),
                    "changes_requested" => tr("Changes requested"),
                    _ => tr("Approved"),
                };
                let at = item["at"].as_i64().unwrap_or_default();
                rput(buf, inner.right(), y, &format!("{approval} · {}", when(at)), t.dim.patch(base));
            }
        }
    }
    footer(buf, inner, r.error.as_deref(), "↵ approve · c changes · s review · d draft · r refresh · ⇧←→ pages · esc");
}
