//! A bot's Library tab: its collections, its artifacts and the files shared in its chat, newest first, with a
//! search field (`/`) and a batch export (`E`).

use super::{App, Buffer, Rect, centered, footer, frame_box, name_of, page_tabs, put, restyle, rput, theme, u, window};
use crate::chat::artifacts::Artifact;
use crate::tui::l10n::tr;
use crate::tui::manage::{Library, LibraryItem, LibraryRow, Page};
use crate::tui::md::truncate;
use crate::tui::view::{file_size, input_line, when};
use chrono::TimeZone as _;

pub fn draw(buf: &mut Buffer, area: Rect, app: &App, l: &Library) {
    let t = theme();
    let r = centered(area, 100, 28);
    let title = name_of(app, &l.bot);
    let inner = frame_box(buf, r, t.text, t.panel, Some((&title, t.text)));
    let inner = page_tabs(buf, inner, Page::Library);
    input_line(
        buf,
        Rect::new(inner.x, inner.y, inner.width, 1),
        inner.y,
        &l.query,
        "Search artifacts",
        l.searching,
        true,
    );
    if !l.searching && l.collection.is_some() {
        rput(buf, inner.right(), inner.y, "esc shows everything", t.dim.patch(t.panel));
    }
    let body = Rect::new(inner.x, inner.y + 2, inner.width, inner.height.saturating_sub(2));
    if l.query.text.trim().is_empty() {
        items_view(buf, body, l);
    } else {
        results_view(buf, body, l);
    }
    if let Some(export) = app.exporting.as_ref().filter(|export| export.bot == l.bot) {
        let done = (export.done + 1).min(export.total);
        let line = format!("{} {done}/{} · {}", tr("Exporting"), export.total, export.title);
        let room = usize::from(inner.width);
        put(buf, inner.x, inner.bottom() - 2, inner.width, &truncate(&line, room), t.amber.patch(t.panel));
    }
    let keys = if l.searching {
        "↵ open · ↑↓ move · esc clears"
    } else {
        "↵ open · f save · P pdf · G png · l links · v versions · m comments · c collect · n new · E export · d del · esc"
    };
    footer(buf, inner, None, keys);
}

/// The Library's collections and items, under their headings, or why there is nothing.
fn items_view(buf: &mut Buffer, body: Rect, l: &Library) {
    let t = theme();
    let Some(items) = l.items.as_deref() else {
        put(buf, body.x, body.y, body.width, &tr("Loading…"), t.dim.patch(t.panel));
        return;
    };
    let rows = l.rows();
    if rows.is_empty() {
        let (head, note) = if l.collection.is_some() {
            (tr("This collection is empty"), tr("Add artifacts to it from an artifact's collections (c).").into_owned())
        } else {
            (
                tr("Library is empty"),
                tr("Artifacts this bot makes and files shared in this chat show here.").into_owned(),
            )
        };
        put(buf, body.x, body.y, body.width, &head, t.bold.patch(t.panel));
        put(buf, body.x, body.y + 1, body.width, &note, t.secondary.patch(t.panel));
        return;
    }
    let now = crate::store::now_ms();
    // Rows and the headings between them: `None` is a heading.
    let mut lines: Vec<(Option<LibraryRow>, String)> = vec![];
    if l.collection.is_none() && !l.collections.is_empty() {
        lines.push((None, tr("Collections").into_owned()));
        for (i, collection) in l.collections.iter().enumerate() {
            let count = collection.artifact_ids.len();
            lines.push((
                Some(LibraryRow::Collection(i)),
                format!("▣ {} · {count} {}", collection.name, tr("artifacts")),
            ));
        }
        lines.push((None, tr("Everything").into_owned()));
    }
    if let Some(name) = l.collection.as_deref() {
        lines.push((None, format!("{} · {name}", tr("Collection"))));
    }
    let mut last_heading: Option<&str> = None;
    for row in &rows {
        let LibraryRow::Item(i) = *row else { continue };
        let Some(item) = items.get(i) else { continue };
        let heading = section(item.at(), now);
        if last_heading != Some(heading) {
            lines.push((None, tr(heading).into_owned()));
            last_heading = Some(heading);
        }
        lines.push((Some(*row), label(item, &l.references)));
    }
    let cursor_row = rows.get(l.cursor).copied();
    let at = lines.iter().position(|(row, _)| *row == cursor_row && row.is_some()).unwrap_or(0);
    let h = usize::from(body.height.saturating_sub(2));
    let room = usize::from(body.width.saturating_sub(10));
    for (y, (row, text)) in (body.y..).zip(lines.iter().skip(window(at, h)).take(h)) {
        let Some(row) = row else {
            put(buf, body.x, y, body.width, text, t.dim.patch(t.panel));
            continue;
        };
        let selected = Some(*row) == cursor_row;
        let base = row_style(buf, body, y, selected);
        put(buf, body.x, y, u(room) + 2, &truncate(text, room + 2), t.text.patch(base));
        let right = match *row {
            LibraryRow::Collection(i) => l.collections.get(i).map_or_else(String::new, |c| when(c.at)),
            LibraryRow::Item(i) => items.get(i).map_or_else(String::new, |item| when(item.at())),
            LibraryRow::Hit(_) => String::new(),
        };
        rput(buf, body.right(), y, &right, t.dim.patch(base));
    }
}

/// A search's hits, each with the words around the match.
fn results_view(buf: &mut Buffer, body: Rect, l: &Library) {
    let t = theme();
    let Some(hits) = l.results.as_deref() else {
        put(buf, body.x, body.y, body.width, &tr("Searching…"), t.dim.patch(t.panel));
        return;
    };
    if hits.is_empty() {
        put(buf, body.x, body.y, body.width, &tr("Nothing matches"), t.bold.patch(t.panel));
        let note = tr("No artifact in this chat has those words in its title or text.");
        put(buf, body.x, body.y + 1, body.width, &note, t.secondary.patch(t.panel));
        return;
    }
    let h = usize::from(body.height.saturating_sub(2)) / 2;
    let start = window(l.cursor, h);
    let room = usize::from(body.width.saturating_sub(4));
    for (i, hit) in hits.iter().enumerate().skip(start).take(h) {
        let y = body.y + u((i - start) * 2);
        let base = row_style(buf, body, y, i == l.cursor);
        let title = format!("▤ {}", hit.title);
        put(buf, body.x, y, body.width, &truncate(&title, usize::from(body.width)), t.text.patch(base));
        if !hit.snippet.is_empty() {
            put(
                buf,
                body.x + 2,
                y + 1,
                u16::try_from(room).unwrap_or(u16::MAX),
                &truncate(&hit.snippet, room),
                t.secondary.patch(base),
            );
        }
    }
}

/// A selectable row's background, highlighted when `sel`.
fn row_style(buf: &mut Buffer, body: Rect, y: u16, sel: bool) -> ratatui::style::Style {
    let t = theme();
    if sel {
        let rect = Rect::new(body.x.saturating_sub(1), y, body.width + 2, 1);
        restyle(buf, rect, t.sel);
        t.sel
    } else {
        t.panel
    }
}

/// A row as the chat shows it: `▤ <title>` for an artifact, `▤ name · size` for a file. A deck says how many slides it
/// has; a file marked as a design reference carries `◆`.
fn label(item: &LibraryItem, references: &std::collections::HashSet<String>) -> String {
    match item {
        LibraryItem::Artifact(a) if a.slides.is_empty() => format!("▤ {}{}", a.title, follows(a)),
        LibraryItem::Artifact(a) => format!("▤ {} · {} {}{}", a.title, a.slides.len(), tr("slides"), follows(a)),
        LibraryItem::File { file, .. } => format!("▤ {} · {}", file.name, file_size(file.size)),
        LibraryItem::Attachment { id, name, size, .. } => {
            let mark = if references.contains(id) { "◆ " } else { "" };
            format!("▤ {mark}{name} · {}", file_size(*size))
        }
    }
}

/// The artifact's provenance, after its name: " · Follows Terminal · `OpenDesign` acme".
fn follows(artifact: &Artifact) -> String {
    artifact
        .provenance
        .as_ref()
        .and_then(crate::chat::artifacts::Provenance::line)
        .map_or_else(String::new, |line| format!(" · {line}"))
}

/// Today / Yesterday / This week / Earlier: the local day it was published or shared, from `now`.
fn section(at: i64, now: i64) -> &'static str {
    let day = |ms: i64| chrono::Local.timestamp_millis_opt(ms).single().map(|t| t.date_naive());
    match day(now).zip(day(at)).map(|(today, d)| (today - d).num_days()) {
        Some(..=0) => "Today",
        Some(1) => "Yesterday",
        Some(2..=6) => "This week",
        _ => "Earlier",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_group_by_the_local_day() {
        let noon = |days_back: u64| {
            let date = chrono::NaiveDate::from_ymd_opt(2026, 10, 24).expect("a date") - chrono::Days::new(days_back);
            let time = date.and_hms_opt(12, 0, 0).expect("noon");
            chrono::Local.from_local_datetime(&time).earliest().expect("noon exists").timestamp_millis()
        };
        let now = noon(0);
        assert_eq!(section(now - 3_600_000, now), "Today");
        assert_eq!(section(noon(1), now), "Yesterday");
        assert_eq!(section(noon(6), now), "This week");
        assert_eq!(section(noon(7), now), "Earlier");
        assert_eq!(section(0, now), "Earlier");
    }

    #[test]
    fn rows_read_like_the_chat() {
        let attachment = LibraryItem::Attachment { id: "u".into(), name: "a.png".into(), size: 2048, at: 0 };
        assert_eq!(label(&attachment, &Default::default()), "▤ a.png · 2 KB");
        let marked: std::collections::HashSet<String> = ["u".to_owned()].into();
        assert_eq!(label(&attachment, &marked), "▤ ◆ a.png · 2 KB");
        let file =
            crate::chat::files::SharedFile { id: "f".into(), name: "b.csv".into(), size: 9, sha256: String::new() };
        assert_eq!(label(&LibraryItem::File { entry: "e".into(), file, at: 0 }, &Default::default()), "▤ b.csv · 9 B");
    }
}
