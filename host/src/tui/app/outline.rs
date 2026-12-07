//! The conversation outline (`O`): turns with their tools, artifacts, approvals, errors and time; `↵` jumps.
//! `/` searches the turns (by title, tool, artifact or error) and Enter jumps to the first match.

use super::{After, App, Editor, Focus, Overlay};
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
    /// The search query: what each visible turn is narrowed to.
    pub query: Editor,
    /// Whether the search field has the keyboard.
    pub searching: bool,
}

impl Outline {
    /// The turns `query` shows: a case-insensitive match in the title, a tool, an artifact or an error.
    pub fn shown(&self) -> Vec<&Value> {
        let all = self.turns.as_deref().unwrap_or_default().iter();
        if self.query.text.trim().is_empty() {
            all.collect()
        } else {
            let needle = self.query.text.to_lowercase();
            all.filter(|turn| matches(turn, &needle)).collect()
        }
    }

    /// The turn under the cursor, in the narrowed list.
    fn current(&self) -> Option<&Value> {
        self.shown().get(self.cursor).copied()
    }
}
/// Whether one turn's title, a tool, an artifact or an error holds `needle` (already lowercased).
pub fn matches(turn: &Value, needle: &str) -> bool {
    let holds = |value: &Value| value.as_str().unwrap_or_default().to_lowercase().contains(needle);
    if holds(&turn["title"]) {
        return true;
    }
    let in_list = |key: &str, fields: &[&str]| {
        turn[key].as_array().into_iter().flatten().any(|item| {
            if let Some(text) = item.as_str() {
                text.to_lowercase().contains(needle)
            } else {
                fields.iter().any(|field| holds(&item[*field]))
            }
        })
    };
    in_list("tools", &["kind", "title"]) || in_list("artifacts", &["title"]) || in_list("errors", &[])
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
            query: Editor::default(),
            searching: false,
        })));
    }

    pub(super) fn outline_key(&mut self, mut s: Box<Outline>, key: KeyEvent) -> Option<Overlay> {
        if key.code == KeyCode::Esc {
            if s.searching {
                s.searching = false;
                return Some(Overlay::Outline(s));
            }
            return None;
        }
        if s.busy {
            return Some(Overlay::Outline(s));
        }
        if s.searching {
            match key.code {
                KeyCode::Enter => {
                    s.searching = false;
                    s.cursor = 0;
                    if let Some(entry) = s.current().and_then(|turn| turn["entryId"].as_str()) {
                        let entry = entry.to_owned();
                        return self.jump_outline(&s, &entry);
                    }
                }
                _ => {
                    let before = s.query.text.clone();
                    s.query.key(key);
                    if s.query.text != before {
                        s.cursor = 0;
                    }
                }
            }
            return Some(Overlay::Outline(s));
        }
        let len = s.shown().len();
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => s.cursor = (s.cursor + 1).min(len.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.cursor = s.cursor.saturating_sub(1),
            KeyCode::Char('/') => s.searching = true,
            KeyCode::Char(' ') => {
                if let Some(turn) = s.current().and_then(|turn| turn["turn"].as_i64()) {
                    if !s.folded.remove(&turn) {
                        s.folded.insert(turn);
                    }
                }
            }
            KeyCode::Enter => {
                if let Some(entry) = s.current().and_then(|turn| turn["entryId"].as_str()) {
                    let entry = entry.to_owned();
                    return self.jump_outline(&s, &entry);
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

    /// Opens the turn's first entry in the chat: `None` closes the overlay.
    fn jump_outline(&mut self, s: &Outline, entry: &str) -> Option<Overlay> {
        self.select(&s.bot);
        self.chat_page = true;
        self.focus = Focus::Chat;
        self.focus_entry = Some(entry.to_owned());
        None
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
                    s.cursor = s.cursor.min(s.shown().len().saturating_sub(1));
                }
                Err(error) => s.error = Some(error.clone()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outline(turns: Vec<Value>) -> Outline {
        Outline {
            bot: "b".into(),
            turns: Some(turns),
            totals: None,
            error: None,
            busy: false,
            cursor: 0,
            folded: HashSet::new(),
            query: Editor::default(),
            searching: false,
        }
    }

    #[test]
    fn folded_turns_start_open() {
        let outline = outline(vec![json!({"turn": 1})]);
        assert!(outline.folded.is_empty());
    }

    #[test]
    fn searching_narrows_turns_by_their_text_tools_artifacts_and_errors() {
        let turns = vec![
            json!({"turn": 1, "title": "Build the report", "tools": [{"kind": "execute", "title": "make report"}],
                   "artifacts": [], "errors": []}),
            json!({"turn": 2, "title": "Change the title", "tools": [], "artifacts": [{"title": "Pricing"}], "errors": []}),
            json!({"turn": 3, "title": "Fix the layout", "tools": [], "artifacts": [], "errors": ["Tool failed: edit"]}),
        ];
        let mut s = outline(turns);
        assert_eq!(s.shown().len(), 3, "no query shows every turn");
        s.query = Editor::with("pricing");
        assert_eq!(s.shown()[0]["turn"], 2, "an artifact's title matches");
        s.query = Editor::with("FAILED");
        assert_eq!(s.shown()[0]["turn"], 3, "a search is case-insensitive");
        s.query = Editor::with("make report");
        assert_eq!(s.shown()[0]["turn"], 1, "a tool's title matches");
        s.query = Editor::with("nothing matches");
        assert!(s.shown().is_empty());
        // The cursor addresses the narrowed list, so `current` follows the search.
        s.query = Editor::with("layout");
        s.cursor = 0;
        assert_eq!(s.current().unwrap()["turn"], 3);
    }
}
