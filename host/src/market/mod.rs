//! The marketplace behind the phone's Plugins screen:
//!
//! - **Connectors** are MCP servers, found in the official MCP Registry
//!   (<https://registry.modelcontextprotocol.io>) or added by hand. They're
//!   installed once per computer and handed to the agent as `mcpServers` when a
//!   bot that has them turned on starts or resumes its session.
//! - **Apps** are MCP servers built from the reviewed `CopilotKit/OpenBot` catalogue
//!   (`copilotkit`, through its `install.rs` bridge), connected through Composio as
//!   `composio-*` connectors (`composio`), or added from the nightly app list (`openbot`).
//! - **Skills** are instruction folders (a `SKILL.md` plus any files it uses),
//!   from <https://github.com/anthropics/skills> or written in Codync (by the
//!   user, or by a bot with `chat::skills`), kept in
//!   `~/.codync/skills/<id>`. A bot that has one turned on is told where it is
//!   and reads it when the task calls for it.
//! - **Agents** come from the ACP registry; see `backends`.
//!
//! Registry and GitHub JSON is untrusted input: names become ids and paths, so
//! they're reduced to a safe slug first. Secret values (API keys, tokens) stay
//! on this computer; listings only say which keys are set. On a Codync Cloud
//! computer, remote connectors' secrets are its keeper's: see `connector_keeper`.

pub mod agent_sign_in;
pub mod bot_secrets;
pub mod catalog;
pub mod composio;
pub mod connector_update;
pub mod copilotkit;
pub mod guide;
pub mod hermes;
pub mod hermes_apps;
pub mod login;
pub mod logins;
pub mod oauth;
pub mod openbot;
pub mod passwords;
pub mod requests;
pub mod vault;
pub mod verify;

mod bundled_skills;
mod command_line;
mod connector_keeper;
mod custom;
mod discovery;
mod install;
mod registry;
mod runtime_identity;
mod secret_tools;
pub mod skill_history;
mod skill_usage;
mod skills;
mod updates;

#[cfg(test)]
pub use custom::add_custom_connector;
pub use custom::add_custom_connector_as;
pub use install::{import_connectors, install_connector, list_connectors, list_connectors_for, remove_connector};
pub use registry::{browse_connectors, connector_info, refresh_first_page};
pub use skill_usage::{
    load_tokens as skill_load_tokens, note_load as note_skill_load, note_use as note_skill_use, offer_skill,
    report as skill_usage_report, retire_dormant as retire_dormant_skills, skill_read, skill_touched, skills_root,
    written_skills,
};
pub use skills::{
    MAX_WRITTEN_PER_BOT, SKILL_CREATOR, add_custom_skill, ensure_member_can_change, ensure_usable, expand_command,
    install_skill, list_skills, list_skills_for, record_bundled, remove_skill, reserve_bundled, skill_details,
    skills_brief, slash_command, turn_on_installed_once, update_custom_skill,
};
pub(crate) use skills::{body as skill_body, front_matter};

pub use updates::{automatic_loop, refresh_connector};

use crate::LockExt;
use crate::egress::Policy;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

const MCP_REGISTRY: &str = "https://registry.modelcontextprotocol.io/v0/servers";
const SKILLS_REPO: &str = "anthropics/skills";
/// Where skill listings and files may be fetched from (download links come from GitHub's answer).
const GITHUB: Policy = Policy::Only(&["api.github.com", "github.com", "raw.githubusercontent.com"]);
const UA: &str = concat!("codync-host/", env!("CARGO_PKG_VERSION"));
const TIMEOUT: Duration = Duration::from_secs(15);
/// Registry search is slow (often 20-30 s); lookups by name are fast.
const SEARCH_TIMEOUT: Duration = Duration::from_secs(45);

/// The largest value a connector keeps in its environment or headers.
pub const MAX_CREDENTIAL_BYTES: usize = 64 * 1024;

// MARK: stored items

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Connector {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// The MCP Registry name it was installed from, if any.
    #[serde(default)]
    pub registry_name: Option<String>,
    /// The marketplace app it was installed from (`market::openbot`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalog: Option<String>,
    /// stdio servers: the command the agent spawns.
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    /// A command run with `env` before each start, to sign a local server in (Proton Pass).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub login: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Remote (streamable HTTP) servers.
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// Remote servers that want sign-in; see `oauth`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth: Option<oauth::OAuth>,
    /// The person who added it (`people`): only their bots and devices see it. Empty = shared with
    /// every bot on this computer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
}

impl Connector {
    /// What its URL may reach: one the user typed may be on their own network; one the MCP
    /// Registry lists may not.
    pub fn egress(&self) -> Policy {
        if self.registry_name.is_some() { Policy::Public } else { Policy::UserChosen }
    }

    /// ACP `McpServer`. Remote servers run through this host's `remote` proxy (`codync-host mcp remote`),
    /// which keeps sign-in tokens fresh and works with agents that only speak stdio.
    /// A remote server still waiting for sign-in is left out.
    pub fn acp(&self, exe: &std::path::Path, port: u16) -> Option<Value> {
        if crate::native_channels::is_native(self) {
            return None;
        }
        let kind = if self.command.is_some() {
            "local"
        } else {
            self.url.as_ref()?;
            if self.oauth.as_ref().is_some_and(|o| !o.signed_in()) {
                return None;
            }
            "remote"
        };
        Some(crate::mcp::acp_server(&self.id, exe, &[kind, "--connector", &self.id], port))
    }

    /// What clients see: everything but the secret values.
    pub fn public(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "description": self.description,
            "registryName": self.registry_name,
            "catalog": self.catalog,
            "kind": if self.command.is_some() { "local" } else { "remote" },
            "command": self.command.clone(),
            "url": self.url.as_deref().and_then(|raw| reqwest::Url::parse(raw).ok()).map(|mut url| {
                let _ = url.set_username(""); let _ = url.set_password(None);
                url.set_query(None); url.set_fragment(None); url.to_string()
            }),
            "keys": self.env.keys().chain(self.headers.keys()).collect::<Vec<_>>(),
            "auth": match &self.oauth {
                None => "none",
                Some(o) if o.signed_in() => "signedIn",
                Some(_) => "signedOut",
            },
            // Set up with a token before Codync could sign in to it (GitHub): it can switch.
            "canSignIn": self.oauth.is_none() && self.url.as_deref().is_some_and(oauth::offers_sign_in),
            // Empty = shared with every bot on this computer; otherwise only that person's bots and devices.
            "person": self.person,
        })
    }
}

/// Whether `person` (the caller's, where `None` is the owner) may see a connector: shared ones, or their own.
pub fn visible_to(c: &Connector, person: Option<&str>) -> bool {
    match person {
        None => true,
        Some(person) => c.person.is_none() || c.person.as_deref() == Some(person),
    }
}

/// Whether `person` may change a connector: only the person who added it (the owner, for a shared one).
pub fn owned_by(c: &Connector, person: Option<&str>) -> bool {
    c.person.as_deref() == person
}

/// Whether a bot of `person` may use a connector: shared ones, and that person's own. A bot's person is
/// empty for the owner's bots, which get the shared ones and nothing that belongs to a member.
pub fn for_bot(c: &Connector, person: Option<&str>) -> bool {
    c.person.is_none() || (person.is_some() && c.person.as_deref() == person)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Skill {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// "anthropics/skills" or "custom".
    #[serde(default)]
    pub source: String,
    /// The bot that saved it (`chat::skills`): it's on only for that bot until the user turns it on for others,
    /// and only that bot can rewrite it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_by: Option<String>,
}

impl Skill {
    pub fn dir(&self) -> PathBuf {
        skills_dir().join(&self.id)
    }

    pub fn public(&self) -> Value {
        json!({"id": self.id, "name": self.name, "description": self.description, "source": self.source,
               "path": self.dir().join("SKILL.md").to_string_lossy()})
    }

    /// The person who owns this skill: the person of the bot that wrote it (`None` is the owner). A
    /// deployment skill (no author) belongs to the computer, so its owner is the owner of it.
    pub fn owner(&self, store: &crate::store::Store) -> Option<String> {
        self.written_by
            .as_deref()
            .and_then(|bot| store.bot(bot).ok().flatten())
            .filter(|row| !row.deleted)
            .and_then(|row| row.config.person)
    }

    /// Whether a bot whose person is `person` may have this skill: a personal one only on a bot of its
    /// author's person, a deployment one on any bot.
    pub fn usable_by(&self, store: &crate::store::Store, person: Option<&str>) -> bool {
        self.written_by.is_none() || self.owner(store).as_deref() == person
    }
}

fn skills_dir() -> PathBuf {
    crate::service::data_dir().join("skills")
}

/// Lowercase ASCII letters, digits and dashes; never empty, never a path.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').chars().take(48).collect::<String>();
    if out.is_empty() { "item".into() } else { out }
}

fn load<T: for<'de> Deserialize<'de>>(store: &crate::store::Store, key: &str) -> Vec<T> {
    store.kv_get(key).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

const CONNECTORS_SLOT: &str = "connectors";

pub fn connectors(store: &crate::store::Store) -> Result<Vec<Connector>> {
    vault::read(store, CONNECTORS_SLOT)?
        .map_or_else(|| Ok(Vec::new()), |s| serde_json::from_str(&s).map_err(Into::into))
}

pub fn skills(store: &crate::store::Store) -> Vec<Skill> {
    load(store, "skills")
}

/// Whether a connector or connected app was ever saved, answered without the vault.
pub fn connectors_saved(store: &crate::store::Store) -> Result<bool> {
    Ok(vault::saved(store, CONNECTORS_SLOT)? || vault::saved(store, composio::SLOT)?)
}

/// Everything a bot can turn on: installed connectors and connected apps.
pub fn connector_ids(store: &crate::store::Store) -> Result<Vec<String>> {
    Ok(list_connectors(store)?["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c["id"].as_str().map(str::to_owned))
        .collect())
}

/// What a bot's profile says about connectors: which exist on this computer and which it holds.
///
/// A bot that lacks one asks the user to add it in Codync, instead of reaching the vendor's
/// service another way (a browser, a shell command or a direct request). Ported in behaviour from
/// CopilotKit/OpenBot's governed MCP (MIT; see `THIRD-PARTY-NOTICES.md`).
pub fn connectors_brief(store: &crate::store::Store, cfg: &crate::store::BotConfig) -> Option<String> {
    let all = connectors(store).ok()?;
    let visible: Vec<&Connector> = all.iter().filter(|c| c.person.is_none() || c.person == cfg.person).collect();
    if visible.is_empty() {
        return None;
    }
    let mut held = Vec::new();
    let mut rest = Vec::new();
    for c in &visible {
        if cfg.connectors.iter().any(|id| id == &c.id) {
            held.push(c.name.as_str())
        } else {
            rest.push(c.name.as_str())
        }
    }
    let names = |list: &[&str]| list.join(", ");
    let exists: Vec<&str> = visible.iter().map(|c| c.name.as_str()).collect();
    let mut line = format!("Connectors on this computer: {}.", names(&exists));
    if !held.is_empty() {
        line.push_str(&format!(" This bot holds: {}.", names(&held)));
    }
    if !rest.is_empty() {
        line.push_str(
            " For one it does not hold, ask the user to add it in Codync; never reach that service \
             another way (a browser, a shell command or a direct request).",
        );
    }
    Some(line)
}

/// The connectors a bot with `person` can turn on: shared ones and that person's own (a bot with no person
/// is the owner's, and gets only the shared ones), then connected apps, which belong to the computer.
pub fn connector_ids_for(store: &crate::store::Store, person: Option<&str>) -> Result<Vec<String>> {
    let mut ids: Vec<String> = connectors(store)?.into_iter().filter(|c| for_bot(c, person)).map(|c| c.id).collect();
    ids.extend(
        composio::connections(store)?
            .iter()
            .filter(|c| c.active())
            .map(|c| format!("{}{}", composio::PREFIX, c.toolkit)),
    );
    Ok(ids)
}

/// The bots that have this connector turned on.
pub fn bots_using(store: &crate::store::Store, id: &str) -> Result<Vec<crate::store::BotRow>> {
    let mut bots = store.bots()?;
    bots.retain(|row| !row.deleted && !row.config.is_group() && row.config.connectors.iter().any(|c| c == id));
    Ok(bots)
}

/// What the computer installs for its bots.
#[derive(Clone, Copy)]
pub enum Installed {
    Connectors,
    Skills,
}

impl Installed {
    /// What every bot gets: a skill a bot wrote stays with that bot, and a connector goes only to bots
    /// of its person (shared ones to all).
    pub fn ids(self, store: &crate::store::Store) -> Result<Vec<String>> {
        match self {
            Self::Connectors => connector_ids(store),
            Self::Skills => Ok(skills(store).into_iter().filter(|s| s.written_by.is_none()).map(|s| s.id).collect()),
        }
    }
}

/// A connector or skill installed on the computer is on for every bot that can use it; each bot can turn it off.
/// A member's connector only reaches that person's bots, never the owner's.
pub fn enable_new(hub: &crate::hub::Hub, kind: Installed, before: &[String]) -> Result<()> {
    let new: Vec<String> = kind.ids(&hub.store)?.into_iter().filter(|id| !before.contains(id)).collect();
    turn_on(hub, kind, &new, None)
}

/// Turns `ids` on for `bot`, or for every bot that can use them. One call at a time reads and writes the bots'
/// lists, so two installs can't drop each other's ids; a bot that can't take the change (its folder is gone, say)
/// is skipped.
pub fn turn_on(hub: &crate::hub::Hub, kind: Installed, ids: &[String], bot: Option<&str>) -> Result<()> {
    static TURN_ON: std::sync::Mutex<()> = std::sync::Mutex::new(());
    if ids.is_empty() {
        return Ok(());
    }
    let _guard = TURN_ON.locked();
    // Which person each new connector belongs to; a skill's own list says which bot may have it.
    let owners: BTreeMap<String, Option<String>> = match kind {
        Installed::Connectors => {
            connectors(&hub.store)?.into_iter().filter(|c| ids.contains(&c.id)).map(|c| (c.id, c.person)).collect()
        }
        Installed::Skills => BTreeMap::new(),
    };
    let all_skills = match kind {
        Installed::Connectors => Vec::new(),
        Installed::Skills => skills(&hub.store),
    };
    for row in hub.store.bots()? {
        if row.deleted || row.config.is_group() || bot.is_some_and(|b| b != row.config.id) {
            continue;
        }
        let (key, mut on) = match kind {
            Installed::Connectors => ("connectors", row.config.connectors),
            Installed::Skills => ("skills", row.config.skills),
        };
        for id in ids {
            match kind {
                Installed::Connectors => {
                    // A shared connector is on for every bot; a personal one only for bots of its person.
                    let personal = owners.get(id).and_then(|person| person.as_deref());
                    if personal.is_some_and(|person| Some(person) != row.config.person.as_deref()) {
                        continue;
                    }
                }
                // A personal skill reaches only bots of the person who wrote it.
                Installed::Skills => {
                    let Some(skill) = all_skills.iter().find(|skill| &skill.id == id) else { continue };
                    if !skill.usable_by(&hub.store, row.config.person.as_deref()) {
                        continue;
                    }
                }
            }
            if !on.contains(id) {
                on.push(id.clone());
            }
        }
        if let Err(e) = hub.update_bot(&json!({"id": row.config.id, key: on})) {
            tracing::warn!(bot = %row.config.id, error = format!("{e:#}"), "couldn't turn on a new install");
        }
    }
    Ok(())
}

fn save<T: Serialize>(store: &crate::store::Store, key: &str, items: &[T]) -> Result<()> {
    store.kv_set(key, &serde_json::to_string(items)?)
}

pub fn save_connectors(store: &crate::store::Store, items: &[Connector]) -> Result<()> {
    if crate::remote::managed::is_managed(store) {
        let mut items = items.to_vec();
        connector_keeper::hand_over(store, &mut items)?;
        return vault::write(store, CONNECTORS_SLOT, &serde_json::to_string(&items)?);
    }
    vault::write(store, CONNECTORS_SLOT, &serde_json::to_string(items)?)
}

/// Serialize read/modify/write so OAuth refreshes and installations cannot replace each other.
pub fn update_connectors<T>(
    store: &crate::store::Store,
    change: impl FnOnce(&mut Vec<Connector>) -> Result<T>,
) -> Result<T> {
    let _guard = store.connector_lock.locked();
    let mut all = connectors(store)?;
    let previous = all.clone();
    let result = change(&mut all)?;
    for old in previous {
        if !all.iter().any(|item| item.id == old.id && item.runtime_identity() == old.runtime_identity()) {
            store.revoke_mcp_connector(None, &old.id)?;
        }
    }
    save_connectors(store, &all)?;
    Ok(result)
}

pub(crate) fn add_connector(store: &crate::store::Store, mut c: Connector) -> Result<Value> {
    update_connectors(store, |all| {
        if c.registry_name.is_none() && c.catalog.is_none() {
            // Recheck under the write lock: another install may have finished during OAuth discovery.
            ensure_name_available(&c.name, all, c.person.as_deref())?;
        }
        // A registry server, or a catalogue app, is installed once: installing it again replaces it
        // under the id the bots know. Each person's install is their own, with their own sign-in.
        let existing = match (c.registry_name.as_deref(), c.catalog.as_deref()) {
            (Some(name), _) => {
                all.iter_mut().find(|x| x.person == c.person && x.registry_name.as_deref() == Some(name))
            }
            (None, Some(app)) => all.iter_mut().find(|x| x.person == c.person && x.catalog.as_deref() == Some(app)),
            (None, None) => None,
        };
        if let Some(existing) = existing {
            c.id.clone_from(&existing.id);
            *existing = c;
            return Ok(existing.public());
        }
        c.id = unique_id(&c.name, &all.iter().map(|c| c.id.clone()).collect::<Vec<_>>());
        let public = c.public();
        all.push(c);
        Ok(public)
    })
}

/// Installs the app `id` from whichever catalogue ships it, with the values the user typed.
///
/// The reviewed `CopilotKit/OpenBot` catalogue has its own bridge; the nightly list's apps are
/// servers the user's fields configure, added like a custom connector. `person` is whose library it goes in
/// (`None` = the owner's, shared with every bot).
pub(crate) async fn install_app_as(
    store: &crate::store::Store,
    id: &str,
    values: &Value,
    person: Option<&str>,
) -> Result<Value> {
    if copilotkit::app(id).is_ok() {
        return copilotkit::install_app_as(store, id, values, person).await;
    }
    openbot::install_app(store, id, values, person).await
}

/// A custom connector can't take another connector's name within the same person's library (a member's
/// "GitHub" and the owner's are separate). Names are compared as given, not as slugs: distinct names may
/// share an id prefix.
fn ensure_name_available(name: &str, all: &[Connector], person: Option<&str>) -> Result<()> {
    if all.iter().any(|c| c.name == name && c.person.as_deref() == person) {
        bail!(
            "A connector named \"{name}\" is already installed. Sign in to it or remove it in your library, or choose another name."
        );
    }
    Ok(())
}

pub(crate) fn unique_id(base: &str, taken: &[String]) -> String {
    let base = slug(base);
    let mut id = base.clone();
    let mut n = 2;
    while taken.contains(&id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

async fn get_json(url: &str) -> Result<Value> {
    get_json_within(url, TIMEOUT).await
}

async fn get_json_within(url: &str, timeout: Duration) -> Result<Value> {
    fetch_json(Policy::Public, url, timeout).await
}

/// Largest registry or GitHub listing read.
const MAX_JSON: usize = 8 * 1024 * 1024;

/// GETs JSON from `url` under `policy`.
async fn fetch_json(policy: Policy, url: &str, timeout: Duration) -> Result<Value> {
    crate::egress::json(get(policy, url, timeout).await?, MAX_JSON).await
}

/// GETs `url` under `policy`, refusing answers over `max` bytes.
async fn get_bytes(policy: Policy, url: &str, timeout: Duration, max: usize) -> Result<Vec<u8>> {
    crate::egress::body(get(policy, url, timeout).await?, max).await
}

async fn get(policy: Policy, url: &str, timeout: Duration) -> Result<reqwest::Response> {
    let res =
        crate::egress::client(policy, url).await?.get(url).header("user-agent", UA).timeout(timeout).send().await?;
    if !res.status().is_success() {
        bail!("{} answered {}", url.split('/').nth(2).unwrap_or(url), res.status());
    }
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One method installs from either catalogue, and an id neither ships still says so.
    #[tokio::test]
    async fn an_app_install_finds_the_catalogue_that_ships_it() {
        let store = crate::store::Store::open(std::path::Path::new(":memory:")).expect("store");
        let error = install_app_as(&store, "nope", &json!({}), None).await.unwrap_err();
        assert!(error.to_string().contains("Unknown app"), "{error}");
    }

    #[test]
    fn slugs_are_safe() {
        assert_eq!(slug("GitHub MCP Server"), "github-mcp-server");
        assert_eq!(slug("../../etc/passwd"), "etc-passwd");
        assert_eq!(slug("中文"), "item");
    }

    #[test]
    fn a_bots_profile_says_which_connectors_exist_and_which_it_holds() {
        let store = crate::store::Store::open(std::path::Path::new(":memory:")).expect("memory store");
        for (id, name) in [("notion", "Notion"), ("github", "GitHub")] {
            let connector = Connector {
                id: id.into(),
                name: name.into(),
                description: String::new(),
                registry_name: None,
                catalog: None,
                command: None,
                args: vec![],
                login: vec![],
                env: BTreeMap::new(),
                url: Some("https://example.com/mcp".into()),
                headers: BTreeMap::new(),
                oauth: None,
                person: None,
            };
            add_connector(&store, connector).expect("add the connector");
        }
        let mut cfg: crate::store::BotConfig = serde_json::from_value(json!({
            "id": "5f0c7a52-0000-4000-8000-000000000001", "name": "Worker", "backend": "claude",
            "cwd": "/tmp", "connectors": ["notion"]
        }))
        .expect("valid bot");
        let brief = connectors_brief(&store, &cfg).expect("brief");
        assert!(brief.contains("Connectors on this computer: Notion, GitHub."), "{brief}");
        assert!(brief.contains("This bot holds: Notion."), "{brief}");
        assert!(brief.contains("never reach that service"), "{brief}");
        cfg.connectors.clear();
        let brief = connectors_brief(&store, &cfg).expect("brief");
        assert!(!brief.contains("This bot holds"), "{brief}");
    }

    #[test]
    fn connectors_become_acp_servers() {
        let mut c = Connector {
            id: "gh".into(),
            name: "GitHub".into(),
            description: String::new(),
            registry_name: None,
            catalog: None,
            command: Some("npx".into()),
            args: vec!["-y".into(), "pkg@1".into()],
            login: vec![],
            env: BTreeMap::from([("TOKEN".into(), "x".into())]),
            url: None,
            headers: BTreeMap::new(),
            oauth: None,
            person: None,
        };
        let exe = std::path::Path::new("/bin/codync-host");
        let config = c.acp(exe, 1).unwrap();
        assert_eq!(config["args"][1], "local");
        let only_data_dir = json!([{"name": "CODYNC_HOME", "value": crate::service::data_dir()}]);
        assert_eq!(config["env"], only_data_dir, "never the connector's secrets");
        assert!(!config.to_string().contains("secret"));
        assert!(c.public().get("env").is_none(), "secrets never leave the host");
        c.command = None;
        c.url = Some("https://example.com/mcp".into());
        let remote = c.acp(exe, 1).unwrap();
        assert_eq!(remote["args"][1], "remote", "remote servers go through the proxy");
        assert_eq!(remote["env"], only_data_dir);
        assert_eq!(c.public()["canSignIn"], false, "only servers Codync has its own app for");
        c.oauth = Some(oauth::OAuth::default());
        assert!(c.acp(exe, 1).is_none(), "not signed in yet");
        assert_eq!(c.public()["auth"], "signedOut");
        assert_eq!(c.public()["canSignIn"], false, "already signs in");
        c.url = Some("https://api.githubcopilot.com/mcp/".into());
        assert_eq!(c.public()["canSignIn"], false, "already signs in");
        c.oauth = None;
        assert_eq!(c.public()["canSignIn"], true, "set up with a token: can switch to signing in");
    }

    /// The credential store stays shut until something was saved, and a new bot still gets all of it after that.
    #[tokio::test]
    async fn a_new_bot_gets_what_the_computer_saved() {
        let dir = std::env::temp_dir().join(format!("codync-new-bot-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let app = json!({"id": "1", "toolkit": "slack", "name": "Slack", "status": "active"});
        for (slot, saved, id) in [
            (CONNECTORS_SLOT, json!([{"id": "linear", "name": "Linear", "url": "https://example.com/mcp"}]), "linear"),
            (composio::SLOT, json!({"key": "k", "userId": "u", "connections": [app]}), "composio-slack"),
        ] {
            let store = crate::store::Store::open(std::path::Path::new(":memory:")).expect("memory store");
            let hub = crate::hub::Hub::new(
                store,
                "test".into(),
                crate::remote::identity::Identity::load_or_create(&dir).expect("identity"),
                "test".into(),
                19222,
            );
            let new_bot = async || {
                let asked = json!({"name": "n", "backend": "fixture", "command": "true", "cwd": dir});
                crate::agent::new_bot::with_defaults(&hub, asked).await.expect("new bot").connectors
            };
            assert!(new_bot().await.is_empty(), "nothing saved yet");
            vault::write(&hub.store, slot, &saved.to_string()).expect("save");
            assert_eq!(new_bot().await, [id], "{slot}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn new_installs_turn_on_for_every_bot() {
        let dir = std::env::temp_dir().join(format!("codync-connectors-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let store = crate::store::Store::open(std::path::Path::new(":memory:")).expect("memory store");
        for (id, on) in [("a", json!([])), ("b", json!(["old"]))] {
            let cfg: crate::store::BotConfig = serde_json::from_value(
                json!({"id": id, "name": id, "backend": "fixture", "command": "true", "cwd": dir, "connectors": on, "notify": false}),
            )
            .expect("bot config");
            store.save_bot(&cfg).expect("save bot");
        }
        let connector = |id: &str| -> Connector {
            serde_json::from_value(json!({"id": id, "name": id, "url": "https://example.com/mcp"})).expect("connector")
        };
        save_connectors(&store, &[connector("old")]).expect("save");
        let hub = crate::hub::Hub::new(
            store,
            "test".into(),
            crate::remote::identity::Identity::load_or_create(&dir).expect("identity"),
            "test".into(),
            19222,
        );
        hub.start().expect("start");
        let before = connector_ids(&hub.store).expect("ids");
        save_connectors(&hub.store, &[connector("old"), connector("linear")]).expect("save");
        enable_new(&hub, Installed::Connectors, &before).expect("enable");
        let on = |id: &str| hub.store.bot(id).expect("read").expect("bot").config.connectors;
        assert_eq!(on("a"), ["linear"], "the new connector is on; one turned off stays off");
        assert_eq!(on("b"), ["old", "linear"]);
        let list = r#"[{"id":"pdf","name":"PDF"},{"id":"mine","name":"Mine","writtenBy":"a"}]"#;
        hub.store.kv_set("skills", list).expect("install a skill");
        enable_new(&hub, Installed::Skills, &[]).expect("enable");
        let skills = |id: &str| hub.store.bot(id).expect("read").expect("bot").config.skills;
        let pdf = vec!["pdf".to_owned()];
        assert_eq!((skills("a"), skills("b")), (pdf.clone(), pdf), "new skills too, but not one a bot wrote");
        let _ = std::fs::remove_dir_all(dir);
    }
}
