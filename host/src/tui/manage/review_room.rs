//! The design review room, opened over the review inbox with `o` (`artifactReviewRoom`): what the current revision
//! changed against a saved version, the comments on the page (open or answered by this revision), and the verdict.
//! `a` approves; `c` asks for changes with a note, which the host sends the bot (`requestArtifactRevision`); `v` steps
//! to an older version to compare with.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{After, App};
use super::{Reply, Review};

/// One artifact's review room; `data` is `None` while it loads.
pub struct ReviewRoom {
    pub bot: String,
    pub artifact: String,
    pub data: Option<Value>,
    /// The saved version compared with, `None` for the newest.
    pub compare_at: Option<i64>,
    /// The note being typed for a change request: `Some` while the box is open.
    pub note: Option<String>,
    pub scroll: usize,
    pub error: Option<String>,
    pub busy: bool,
}

impl ReviewRoom {
    /// The body `artifactReviewRoom` reads.
    pub fn request(&self) -> Value {
        let mut body = json!({"botId": self.bot, "artifactId": self.artifact});
        if let Some(at) = self.compare_at {
            body["compareAt"] = at.into();
        }
        body
    }

    /// The saved version after the one compared with now (older), wrapping back to the newest.
    fn next_version(&self) -> Option<i64> {
        let versions: Vec<i64> = self
            .data
            .as_ref()
            .and_then(|data| data["versions"].as_array())
            .into_iter()
            .flatten()
            .filter_map(|version| version["at"].as_i64())
            .collect();
        let current = self.data.as_ref().and_then(|data| data["compare"]["at"].as_i64());
        let at = current.and_then(|current| versions.iter().position(|at| *at == current));
        match at {
            Some(index) => versions.get(index + 1).or_else(|| versions.first()).copied(),
            None => versions.first().copied(),
        }
    }

    /// The room's lines: the comparison, then the comments.
    pub fn lines(&self) -> Vec<(String, Line)> {
        let Some(data) = &self.data else { return Vec::new() };
        let mut lines = Vec::new();
        let compare = &data["compare"];
        if compare.is_null() {
            lines.push(("No earlier version to compare with.".into(), Line::Dim));
        } else if compare["identical"].as_bool() == Some(true) {
            lines.push(("The text didn't change since that version.".into(), Line::Dim));
        } else {
            let added = compare["addedCount"].as_u64().unwrap_or_default();
            let removed = compare["removedCount"].as_u64().unwrap_or_default();
            lines.push((format!("+{added} −{removed} lines"), Line::Heading));
            for line in compare["added"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                lines.push((format!("+ {line}"), Line::Added));
            }
            for line in compare["removed"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                lines.push((format!("− {line}"), Line::Removed));
            }
        }
        let comments = data["comments"].as_array().map_or(&[][..], Vec::as_slice);
        let open = data["openComments"].as_u64().unwrap_or_default();
        lines.push((String::new(), Line::Dim));
        lines.push((format!("Comments · {open} open"), Line::Heading));
        if comments.is_empty() {
            lines.push(("No comments on this artifact yet.".into(), Line::Dim));
        }
        for comment in comments {
            let mark = if comment["addressed"].as_bool() == Some(true) { "✓" } else { "•" };
            let selector = comment["selector"].as_str().unwrap_or_default();
            let text = comment["text"].as_str().unwrap_or_default();
            lines.push((format!("{mark} {selector}: {text}"), Line::Text));
        }
        lines
    }
}

/// How a room line is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Line {
    Heading,
    Added,
    Removed,
    Text,
    Dim,
}

impl App {
    /// Opens the room for the inbox item under the cursor.
    pub(in crate::tui) fn open_review_room(&mut self, r: &mut Review, bot: String, artifact: String) {
        let room =
            ReviewRoom { bot, artifact, data: None, compare_at: None, note: None, scroll: 0, error: None, busy: false };
        self.sheet("artifactReviewRoom", room.request(), Reply::ReviewRoom);
        r.room = Some(room);
    }

    /// A key while the room is open; `false` closes it.
    pub(in crate::tui) fn review_room_key(&mut self, room: &mut ReviewRoom, k: KeyEvent) -> bool {
        if let Some(note) = room.note.as_mut() {
            match k.code {
                KeyCode::Esc => room.note = None,
                KeyCode::Enter => {
                    let note = room.note.take().unwrap_or_default();
                    room.busy = true;
                    room.error = None;
                    self.call(
                        "requestArtifactRevision",
                        json!({"botId": room.bot, "artifactId": room.artifact, "note": note}),
                        After::Sheet(Reply::ReviewRoomAction),
                    );
                }
                KeyCode::Backspace => {
                    note.pop();
                }
                KeyCode::Char(c) => note.push(c),
                _ => {}
            }
            return true;
        }
        let n = room.lines().len();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return false,
            KeyCode::Down | KeyCode::Char('j') => room.scroll = (room.scroll + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => room.scroll = room.scroll.saturating_sub(1),
            KeyCode::Char('a') if !room.busy => {
                room.busy = true;
                room.error = None;
                self.call(
                    "setArtifactApproval",
                    json!({"botId": room.bot, "artifactId": room.artifact, "approval": "approved"}),
                    After::Sheet(Reply::ReviewRoomAction),
                );
            }
            KeyCode::Char('c') if !room.busy => room.note = Some(String::new()),
            KeyCode::Char('v') if !room.busy => {
                if let Some(at) = room.next_version() {
                    room.compare_at = Some(at);
                    room.data = None;
                    room.scroll = 0;
                    self.sheet("artifactReviewRoom", room.request(), Reply::ReviewRoom);
                }
            }
            KeyCode::Char('r') => self.sheet("artifactReviewRoom", room.request(), Reply::ReviewRoom),
            _ => {}
        }
        true
    }

    /// The room's details arrived.
    pub(in crate::tui) fn review_room_loaded(&mut self, v: &Value) {
        for o in &mut self.overlays {
            if let super::super::app::Overlay::Review(r) = o
                && let Some(room) = r.room.as_mut()
                && v["artifact"]["id"].as_str() == Some(room.artifact.as_str())
            {
                room.data = Some(v.clone());
                room.busy = false;
                room.error = None;
                room.scroll = room.scroll.min(room.lines().len().saturating_sub(1));
            }
        }
    }

    /// The room couldn't be read, or its last action failed: it says why.
    pub(in crate::tui) fn review_room_failed(&mut self, error: &str) {
        for o in &mut self.overlays {
            if let super::super::app::Overlay::Review(r) = o
                && let Some(room) = r.room.as_mut()
            {
                room.busy = false;
                room.error = Some(error.to_owned());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(data: Value) -> ReviewRoom {
        ReviewRoom {
            bot: "b".into(),
            artifact: "a".into(),
            data: Some(data),
            compare_at: None,
            note: None,
            scroll: 0,
            error: None,
            busy: false,
        }
    }

    #[test]
    fn the_room_lists_the_changes_then_the_comments() {
        let r = room(json!({
            "compare": {"at": 2, "addedCount": 1, "removedCount": 1, "added": ["New"], "removed": ["Old"], "identical": false},
            "comments": [{"selector": "#hero", "text": "Bigger", "addressed": true}],
            "openComments": 0,
            "versions": [{"at": 2}, {"at": 1}],
        }));
        let lines = r.lines();
        assert_eq!(lines[0], ("+1 −1 lines".to_owned(), Line::Heading));
        assert_eq!(lines[1], ("+ New".to_owned(), Line::Added));
        assert_eq!(lines[2], ("− Old".to_owned(), Line::Removed));
        assert!(lines.iter().any(|(text, _)| text == "✓ #hero: Bigger"));
        assert_eq!(r.next_version(), Some(1), "v steps to the older version");
    }

    #[test]
    fn a_room_without_versions_says_there_is_nothing_to_compare() {
        let r = room(json!({"compare": null, "comments": [], "openComments": 0, "versions": []}));
        assert_eq!(r.lines()[0].0, "No earlier version to compare with.");
        assert_eq!(r.next_version(), None);
        assert_eq!(r.request(), json!({"botId": "b", "artifactId": "a"}));
    }
}
