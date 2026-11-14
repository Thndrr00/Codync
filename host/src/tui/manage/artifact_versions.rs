//! An artifact's saved versions (`artifactVersions`, `docs/features/artifacts.md`): every publish that replaces an
//! artifact keeps the HTML it replaced, so the user can go back to it (`restoreArtifact`).

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Confirm, ConfirmAct, Overlay};
use super::Reply;
use crate::tui::l10n::tr;

/// One saved version of an artifact's HTML: when it was published, how big it was and the title it had then.
#[derive(Clone, Debug)]
pub struct Version {
    pub at: i64,
    pub size: u64,
    pub title: String,
}

impl Version {
    fn parse(v: &Value) -> Option<Self> {
        Some(Self {
            at: v["at"].as_i64()?,
            size: v["size"].as_u64().unwrap_or_default(),
            title: v["title"].as_str().unwrap_or_default().to_owned(),
        })
    }
}

/// An artifact's versions, newest first (`None` while they load).
pub struct Versions {
    pub bot: String,
    pub artifact: String,
    pub title: String,
    pub items: Option<Vec<Version>>,
    pub cursor: usize,
}

impl App {
    /// `v` on an artifact: its versions, over its Library.
    pub(in crate::tui) fn open_versions(&mut self, bot: String, artifact: String, title: String) {
        self.sheet(
            "artifactVersions",
            json!({"botId": bot, "artifactId": artifact}),
            Reply::ArtifactVersions { bot: bot.clone(), artifact: artifact.clone() },
        );
        self.overlays.push(Overlay::Versions(Versions { bot, artifact, title, items: None, cursor: 0 }));
    }

    pub(in crate::tui) fn versions_key(&mut self, mut v: Versions, k: KeyEvent) -> Option<Overlay> {
        let n = v.items.as_ref().map_or(0, Vec::len);
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('v') => return None,
            KeyCode::Down | KeyCode::Char('j') => v.cursor = (v.cursor + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => v.cursor = v.cursor.saturating_sub(1),
            KeyCode::Enter => {
                let at = v.items.as_ref().and_then(|items| items.get(v.cursor)).map(|version| version.at);
                let Some(at) = at else { return Some(Overlay::Versions(v)) };
                // Restoring saves the state it replaces first: asked for, since it changes what the artifact shows.
                let c = Confirm {
                    title: tr("Restore the version from {when}?").replace("{when}", &crate::tui::view::when(at)),
                    detail: tr("The version shown now is kept as a version too, so this can be undone.").into_owned(),
                    note: String::new(),
                    button: "Restore",
                    act: ConfirmAct::RestoreArtifact(v.bot.clone(), v.artifact.clone(), at),
                };
                self.overlays.push(Overlay::Versions(v));
                self.overlays.push(Overlay::Confirm(c));
                return None;
            }
            _ => {}
        }
        Some(Overlay::Versions(v))
    }

    /// The versions of an artifact arrived: shown, its most recent first.
    pub(in crate::tui) fn versions_loaded(&mut self, bot: &str, artifact: &str, versions: &[Value]) {
        let items: Vec<Version> = versions.iter().filter_map(Version::parse).collect();
        for o in &mut self.overlays {
            if let Overlay::Versions(v) = o
                && v.bot == bot
                && v.artifact == artifact
            {
                v.cursor = v.cursor.min(items.len().saturating_sub(1));
                v.items = Some(items.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_parse_newest_first_as_the_host_sends_them() {
        let versions = [
            json!({"at": 9, "size": 12, "sha256": "0".repeat(64), "title": "New"}),
            json!({"at": 4, "size": 3, "sha256": "0".repeat(64), "title": "Old"}),
            json!({"size": 1}),
        ];
        let parsed: Vec<Version> = versions.iter().filter_map(Version::parse).collect();
        assert_eq!(parsed.len(), 2, "a version without its time is skipped");
        assert_eq!(parsed[0].at, 9);
        assert_eq!((parsed[0].size, parsed[1].title.as_str()), (12, "Old"));
    }
}
