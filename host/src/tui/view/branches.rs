//! The conversation branches overlay (`B`) and a branch's own conversation.

use super::super::app::{
    App,
    branches::{BranchChat, Branches},
};
use super::info_page::{InfoPage, info_page};
use super::time::when;
use ratatui::{buffer::Buffer, layout::Rect};

pub(super) fn branches(buf: &mut Buffer, area: Rect, app: &App, s: &Branches) {
    let mut rows: Vec<(String, String)> = Vec::new();
    if s.creating {
        rows.push((format!("New branch · {}", s.name.text), "type a name".into()));
        rows.push((
            format!("Color: {}", ["blue", "violet", "green", "orange", "red", "cyan", "yellow", "magenta"][s.color]),
            "tab changes it · ↵ creates · esc cancels".into(),
        ));
    } else {
        for (i, branch) in s.items.as_deref().unwrap_or_default().iter().enumerate() {
            let name = branch["name"].as_str().unwrap_or("Branch");
            let state = branch["state"].as_str().unwrap_or("open");
            let summary = branch["summary"].as_str().filter(|t| !t.is_empty());
            let parent = branch["parentText"].as_str().filter(|t| !t.is_empty());
            let updated = branch["updatedAt"].as_i64().filter(|at| *at > 0).map(when).unwrap_or_default();
            rows.push((
                format!("{}{} · {name}", if i == s.cursor { "> " } else { "  " }, state),
                [
                    branch["color"].as_str().unwrap_or_default(),
                    summary.or(parent).unwrap_or_default(),
                    updated.as_str(),
                ]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
            ));
        }
        if s.items.as_ref().is_some_and(Vec::is_empty) {
            rows.push(("No branches yet".into(), "n starts one".into()));
        }
    }
    let title = format!(
        "Branches · {}{}",
        app.bots.get(&s.bot).map_or("This bot", |bot| bot.name.as_str()),
        if s.creating { " · new" } else { "" }
    );
    info_page(
        buf,
        area,
        InfoPage {
            title: &title,
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.busy,
            scroll: s.cursor,
            footer: if s.creating {
                " type · tab color · ↵ create · esc cancel"
            } else {
                " ↑↓ move · ↵ open · n new · m bring back · a archive · o reopen · r refresh · esc"
            },
        },
    );
}

pub(super) fn branch_chat(buf: &mut Buffer, area: Rect, app: &App, s: &BranchChat) {
    let mut rows: Vec<(String, String)> = Vec::new();
    for entry in s.entries.as_deref().unwrap_or_default() {
        let kind = entry["kind"].as_str().unwrap_or_default();
        let text = entry["data"]["text"].as_str().unwrap_or_default();
        if text.trim().is_empty() {
            continue;
        }
        let who = match kind {
            "user" => "You",
            "agent" if entry["data"]["final"] == true => "Bot",
            _ => continue,
        };
        rows.push((format!("{who}: {}", truncate(text, 120)), String::new()));
    }
    if s.entries.as_ref().is_some_and(Vec::is_empty) {
        rows.push(("This branch starts from the main chat".into(), "type a message below".into()));
    }
    rows.push((format!("> {}", s.draft.text.replace('\n', " ")), "↵ send".into()));
    let title = format!(
        "Branch · {} · {} · {}",
        s.name,
        s.state,
        app.bots.get(&s.bot).map_or("This bot", |bot| bot.name.as_str())
    );
    info_page(
        buf,
        area,
        InfoPage {
            title: &title,
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.busy,
            scroll: s.entries.as_ref().map_or(0, Vec::len).saturating_sub(8),
            footer: " type · ctrl-j newline · ↵ send · esc close",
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
