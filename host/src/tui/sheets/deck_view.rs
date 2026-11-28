//! A deck, slide by slide: its slides' titles and the speaker notes of the one shown. `n`/`p` move between
//! slides, `a` approves the one shown, and `↵` opens the deck in the browser at that slide.

use super::{App, Buffer, Rect, centered, footer, frame_box, put, row, theme, u, window};
use crate::tui::l10n::tr;
use crate::tui::manage::Deck;
use crate::tui::md::{truncate, wrap};
use ratatui::text::Span;

pub fn draw(buf: &mut Buffer, area: Rect, _app: &App, d: &Deck) {
    let t = theme();
    let r = centered(area, 88, 26);
    let title = d.artifact.provenance.as_ref().and_then(crate::chat::artifacts::Provenance::line).map_or_else(
        || format!("{} · {} {}", tr("Deck"), d.artifact.slides.len(), tr("slides")),
        |line| format!("{} · {line}", d.artifact.title),
    );
    let inner = frame_box(buf, r, t.text, t.panel, Some((&title, t.text)));
    let at = d.slide.min(d.artifact.slides.len().saturating_sub(1));
    let Some(current) = d.artifact.slides.get(at) else { return };
    let heading = format!("{}/{} · {}", at + 1, d.artifact.slides.len(), current.title);
    put(buf, inner.x, inner.y, inner.width, &truncate(&heading, usize::from(inner.width)), t.bold.patch(t.panel));
    // Room for the notes and the footer under the list.
    let room = usize::from(inner.height.saturating_sub(12)).max(1);
    let mut y = inner.y + 2;
    for (i, slide) in d.artifact.slides.iter().enumerate().skip(window(at, room)).take(room) {
        let base = row(buf, inner, y, i == at);
        let label = format!("{} {}. {}", if d.approved(i) { "✓" } else { "·" }, i + 1, slide.title);
        put(buf, inner.x, y, inner.width, &truncate(&label, usize::from(inner.width)), t.text.patch(base));
        y += 1;
    }
    draw_notes(buf, inner, d, at);
    footer(
        buf,
        inner,
        None,
        "n/p slides · a approve · ↵ open · f save · P pdf · G png · i implement · m comments · l links · esc",
    );
}

/// The speaker notes of the slide shown, wrapped at the bottom of the sheet.
fn draw_notes(buf: &mut Buffer, inner: Rect, d: &Deck, at: usize) {
    let t = theme();
    let top = inner.bottom().saturating_sub(8);
    put(buf, inner.x, top, inner.width, &tr("Notes"), t.dim.patch(t.panel));
    let notes = d.artifact.slides.get(at).and_then(|slide| slide.notes.as_deref()).unwrap_or_default();
    if notes.is_empty() {
        put(buf, inner.x, top + 1, inner.width, &tr("No notes for this slide"), t.dim.patch(t.panel));
        return;
    }
    let width = usize::from(inner.width.saturating_sub(1)).max(1);
    let lines = wrap(&[Span::styled(notes.to_owned(), t.secondary)], width, &[], &[]);
    for (i, line) in lines.iter().take(6).enumerate() {
        let text: String = line.spans.iter().map(|span| span.content.as_ref()).collect();
        put(buf, inner.x, top + 1 + u(i), inner.width, &text, t.secondary.patch(t.panel));
    }
}
