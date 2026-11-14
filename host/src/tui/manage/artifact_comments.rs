//! An artifact's anchored comments (`artifactComments`, `addArtifactComment`): what the user wants changed at one node
//! (a CSS selector) or on the page. The bot reads them as surgical edits (`read_artifact_comments`).

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{After, App, Editor, Overlay};
use super::Reply;
use crate::tui::l10n::tr;

/// One comment as the host keeps it, newest first.
#[derive(Clone, Debug)]
pub struct Comment {
    pub selector: String,
    pub text: String,
    pub at: i64,
}

impl Comment {
    fn parse(v: &Value) -> Option<Self> {
        Some(Self {
            selector: v["selector"].as_str().unwrap_or_default().to_owned(),
            text: v["text"].as_str()?.to_owned(),
            at: v["at"].as_i64().unwrap_or_default(),
        })
    }
}

/// Which field the keyboard writes in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommentField {
    Text,
    Selector,
}

/// An artifact's comments, with a box to add one (`None` while they load).
pub struct Comments {
    pub bot: String,
    pub artifact: String,
    pub title: String,
    pub items: Option<Vec<Comment>>,
    pub text: Editor,
    pub selector: Editor,
    pub field: CommentField,
    pub saving: bool,
    pub error: Option<String>,
}

impl App {
    /// `c` on an artifact: its comments, over its Library.
    pub(in crate::tui) fn open_comments(&mut self, bot: String, artifact: String, title: String) {
        self.sheet(
            "artifactComments",
            json!({"botId": bot, "artifactId": artifact}),
            Reply::ArtifactComments { bot: bot.clone(), artifact: artifact.clone() },
        );
        self.overlays.push(Overlay::Comments(Comments {
            bot,
            artifact,
            title,
            items: None,
            text: Editor::default(),
            selector: Editor::default(),
            field: CommentField::Text,
            saving: false,
            error: None,
        }));
    }

    pub(in crate::tui) fn comments_key(&mut self, mut c: Comments, k: KeyEvent) -> Option<Overlay> {
        match k.code {
            KeyCode::Esc => return None,
            KeyCode::Tab | KeyCode::BackTab => {
                c.field = if c.field == CommentField::Text { CommentField::Selector } else { CommentField::Text };
            }
            KeyCode::Enter if !c.saving => {
                let text = c.text.text.trim().to_owned();
                if text.is_empty() {
                    self.flash(tr("Write the comment first").as_ref());
                } else {
                    c.saving = true;
                    c.error = None;
                    self.call(
                        "addArtifactComment",
                        json!({
                            "botId": c.bot.clone(),
                            "artifactId": c.artifact.clone(),
                            "selector": if c.selector.text.trim().is_empty() { "body" } else { c.selector.text.trim() },
                            "text": text,
                        }),
                        After::Sheet(Reply::CommentAdded { bot: c.bot.clone(), artifact: c.artifact.clone() }),
                    );
                }
            }
            _ => match c.field {
                CommentField::Text => {
                    c.text.key(k);
                }
                CommentField::Selector => {
                    c.selector.key(k);
                }
            },
        }
        Some(Overlay::Comments(c))
    }

    /// The comments arrived: shown, newest first.
    pub(in crate::tui) fn comments_loaded(&mut self, bot: &str, artifact: &str, comments: &[Value]) {
        let items: Vec<Comment> = comments.iter().filter_map(Comment::parse).collect();
        for o in &mut self.overlays {
            if let Overlay::Comments(c) = o
                && c.bot == bot
                && c.artifact == artifact
            {
                c.items = Some(items.clone());
                c.saving = false;
                c.error = None;
            }
        }
    }

    /// A comment was stored: its box empties and the list reads again.
    pub(in crate::tui) fn comment_added(&mut self, bot: &str, artifact: &str) {
        for o in &mut self.overlays {
            if let Overlay::Comments(c) = o
                && c.bot == bot
                && c.artifact == artifact
            {
                c.text.clear();
                c.selector.clear();
                c.saving = false;
                c.error = None;
            }
        }
        self.call(
            "artifactComments",
            json!({"botId": bot, "artifactId": artifact}),
            After::Sheet(Reply::ArtifactComments { bot: bot.to_owned(), artifact: artifact.to_owned() }),
        );
    }

    /// A comment that couldn't be added: its box says why and stays as it was.
    pub(in crate::tui) fn comment_failed(&mut self, bot: &str, artifact: &str, error: &str) {
        for o in &mut self.overlays {
            if let Overlay::Comments(c) = o
                && c.bot == bot
                && c.artifact == artifact
            {
                c.saving = false;
                c.error = Some(error.to_owned());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comments_parse_newest_first_as_the_host_sends_them() {
        let comments = [
            json!({"id": "a", "selector": "#price", "text": "Raise it", "at": 9}),
            json!({"id": "b", "selector": "", "text": "Bigger title", "at": 4}),
            json!({"id": "c"}),
        ];
        let parsed: Vec<Comment> = comments.iter().filter_map(Comment::parse).collect();
        assert_eq!(parsed.len(), 2, "a comment without its text is skipped");
        assert_eq!((parsed[0].at, parsed[0].selector.as_str()), (9, "#price"));
        assert_eq!((parsed[1].at, parsed[1].text.as_str()), (4, "Bigger title"));
    }
}
