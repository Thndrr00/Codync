//! One of the user's own messages (`E`): its text, its earlier versions with a diff (`messageEditDiff`) and a restore
//! (`restoreMessage`), and answering it in a thread of its own (`replyInThread`).

use super::{After, App, Editor, Overlay};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};

pub struct MessageEdit {
    pub bot: String,
    pub id: String,
    pub text: Editor,
    /// The versions the host keeps, newest first, once asked for.
    pub versions: Option<Vec<Value>>,
    pub current: u32,
    pub cursor: usize,
    /// The line diff being shown, and the two versions it compares.
    pub diff: Option<(u32, u32, String)>,
    pub error: Option<String>,
    pub busy: bool,
    pub field: usize,
}

/// One message a person is answering in a thread of its own (`t`): its quote and the reply text.
pub struct ThreadReply {
    pub bot: String,
    pub entry: String,
    pub quote: String,
    pub text: Editor,
    pub error: Option<String>,
    pub busy: bool,
}

impl App {
    pub(super) fn open_message_edit(&mut self, entry: &super::Entry) {
        if !entry.is_editable() {
            self.flash("Only your own messages can be edited");
            return;
        }
        let bot = self.selected.clone().unwrap_or_default();
        self.call("messageEdits", json!({"botId": bot, "entryId": entry.id}), After::MessageEdits);
        self.overlays.push(Overlay::MessageEdit(Box::new(MessageEdit {
            bot,
            id: entry.id.clone(),
            text: Editor::with(entry.text()),
            versions: None,
            current: 1,
            cursor: 0,
            diff: None,
            error: None,
            busy: true,
            field: 0,
        })));
    }

    pub(super) fn message_edit_key(&mut self, mut s: Box<MessageEdit>, key: KeyEvent) -> Option<Overlay> {
        if key.code == KeyCode::Esc {
            if s.diff.take().is_some() {
                return Some(Overlay::MessageEdit(s));
            }
            return None;
        }
        if s.busy {
            return Some(Overlay::MessageEdit(s));
        }
        let versions = s.versions.as_deref().unwrap_or_default();
        match key.code {
            KeyCode::Tab => s.field = 1 - s.field,
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) && s.text.text.trim().is_empty() => {
                Some(Overlay::MessageEdit(s))
            }
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                s.busy = true;
                let body = json!({"botId": s.bot, "entryId": s.id, "text": s.text.text});
                self.call("editMessage", body, After::MessageEdited);
                // The sheet closes on its own once the host saved the new text.
                None
            }
            KeyCode::Enter if s.field == 1 => {
                if s.text.text.trim().is_empty() {
                    return Some(Overlay::MessageEdit(s));
                }
                s.busy = true;
                let body = json!({"botId": s.bot, "entryId": s.id, "text": s.text.text});
                self.call("editMessage", body, After::MessageEdited);
                None
            }
            KeyCode::Char('r') if s.field == 0 => {
                if let Some(version) = versions.get(s.cursor) {
                    if let Some(number) = version["version"].as_u64().and_then(|v| u32::try_from(v).ok()) {
                        s.busy = true;
                        self.call(
                            "restoreMessage",
                            json!({"botId": s.bot, "entryId": s.id, "version": number}),
                            After::MessageEdited,
                        );
                        return None;
                    }
                }
                Some(Overlay::MessageEdit(s))
            }
            KeyCode::Char('d') if s.field == 0 => {
                if let Some(version) = versions.get(s.cursor)
                    && let Some(number) = version["version"].as_u64().and_then(|v| u32::try_from(v).ok())
                {
                    s.busy = true;
                    self.call(
                        "messageEditDiff",
                        json!({"botId": s.bot, "entryId": s.id, "from": number, "to": s.current}),
                        After::MessageDiff(number, s.current),
                    );
                }
                Some(Overlay::MessageEdit(s))
            }
            KeyCode::Down | KeyCode::Char('j') if s.field == 0 => {
                s.cursor = (s.cursor + 1).min(versions.len().saturating_sub(1));
                Some(Overlay::MessageEdit(s))
            }
            KeyCode::Up | KeyCode::Char('k') if s.field == 0 => {
                s.cursor = s.cursor.saturating_sub(1);
                Some(Overlay::MessageEdit(s))
            }
            _ if s.field == 1 => {
                s.text.key(key);
                Some(Overlay::MessageEdit(s))
            }
            _ => Some(Overlay::MessageEdit(s)),
        }
    }

    pub(super) fn message_edits_loaded(&mut self, result: Result<Value, String>) {
        for overlay in &mut self.overlays {
            let Overlay::MessageEdit(s) = overlay else { continue };
            s.busy = false;
            match &result {
                Ok(value) => {
                    s.current = value["current"].as_u64().and_then(|v| u32::try_from(v).ok()).unwrap_or(1);
                    s.versions = value["versions"].as_array().cloned();
                    s.error = None;
                    s.cursor = s.cursor.min(s.versions.as_ref().map_or(0, Vec::len).saturating_sub(1));
                }
                Err(error) => s.error = Some(error.clone()),
            }
        }
    }

    /// The diff between two versions, kept under the version the person is comparing.
    pub(super) fn message_diff(&mut self, from: u32, to: u32, result: Result<Value, String>) {
        for overlay in &mut self.overlays {
            let Overlay::MessageEdit(s) = overlay else { continue };
            s.busy = false;
            match &result {
                Ok(value) => s.diff = Some((from, to, value["diff"].as_str().unwrap_or_default().to_owned())),
                Err(error) => s.error = Some(error.clone()),
            }
        }
    }

    /// A saved edit or restore: its entry replaced and the sheet closed.
    pub(super) fn message_edited(&mut self, result: Result<Value, String>) {
        match result {
            Ok(value) => {
                if let Some((bot, entry)) = value.get("entry").and_then(super::Entry::parse) {
                    self.entries.entry(bot).or_default().insert(entry.seq, entry);
                }
                self.overlays.retain(|overlay| !matches!(overlay, Overlay::MessageEdit(_)));
                self.flash("Message saved");
            }
            Err(error) => {
                for overlay in &mut self.overlays {
                    if let Overlay::MessageEdit(s) = overlay {
                        s.busy = false;
                        s.error = Some(error.clone());
                    }
                }
            }
        }
    }

    /// `replyInThread`: the branch it opened shows at once (`After::BranchThread` asks for its messages).
    pub(super) fn thread_reply_opened(&mut self, result: Result<Value, String>) {
        match result {
            Ok(value) => {
                let branch = &value["branch"];
                let bot = branch["botId"].as_str().unwrap_or_default().to_owned();
                let id = branch["id"].as_str().unwrap_or_default();
                let root = format!("branch:{id}");
                self.call("thread", json!({"botId": bot, "rootId": root}), After::BranchThread(root.clone()));
                self.overlays.push(Overlay::BranchChat(Box::new(super::branches::BranchChat {
                    bot,
                    root,
                    name: branch["name"].as_str().unwrap_or("Branch").to_owned(),
                    state: "open".into(),
                    entries: None,
                    error: None,
                    busy: true,
                    draft: Editor::default(),
                })));
                self.flash("Answered in a thread. One alert when it closes.");
            }
            Err(error) => {
                for overlay in &mut self.overlays {
                    if let Overlay::ThreadReply(reply) = overlay {
                        reply.busy = false;
                        reply.error = Some(error.clone());
                    }
                }
            }
        }
    }

    pub(super) fn thread_reply_key(&mut self, mut s: Box<ThreadReply>, key: KeyEvent) -> Option<Overlay> {
        if key.code == KeyCode::Esc {
            return None;
        }
        if s.busy {
            return Some(Overlay::ThreadReply(s));
        }
        match key.code {
            KeyCode::Enter => {
                if s.text.text.trim().is_empty() {
                    return Some(Overlay::ThreadReply(s));
                }
                s.busy = true;
                // The answer goes first, then the branch it opened shows (`After::ThreadReplyOpened`).
                self.call(
                    "replyInThread",
                    json!({"botId": s.bot, "entryId": s.entry, "text": s.text.text.trim()}),
                    After::ThreadReplyOpened,
                );
                None
            }
            KeyCode::Char('j') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                s.text.insert("\n");
                Some(Overlay::ThreadReply(s))
            }
            _ => {
                s.text.key(key);
                Some(Overlay::ThreadReply(s))
            }
        }
    }
}
