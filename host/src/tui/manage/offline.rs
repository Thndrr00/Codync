//! The terminal's offline queue conflicts: a routine another device already has, or a draft
//! another device changed, that this terminal wrote while the computer was away. The sheet
//! names the conflict and the computer's side, and writes the person's choice.

use super::super::app::{After, App, Editor, Overlay};
use super::Reply;
use crate::tui::offline::QueuedOperation;
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

/// One conflict from `offlineReconcile`: what this terminal tried, and the computer's copy.
#[derive(Clone, Debug)]
pub struct OfflineConflict {
    pub id: String,
    /// `routine` or `draft`.
    pub kind: String,
    pub bot_id: String,
    /// The queued operation's own words (the routine's name, or the draft's text).
    pub local: String,
    /// A routine's whole queued request, so saving it as new keeps its instruction and triggers.
    pub local_body: Value,
    /// The computer's explanation.
    pub reason: String,
    /// The computer's current copy, when it sent one.
    pub remote: Value,
    /// Which choice is highlighted: 0 keeps this terminal's, 1 takes the computer's.
    pub choice: usize,
}

impl OfflineConflict {
    pub fn new(operation: &QueuedOperation, reason: String, remote: &Value) -> Self {
        let local = match operation.kind.as_str() {
            "routine" => operation.routine_name.clone().unwrap_or_default(),
            _ => operation.draft.clone().unwrap_or_default(),
        };
        Self {
            id: operation.id.clone(),
            kind: operation.kind.clone(),
            bot_id: operation.bot_id.clone(),
            local,
            local_body: operation.routine.clone().unwrap_or(Value::Null),
            reason,
            remote: remote.clone(),
            choice: 0,
        }
    }

    /// The computer's copy, as the sheet shows it.
    pub fn remote_text(&self) -> String {
        match self.kind.as_str() {
            "routine" => self.remote["routine"]["name"]
                .as_str()
                .or_else(|| self.remote["routine"]["instruction"].as_str())
                .unwrap_or("Already on the computer")
                .to_owned(),
            _ => self.remote["draft"].as_str().unwrap_or_default().to_owned(),
        }
    }

    /// The two choices, in the sheet's words.
    pub fn choices(&self) -> [&'static str; 2] {
        match self.kind.as_str() {
            "routine" => ["Save as a new routine", "Keep the computer's"],
            _ => ["Keep mine", "Use theirs"],
        }
    }
}

/// The conflicts that came back together, shown one at a time.
pub struct OfflineConflictSheet {
    pub conflicts: Vec<OfflineConflict>,
    pub cursor: usize,
    pub error: Option<String>,
    /// A rename being typed for a routine conflict.
    pub rename: Option<Editor>,
}

impl OfflineConflictSheet {
    pub fn new(conflicts: Vec<OfflineConflict>) -> Self {
        Self { conflicts, cursor: 0, error: None, rename: None }
    }

    pub fn current(&self) -> Option<&OfflineConflict> {
        self.conflicts.get(self.cursor)
    }
}

impl App {
    /// Opens what this terminal wrote offline: reconciles it now, or shows what still waits.
    pub(in crate::tui) fn open_offline(&mut self) {
        if self.offline.queue().is_empty() {
            self.flash("Nothing waits: routines and drafts sync as you write them");
            return;
        }
        // Ask the computer again; its answer opens the conflicts, if any.
        self.reconcile_offline();
        self.flash(&format!("Checking {} saved offline", self.offline.queue().len()));
    }

    pub(in crate::tui) fn offline_conflicts_key(
        &mut self,
        mut sheet: Box<OfflineConflictSheet>,
        k: KeyEvent,
    ) -> Option<Overlay> {
        if let Some(mut editor) = sheet.rename.take() {
            match k.code {
                KeyCode::Esc => {}
                KeyCode::Enter => {
                    let name = editor.text.trim().to_owned();
                    if name.is_empty() {
                        sheet.error = Some("A routine needs a name.".into());
                    } else {
                        self.save_conflict(&sheet, &name);
                        sheet.conflicts.remove(sheet.cursor);
                        sheet.cursor = sheet.cursor.min(sheet.conflicts.len().saturating_sub(1));
                        if sheet.conflicts.is_empty() {
                            return None;
                        }
                    }
                }
                _ => {
                    editor.key(k);
                    sheet.rename = Some(editor);
                }
            }
            return Some(Overlay::OfflineConflicts(sheet));
        }
        let Some(conflict) = sheet.current().cloned() else { return None };
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down | KeyCode::Tab => {
                if let Some(current) = sheet.conflicts.get_mut(sheet.cursor) {
                    current.choice = usize::from(current.choice == 0);
                }
            }
            KeyCode::Enter => {
                if conflict.choice == 0 && conflict.kind == "routine" {
                    // Saving as new needs a name the computer doesn't already have.
                    sheet.rename = Some(Editor::with(&conflict.local));
                    return Some(Overlay::OfflineConflicts(sheet));
                }
                self.resolve_conflict(&conflict);
                sheet.conflicts.remove(sheet.cursor);
                sheet.cursor = sheet.cursor.min(sheet.conflicts.len().saturating_sub(1));
                if sheet.conflicts.is_empty() {
                    return None;
                }
            }
            _ => {}
        }
        Some(Overlay::OfflineConflicts(sheet))
    }

    /// Saves the local side of a conflict: a routine under a fresh name (or its own, on the
    /// computer's say), a draft forced over the computer's text.
    fn save_conflict(&mut self, sheet: &OfflineConflictSheet, name: &str) {
        let Some(conflict) = sheet.current() else { return };
        if conflict.kind == "routine" {
            // The queued request keeps its instruction and triggers; only the name changes.
            let mut body = conflict.local_body.clone();
            body["name"] = name.into();
            body["botId"] = conflict.bot_id.clone().into();
            // A fresh request: the old nonce would map to the same id the computer refused.
            if let Some(object) = body.as_object_mut() {
                object.remove("clientNonce");
                object.remove("id");
            }
            self.call("saveRoutine", body, After::Sheet(Reply::RoutineSaved));
        }
    }

    /// Writes the person's choice for a conflict: a routine the computer's way, or a draft
    /// kept as this terminal typed it.
    fn resolve_conflict(&mut self, conflict: &OfflineConflict) {
        let resolution = if conflict.choice == 0 { "keepMine" } else { "keepTheirs" };
        let mut body =
            json!({"id": conflict.id, "kind": conflict.kind, "botId": conflict.bot_id, "resolution": resolution});
        if conflict.kind == "draft" && resolution == "keepMine" {
            body["draft"] = conflict.local.clone().into();
        }
        self.call("resolveOfflineConflict", body, After::Sheet(Reply::Changed));
    }
}
