//! The project's prompt templates (`/template`): the list, and the form that fills one.

use super::super::app::{App, templates::Templates};
use super::info_page::{InfoPage, info_page};
use ratatui::{buffer::Buffer, layout::Rect};

pub(super) fn templates(buf: &mut Buffer, area: Rect, app: &App, s: &Templates) {
    let mut rows: Vec<(String, String)> = Vec::new();
    let title = format!("Prompt templates · {}", app.bots.get(&s.bot).map_or("This bot", |bot| bot.name.as_str()));
    let footer;
    if let Some(template) = &s.filling {
        let name = template["name"].as_str().unwrap_or("Template");
        for (i, (variable, value)) in s.values.iter().enumerate() {
            let required = template["variables"]
                .as_array()
                .and_then(|list| list.iter().find(|v| v["name"] == variable.as_str()))
                .and_then(|v| v["required"].as_bool())
                .unwrap_or(true);
            rows.push((
                format!("{}{variable} = {}", if i == s.field { "> " } else { "  " }, value.text),
                if required { "required".into() } else { "optional".into() },
            ));
        }
        if let Some((text, missing)) = &s.preview {
            rows.push((format!("Preview: {}", text.replace('\n', " ")), String::new()));
            if !missing.is_empty() {
                rows.push((format!("Still needed: {}", missing.join(", ")), String::new()));
            }
        }
        footer = format!(" {name} · ↑↓ move · type · ctrl-p preview · ↵ use · esc back");
    } else {
        for (i, template) in s.items.as_deref().unwrap_or_default().iter().enumerate() {
            let name = template["name"].as_str().unwrap_or("Template");
            let description = template["description"].as_str().filter(|t| !t.is_empty());
            let variables = template["variables"].as_array().map_or(0, Vec::len);
            rows.push((
                format!("{}{name}", if i == s.cursor { "> " } else { "  " }),
                description.map(str::to_owned).unwrap_or_else(|| format!("{variables} variables")),
            ));
        }
        if s.items.as_ref().is_some_and(Vec::is_empty) {
            rows.push(("No prompt templates yet".into(), "save one in a bot's workspace".into()));
        }
        footer = " ↑↓ move · ↵ fill · r refresh · esc".into();
    }
    info_page(
        buf,
        area,
        InfoPage {
            title: &title,
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.busy,
            scroll: s.cursor,
            footer: &footer,
        },
    );
}
