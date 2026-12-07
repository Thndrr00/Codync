//! The review inbox (`reviewItems`): every artifact waiting for the user's look (a draft, in review or with changes
//! requested), newest first, with the bot that made it and its age. `a` or `↵` approves the one selected, `m` approves
//! it with a note the bot reads, and `o` opens its review room (`review_room`); a new version of an approved artifact
//! comes back here as a draft.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{After, App, Overlay};
use super::{Page, Reply};

/// The artifacts waiting for the user's review; `None` while they load.
pub struct Review {
    pub items: Option<Vec<Value>>,
    pub cursor: usize,
    pub error: Option<String>,
    pub busy: bool,
    /// The review room open over the list, if any.
    pub room: Option<super::ReviewRoom>,
    /// The note being typed with the current verdict: `Some` while the box is open, with the approval it goes with.
    pub note: Option<(String, String)>,
}

impl App {
    /// The Review page: every bot's artifacts waiting for the user, across the computer.
    pub(in crate::tui) fn open_review(&mut self) {
        self.sheet("reviewItems", json!({}), Reply::Review);
        self.overlays.push(Overlay::Review(Review {
            items: None,
            cursor: 0,
            error: None,
            busy: false,
            room: None,
            note: None,
        }));
    }

    pub(in crate::tui) fn review_key(&mut self, mut r: Review, k: KeyEvent) -> Option<Overlay> {
        if let Some(mut room) = r.room.take() {
            if self.review_room_key(&mut room, k) {
                r.room = Some(room);
            }
            return Some(Overlay::Review(r));
        }
        if let Some((approval, mut note)) = r.note.take() {
            match k.code {
                KeyCode::Esc => {}
                KeyCode::Enter => {
                    let Some(item) = r.items.as_ref().and_then(|items| items.get(r.cursor)).cloned() else {
                        return Some(Overlay::Review(r));
                    };
                    let (bot, artifact) = (
                        item["botId"].as_str().unwrap_or_default().to_owned(),
                        item["artifactId"].as_str().unwrap_or_default().to_owned(),
                    );
                    if bot.is_empty() || artifact.is_empty() {
                        return Some(Overlay::Review(r));
                    }
                    r.busy = true;
                    r.error = None;
                    self.call(
                        "setArtifactApproval",
                        json!({"botId": bot, "artifactId": artifact, "approval": approval, "note": note}),
                        After::Sheet(Reply::Changed),
                    );
                }
                KeyCode::Backspace => {
                    note.pop();
                    r.note = Some((approval, note));
                }
                KeyCode::Char(c) => {
                    note.push(c);
                    r.note = Some((approval, note));
                }
                _ => r.note = Some((approval, note)),
            }
            return Some(Overlay::Review(r));
        }
        if let Some(page) = Page::Review.step(k) {
            self.open_page(page);
            return None;
        }
        let n = r.items.as_ref().map_or(0, Vec::len);
        let current = r.items.as_ref().and_then(|items| items.get(r.cursor)).cloned();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => r.cursor = (r.cursor + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => r.cursor = r.cursor.saturating_sub(1),
            KeyCode::Enter | KeyCode::Char('a' | 'c' | 's' | 'd' | 'm') if !r.busy => {
                let approval = match k.code {
                    KeyCode::Char('c') => "changes_requested",
                    KeyCode::Char('s') => "in_review",
                    KeyCode::Char('d') => "draft",
                    _ => "approved",
                };
                // `m` opens a note box first; an empty note is the same as the plain key.
                if k.code == KeyCode::Char('m') {
                    r.note = Some((approval.to_owned(), String::new()));
                    return Some(Overlay::Review(r));
                }
                let Some(item) = current else { return Some(Overlay::Review(r)) };
                let (bot, artifact) = (
                    item["botId"].as_str().unwrap_or_default().to_owned(),
                    item["artifactId"].as_str().unwrap_or_default().to_owned(),
                );
                if bot.is_empty() || artifact.is_empty() {
                    return Some(Overlay::Review(r));
                }
                r.busy = true;
                r.error = None;
                self.call(
                    "setArtifactApproval",
                    json!({"botId": bot, "artifactId": artifact, "approval": approval}),
                    After::Sheet(Reply::Changed),
                );
            }
            KeyCode::Char('o') => {
                if let Some(item) = current {
                    let bot = item["botId"].as_str().unwrap_or_default().to_owned();
                    let artifact = item["artifactId"].as_str().unwrap_or_default().to_owned();
                    if !bot.is_empty() && !artifact.is_empty() {
                        self.open_review_room(&mut r, bot, artifact);
                    }
                }
            }
            KeyCode::Char('r') => {
                r.busy = true;
                self.call("reviewItems", json!({}), After::Sheet(Reply::Review));
            }
            _ => {}
        }
        Some(Overlay::Review(r))
    }

    /// The review list arrived: shown, newest first, as the host sends it.
    pub(in crate::tui) fn review_loaded(&mut self, items: &[Value]) {
        for o in &mut self.overlays {
            if let Overlay::Review(r) = o {
                r.items = Some(items.to_vec());
                r.cursor = r.cursor.min(items.len().saturating_sub(1));
                r.busy = false;
                r.error = None;
            }
        }
    }

    /// The review list couldn't be read: the page says why.
    pub(in crate::tui) fn review_failed(&mut self, error: &str) {
        for o in &mut self.overlays {
            if let Overlay::Review(r) = o {
                r.busy = false;
                r.error = Some(error.to_owned());
            }
        }
    }
}
