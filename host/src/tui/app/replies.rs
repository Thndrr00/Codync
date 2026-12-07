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
    /// The reply text with its variables filled, as the host previews it (`expandSavedReply`) for the reply being
    /// edited or, in the list, the one under the cursor.
    pub preview: Option<String>,
    /// The reply text as saved, while its expansion is on the way: an older host inserts this verbatim.
    pub inserting: Option<String>,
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
            preview: None,
            inserting: None,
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
                KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    // Preview: the text with its variables filled for this chat.
                    s.preview = Some("…".into());
                    self.call("expandSavedReply", json!({"botId": s.bot, "text": s.text.text}), After::ReplyPreview);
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
                KeyCode::Char('p') => {
                    // Preview the reply under the cursor with its variables filled.
                    if let Some(reply) = current {
                        s.preview = Some("…".into());
                        self.call(
                            "expandSavedReply",
                            json!({"botId": s.bot, "text": reply["text"]}),
                            After::ReplyPreview,
                        );
                    }
                }
                KeyCode::Char('n') => {
                    s.editing = true;
                    s.id = None;
                    s.name.clear();
                    s.preview = None;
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
                        s.preview = None;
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
                        let text = reply["text"].as_str().unwrap_or_default().to_owned();
                        // Insert the expanded text so the variables read right in this chat.
                        s.busy = true;
                        s.inserting = Some(text.clone());
                        self.call("expandSavedReply", json!({"botId": s.bot, "text": text}), After::ReplyInsert);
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

    /// The preview of a reply the host expanded (`expandSavedReply`).
    pub(super) fn replies_preview(&mut self, result: Result<Value, String>) {
        for overlay in &mut self.overlays {
            let Overlay::Replies(s) = overlay else { continue };
            match &result {
                Ok(value) => s.preview = value["text"].as_str().map(str::to_owned),
                Err(error) => {
                    s.preview = None;
                    s.error = Some(error.clone());
                }
            }
        }
    }

    /// The expanded text of the reply the user picked: it goes into the composer, and the picker closes. When the
    /// host can't expand it, the text as saved goes in instead.
    pub(super) fn replies_insert(&mut self, result: Result<Value, String>) {
        let mut insert = None;
        let mut bot = None;
        for overlay in &mut self.overlays {
            let Overlay::Replies(s) = overlay else { continue };
            s.busy = false;
            match &result {
                Ok(value) => {
                    if let Some(text) = value["text"].as_str() {
                        insert = Some(text.to_owned());
                        bot = Some(s.bot.clone());
                    }
                }
                // An older host has no `expandSavedReply`: the reply goes in as saved.
                Err(_) => {
                    if let Some(text) = s.inserting.take() {
                        insert = Some(text);
                        bot = Some(s.bot.clone());
                    }
                }
            }
        }
        let Some(text) = insert else { return };
        // The picker closes; its chat's draft takes the expanded text.
        self.overlays.retain(|overlay| !matches!(overlay, Overlay::Replies(_)));
        let Some(bot) = bot.or_else(|| self.selected.clone()) else { return };
        let draft = self.drafts.entry(bot).or_default();
        if draft.text.starts_with('/') {
            draft.clear();
        }
        draft.insert(&text);
        self.typing = true;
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
