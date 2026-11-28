//! An artifact's public links (`artifactLinks`, `publishArtifactLink`, `revokeArtifactLink`,
//! `docs/features/artifacts.md`): the "Anyone with the link" snapshots, newest first, with their state. A link's URL
//! is the capability, so only an active link carries one; expired and revoked links stay as history without it.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{After, App, Confirm, ConfirmAct, Overlay};
use super::Reply;
use crate::tui::l10n::tr;

/// Where a public link is in its life, as the host names it (`artifactLinks`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LinkState {
    Active,
    Expired,
    Revoked,
}

impl LinkState {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "active" => Some(Self::Active),
            "expired" => Some(Self::Expired),
            "revoked" => Some(Self::Revoked),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Expired => "Expired",
            Self::Revoked => "Revoked",
        }
    }

    /// Whether the link still opens the artifact, and so has a URL worth copying.
    pub fn is_active(self) -> bool {
        self == Self::Active
    }
}

/// One public link as the host lists it. `url` is `None` once the link expired or was revoked: the token lives in
/// the URL, so the list stops carrying one.
#[derive(Clone, Debug)]
pub struct PublicLink {
    pub id: String,
    pub created_at: i64,
    pub expires_at: i64,
    pub state: LinkState,
    pub url: Option<String>,
}

impl PublicLink {
    fn parse(v: &Value) -> Option<Self> {
        let state = LinkState::parse(v["state"].as_str()?)?;
        // The host already leaves the URL out past its life; this also keeps an older or buggy answer from
        // showing a token that no longer opens anything.
        let url = v["url"].as_str().filter(|url| !url.is_empty() && state.is_active()).map(str::to_owned);
        Some(Self {
            id: v["id"].as_str()?.to_owned(),
            created_at: v["createdAt"].as_i64().unwrap_or_default(),
            expires_at: v["expiresAt"].as_i64().unwrap_or_default(),
            state,
            url,
        })
    }
}

/// An artifact's public links, newest first (`None` while they load), and whether a new one is being made.
pub struct PublicLinks {
    pub bot: String,
    pub artifact: String,
    pub title: String,
    pub items: Option<Vec<PublicLink>>,
    pub cursor: usize,
    pub creating: bool,
}

impl App {
    /// `l` on an artifact: its public links, over its Library or deck.
    pub(in crate::tui) fn open_links(&mut self, bot: String, artifact: String, title: String) {
        self.sheet(
            "artifactLinks",
            json!({"botId": bot, "artifactId": artifact}),
            Reply::ArtifactLinks { bot: bot.clone(), artifact: artifact.clone() },
        );
        self.overlays.push(Overlay::PublicLinks(PublicLinks {
            bot,
            artifact,
            title,
            items: None,
            cursor: 0,
            creating: false,
        }));
    }

    /// Reads the links of `bot`'s artifact again, for its open list.
    pub(in crate::tui) fn refresh_links(&self, bot: &str, artifact: &str) {
        self.sheet(
            "artifactLinks",
            json!({"botId": bot, "artifactId": artifact}),
            Reply::ArtifactLinks { bot: bot.to_owned(), artifact: artifact.to_owned() },
        );
    }

    pub(in crate::tui) fn links_key(&mut self, mut links: PublicLinks, k: KeyEvent) -> Option<Overlay> {
        let count = links.items.as_ref().map_or(0, Vec::len);
        match k.code {
            KeyCode::Esc | KeyCode::Char('q' | 'l') => return None,
            KeyCode::Down | KeyCode::Char('j') => links.cursor = (links.cursor + 1).min(count.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => links.cursor = links.cursor.saturating_sub(1),
            KeyCode::Char('n') => self.create_link(&mut links),
            KeyCode::Char('y') => copy_selected(self, &links),
            KeyCode::Char('r') => {
                let Some(link) = selected(&links) else {
                    self.flash(tr("Create a link first").as_ref());
                    return Some(Overlay::PublicLinks(links));
                };
                let c = Confirm {
                    title: tr("Revoke this public link?").into_owned(),
                    detail: tr("Anyone with this link will no longer be able to open the artifact.").into_owned(),
                    note: tr("The link stays in the list, without a working URL.").into_owned(),
                    button: "Revoke link",
                    act: ConfirmAct::RevokeArtifactLink(links.bot.clone(), links.artifact.clone(), link.id.clone()),
                };
                self.overlays.push(Overlay::PublicLinks(links));
                self.overlays.push(Overlay::Confirm(c));
                return None;
            }
            _ => {}
        }
        Some(Overlay::PublicLinks(links))
    }

    /// `n`: makes a 7-day link of the version shown now, then copies its URL (`link_created` does both).
    fn create_link(&mut self, links: &mut PublicLinks) {
        if links.creating {
            return;
        }
        links.creating = true;
        self.call(
            "publishArtifactLink",
            json!({"botId": &links.bot, "artifactId": &links.artifact, "days": 7}),
            After::Sheet(Reply::ArtifactLinkCreated { bot: links.bot.clone(), artifact: links.artifact.clone() }),
        );
    }

    /// The links arrived: shown newest first, with the cursor still on a row.
    pub(in crate::tui) fn links_loaded(&mut self, bot: &str, artifact: &str, links: &[Value]) {
        let mut items: Vec<PublicLink> = links.iter().filter_map(PublicLink::parse).collect();
        items.sort_by_key(|link| std::cmp::Reverse(link.created_at));
        for o in &mut self.overlays {
            if let Overlay::PublicLinks(l) = o
                && l.bot == bot
                && l.artifact == artifact
            {
                l.cursor = l.cursor.min(items.len().saturating_sub(1));
                l.items = Some(items.clone());
            }
        }
    }

    /// A new link was made: its URL is copied at once (it is the capability), then the list reads again.
    pub(in crate::tui) fn link_created(&mut self, bot: &str, artifact: &str, response: &Value) {
        let url = response["url"].as_str().filter(|url| !url.is_empty());
        if let Some(url) = url {
            crate::tui::app::copy(url);
        }
        for o in &mut self.overlays {
            if let Overlay::PublicLinks(l) = o
                && l.bot == bot
                && l.artifact == artifact
            {
                l.creating = false;
            }
        }
        let message =
            if url.is_some() { tr("Created and copied a 7-day public link") } else { tr("Created a public link") };
        self.flash(message.as_ref());
        self.refresh_links(bot, artifact);
    }

    /// A link was revoked: the list reads again, so the row shows revoked without its URL.
    pub(in crate::tui) fn link_revoked(&mut self, bot: &str, artifact: &str) {
        self.flash(tr("Public link revoked").as_ref());
        self.refresh_links(bot, artifact);
    }

    /// A create that couldn't be made stops holding the list.
    pub(in crate::tui) fn link_create_failed(&mut self, bot: &str, artifact: &str) {
        for o in &mut self.overlays {
            if let Overlay::PublicLinks(l) = o
                && l.bot == bot
                && l.artifact == artifact
            {
                l.creating = false;
            }
        }
    }
}

fn selected(links: &PublicLinks) -> Option<&PublicLink> {
    links.items.as_ref()?.get(links.cursor)
}

/// `y`: copies the selected link's URL, which only an active link still has.
fn copy_selected(app: &mut App, links: &PublicLinks) {
    let Some(link) = selected(links) else {
        app.flash(tr("Create a link first").as_ref());
        return;
    };
    match link.url.as_deref() {
        Some(url) => {
            crate::tui::app::copy(url);
            app.flash(tr("Public link copied").as_ref());
        }
        None => app.flash(tr("This link no longer works").as_ref()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(id: &str, created_at: i64, state: &str, url: Option<&str>) -> Value {
        let mut value = json!({"id": id, "createdAt": created_at, "expiresAt": created_at + 1_000, "state": state});
        if let Some(url) = url {
            value["url"] = url.into();
        }
        value
    }

    #[test]
    fn links_parse_newest_first_and_keep_a_url_only_while_active() {
        let links = [
            link("old", 1, "expired", Some("https://api.example.test/v1/share/old?t=secret")),
            link("live", 9, "active", Some("https://api.example.test/v1/share/live?t=secret")),
            link("gone", 5, "revoked", Some("https://api.example.test/v1/share/gone?t=secret")),
            json!({"id": "unknown", "state": "something"}),
        ];
        let mut parsed: Vec<PublicLink> = links.iter().filter_map(PublicLink::parse).collect();
        parsed.sort_by_key(|link| std::cmp::Reverse(link.created_at));
        assert_eq!(
            parsed.iter().map(|link| link.id.as_str()).collect::<Vec<_>>(),
            ["live", "gone", "old"],
            "a link without a known state is skipped"
        );
        assert_eq!(parsed[0].state, LinkState::Active);
        assert_eq!(parsed[0].url.as_deref(), Some("https://api.example.test/v1/share/live?t=secret"));
        assert_eq!(parsed[1].state, LinkState::Revoked);
        assert!(parsed[1].url.is_none(), "a revoked link carries no URL");
        assert_eq!(parsed[2].state, LinkState::Expired);
        assert!(parsed[2].url.is_none(), "an expired link carries no URL, even if an older answer included one");
    }

    #[test]
    fn states_read_as_the_apps_show_them() {
        assert_eq!(
            [LinkState::Active, LinkState::Expired, LinkState::Revoked].map(LinkState::label),
            ["Active", "Expired", "Revoked"]
        );
        assert!(LinkState::Active.is_active());
        assert!(!LinkState::Expired.is_active() && !LinkState::Revoked.is_active());
    }
}
