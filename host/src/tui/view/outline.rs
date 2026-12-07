//! The conversation outline overlay (`O`). `/` opens a search that narrows the turns; Enter jumps to one.

use super::super::app::{App, outline::Outline};
use super::info_page::{InfoPage, info_page};
use ratatui::{buffer::Buffer, layout::Rect};

pub(super) fn outline(buf: &mut Buffer, area: Rect, app: &App, s: &Outline) {
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut focus_row = 0;
    if let Some(totals) = &s.totals {
        rows.push((
            format!(
                "{} turns · {} spent · {} tools",
                totals["turns"].as_u64().unwrap_or_default(),
                duration(totals["durationMs"].as_i64().unwrap_or_default()),
                totals["tools"].as_u64().unwrap_or_default()
            ),
            format!(
                "{} artifacts · {} approvals{}",
                totals["artifacts"].as_u64().unwrap_or_default(),
                totals["approvals"].as_u64().unwrap_or_default(),
                totals["errors"].as_u64().filter(|n| *n > 0).map_or_else(String::new, |n| format!(" · {n} errors"))
            ),
        ));
    }
    if s.searching || !s.query.text.trim().is_empty() {
        rows.push((
            format!("Search · {}▏", s.query.text),
            if s.searching { "type · ↵ jump to the match · esc close search".into() } else { String::new() },
        ));
    }
    let shown = s.shown();
    for (i, turn) in shown.iter().enumerate() {
        let number = turn["turn"].as_i64().unwrap_or_default();
        let mark = if i == s.cursor { "> " } else { "  " };
        if i == s.cursor {
            focus_row = rows.len();
        }
        let status = match turn["status"].as_str() {
            Some("error") => "!",
            Some("working") => "·",
            Some("queued") => "…",
            _ => "✓",
        };
        let approvals = turn["approvals"].as_u64().unwrap_or_default();
        let pending = turn["pendingApprovals"].as_u64().unwrap_or_default();
        let mut meta = vec![
            format!("#{number}"),
            duration(turn["durationMs"].as_i64().unwrap_or_default()),
            format!("{} tools", turn["tools"].as_array().map_or(0, Vec::len)),
            format!("{} artifacts", turn["artifacts"].as_array().map_or(0, Vec::len)),
        ];
        if approvals > 0 {
            meta.push(format!("{approvals} approvals"));
        }
        if pending > 0 {
            meta.push("waiting on you".into());
        }
        rows.push((format!("{mark}{status} {}", turn["title"].as_str().unwrap_or("Turn")), meta.join(" · ")));
        if !s.folded.contains(&number) {
            for tool in turn["tools"].as_array().into_iter().flatten() {
                let failed = tool["status"] == "failed";
                rows.push((
                    format!(
                        "     {} · {}",
                        tool["kind"].as_str().unwrap_or("tool"),
                        tool["title"].as_str().unwrap_or_default()
                    ),
                    if failed { "failed".into() } else { String::new() },
                ));
            }
            for artifact in turn["artifacts"].as_array().into_iter().flatten() {
                rows.push(("     artifact".into(), artifact["title"].as_str().unwrap_or_default().into()));
            }
            for error in turn["errors"].as_array().into_iter().flatten() {
                rows.push(("     error".into(), error.as_str().unwrap_or_default().into()));
            }
        }
    }
    if s.turns.as_ref().is_some_and(Vec::is_empty) {
        rows.push(("No turns yet".into(), String::new()));
    } else if shown.is_empty() && !s.query.text.trim().is_empty() {
        rows.push((format!("No turns match “{}”", s.query.text.trim()), String::new()));
    }
    let title = format!(
        "Outline · {}{}",
        app.bots.get(&s.bot).map_or("This bot", |bot| bot.name.as_str()),
        if app.attention.total > 0 { format!(" · {} waiting", app.attention.total) } else { String::new() }
    );
    let footer = if s.searching {
        " type to search · ↵ jump to the first match · esc close search"
    } else {
        " ↑↓ move · / search · space fold · ↵ jump to the turn · r refresh · esc"
    };
    info_page(
        buf,
        area,
        InfoPage {
            title: &title,
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.busy,
            scroll: focus_row.saturating_sub(1),
            footer,
        },
    );
}

fn duration(ms: i64) -> String {
    let seconds = ms.max(0) / 1000;
    let minutes = seconds / 60;
    if minutes >= 60 {
        format!("{}:{:02}:{:02}", minutes / 60, minutes % 60, seconds % 60)
    } else {
        format!("{minutes}:{:02}", seconds % 60)
    }
}
