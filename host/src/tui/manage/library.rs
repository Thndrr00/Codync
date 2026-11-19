//! A bot's Library (`docs/features/artifacts.md`): the artifacts it published and the files shared in its chat,
//! newest first; also the newest titles artifact cards show, and opening or saving an artifact.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

use super::super::app::{After, App, Confirm, ConfirmAct, Editor, Entry, Overlay};
use super::super::net::artifacts::ArtifactTo;
use super::{Fields, Input, Library, Page, Reply, Submit};
use crate::chat::artifacts::{Approval, Artifact};
use crate::chat::files::SharedFile;
use crate::tui::l10n::tr;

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
    asked: HashSet<String>,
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
        self.artifact.slide_approval.iter().any(|slide| {
            usize::try_from(slide.index).is_ok_and(|at| at == index) && slide.status == Approval::Approved
        })
    }
}

impl LibraryItem {
    fn parse(v: &Value) -> Option<Self> {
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

impl App {
    pub fn open_library(&mut self) {
        let Some(b) = self.bot() else {
            self.flash("Open a chat first: its Library shows there");
            return;
        };
        let bot = b.id.clone();
        self.sheet("library", json!({"botId": bot}), Reply::Library(bot.clone()));
        self.sheet("designReferences", json!({"botId": bot}), Reply::DesignReferences(bot.clone()));
        self.overlays.push(Overlay::Library(Library {
            bot,
            items: None,
            cursor: 0,
            references: std::collections::HashSet::new(),
        }));
    }

    pub(in crate::tui) fn library_key(&mut self, mut l: Library, k: KeyEvent) -> Option<Overlay> {
        if let Some(page) = Page::Library.step(k) {
            self.open_page(page);
            return None;
        }
        let n = l.items.as_ref().map_or(0, Vec::len);
        let current = l.items.as_ref().and_then(|v| v.get(l.cursor)).cloned();
        let bot = l.bot.clone();
        match (k.code, current) {
            (KeyCode::Esc | KeyCode::Char('q' | 'L'), _) => return None,
            (KeyCode::Down | KeyCode::Char('j'), _) => l.cursor = (l.cursor + 1).min(n.saturating_sub(1)),
            (KeyCode::Up | KeyCode::Char('k'), _) => l.cursor = l.cursor.saturating_sub(1),
            (KeyCode::Enter | KeyCode::Char('o'), Some(LibraryItem::Artifact(a))) if !a.slides.is_empty() => {
                self.overlays.push(Overlay::Library(l));
                self.overlays.push(Overlay::Deck(Deck { bot: a.bot_id.clone(), artifact: a, slide: 0 }));
                return None;
            }
            (KeyCode::Enter | KeyCode::Char('o'), Some(LibraryItem::Artifact(a))) => {
                self.fetch_artifact(&a.bot_id, &a.id, ArtifactTo::Browser);
            }
            (KeyCode::Enter | KeyCode::Char('o'), Some(_)) => self.flash("f saves it to Downloads"),
            (KeyCode::Char('f'), Some(item)) => self.save_item(&bot, item),
            (KeyCode::Char('r'), Some(LibraryItem::Artifact(a))) => {
                let owner = a.bot_id.clone();
                self.overlays.push(Overlay::Library(l));
                self.overlays.push(Overlay::Fields(Box::new(rename_fields(owner, a.id, &a.title))));
                return None;
            }
            (KeyCode::Char('r'), Some(_)) => self.flash("Only artifacts can be renamed"),
            (KeyCode::Char('p'), Some(LibraryItem::Artifact(a))) => {
                let pinned = !a.pinned;
                self.call(
                    "pinArtifact",
                    json!({"botId": a.bot_id, "artifactId": a.id, "pinned": pinned}),
                    After::Sheet(Reply::Changed),
                );
                self.flash(if pinned { "Pinned" } else { "Unpinned" });
            }
            (KeyCode::Char('p'), Some(_)) => self.flash("Only artifacts can be pinned"),
            (KeyCode::Char('v'), Some(LibraryItem::Artifact(a))) => {
                let owner = a.bot_id.clone();
                self.overlays.push(Overlay::Library(l));
                self.open_versions(owner, a.id, a.title);
                return None;
            }
            (KeyCode::Char('v'), Some(_)) => self.flash("Only artifacts have versions"),
            (KeyCode::Char('c'), Some(LibraryItem::Artifact(a))) => {
                let (owner, id, title) = (a.bot_id.clone(), a.id.clone(), a.title.clone());
                self.overlays.push(Overlay::Library(l));
                self.open_comments(owner, id, title);
                return None;
            }
            (KeyCode::Char('c'), Some(_)) => self.flash("Only artifacts have comments"),
            (KeyCode::Char('i'), Some(LibraryItem::Artifact(a))) => {
                let owner = a.bot_id.clone();
                self.implement_artifact(&owner, &a);
            }
            (KeyCode::Char('i'), Some(_)) => self.flash("Only artifacts can be implemented"),
            (KeyCode::Char('x'), Some(LibraryItem::Attachment { id, name, .. })) => {
                let on = !l.references.contains(&id);
                self.call(
                    "markDesignReference",
                    json!({"botId": l.bot, "uploadId": id, "on": on}),
                    After::Sheet(Reply::DesignReferences(l.bot.clone())),
                );
                if on {
                    l.references.insert(id);
                    self.flash(&format!("{name}: a design reference now"));
                } else {
                    l.references.remove(&id);
                    self.flash(&format!("{name}: no longer a design reference"));
                }
            }
            (KeyCode::Char('x'), Some(_)) => self.flash("Only attachments can be design references"),
            (KeyCode::Char('d'), Some(LibraryItem::Artifact(a))) => {
                let c = Confirm {
                    title: tr("Delete {name}?").replace("{name}", &a.title),
                    detail: tr("Its cards stay in the chat.").into_owned(),
                    note: tr("Its versions go too, and this can't be undone.").into_owned(),
                    button: "Delete",
                    act: ConfirmAct::DeleteArtifact(a.bot_id, a.id),
                };
                self.overlays.push(Overlay::Library(l));
                self.overlays.push(Overlay::Confirm(c));
                return None;
            }
            (KeyCode::Char('d'), Some(_)) => self.flash("Only artifacts can be deleted"),
            _ => {}
        }
        Some(Overlay::Library(l))
    }

    /// `f`: saves the row to Downloads, or stops the download running.
    fn save_item(&mut self, bot: &str, item: LibraryItem) {
        if self.cancel_download() {
            return;
        }
        match item {
            LibraryItem::Artifact(a) => self.fetch_artifact(&a.bot_id, &a.id, ArtifactTo::Downloads),
            LibraryItem::File { entry, file, .. } => self.download_shared(entry, file),
            LibraryItem::Attachment { id, name, .. } => self.save_uploads(bot, vec![(id, name)]),
        }
    }

    /// Reads the artifact's HTML into the browser or Downloads, in place of any download running.
    pub(in crate::tui) fn fetch_artifact(&mut self, bot: &str, artifact: &str, to: ArtifactTo) {
        self.fetch_artifact_at(bot, artifact, to, None);
    }

    /// `i` on an artifact: sends it to its bot, in its own chat, as the spec for the code it should become. The bot's
    /// own tools make the branch, run the checks and open the PR; nothing here talks to a git host.
    fn implement_artifact(&mut self, bot: &str, artifact: &Artifact) {
        let body = json!({
            "botId": bot,
            "text": implementation_prompt(artifact),
            "clientNonce": uuid::Uuid::new_v4().to_string(),
        });
        self.call("send", body, After::Implemented);
    }

    /// The same, opening a deck at `slide` (1-based) in the browser.
    pub(in crate::tui) fn fetch_artifact_at(
        &mut self,
        bot: &str,
        artifact: &str,
        to: ArtifactTo,
        slide: Option<usize>,
    ) {
        self.download =
            Some(self.client.fetch_artifact(bot.to_owned(), artifact.to_owned(), to, slide, self.tx.clone()));
        self.flash(match to {
            ArtifactTo::Browser => "Opening the artifact… · f cancels",
            ArtifactTo::Downloads => "Saving the artifact… · f cancels",
        });
    }

    /// A deck's keys: `n`/`p` (or ↓↑, →←) move between slides, `a` approves the slide shown, `↵`/`o` opens the deck
    /// at the slide, `f` saves it, `i` sends it to its bot to implement.
    pub(in crate::tui) fn deck_key(&mut self, mut d: Deck, k: KeyEvent) -> Option<Overlay> {
        let last = d.artifact.slides.len().saturating_sub(1);
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Right | KeyCode::Char('n' | 'j') => d.slide = (d.slide + 1).min(last),
            KeyCode::Up | KeyCode::Left | KeyCode::Char('p' | 'k') => d.slide = d.slide.saturating_sub(1),
            KeyCode::Char('a') => {
                // The deck is approved once every slide is; the host answers with the artifact as it stands now.
                let body = json!({
                    "botId": d.bot.clone(),
                    "artifactId": d.artifact.id.clone(),
                    "index": d.slide,
                    "approval": "approved",
                });
                let reply = Reply::DeckApproval { bot: d.bot.clone(), artifact: d.artifact.id.clone() };
                self.call("setSlideApproval", body, After::Sheet(reply));
                self.flash(&format!("Slide {} approved", d.slide + 1));
            }
            KeyCode::Enter | KeyCode::Char('o') => {
                self.fetch_artifact_at(&d.bot, &d.artifact.id, ArtifactTo::Browser, Some(d.slide + 1));
                return None;
            }
            KeyCode::Char('f') => {
                self.fetch_artifact_at(&d.bot, &d.artifact.id, ArtifactTo::Downloads, None);
                return None;
            }
            KeyCode::Char('i') => {
                self.implement_artifact(&d.bot, &d.artifact);
                return None;
            }
            KeyCode::Char('c') => {
                let (bot, id, title) = (d.bot.clone(), d.artifact.id.clone(), d.artifact.title.clone());
                self.overlays.push(Overlay::Deck(d));
                self.open_comments(bot, id, title);
                return None;
            }
            _ => {}
        }
        Some(Overlay::Deck(d))
    }

    /// A card's title: the newest one known (a rename or a publish since), else the card's own.
    pub(in crate::tui) fn artifact_title(&self, e: &Entry) -> Option<String> {
        let card = &e.data["artifact"];
        let id = card["id"].as_str()?;
        let title = self
            .artifact_titles
            .titles
            .get(id)
            .map_or_else(|| card["title"].as_str().unwrap_or_default(), String::as_str);
        Some(title.to_owned())
    }

    /// A new entry in `bot`'s chat. One that adds to its Library (an artifact card, a message with files)
    /// reads an open Library again. An artifact card also reads it once a run, so every card of an artifact
    /// shows its newest title (a card keeps the title it was posted with).
    pub(in crate::tui) fn entry_added(&mut self, bot: &str, e: &Entry) {
        let open = self.overlays.iter().any(|o| matches!(o, Overlay::Library(l) if l.bot == bot));
        let first_card = e.artifact().is_some() && !self.artifact_titles.asked.contains(bot);
        if open && adds_to_library(e) || first_card {
            self.artifact_titles.asked.insert(bot.to_owned());
            self.sheet("library", json!({"botId": bot}), Reply::Library(bot.to_owned()));
        }
    }

    /// A fetched Library: shown, and its artifacts' titles kept for their cards.
    pub(in crate::tui) fn library_loaded(&mut self, bot: &str, items: &[Value]) {
        let items: Vec<LibraryItem> = items.iter().filter_map(LibraryItem::parse).collect();
        for item in &items {
            if let LibraryItem::Artifact(a) = item {
                self.artifact_titles.titles.insert(a.id.clone(), a.title.clone());
            }
        }
        for o in &mut self.overlays {
            if let Overlay::Library(l) = o
                && l.bot == bot
            {
                l.cursor = l.cursor.min(items.len().saturating_sub(1));
                l.items = Some(items.clone());
            }
        }
    }

    /// An `artifact` event (a publish or a rename): its cards' title, and the open Library lists it first.
    pub(in crate::tui) fn artifact_changed(&mut self, v: &Value) {
        let Ok(artifact) = serde_json::from_value::<Artifact>(v.clone()) else { return };
        self.artifact_titles.titles.insert(artifact.id.clone(), artifact.title.clone());
        for o in &mut self.overlays {
            let Overlay::Library(l) = o else { continue };
            let Some(items) = l.items.as_mut().filter(|_| l.bot == artifact.bot_id) else { continue };
            items.retain(|x| !matches!(x, LibraryItem::Artifact(a) if a.id == artifact.id));
            items.push(LibraryItem::Artifact(artifact.clone()));
            items.sort_by_key(|x| std::cmp::Reverse(x.at()));
        }
    }
}

/// Whether an entry puts something in its chat's Library: an artifact card, or a message with files the
/// bot shared or the user attached.
fn adds_to_library(e: &Entry) -> bool {
    e.artifact().is_some()
        || ["files", "attachments"].iter().any(|k| e.data[*k].as_array().is_some_and(|a| !a.is_empty()))
}

/// The message an artifact's bot gets to implement it: which artifact it is, where its HTML is, and what to do with it.
fn implementation_prompt(artifact: &Artifact) -> String {
    let html = artifact
        .path
        .as_deref()
        .map_or_else(|| "Read its HTML with list_artifacts".to_owned(), |path| format!("Read its HTML at {path}"));
    format!(
        "Implement the artifact \"{}\" (id {}) as real code in this workspace. {html}, create a branch, make the \
         smallest set of changes, run the project's checks, and open a PR if a remote is configured; otherwise \
         summarize the diff.",
        artifact.title, artifact.id
    )
}

/// `r` on an artifact: its title in a field of its own.
fn rename_fields(bot: String, artifact: String, title: &str) -> Fields {
    Fields {
        title: "Rename artifact".into(),
        note: String::new(),
        choices: vec![],
        choice: 0,
        inputs: vec![Input {
            name: "title".into(),
            label: "Artifact title".into(),
            secret: false,
            required: true,
            multiline: false,
            placeholder: String::new(),
            ed: Editor::with(title),
        }],
        cursor: 0,
        error: None,
        saving: false,
        submit: Submit::RenameArtifact { bot, artifact },
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::app::Msg;
    use super::*;

    fn artifact(id: &str, title: &str, updated_at: i64) -> Value {
        json!({"id": id, "botId": "bot", "title": title, "size": 1, "sha256": "0".repeat(64),
               "createdAt": 0, "updatedAt": updated_at})
    }

    #[test]
    fn the_implement_message_names_the_artifact_and_its_html_file() {
        let mut value = artifact("a", "Pricing page", 1);
        value["path"] = "/data/bots/bot/artifacts/a.html".into();
        let located: Artifact = serde_json::from_value(value).expect("an artifact");
        assert_eq!(
            implementation_prompt(&located),
            "Implement the artifact \"Pricing page\" (id a) as real code in this workspace. Read its HTML at \
             /data/bots/bot/artifacts/a.html, create a branch, make the smallest set of changes, run the project's \
             checks, and open a PR if a remote is configured; otherwise summarize the diff."
        );
        let older: Artifact = serde_json::from_value(artifact("a", "Pricing page", 1)).expect("an artifact");
        assert!(implementation_prompt(&older).contains("Read its HTML with list_artifacts, create a branch"));
    }

    #[test]
    fn artifact_cards_and_messages_with_files_add_to_the_library() {
        let entry = |kind: &str, data: Value| {
            Entry::parse(&json!({"id": "e", "botId": "bot", "seq": 1, "kind": kind, "data": data})).expect("parses").1
        };
        let card = json!({"text": "Artifact: A", "final": true, "artifact": {"id": "a", "title": "A", "updatedAt": 1}});
        assert!(adds_to_library(&entry("agent", card)));
        let file = json!({"name": "a.csv", "id": "f", "size": 1, "sha256": ""});
        assert!(adds_to_library(&entry("agent", json!({"text": "", "final": true, "files": [file]}))));
        let attachment = json!({"id": "u", "name": "b.png", "size": 1});
        assert!(adds_to_library(&entry("user", json!({"text": "look", "attachments": [attachment]}))));
        assert!(!adds_to_library(&entry("user", json!({"text": "hi", "attachments": []}))));
        assert!(!adds_to_library(&entry("agent", json!({"text": "Done.", "final": true}))));
        assert!(!adds_to_library(&entry("tool", json!({"artifact": {"id": "a"}}))), "only a final reply is a card");
    }

    #[tokio::test]
    async fn artifact_events_rename_cards_and_move_the_artifact_to_the_top() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let mut app = App::new(crate::tui::net::Client::new("http://127.0.0.1:1", None), tx, String::new());
        app.on_msg(Msg::Event(json!({"type": "bot", "bot": {"id": "bot", "name": "Artifacts"}})));
        let card = Entry::parse(&json!({"id": "e", "botId": "bot", "seq": 1, "kind": "agent",
            "data": {"text": "Artifact: Old", "final": true, "artifact": {"id": "a", "title": "Old", "updatedAt": 1}}}))
        .expect("a card parses")
        .1;
        assert_eq!(app.artifact_title(&card).as_deref(), Some("Old"));
        app.overlays.push(Overlay::Library(Library {
            bot: "bot".into(),
            items: None,
            cursor: 0,
            references: Default::default(),
        }));
        let file = json!({"id": "x", "name": "a.csv", "size": 9, "sha256": "0".repeat(64)});
        app.library_loaded(
            "bot",
            &[
                json!({"kind": "file", "at": 3, "entryId": "f", "file": file}),
                json!({"kind": "attachment", "at": 2, "entryId": "u", "file": {"id": "y", "name": "b.png", "size": 4}}),
                json!({"kind": "artifact", "at": 1, "artifact": artifact("a", "Old", 1)}),
                json!({"kind": "unknown", "at": 0}),
            ],
        );
        app.on_msg(Msg::Event(json!({"type": "artifact", "artifact": artifact("a", "New", 9)})));
        assert_eq!(app.artifact_title(&card).as_deref(), Some("New"), "the newest title");
        let Some(Overlay::Library(l)) = app.overlays.last() else { panic!("the Library stays open") };
        let rows: Vec<String> = l
            .items
            .iter()
            .flatten()
            .map(|item| match item {
                LibraryItem::Artifact(a) => format!("artifact {}", a.title),
                LibraryItem::File { file, .. } => format!("file {}", file.name),
                LibraryItem::Attachment { name, .. } => format!("attachment {name}"),
            })
            .collect();
        assert_eq!(rows, ["artifact New", "file a.csv", "attachment b.png"]);
    }
}
