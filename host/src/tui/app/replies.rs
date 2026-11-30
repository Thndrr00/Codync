//! Saved composer text: /replies opens a keyboard-driven picker and editor.
use super::{After, App, Editor, Overlay};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};

pub struct Replies {
    pub bot: String,
    pub items: Option<Vec<Value>>,
    pub error: Option<String>,
    pub busy: bool,
    pub cursor: usize,
    pub editing: bool,
    pub id: Option<String>,
    pub name: Editor,
    pub text: Editor,
    pub global: bool,
    pub field: usize,
}

impl App {
    pub(super) fn open_replies(&mut self) {
        let Some(bot) = self.selected.clone() else { return };
        let draft = self.draft().text;
        self.call("savedReplies", json!({"botId": bot}), After::Replies(bot.clone()));
        self.overlays.push(Overlay::Replies(Replies {
            bot,
            items: None,
            error: None,
            busy: true,
            cursor: 0,
            editing: false,
            id: None,
            name: Editor::default(),
            text: Editor::with(if draft.starts_with('/') { "" } else { &draft }),
            global: false,
            field: 0,
        }));
    }

    pub(super) fn replies_key(&mut self, mut s: Replies, key: KeyEvent) -> Option<Overlay> {
        if key.code == KeyCode::Esc {
            return None;
        }
        if s.busy {
            return Some(Overlay::Replies(s));
        }
        if s.editing {
            match key.code {
                KeyCode::Tab => s.field = (s.field + 1) % 4,
                KeyCode::Enter if s.field == 2 => s.global = !s.global,
                KeyCode::Enter if s.field == 3 => {
                    s.busy = true;
                    self.call("saveReply", json!({"botId": s.bot, "id": s.id, "name": s.name.text, "text": s.text.text, "scope": if s.global { "global" } else { "bot" }}), After::Replies(s.bot.clone()));
                }
                KeyCode::Char('j') if key.modifiers.contains(KeyModifiers::CONTROL) && s.field == 1 => {
                    s.text.insert("\n")
                }
                _ if s.field == 0 => {
                    s.name.key(key);
                }
                _ if s.field == 1 => {
                    s.text.key(key);
                }
                _ => {}
            }
        } else {
            let items = s.items.as_deref().unwrap_or_default();
            let current = items.get(s.cursor).cloned();
            match key.code {
                KeyCode::Down => s.cursor = (s.cursor + 1).min(items.len().saturating_sub(1)),
                KeyCode::Up => s.cursor = s.cursor.saturating_sub(1),
                KeyCode::Char('n') => {
                    s.editing = true;
                    s.id = None;
                    s.name.clear();
                    s.field = 0;
                }
                KeyCode::Char('e') => {
                    if let Some(reply) = current {
                        s.editing = true;
                        s.id = reply["id"].as_str().map(str::to_owned);
                        s.name = Editor::with(reply["name"].as_str().unwrap_or_default());
                        s.text = Editor::with(reply["text"].as_str().unwrap_or_default());
                        s.global = reply["botId"].is_null();
                        s.field = 0;
                    }
                }
                KeyCode::Char('d') => {
                    if let Some(reply) = current {
                        s.busy = true;
                        self.call(
                            "deleteReply",
                            json!({"botId": s.bot, "id": reply["id"]}),
                            After::Replies(s.bot.clone()),
                        );
                    }
                }
                KeyCode::Enter => {
                    if let Some(reply) = current {
                        let draft = self.drafts.entry(s.bot.clone()).or_default();
                        if draft.text.starts_with('/') {
                            draft.clear();
                        }
                        draft.insert(reply["text"].as_str().unwrap_or_default());
                        self.typing = true;
                        return None;
                    }
                }
                KeyCode::Char('r') => {
                    s.busy = true;
                    self.call("savedReplies", json!({"botId": s.bot}), After::Replies(s.bot.clone()));
                }
                _ => {}
            }
        }
        Some(Overlay::Replies(s))
    }

    pub(super) fn replies_loaded(&mut self, bot: &str, result: Result<Value, String>) {
        for overlay in &mut self.overlays {
            if let Overlay::Replies(s) = overlay
                && s.bot == bot
            {
                s.busy = false;
                match &result {
                    Ok(value) => {
                        s.items = value["replies"].as_array().cloned();
                        s.error = None;
                        s.editing = false;
                        s.cursor = s.cursor.min(s.items.as_ref().map_or(0, Vec::len).saturating_sub(1));
                    }
                    Err(error) => s.error = Some(error.clone()),
                }
            }
        }
    }
}
