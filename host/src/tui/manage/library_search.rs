//! A Library's search (`searchArtifacts`): `/` focuses the field, typing reads the host, and esc clears it.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Overlay};
use super::super::net::artifacts::ArtifactTo;
use super::{Library, Reply, SearchHit};

impl App {
    /// Keys in the Library's search field: typing reads `searchArtifacts`, ↑↓ pick a hit, ↵ opens it, esc clears.
    pub(super) fn library_search_key(&mut self, mut l: Library, k: KeyEvent) -> Option<Overlay> {
        match k.code {
            KeyCode::Esc => {
                l.query.clear();
                l.results = None;
                l.searched.clear();
                l.searching = false;
                l.cursor = 0;
            }
            KeyCode::Enter => {
                if let Some(hit) = l.results.as_ref().and_then(|v| v.get(l.cursor)).cloned() {
                    let owner = if hit.bot_id.is_empty() { l.bot.clone() } else { hit.bot_id };
                    self.fetch_artifact(&owner, &hit.artifact_id, ArtifactTo::Browser);
                }
            }
            KeyCode::Down | KeyCode::Up => {
                let n = l.results.as_ref().map_or(0, Vec::len);
                l.cursor = if k.code == KeyCode::Down {
                    (l.cursor + 1).min(n.saturating_sub(1))
                } else {
                    l.cursor.saturating_sub(1)
                };
            }
            _ => {
                if l.query.key(k) {
                    self.run_library_search(&mut l);
                }
            }
        }
        Some(Overlay::Library(l))
    }

    /// Asks the host for the artifacts whose title or words hold the typed query; an empty one shows everything.
    fn run_library_search(&mut self, l: &mut Library) {
        let query = l.query.text.trim().to_owned();
        l.cursor = 0;
        if query.is_empty() {
            l.results = None;
            l.searched.clear();
            return;
        }
        if l.searched == query {
            return;
        }
        l.searched.clone_from(&query);
        l.results = None;
        self.sheet(
            "searchArtifacts",
            json!({"botId": l.bot, "query": query.clone()}),
            Reply::LibrarySearch { bot: l.bot.clone(), query },
        );
    }

    /// The search's hits arrived, when the query in the field is still the one asked.
    pub(in crate::tui) fn library_searched(&mut self, bot: &str, query: &str, hits: &[Value]) {
        let items: Vec<SearchHit> = hits.iter().filter_map(SearchHit::parse).collect();
        for o in &mut self.overlays {
            if let Overlay::Library(l) = o
                && l.bot == bot
                && l.query.text.trim() == query
            {
                let len = items.len();
                l.results = Some(items.clone());
                l.cursor = l.cursor.min(len.saturating_sub(1));
            }
        }
    }
}
