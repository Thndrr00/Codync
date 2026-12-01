//! Conversation branches (`B`): open a named side conversation, work in it, and bring its result back.

use super::{After, App, Editor, Overlay};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};

const COLORS: [&str; 8] = ["blue", "violet", "green", "orange", "red", "cyan", "yellow", "magenta"];

pub struct Branches {
    pub bot: String,
    pub items: Option<Vec<Value>>,
    pub error: Option<String>,
    pub busy: bool,
    pub cursor: usize,
    pub creating: bool,
    pub name: Editor,
    pub color: usize,
}

pub struct BranchChat {
    pub bot: String,
    pub root: String,
    pub name: String,
    pub state: String,
    pub entries: Option<Vec<Value>>,
    pub error: Option<String>,
    pub busy: bool,
    pub draft: Editor,
}

impl App {
    pub(super) fn open_branches(&mut self) {
        let Some(bot) = self.selected.clone() else { return };
        self.call("branches", json!({"botId": bot}), After::Branches);
        self.overlays.push(Overlay::Branches(Box::new(Branches {
            bot,
            items: None,
            error: None,
            busy: true,
            cursor: 0,
            creating: false,
            name: Editor::default(),
            color: 0,
        })));
    }

    pub(super) fn branches_key(&mut self, mut s: Box<Branches>, key: KeyEvent) -> Option<Overlay> {
        if key.code == KeyCode::Esc {
            if s.creating {
                s.creating = false;
                return Some(Overlay::Branches(s));
            }
            return None;
        }
        if s.busy {
            return Some(Overlay::Branches(s));
        }
        if s.creating {
            match key.code {
                KeyCode::Enter => {
                    if !s.name.text.trim().is_empty() {
                        s.busy = true;
                        self.call(
                            "createBranch",
                            json!({"botId": s.bot, "name": s.name.text, "color": COLORS[s.color]}),
                            After::BranchCreated,
                        );
                    }
                }
                KeyCode::Tab => s.color = (s.color + 1) % COLORS.len(),
                _ => s.name.key(key),
            }
            return Some(Overlay::Branches(s));
        }
        let items = s.items.as_deref().unwrap_or_default();
        let current = items.get(s.cursor).cloned();
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => s.cursor = (s.cursor + 1).min(items.len().saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.cursor = s.cursor.saturating_sub(1),
            KeyCode::Char('n') => {
                s.creating = true;
                s.name.clear();
                s.color = (s.color + 1) % COLORS.len();
            }
            KeyCode::Char('r') => {
                s.busy = true;
                self.call("branches", json!({"botId": s.bot}), After::Branches);
            }
            KeyCode::Char('m') => {
                if let Some(branch) = current {
                    self.branch_action(&mut s, &branch, "merge");
                }
            }
            KeyCode::Char('a') => {
                if let Some(branch) = current {
                    self.branch_action(&mut s, &branch, "archive");
                }
            }
            KeyCode::Char('o') => {
                if let Some(branch) = current {
                    self.branch_action(&mut s, &branch, "reopen");
                }
            }
            KeyCode::Enter => {
                if let Some(branch) = current {
                    let id = branch["id"].as_str().unwrap_or_default();
                    let name = branch["name"].as_str().unwrap_or("Branch");
                    let state = branch["state"].as_str().unwrap_or("open");
                    let root = format!("branch:{id}");
                    self.call("thread", json!({"botId": s.bot, "rootId": root}), After::BranchThread(root.clone()));
                    self.overlays.push(Overlay::BranchChat(Box::new(BranchChat {
                        bot: s.bot.clone(),
                        root,
                        name: name.to_owned(),
                        state: state.to_owned(),
                        entries: None,
                        error: None,
                        busy: true,
                        draft: Editor::default(),
                    })));
                    return None;
                }
            }
            _ => {}
        }
        Some(Overlay::Branches(s))
    }

    fn branch_action(&mut self, s: &mut Branches, branch: &Value, action: &'static str) {
        s.busy = true;
        self.call(
            "updateBranch",
            json!({"botId": s.bot, "branchId": branch["id"], "action": action}),
            After::BranchDone,
        );
    }

    pub(super) fn branches_reply(&mut self, result: Result<Value, String>) {
        for overlay in &mut self.overlays {
            let Overlay::Branches(s) = overlay else { continue };
            s.busy = false;
            match &result {
                Ok(value) => {
                    s.items = value["branches"].as_array().cloned();
                    s.error = None;
                    s.creating = false;
                    s.cursor = s.cursor.min(s.items.as_ref().map_or(0, Vec::len).saturating_sub(1));
                }
                Err(error) => s.error = Some(error.clone()),
            }
        }
    }

    pub(super) fn branch_done(&mut self, result: Result<Value, String>) {
        let mut bot = None;
        for overlay in &mut self.overlays {
            let Overlay::Branches(s) = overlay else { continue };
            s.busy = false;
            if let Err(error) = &result {
                s.error = Some(error.clone());
            }
            bot = Some(s.bot.clone());
        }
        if let Some(bot) = bot {
            self.call("branches", json!({"botId": bot}), After::Branches);
        }
    }

    pub(super) fn branch_created(&mut self, result: Result<Value, String>) {
        if let Ok(value) = &result
            && let Some(branch) = value.get("branch")
            && let Some(bot) = branch["botId"].as_str()
        {
            let id = branch["id"].as_str().unwrap_or_default();
            let name = branch["name"].as_str().unwrap_or("Branch");
            let root = format!("branch:{id}");
            self.call("thread", json!({"botId": bot, "rootId": root}), After::BranchThread(root.clone()));
            self.overlays.push(Overlay::BranchChat(Box::new(BranchChat {
                bot: bot.to_owned(),
                root,
                name: name.to_owned(),
                state: "open".into(),
                entries: None,
                error: None,
                busy: true,
                draft: Editor::default(),
            })));
            self.call("branches", json!({"botId": bot}), After::Branches);
            self.flash("Branch opened. Type a message and ↵.");
        } else if let Err(error) = result {
            for overlay in &mut self.overlays {
                if let Overlay::Branches(s) = overlay {
                    s.error = Some(error.clone());
                }
            }
        }
    }

    pub(super) fn branch_thread_reply(&mut self, root: &str, result: Result<Value, String>) {
        for overlay in &mut self.overlays {
            let Overlay::BranchChat(s) = overlay else { continue };
            if s.root != root {
                continue;
            }
            s.busy = false;
            match &result {
                Ok(value) => {
                    s.entries = value["entries"].as_array().cloned();
                    if let Some(branch) = value.get("branch") {
                        s.name = branch["name"].as_str().unwrap_or(&s.name).to_owned();
                        s.state = branch["state"].as_str().unwrap_or(&s.state).to_owned();
                    }
                    s.error = None;
                }
                Err(error) => s.error = Some(error.clone()),
            }
        }
    }

    pub(super) fn branch_chat_key(&mut self, mut s: Box<BranchChat>, key: KeyEvent) -> Option<Overlay> {
        if key.code == KeyCode::Esc {
            return None;
        }
        if s.busy {
            return Some(Overlay::BranchChat(s));
        }
        match key.code {
            KeyCode::Enter => {
                let text = s.draft.text.trim().to_owned();
                if !text.is_empty() {
                    s.busy = true;
                    s.draft.clear();
                    self.call(
                        "send",
                        json!({"botId": s.bot, "text": text, "threadId": s.root}),
                        After::BranchSent(s.root.clone()),
                    );
                }
            }
            KeyCode::Char('j') if key.modifiers.contains(KeyModifiers::CONTROL) => s.draft.insert("\n"),
            _ => s.draft.key(key),
        }
        Some(Overlay::BranchChat(s))
    }

    pub(super) fn branch_sent(&mut self, root: &str, result: Result<Value, String>) {
        let mut bot = None;
        for overlay in &mut self.overlays {
            let Overlay::BranchChat(s) = overlay else { continue };
            if s.root != root {
                continue;
            }
            s.busy = false;
            if let Err(error) = &result {
                s.error = Some(error.clone());
            }
            bot = Some(s.bot.clone());
        }
        if let Some(bot) = bot {
            self.call("thread", json!({"botId": bot, "rootId": root}), After::BranchThread(root.to_owned()));
        }
    }
}
