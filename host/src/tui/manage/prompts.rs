//! The image prompt catalog page (`designPrompts`): a list of briefs, `c` copies the selected one.
//! The prompts are plain text; nothing here calls an image provider.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Overlay, copy};
use super::{Reply, ctrl};

pub struct Prompts {
    /// The catalog as the host lists it; `None` while it loads, and where the method is missing.
    pub items: Option<Vec<Value>>,
    pub cursor: usize,
    /// Why the catalog didn't come, if it didn't.
    pub error: Option<String>,
}

impl Prompts {
    /// The selected prompt's brief, the text `c` copies.
    pub fn selected(&self) -> Option<&Value> {
        self.items.as_ref()?.get(self.cursor)
    }
}

impl App {
    /// Opens the catalog: every brief the host ships, grouped only by the name each row shows.
    pub fn open_prompts(&mut self) {
        self.sheet("designPrompts", json!({}), Reply::Prompts);
        self.overlays.push(Overlay::Prompts(Prompts { items: None, cursor: 0, error: None }));
    }

    pub(in crate::tui) fn prompts_key(&mut self, mut p: Prompts, k: KeyEvent) -> Option<Overlay> {
        let n = p.items.as_ref().map_or(0, Vec::len);
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => p.cursor = (p.cursor + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => p.cursor = p.cursor.saturating_sub(1),
            KeyCode::Char('g') if ctrl(k) => p.cursor = 0,
            KeyCode::Char('e') if ctrl(k) => p.cursor = n.saturating_sub(1),
            KeyCode::Char('c' | 'y') | KeyCode::Enter => {
                if let Some(prompt) = p.selected() {
                    if let Some(text) = prompt["prompt"].as_str() {
                        copy(text);
                        self.flash("Prompt copied");
                    }
                }
            }
            _ => {}
        }
        Some(Overlay::Prompts(p))
    }
}
