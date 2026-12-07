//! The Review page: every artifact waiting for the user's look, newest first, with the bot that made it, its approval
//! and its age. `↵` or `a` approves the one selected; `m` approves it with a note.

use super::{App, Buffer, Rect, centered, footer, frame_box, page_tabs, put, row, rput, theme, u, window};
use crate::tui::l10n::tr;
use crate::tui::manage::{Page, ReviewRoom, ReviewRoomLine};
use crate::tui::md::truncate;
use crate::tui::view::when;

pub fn draw(buf: &mut Buffer, area: Rect, _app: &App, r: &crate::tui::manage::Review) {
    if let Some(room) = &r.room {
        draw_room(buf, area, room);
        return;
    }
    let t = theme();
    let rect = centered(area, 90, 26);
    let inner = frame_box(buf, rect, t.text, t.panel, Some((&tr("Review"), t.text)));
    let inner = page_tabs(buf, inner, Page::Review);
    // A note with a verdict: what the bot reads with it.
    if let Some((approval, note)) = &r.note {
        let label = match approval.as_str() {
            "changes_requested" => tr("What should change"),
            "in_review" => tr("Note with the review"),
            "draft" => tr("Note back to draft"),
            _ => tr("Note with the approval"),
        };
        put(
            buf,
            inner.x,
            inner.y,
            inner.width,
            &truncate(&format!("{label}: {note}▏"), usize::from(inner.width)),
            t.bold.patch(t.panel),
        );
        footer(buf, inner, r.error.as_deref(), "↵ send it with the verdict · esc cancel");
        return;
    }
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
                let approval = approval_label(item["approval"].as_str().unwrap_or_default());
                let at = item["at"].as_i64().unwrap_or_default();
                rput(buf, inner.right(), y, &format!("{approval} · {}", when(at)), t.dim.patch(base));
            }
        }
    }
    footer(
        buf,
        inner,
        r.error.as_deref(),
        "↵ approve · m approve with a note · o room · c changes · s review · d draft · r refresh · ⇧←→ pages · esc",
    );
}

/// The review room over the inbox: the comparison and the comments, with the verdict keys.
fn draw_room(buf: &mut Buffer, area: Rect, room: &ReviewRoom) {
    let t = theme();
    let rect = centered(area, 90, 26);
    let inner = frame_box(buf, rect, t.text, t.panel, Some((&tr("Review room"), t.text)));
    let Some(data) = &room.data else {
        let text = room.error.clone().unwrap_or_else(|| tr("Loading…").into_owned());
        put(buf, inner.x, inner.y, inner.width, &text, t.dim.patch(t.panel));
        footer(buf, inner, room.error.as_deref(), "r retry · esc back");
        return;
    };
    let title = data["artifact"]["title"].as_str().unwrap_or_default();
    let approval = approval_label(data["artifact"]["approval"].as_str().unwrap_or_default());
    put(buf, inner.x, inner.y, inner.width, &truncate(title, usize::from(inner.width)), t.bold.patch(t.panel));
    rput(buf, inner.right(), inner.y, &approval, t.dim.patch(t.panel));
    let lines = room.lines();
    let h = usize::from(inner.height.saturating_sub(4));
    let width = usize::from(inner.width);
    for (y, (i, (text, kind))) in (inner.y + 1..).zip(lines.iter().enumerate().skip(window(room.scroll, h)).take(h)) {
        let style = match kind {
            ReviewRoomLine::Heading => t.bold,
            ReviewRoomLine::Added => t.green,
            ReviewRoomLine::Removed => t.red,
            ReviewRoomLine::Text => t.text,
            ReviewRoomLine::Dim => t.dim,
        };
        let base = row(buf, inner, y, i == room.scroll);
        put(buf, inner.x, y, inner.width, &truncate(&tr(text), width), style.patch(base));
    }
    if let Some(note) = &room.note {
        let y = inner.bottom().saturating_sub(2);
        put(buf, inner.x, y, inner.width, &format!("{}: {note}▏", tr("What to change")), t.text.patch(t.panel));
        footer(buf, inner, room.error.as_deref(), "↵ send to the bot · esc cancel");
    } else {
        footer(
            buf,
            inner,
            room.error.as_deref(),
            "a approve · c request changes · v older version · r refresh · esc back",
        );
    }
}

/// What the apps call an approval state.
fn approval_label(approval: &str) -> std::borrow::Cow<'static, str> {
    match approval {
        "draft" => tr("Draft"),
        "in_review" => tr("In review"),
        "changes_requested" => tr("Changes requested"),
        _ => tr("Approved"),
    }
}
