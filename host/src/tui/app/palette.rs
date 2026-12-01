//! The command palette: one host search across bots, messages, artifacts, files,
//! routines and settings, with keys to run the selected row.

use super::Editor;
use serde_json::Value;

pub struct Palette {
    pub query: Editor,
    pub cursor: usize,
    pub results: Vec<Value>,
    pub loading: bool,
}

impl Palette {
    pub fn new() -> Self {
        Self { query: Editor::default(), cursor: 0, results: Vec::new(), loading: false }
    }
}

/// The host's grouped answer flattened into rows the terminal can list.
pub fn rows(answer: &Value) -> Vec<Value> {
    let mut rows = Vec::new();
    for (group, icon) in [
        ("bots", "bubble.left"),
        ("messages", "text.bubble"),
        ("artifacts", "doc.richtext"),
        ("files", "doc"),
        ("routines", "clock.arrow.circlepath"),
        ("settings", "gearshape"),
    ] {
        for item in answer[group].as_array().into_iter().flatten() {
            let title = item["name"]
                .as_str()
                .or_else(|| item["title"].as_str())
                .or_else(|| item["text"].as_str())
                .or_else(|| item["label"].as_str())
                .unwrap_or_default();
            let subtitle = item["botName"]
                .as_str()
                .or_else(|| item["detail"].as_str())
                .or_else(|| item["path"].as_str())
                .or_else(|| item["description"].as_str())
                .unwrap_or_default();
            if title.is_empty() {
                continue;
            }
            rows.push(serde_json::json!({
                "title": title,
                "subtitle": subtitle,
                "icon": icon,
                "action": item["action"].clone(),
            }));
        }
    }
    rows
}
