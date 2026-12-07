//! One of the user's own messages (`E`): its text, its earlier versions, a line diff and a restore.

use super::super::app::{
    App,
    message_edit::{MessageEdit, ThreadReply},
};
use super::info_page::{InfoPage, info_page};
use ratatui::{buffer::Buffer, layout::Rect};

pub(super) fn message_edit(buf: &mut Buffer, area: Rect, app: &App, s: &MessageEdit) {
    let mut rows: Vec<(String, String)> = Vec::new();
    let text = s.text.text.replace('\n', " ");
    rows.push((format!("Text: {text}"), if s.field == 1 { "editing" } else { "tab edits" }.into()));
    if s.field == 1 {
        rows.push(("Ctrl-S saves · tab back to versions".into(), String::new()));
    }
    for (i, version) in s.versions.as_deref().unwrap_or_default().iter().enumerate() {
        let number = version["version"].as_u64().unwrap_or(0);
        let current = version["current"].as_bool().unwrap_or(false);
        let chars = version["chars"].as_u64().unwrap_or(0);
        let mark = if i == s.cursor && s.field == 0 { "> " } else { "  " };
        rows.push((
            format!("{mark}Version {number}{} · {chars} characters", if current { " · current" } else { "" }),
            if current { String::new() } else { "d diff · r restore".into() },
        ));
    }
    if s.versions.as_ref().is_some_and(|v| v.len() <= 1) {
        rows.push(("No earlier versions yet".into(), String::new()));
    }
    if let Some((from, to, diff)) = &s.diff {
        rows.push((format!("Versions {from} → {to}"), String::new()));
        for line in diff.lines().take(60) {
            rows.push((format!("  {line}"), String::new()));
        }
    }
    let title = format!("Edit message · {}", app.bots.get(&s.bot).map_or("This bot", |bot| bot.name.as_str()));
    let footer = if s.diff.is_some() {
        " esc closes the diff"
    } else if s.field == 1 {
        " type · ctrl-s save · tab versions · esc"
    } else {
        " ↑↓ version · d diff · r restore · tab text · esc"
    };
    info_page(
        buf,
        area,
        InfoPage { title: &title, rows: &rows, error: s.error.as_deref(), loading: s.busy, scroll: s.cursor, footer },
    );
}

pub(super) fn thread_reply(buf: &mut Buffer, area: Rect, app: &App, s: &ThreadReply) {
    let rows = vec![
        (format!("Re: {}", truncate(&s.quote, 100)), String::new()),
        (format!("> {}", s.text.text.replace('\n', " ")), "↵ answers in a new thread".into()),
    ];
    let title = format!("Reply in a thread · {}", app.bots.get(&s.bot).map_or("This bot", |bot| bot.name.as_str()));
    info_page(
        buf,
        area,
        InfoPage {
            title: &title,
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.busy,
            scroll: 0,
            footer: " type · ctrl-j newline · ↵ reply · esc",
        },
    );
}

fn truncate(text: &str, limit: usize) -> String {
    let mut out: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.chars().count() > limit {
        out = out.chars().take(limit).collect::<String>() + "…";
    }
    out
}
