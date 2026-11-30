//! The host-owned data and privacy map, with management and policy links.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Overlay};
use super::Reply;

pub struct Privacy {
    /// The host's answer; `None` while it loads.
    pub data: Option<Value>,
    pub error: Option<String>,
    pub scroll: usize,
}

impl Privacy {
    /// A complete, wrapped description of every data category.
    pub fn rows(&self) -> Vec<(String, String)> {
        let Some(data) = &self.data else { return Vec::new() };
        let mut rows = Vec::new();
        for entry in data["entries"].as_array().into_iter().flatten() {
            let text = |key: &str| entry[key].as_str().unwrap_or_default().to_owned();
            rows.push((text("title"), String::new()));
            rows.push(("Stored".into(), text("location")));
            rows.push(("Kept".into(), text("retention")));
            rows.push(("Leaves the computer".into(), text("egress")));
            rows.push(("Export or remove this data".into(), text("manageUrl")));
        }
        if rows.is_empty() {
            rows.push(("No data categories reported by this computer.".into(), String::new()));
        }
        rows.push(("Privacy policy".into(), data["policyUrl"].as_str().unwrap_or_default().into()));
        rows.into_iter()
            .flat_map(|(label, detail)| {
                let mut wrapped = vec![];
                let mut line = String::new();
                let mut first = true;
                for word in detail.split_whitespace() {
                    if !line.is_empty() && line.len() + word.len() + 1 > 48 {
                        wrapped.push((if first { label.clone() } else { String::new() }, std::mem::take(&mut line)));
                        first = false;
                    }
                    if !line.is_empty() {
                        line.push(' ');
                    }
                    line.push_str(word);
                }
                wrapped.push((if first { label } else { String::new() }, line));
                wrapped
            })
            .collect()
    }
}

impl App {
    /// Opens the data map; an older host answers an unknown method.
    pub fn open_privacy(&mut self) {
        self.sheet("privacyDataMap", json!({}), Reply::Privacy);
        self.overlays.push(Overlay::Privacy(Privacy { data: None, error: None, scroll: 0 }));
    }

    pub(in crate::tui) fn privacy_key(&mut self, mut s: Privacy, k: KeyEvent) -> Option<Overlay> {
        let n = s.rows().len();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => s.scroll = (s.scroll + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.scroll = s.scroll.saturating_sub(1),
            KeyCode::PageDown => s.scroll = (s.scroll + 10).min(n.saturating_sub(1)),
            KeyCode::PageUp => s.scroll = s.scroll.saturating_sub(10),
            KeyCode::Char('o') => {
                super::open_browser("https://codync.dev/docs/privacy", &self.url);
            }
            KeyCode::Char('r') => {
                self.sheet("privacyDataMap", json!({}), Reply::Privacy);
                s.data = None;
                s.error = None;
            }
            _ => {}
        }
        Some(Overlay::Privacy(s))
    }
}
