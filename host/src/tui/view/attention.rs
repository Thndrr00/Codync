//! The attention inbox overlay (`W`).

use super::super::app::{App, attention::Inbox};
use super::info_page::{InfoPage, info_page};
use super::time::when;
use ratatui::{buffer::Buffer, layout::Rect};

pub(super) fn attention(buf: &mut Buffer, area: Rect, app: &App, s: &Inbox) {
    let mut rows: Vec<(String, String)> = Vec::new();
    if !s.failures.is_empty() {
        rows.push(("Couldn't finish".into(), s.failures.join(" · ")));
    }
    if let Some(editor) = &s.snooze {
        rows.push((format!("Snooze until {}▏", editor.text), "YYYY-MM-DD HH:MM · ↵ snooze · esc cancel".into()));
    }
    for (i, item) in s.items.as_deref().unwrap_or_default().iter().enumerate() {
        let key = item["key"].as_str().unwrap_or_default();
        let mark = match (i == s.cursor, s.picked.contains(key)) {
            (true, true) => ">●",
            (true, false) => "> ",
            (false, true) => " ●",
            (false, false) => "  ",
        };
        let since = item["since"].as_i64().filter(|at| *at > 0).map(when).unwrap_or_default();
        let detail =
            [item["botName"].as_str().unwrap_or_default(), item["detail"].as_str().unwrap_or_default(), &since]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
        rows.push((format!("{mark} {}", item["title"].as_str().unwrap_or_default()), detail));
    }
    if s.items.as_ref().is_some_and(Vec::is_empty) && s.snooze.is_none() {
        let empty = if s.snoozed { "No snoozed items" } else { "Nothing needs you right now" };
        rows.push((empty.into(), "f changes the type · s shows snoozed".into()));
    }
    let title = format!(
        "Attention · {} · {} · {} · {}{}",
        s.kind_title(),
        app.roster().get(s.bot.saturating_sub(1)).map_or("Every bot", |bot| bot.name.as_str()),
        s.age_title(),
        if s.snoozed { "Snoozed" } else { "Awake" },
        if app.attention.total > 0 { format!(" · {} waiting", app.attention.total) } else { String::new() }
    );
    let footer = if s.snooze.is_some() {
        " type a date and time · ↵ snooze · esc cancel"
    } else {
        " ↑↓ move · space pick · y approve · n reject · t retry · z snooze… · Z snooze 1d · w wake · f type · b bot · a age · s snoozed · ↵ open · esc"
    };
    info_page(
        buf,
        area,
        InfoPage {
            title: &title,
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.busy,
            scroll: s.cursor.saturating_sub(5),
            footer,
        },
    );
}
