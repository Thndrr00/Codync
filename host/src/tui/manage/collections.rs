//! A chat's collections of artifacts (`collections`, `setCollection`): named groups the user keeps together in the
//! Library. `c` on an artifact opens a picker that adds or removes it; `n` names a new one.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Editor, Overlay};
use super::Reply;

/// One collection as the host sends it, newest change first in the chat's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collection {
    pub name: String,
    pub artifact_ids: Vec<String>,
    pub at: i64,
    pub rules: Option<String>,
}

impl Collection {
    fn parse(v: &Value) -> Option<Self> {
        Some(Self {
            name: v["name"].as_str()?.to_owned(),
            artifact_ids: v["artifactIds"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|id| id.as_str().map(str::to_owned))
                .collect(),
            at: v["at"].as_i64().unwrap_or_default(),
            rules: v["rules"].as_str().map(str::to_owned),
        })
    }
}

/// The collections in a `collections` or `setCollection` reply.
pub fn parse_collections(v: &Value) -> Vec<Collection> {
    v["collections"].as_array().into_iter().flatten().filter_map(Collection::parse).collect()
}

/// The artifact's membership in `bot`'s collections, over its Library. Each change is saved at once.
pub struct CollectionPicker {
    pub bot: String,
    pub artifact: String,
    pub title: String,
    pub items: Vec<Collection>,
    pub cursor: usize,
    /// The name of the new collection being typed (`n` focuses it).
    pub name: Editor,
    pub editing: bool,
    pub busy: bool,
    pub error: Option<String>,
}

impl App {
    /// `c` on an artifact: the collections of its chat, each one adding or removing it.
    pub(in crate::tui) fn open_collections(&mut self, bot: String, artifact: String, title: String, new: bool) {
        let items = self.library_collections(&bot);
        self.sheet("collections", json!({"botId": bot}), Reply::Collections(bot.clone()));
        self.overlays.push(Overlay::Collections(CollectionPicker {
            bot,
            artifact,
            title,
            items,
            cursor: 0,
            name: Editor::default(),
            editing: new,
            busy: false,
            error: None,
        }));
    }

    /// The collections an open Library already holds (empty when it isn't open).
    fn library_collections(&self, bot: &str) -> Vec<Collection> {
        self.overlays
            .iter()
            .rev()
            .find_map(|o| match o {
                Overlay::Library(l) if l.bot == bot => Some(l.collections.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    pub(in crate::tui) fn collections_key(&mut self, mut p: CollectionPicker, k: KeyEvent) -> Option<Overlay> {
        if p.editing {
            match k.code {
                KeyCode::Esc => {
                    if p.name.text.is_empty() {
                        return None;
                    }
                    p.name.clear();
                    p.editing = false;
                    p.error = None;
                }
                KeyCode::Enter if !p.busy => self.create_collection(&mut p),
                _ => {
                    p.name.key(k);
                }
            }
            return Some(Overlay::Collections(p));
        }
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => p.cursor = (p.cursor + 1).min(p.items.len().saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => p.cursor = p.cursor.saturating_sub(1),
            KeyCode::Char('n') => {
                p.editing = true;
                p.name = Editor::default();
                p.error = None;
            }
            KeyCode::Enter | KeyCode::Char(' ') if !p.busy => self.toggle_collection(&mut p),
            _ => {}
        }
        Some(Overlay::Collections(p))
    }

    /// Adds the artifact to the collection under the cursor, or takes it out (the last one out removes it).
    fn toggle_collection(&mut self, p: &mut CollectionPicker) {
        let Some(collection) = p.items.get(p.cursor) else { return };
        let mut ids = collection.artifact_ids.clone();
        let name = collection.name.clone();
        if collection.rules.is_some() {
            ids.clear();
        } else if let Some(i) = ids.iter().position(|id| *id == p.artifact) {
            ids.remove(i);
        } else {
            ids.insert(0, p.artifact.clone());
        }
        p.busy = true;
        p.error = None;
        self.sheet(
            "setCollection",
            json!({"botId": p.bot, "name": name, "artifactIds": ids}),
            Reply::CollectionSaved { bot: p.bot.clone() },
        );
    }

    /// `n`: a new collection holding the artifact under its name.
    fn create_collection(&mut self, p: &mut CollectionPicker) {
        let name = p.name.text.trim().to_owned();
        if name.is_empty() {
            p.error = Some("Name the collection first.".into());
            return;
        }
        p.busy = true;
        p.error = None;
        self.sheet(
            "setCollection",
            json!({"botId": p.bot, "name": name, "artifactIds": [p.artifact.clone()]}),
            Reply::CollectionSaved { bot: p.bot.clone() },
        );
    }

    /// The chat's collections arrived or changed: the Library's section and the open picker show them. A save also
    /// clears the new collection's name and leaves the field.
    pub(in crate::tui) fn collections_changed(&mut self, bot: &str, list: Vec<Collection>, saved: bool) {
        for o in &mut self.overlays {
            match o {
                Overlay::Library(l) if l.bot == bot => {
                    l.collections = list.clone();
                    if l.collection.as_deref().is_some_and(|name| !list.iter().any(|c| c.name == name)) {
                        l.collection = None;
                    }
                    l.cursor = l.cursor.min(l.rows().len().saturating_sub(1));
                }
                Overlay::Collections(p) if p.bot == bot => {
                    p.items = list.clone();
                    p.cursor = p.cursor.min(list.len().saturating_sub(1));
                    p.busy = false;
                    p.error = None;
                    if saved {
                        p.name.clear();
                        p.editing = false;
                    }
                }
                _ => {}
            }
        }
    }

    /// An older host has no collections: the section and the picker stay empty.
    pub(in crate::tui) fn collections_unavailable(&mut self, bot: &str) {
        for o in &mut self.overlays {
            match o {
                Overlay::Library(l) if l.bot == bot => {
                    l.collections.clear();
                    l.collection = None;
                    l.cursor = l.cursor.min(l.rows().len().saturating_sub(1));
                }
                Overlay::Collections(p) if p.bot == bot => {
                    p.items.clear();
                    p.busy = false;
                }
                _ => {}
            }
        }
    }

    /// A collection change was refused: the picker says why and can be tried again.
    pub(in crate::tui) fn collection_failed(&mut self, bot: &str, error: &str) {
        for o in &mut self.overlays {
            if let Overlay::Collections(p) = o
                && p.bot == bot
            {
                p.busy = false;
                p.error = Some(error.to_owned());
            }
        }
    }
}
