//! A Library's batch export (`E`): every artifact as its own HTML file in a new folder under Downloads.

use std::collections::HashSet;

use super::super::app::App;
use super::{BatchExport, Library, LibraryItem};

impl App {
    /// `E`: saves every artifact in the Library as its own HTML file, in a new folder under Downloads.
    pub(super) fn export_library(&mut self, l: &Library) {
        if self.exporting.as_ref().is_some_and(|e| e.bot == l.bot) {
            self.flash("This Library is already exporting");
            return;
        }
        let mut seen = HashSet::new();
        let artifacts: Vec<(String, String)> = l
            .items
            .iter()
            .flatten()
            .filter_map(|item| match item {
                LibraryItem::Artifact(a) if seen.insert(a.id.clone()) => Some((a.id.clone(), a.title.clone())),
                _ => None,
            })
            .collect();
        let Some(first) = artifacts.first() else {
            self.flash("No artifacts to export");
            return;
        };
        let total = artifacts.len();
        self.exporting = Some(BatchExport { bot: l.bot.clone(), done: 0, total, title: first.1.clone() });
        self.client.export_all(l.bot.clone(), artifacts, self.tx.clone());
        self.flash(&format!("Exporting {total} artifacts…"));
    }
}
