//! The conversation outline (`O`): turns with their tools, artifacts, approvals, errors and time; `↵` jumps.

use super::{After, App, Focus, Overlay};
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};
use std::collections::HashSet;

pub struct Outline {
    pub bot: String,
    pub turns: Option<Vec<Value>>,
    pub totals: Option<Value>,
    pub error: Option<String>,
    pub busy: bool,
    pub cursor: usize,
    /// Turns whose details are folded away.
    pub folded: HashSet<i64>,
}

impl App {
    pub(super) fn open_outline(&mut self) {
        let Some(bot) = self.selected.clone() else { return };
        self.call("conversationOutline", json!({"botId": bot}), After::Outline);
        self.overlays.push(Overlay::Outline(Box::new(Outline {
            bot,
            turns: None,
            totals: None,
            error: None,
            busy: true,
            cursor: 0,
            folded: HashSet::new(),
        })));
    }

    pub(super) fn outline_key(&mut self, mut s: Box<Outline>, key: KeyEvent) -> Option<Overlay> {
        if key.code == KeyCode::Esc {
            return None;
        }
        if s.busy {
            return Some(Overlay::Outline(s));
        }
        let turns = s.turns.as_deref().unwrap_or_default();
        let len = turns.len();
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => s.cursor = (s.cursor + 1).min(len.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.cursor = s.cursor.saturating_sub(1),
            KeyCode::Char(' ') => {
                if let Some(turn) = turns.get(s.cursor).and_then(|turn| turn["turn"].as_i64()) {
                    if !s.folded.remove(&turn) {
                        s.folded.insert(turn);
                    }
                }
            }
            KeyCode::Enter => {
                if let Some(entry) = turns.get(s.cursor).and_then(|turn| turn["entryId"].as_str()) {
                    let entry = entry.to_owned();
                    self.select(&s.bot);
                    self.chat_page = true;
                    self.focus = Focus::Chat;
                    self.focus_entry = Some(entry);
                    return None;
                }
            }
            KeyCode::Char('r') => {
                s.busy = true;
                self.call("conversationOutline", json!({"botId": s.bot}), After::Outline);
            }
            _ => {}
        }
        Some(Overlay::Outline(s))
    }

    pub(super) fn outline_reply(&mut self, result: Result<Value, String>) {
        for overlay in &mut self.overlays {
            let Overlay::Outline(s) = overlay else { continue };
            s.busy = false;
            match &result {
                Ok(value) => {
                    s.turns = value["turns"].as_array().cloned();
                    s.totals = value.get("totals").cloned();
                    s.error = None;
                    s.cursor = s.cursor.min(s.turns.as_ref().map_or(0, Vec::len).saturating_sub(1));
                }
                Err(error) => s.error = Some(error.clone()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folded_turns_start_open() {
        let outline = Outline {
            bot: "b".into(),
            turns: Some(vec![json!({"turn": 1})]),
            totals: None,
            error: None,
            busy: false,
            cursor: 0,
            folded: HashSet::new(),
        };
        assert!(outline.folded.is_empty());
    }
}
