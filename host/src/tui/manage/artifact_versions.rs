//! An artifact's saved versions (`artifactVersions`, `docs/features/artifacts.md`): every publish that replaces an
//! artifact keeps the HTML it replaced, so the user can go back to it (`restoreArtifact`) or compare two
//! (`readArtifactVersion`).

use std::cell::Cell;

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
    /// The bot turn that published it, when the host recorded one.
    pub turn: Option<i64>,
}

impl Version {
    fn parse(v: &Value) -> Option<Self> {
        Some(Self {
            at: v["at"].as_i64()?,
            size: v["size"].as_u64().unwrap_or_default(),
            title: v["title"].as_str().unwrap_or_default().to_owned(),
            turn: v["turn"].as_i64(),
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
    /// The versions marked with `d`, in the order they were marked (at most two).
    pub marked: Vec<i64>,
    /// The first marked version's HTML, while the second is read.
    pub left: Option<String>,
    /// The comparison of the two marked versions, once both are read.
    pub diff: Option<crate::tui::manage::Diff>,
    pub loading: bool,
    /// Lines scrolled down in the comparison.
    pub scroll: usize,
    /// How far the comparison can scroll, from the last draw.
    pub max_scroll: Cell<usize>,
}

impl App {
    /// `v` on an artifact: its versions, over its Library.
    pub(in crate::tui) fn open_versions(&mut self, bot: String, artifact: String, title: String) {
        self.sheet(
            "artifactVersions",
            json!({"botId": bot, "artifactId": artifact}),
            Reply::ArtifactVersions { bot: bot.clone(), artifact: artifact.clone() },
        );
        self.overlays.push(Overlay::Versions(Versions {
            bot,
            artifact,
            title,
            items: None,
            cursor: 0,
            marked: vec![],
            left: None,
            diff: None,
            loading: false,
            scroll: 0,
            max_scroll: Cell::new(0),
        }));
    }

    pub(in crate::tui) fn versions_key(&mut self, mut v: Versions, k: KeyEvent) -> Option<Overlay> {
        // A comparison is shown: ↑↓ scroll, esc goes back to the list (the marks stay for another look).
        if v.diff.is_some() {
            match k.code {
                KeyCode::Esc | KeyCode::Char('q' | 'd') => {
                    v.diff = None;
                    v.marked.clear();
                    v.left = None;
                    v.loading = false;
                    v.scroll = 0;
                }
                KeyCode::Down | KeyCode::Char('j') => v.scroll = (v.scroll + 1).min(v.max_scroll.get()),
                KeyCode::Up | KeyCode::Char('k') => v.scroll = v.scroll.saturating_sub(1),
                KeyCode::PageDown | KeyCode::Char(' ') => v.scroll = (v.scroll + 10).min(v.max_scroll.get()),
                KeyCode::PageUp => v.scroll = v.scroll.saturating_sub(10),
                KeyCode::Home => v.scroll = 0,
                KeyCode::End => v.scroll = v.max_scroll.get(),
                _ => {}
            }
            return Some(Overlay::Versions(v));
        }
        let n = v.items.as_ref().map_or(0, Vec::len);
        match k.code {
            KeyCode::Esc | KeyCode::Char('q' | 'v') => return None,
            KeyCode::Down | KeyCode::Char('j') => v.cursor = (v.cursor + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => v.cursor = v.cursor.saturating_sub(1),
            KeyCode::Char('d') => self.mark_version(&mut v),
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

    /// `d`: marks a version for comparison; with two marked, both are read and compared.
    fn mark_version(&mut self, v: &mut Versions) {
        let Some(at) = v.items.as_ref().and_then(|items| items.get(v.cursor)).map(|version| version.at) else {
            return;
        };
        if let Some(i) = v.marked.iter().position(|marked| *marked == at) {
            v.marked.remove(i);
            v.diff = None;
            v.left = None;
            v.loading = false;
            v.scroll = 0;
            return;
        }
        if v.marked.len() >= 2 {
            v.marked.clear();
        }
        v.marked.push(at);
        if v.marked.len() < 2 {
            return;
        }
        let (left, right) = (v.marked[0], v.marked[1]);
        v.diff = None;
        v.left = None;
        v.loading = true;
        v.scroll = 0;
        self.sheet(
            "readArtifactVersion",
            json!({"botId": v.bot, "artifactId": v.artifact, "at": left}),
            Reply::VersionHtml {
                bot: v.bot.clone(),
                artifact: v.artifact.clone(),
                at: left,
                other: right,
                second: false,
            },
        );
    }

    /// One marked version's HTML arrived: the first is kept, the second makes the comparison.
    pub(in crate::tui) fn version_html(
        &mut self,
        bot: &str,
        artifact: &str,
        at: i64,
        other: i64,
        second: bool,
        response: &Value,
    ) {
        use base64::Engine as _;
        let text = response["data"]
            .as_str()
            .and_then(|data| base64::engine::general_purpose::STANDARD.decode(data).ok())
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        let Some(text) = text else {
            self.versions_failed(bot, artifact);
            self.flash(tr("Couldn't read a version to compare").as_ref());
            return;
        };
        let mut follow = None;
        for o in &mut self.overlays {
            let Overlay::Versions(v) = o else { continue };
            if v.bot != bot || v.artifact != artifact || v.marked.len() != 2 {
                continue;
            }
            let pair = if second { (v.marked[1], v.marked[0]) } else { (v.marked[0], v.marked[1]) };
            if pair != (at, other) {
                continue;
            }
            if second {
                let Some(left) = v.left.take() else { continue };
                v.diff = Some(crate::tui::manage::line_diff(&left, &text));
                v.loading = false;
                v.scroll = 0;
            } else {
                v.left = Some(text.clone());
                follow = Some((
                    json!({"botId": bot, "artifactId": artifact, "at": other}),
                    Reply::VersionHtml {
                        bot: bot.to_owned(),
                        artifact: artifact.to_owned(),
                        at: other,
                        other: at,
                        second: true,
                    },
                ));
            }
        }
        if let Some((body, reply)) = follow {
            self.sheet("readArtifactVersion", body, reply);
        }
    }

    /// A version couldn't be read for the comparison: the list waits for another pair.
    pub(in crate::tui) fn versions_failed(&mut self, bot: &str, artifact: &str) {
        for o in &mut self.overlays {
            if let Overlay::Versions(v) = o
                && v.bot == bot
                && v.artifact == artifact
            {
                v.loading = false;
                v.left = None;
                v.marked.clear();
                v.scroll = 0;
            }
        }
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
                v.marked.retain(|at| items.iter().any(|version| version.at == *at));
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
