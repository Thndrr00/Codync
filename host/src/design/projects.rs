//! Design projects: a bot workspace folder plus the artifacts its bots published and the design system
//! they follow, shared with the account's team on this computer.
//!
//! A project is only a name, a folder and the bots allowed to read it. Its membership lives in this
//! host's kv store (`design.project.<id>`), so it stays on the computer it was shared on: nothing here
//! syncs to another computer or to the cloud. A member bot is told the projects it belongs to in one
//! line (`chat::context::render`), so its visual work reads that folder as a reference instead of
//! inventing a fresh look.

use crate::store::{Store, now_ms};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

pub const METHODS: &[&str] = &["designProjectsShared", "shareDesignProject"];

const KV_PREFIX: &str = "design.project.";
/// Longest project name, in characters.
const MAX_NAME: usize = 80;
/// Longest project path, in bytes.
const MAX_PATH: usize = 4_096;
/// Names a bot is told, so its brief stays short.
pub const LISTED: usize = 4;

/// One shared design project: its name, the folder bots read, and the bots that may read it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub path: String,
    /// The bots that read this folder as a reference; empty while it is shared with nobody.
    #[serde(default)]
    pub members: Vec<String>,
    /// When it was shared (epoch ms).
    #[serde(default)]
    pub at: i64,
}

fn key(id: &str) -> String {
    format!("{KV_PREFIX}{id}")
}

/// Every project shared on this computer, newest first.
pub fn all(store: &Store) -> Vec<Project> {
    let mut projects: Vec<Project> = store
        .kv_prefix(KV_PREFIX)
        .into_iter()
        .filter_map(|k| serde_json::from_str(&store.kv_get(&k)?).ok())
        .collect();
    projects.sort_by_key(|project| std::cmp::Reverse(project.at));
    projects
}

pub fn get(store: &Store, id: &str) -> Option<Project> {
    serde_json::from_str(&store.kv_get(&key(id))?).ok()
}

/// The projects `bot` belongs to.
fn members_of(store: &Store, bot: &str) -> Vec<Project> {
    all(store).into_iter().filter(|project| project.members.iter().any(|id| id == bot)).collect()
}

/// How many artifacts the project's member bots published: what its folder holds.
fn artifact_count(store: &Store, project: &Project) -> usize {
    project.members.iter().map(|bot| crate::chat::artifacts::list(store, bot).len()).sum()
}

/// The one line a member bot is told, `None` for a bot in none of them.
pub fn line(store: &Store, bot: &str) -> Option<String> {
    let projects = members_of(store, bot);
    if projects.is_empty() {
        return None;
    }
    let named: Vec<String> = projects
        .iter()
        .take(LISTED)
        .map(|project| {
            let artifacts = artifact_count(store, project);
            let count = if artifacts == 0 {
                "no artifacts yet".to_owned()
            } else if artifacts == 1 {
                "1 artifact".to_owned()
            } else {
                format!("{artifacts} artifacts")
            };
            format!("{} ({}; {count})", project.name, project.path)
        })
        .collect();
    let more = projects.len().saturating_sub(named.len());
    let rest = if more > 0 { format!(", and {more} more") } else { String::new() };
    Some(format!(
        "Shared design projects: {}{rest}. Before making anything visual for one, read its DESIGN.md, tokens.css and \
         existing artifacts from its folder: this computer's team keeps them current, so match them instead of \
         inventing a look.",
        named.join("; ")
    ))
}

/// `designProjectsShared {}` and `shareDesignProject {path, name, addBotIds?, removeBotIds?}`.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    match method {
        "designProjectsShared" => Ok(json!({"projects": listed(store)})),
        "shareDesignProject" => share(store, b),
        other => bail!("unknown design project method {other}"),
    }
}

/// Every project as the apps list it: its members by name and the artifacts it holds.
fn listed(store: &Store) -> Vec<Value> {
    all(store)
        .iter()
        .map(|project| {
            let members: Vec<Value> = project
                .members
                .iter()
                .map(|id| {
                    let name = store.bot(id).ok().flatten().map(|row| row.config.name).unwrap_or_else(|| id.clone());
                    json!({"id": id, "name": name})
                })
                .collect();
            json!({
                "id": project.id,
                "name": project.name,
                "path": project.path,
                "members": members,
                "artifactCount": artifact_count(store, project),
                "at": project.at,
            })
        })
        .collect()
}

fn share(store: &Store, b: &Value) -> Result<Value> {
    let name = checked_name(b["name"].as_str().unwrap_or_default())?;
    let path = checked_path(b["path"].as_str().unwrap_or_default())?;
    let id = project_id(&name, &path);
    let mut project = get(store, &id).unwrap_or_else(|| Project {
        id: id.clone(),
        name: name.clone(),
        path: path.clone(),
        members: Vec::new(),
        at: now_ms(),
    });
    for bot in bots(store, b.get("addBotIds"))? {
        if !project.members.contains(&bot) {
            project.members.push(bot);
        }
    }
    for bot in bots(store, b.get("removeBotIds"))? {
        project.members.retain(|id| id != &bot);
    }
    store.kv_set(&key(&id), &serde_json::to_string(&project)?)?;
    if let Err(error) = crate::design::activity::record_share(store, "You", &project) {
        tracing::warn!(
            project = id.as_str(),
            error = format!("{error:#}"),
            "couldn't record the design project's share"
        );
    }
    Ok(json!({"project": listed(store).into_iter().find(|p| p["id"] == id.as_str()).unwrap_or_else(|| json!({}))}))
}

/// The ids a share adds or removes: each an existing bot on this computer.
fn bots(store: &Store, value: Option<&Value>) -> Result<Vec<String>> {
    let Some(value) = value.filter(|value| !value.is_null()) else { return Ok(Vec::new()) };
    let items = value.as_array().context("addBotIds and removeBotIds must be lists of bot ids")?;
    let mut ids = Vec::with_capacity(items.len());
    for item in items {
        let id = item.as_str().filter(|id| !id.trim().is_empty()).context("a bot id can't be empty")?;
        ensure!(store.bot(id)?.is_some_and(|row| !row.deleted), "{id} is not a bot on this computer");
        ids.push(id.to_owned());
    }
    Ok(ids)
}

/// A project id from its name and folder: a readable slug and a short hash, so two folders with the same
/// name stay apart and sharing the same pair again keeps its members.
fn project_id(name: &str, path: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
        if slug.len() >= 32 {
            break;
        }
    }
    let slug = slug.trim_end_matches('-');
    let slug = if slug.is_empty() { "project" } else { slug };
    let digest = Sha256::digest(path.as_bytes());
    let hash: String = digest.iter().take(4).map(|byte| format!("{byte:02x}")).collect();
    format!("{slug}-{hash}")
}

fn checked_name(value: &str) -> Result<String> {
    let value = value.trim();
    ensure!(!value.is_empty(), "a project name is required");
    ensure!(value.chars().count() <= MAX_NAME, "a project name can be at most {MAX_NAME} characters");
    ensure!(!value.chars().any(char::is_control), "a project name can't hold control characters");
    Ok(value.to_owned())
}

fn checked_path(value: &str) -> Result<String> {
    let value = value.trim();
    ensure!(!value.is_empty(), "the project's workspace folder is required");
    ensure!(value.len() <= MAX_PATH, "the project's folder path is too long");
    ensure!(!value.chars().any(char::is_control), "the project's folder path can't hold control characters");
    let path = std::path::Path::new(value);
    ensure!(path.is_absolute(), "the project's workspace folder must be an absolute path");
    ensure!(path.is_dir(), "workspace folder does not exist: {value}");
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::temp_store;

    fn folder() -> String {
        let dir = std::env::temp_dir().join(format!("codync-design-project-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        dir.to_string_lossy().into_owned()
    }

    fn bot(store: &Store, id: &str, name: &str) {
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": id, "name": name, "cwd": "/tmp"})).expect("a bot");
        store.save_bot(&cfg).expect("save");
    }

    #[test]
    fn an_id_is_a_slug_and_a_short_hash_and_the_same_pair_keeps_its_members() {
        let id = project_id("Acme site", "/Users/a/acme");
        assert!(id.starts_with("acme-site-"), "{id}");
        assert_eq!(id.len(), "acme-site-".len() + 8);
        assert_eq!(id, project_id("acme site", "/Users/a/acme"), "the same folder and name keep the project");
        assert_ne!(id, project_id("Acme site", "/Users/a/other"), "another folder is another project");
        assert!(project_id("  ", "/x").starts_with("project-"));
        assert!(project_id("Ünïcode!", "/x").chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    }

    #[test]
    fn sharing_keeps_members_until_they_are_removed() {
        let store = temp_store();
        bot(&store, "b1", "Mika");
        bot(&store, "b2", "Owen");
        let path = folder();
        let body = json!({"name": "Acme", "path": path, "addBotIds": ["b1"]});
        let shared = call(&store, "shareDesignProject", &body).expect("shared");
        assert_eq!(shared["project"]["members"][0]["name"], "Mika");
        let id = shared["project"]["id"].as_str().expect("an id").to_owned();
        // Sharing the same pair again adds the second bot instead of starting over.
        call(&store, "shareDesignProject", &json!({"name": "Acme site", "path": path, "addBotIds": ["b2"]}))
            .expect("shared again");
        assert_eq!(get(&store, &id).expect("the project").members, ["b1", "b2"]);
        call(&store, "shareDesignProject", &json!({"name": "Acme site", "path": path, "removeBotIds": ["b1"]}))
            .expect("removed");
        assert_eq!(get(&store, &id).expect("the project").members, ["b2"]);
        assert_eq!(all(&store).len(), 1, "one project, not one per share");
    }

    #[test]
    fn a_share_needs_a_real_folder_and_real_bots() {
        let store = temp_store();
        bot(&store, "b1", "Mika");
        let path = folder();
        let name = "Acme";
        let missing = std::path::Path::new(&path).join("missing").to_string_lossy().into_owned();
        for bad in [
            json!({"name": "", "path": path}),
            json!({"name": name, "path": "relative/folder"}),
            json!({"name": name, "path": missing}),
            json!({"name": name, "path": path, "addBotIds": ["nobody"]}),
        ] {
            assert!(call(&store, "shareDesignProject", &bad).is_err(), "{bad}");
        }
        assert!(all(&store).is_empty(), "a refused share saves nothing");
    }

    #[test]
    fn only_members_are_told_about_a_project() {
        let store = temp_store();
        bot(&store, "b1", "Mika");
        bot(&store, "b2", "Owen");
        let path = folder();
        assert!(line(&store, "b1").is_none(), "nothing shared yet");
        call(&store, "shareDesignProject", &json!({"name": "Acme site", "path": path, "addBotIds": ["b1"]}))
            .expect("shared");
        let text = line(&store, "b1").expect("a line");
        assert!(text.starts_with("Shared design projects: Acme site ("), "{text}");
        assert!(text.contains("no artifacts yet"), "{text}");
        assert!(line(&store, "b2").is_none(), "a bot outside it is told nothing");
    }

    #[test]
    fn the_list_names_members_and_counts_their_artifacts() {
        let store = temp_store();
        bot(&store, "b1", "Mika");
        let path = folder();
        call(&store, "shareDesignProject", &json!({"name": "Acme", "path": path, "addBotIds": ["b1"]}))
            .expect("shared");
        let listed = call(&store, "designProjectsShared", &json!({})).expect("listed");
        let project = &listed["projects"][0];
        assert_eq!(project["name"], "Acme");
        assert_eq!(project["members"][0]["id"], "b1");
        assert_eq!(project["artifactCount"], 0);
        assert_eq!(project["path"], path.as_str());
    }
}
