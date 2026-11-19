//! What a Library holds and how it is laid out: its artifact, file and attachment rows, the artifacts its cards
//! show, the deck opened over it, and the rows its cursor moves through.

use serde_json::Value;
use std::collections::{HashMap, HashSet};

use super::Library;
use crate::chat::artifacts::{Approval, Artifact};
use crate::chat::files::SharedFile;

/// One row of a Library (`library {botId}`).
#[derive(Clone, Debug)]
pub enum LibraryItem {
    Artifact(Artifact),
    /// A file the bot shared (`readFile`).
    File {
        entry: String,
        file: SharedFile,
        at: i64,
    },
    /// A file the user attached (`readUpload`).
    Attachment {
        id: String,
        name: String,
        size: u64,
        at: i64,
    },
}

/// The newest title of each artifact (artifact id → title), and the bots whose Library was read for them.
#[derive(Default)]
pub struct ArtifactTitles {
    pub(crate) titles: HashMap<String, String>,
    pub(crate) asked: HashSet<String>,
}

/// A deck, slide by slide, over its Library: its slides' titles and the notes of the one shown.
pub struct Deck {
    pub bot: String,
    pub artifact: Artifact,
    pub slide: usize,
}

impl Deck {
    /// Whether the slide at `index` (0-based, as `slides` is) was approved.
    pub fn approved(&self, index: usize) -> bool {
        self.artifact
            .slide_approval
            .iter()
            .any(|slide| usize::try_from(slide.index).is_ok_and(|at| at == index) && slide.status == Approval::Approved)
    }
}

impl LibraryItem {
    pub(super) fn parse(v: &Value) -> Option<Self> {
        let at = v["at"].as_i64().unwrap_or_default();
        let file = &v["file"];
        match v["kind"].as_str()? {
            "artifact" => serde_json::from_value(v["artifact"].clone()).ok().map(Self::Artifact),
            "file" => Some(Self::File {
                entry: v["entryId"].as_str()?.to_owned(),
                file: serde_json::from_value(file.clone()).ok()?,
                at,
            }),
            "attachment" => Some(Self::Attachment {
                id: file["id"].as_str()?.to_owned(),
                name: file["name"].as_str()?.to_owned(),
                size: file["size"].as_u64().unwrap_or_default(),
                at,
            }),
            _ => None,
        }
    }

    /// When it was published or shared (epoch ms): the list's order.
    pub fn at(&self) -> i64 {
        match self {
            Self::Artifact(a) => a.updated_at,
            Self::File { at, .. } | Self::Attachment { at, .. } => *at,
        }
    }
}

/// One artifact a Library search found (`searchArtifacts`): where the words are, and a line around them.
#[derive(Clone, Debug)]
pub struct SearchHit {
    pub artifact_id: String,
    pub bot_id: String,
    pub title: String,
    pub snippet: String,
    pub at: i64,
}

impl SearchHit {
    pub(super) fn parse(v: &Value) -> Option<Self> {
        Some(Self {
            artifact_id: v["artifactId"].as_str()?.to_owned(),
            bot_id: v["botId"].as_str().unwrap_or_default().to_owned(),
            title: v["title"].as_str().unwrap_or_default().to_owned(),
            snippet: v["snippet"].as_str().unwrap_or_default().to_owned(),
            at: v["at"].as_i64().unwrap_or_default(),
        })
    }
}

/// A row the Library shows: one of its collections, one of its items, or a search result.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Row {
    Collection(usize),
    Item(usize),
    Hit(usize),
}

/// A Library export running (`E`): how many artifacts are saved and the one being saved now.
#[derive(Clone, Debug)]
pub struct BatchExport {
    pub bot: String,
    pub done: usize,
    pub total: usize,
    pub title: String,
}

impl Library {
    /// The rows shown now, in order: the collections (unless one is picked), the items, or a search's hits.
    pub fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        if !self.query.text.trim().is_empty() {
            rows.extend((0..self.results.as_ref().map_or(0, Vec::len)).map(Row::Hit));
            return rows;
        }
        if self.collection.is_none() {
            rows.extend((0..self.collections.len()).map(Row::Collection));
        }
        if let Some(items) = &self.items {
            rows.extend(items.iter().enumerate().filter(|(_, item)| self.shows(*item)).map(|(i, _)| Row::Item(i)));
        }
        rows
    }

    /// Whether an item shows with the collection picked: a collection holds artifacts, so files hide.
    fn shows(&self, item: &LibraryItem) -> bool {
        let Some(name) = self.collection.as_deref() else { return true };
        match item {
            LibraryItem::Artifact(a) => {
                self.collections.iter().any(|c| c.name == name && c.artifact_ids.iter().any(|id| id == &a.id))
            }
            _ => false,
        }
    }

    /// Keeps the cursor on a row after the list changed under it.
    pub(super) fn clamp_cursor(&mut self) {
        self.cursor = self.cursor.min(self.rows().len().saturating_sub(1));
    }
}
