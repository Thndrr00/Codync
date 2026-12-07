use super::super::app::{App, replies::Replies};
use super::info_page::{InfoPage, info_page};
use ratatui::{buffer::Buffer, layout::Rect};

pub(super) fn replies(buf: &mut Buffer, area: Rect, _app: &App, s: &Replies) {
    let mut rows = Vec::new();
    if s.editing {
        let fields = [
            ("Name", s.name.text.clone()),
            ("Text", s.text.text.clone()),
            ("Scope", if s.global { "Global".into() } else { "This bot".into() }),
            ("Save", "Enter to save · ctrl-p preview its variables".into()),
        ];
        for (i, (name, text)) in fields.into_iter().enumerate() {
            rows.push((format!("{} {name}", if i == s.field { ">" } else { " " }), text));
        }
        if let Some(preview) = &s.preview {
            rows.push(("Preview".into(), preview.clone()));
        }
    } else if let Some(items) = &s.items {
        for (i, reply) in items.iter().enumerate() {
            rows.push((
                format!(
                    "{} {} · {}",
                    if i == s.cursor { ">" } else { " " },
                    reply["name"].as_str().unwrap_or_default(),
                    if reply["botId"].is_null() { "Global" } else { "This bot" }
                ),
                reply["text"].as_str().unwrap_or_default().chars().take(120).collect(),
            ));
        }
        if let Some(preview) = &s.preview {
            rows.push(("Preview".into(), preview.chars().take(280).collect()));
        }
        if items.is_empty() {
            rows.push(("No saved replies yet".into(), "n saves text, prompts or code".into()));
        }
    }
    info_page(
        buf,
        area,
        InfoPage {
            title: "Saved replies",
            rows: &rows,
            error: s.error.as_deref(),
            loading: s.busy,
            scroll: s.cursor.saturating_sub(5),
            footer: if s.editing {
                " tab field · ctrl-j newline · ctrl-p preview · esc close"
            } else {
                " ↑↓ select · enter insert · p preview · n new · e edit · d delete · r retry · esc close"
            },
        },
    );
}
