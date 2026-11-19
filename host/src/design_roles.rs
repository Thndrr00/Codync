//! What a bot may do inside a shared design project: `view` reads it, `comment` also writes comments
//! on its artifacts, and `edit` also publishes there and shares it further (`designProjectRole`).
//!
//! A bot with no role keeps the old behavior: `edit`, so every project shared before roles existed
//! works as it did. A role is stored per project and bot in kv (`design.roles.<projectId>` as one
//! object) and is checked before the work, never after: publish, comment and the guest review link
//! all ask here first.
//!
//! The project an artifact belongs to is the one recorded on that version
//! (`provenance.designProject`), or else the bot's OpenDesign project. A bot that belongs to shared
//! projects takes the highest role among them when its artifact names none.

use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const METHODS: &[&str] = &["designProjectRole"];

const KV_PREFIX: &str = "design.roles.";
const MAX_PROJECT: usize = 128;

/// A bot's place in one design project. Ordered from least to most allowed.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    View,
    Comment,
    Edit,
}

impl Role {
    fn parse(value: &str) -> Result<Self> {
        match value.trim() {
            "view" => Ok(Self::View),
            "comment" => Ok(Self::Comment),
            "edit" => Ok(Self::Edit),
            other => bail!("a role is view, comment or edit, not {other}"),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Comment => "comment",
            Self::Edit => "edit",
        }
    }
}

/// What a bot is about to do, and the least role it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Publish,
    Comment,
    Share,
}

impl Action {
    fn needed(self) -> Role {
        match self {
            Self::Publish | Self::Share => Role::Edit,
            Self::Comment => Role::Comment,
        }
    }

    fn wording(self) -> &'static str {
        match self {
            Self::Publish => "publish in it",
            Self::Comment => "comment on its artifacts",
            Self::Share => "share its artifacts",
        }
    }
}

fn key(project: &str) -> String {
    format!("{KV_PREFIX}{project}")
}

fn checked_project(project: &str) -> Result<String> {
    let project = project.trim();
    ensure!(!project.is_empty(), "`projectId` is required");
    ensure!(project.chars().count() <= MAX_PROJECT, "a project id is at most {MAX_PROJECT} characters");
    ensure!(!project.chars().any(char::is_control), "a project id can't hold control characters");
    Ok(project.to_owned())
}

/// One project's roles, by bot id.
fn roles_of(store: &Store, project: &str) -> std::collections::BTreeMap<String, Role> {
    store.kv_get(&key(project)).and_then(|saved| serde_json::from_str(&saved).ok()).unwrap_or_default()
}

/// The role `bot` has in `project`, when it was given one.
pub fn role(store: &Store, project: &str, bot: &str) -> Option<Role> {
    roles_of(store, project).get(bot).copied()
}

/// `designProjectRole {projectId, botId?, role?}`: sets one bot's role; with neither `botId` nor
/// `role`, lists the project's roles.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    if method != "designProjectRole" {
        bail!("unknown design role method {method}");
    }
    let project = checked_project(b["projectId"].as_str().context("`projectId` is required")?)?;
    match (b["botId"].as_str().filter(|bot| !bot.trim().is_empty()), b["role"].as_str()) {
        (None, None) => Ok(json!({"projectId": project, "roles": listed(store, &project)})),
        (Some(bot), Some(role)) => set(store, &project, bot, Role::parse(role)?),
        _ => bail!("`botId` and `role` go together"),
    }
}

fn listed(store: &Store, project: &str) -> Vec<Value> {
    roles_of(store, project)
        .into_iter()
        .map(|(bot, role)| {
            let name = store.bot(&bot).ok().flatten().map(|row| row.config.name).unwrap_or_else(|| bot.clone());
            json!({"botId": bot, "name": name, "role": role.label()})
        })
        .collect()
}

/// Gives one bot a role in a project this computer knows.
pub fn set(store: &Store, project: &str, bot: &str, role: Role) -> Result<Value> {
    ensure!(store.bot(bot)?.is_some_and(|row| !row.deleted), "{bot} is not a bot on this computer");
    ensure!(known(store, project), "there is no design project {project} on this computer");
    let project = checked_project(project)?;
    let mut roles = roles_of(store, &project);
    roles.insert(bot.to_owned(), role);
    store.kv_set(&key(&project), &serde_json::to_string(&roles)?)?;
    Ok(json!({"projectId": project, "botId": bot, "role": role.label(), "roles": listed(store, &project)}))
}

/// Whether `project` is a shared design project or one a bot names as its OpenDesign project.
fn known(store: &Store, project: &str) -> bool {
    crate::design::projects::get(store, project).is_some()
        || store
            .bots()
            .unwrap_or_default()
            .into_iter()
            .filter(|row| !row.deleted)
            .any(|row| row.config.design_project.as_deref().map(str::trim) == Some(project.trim()))
}

/// The role that governs `bot` for an artifact in `artifact_project` (its recorded project, when it
/// has one). A bot with no role anywhere keeps `edit`, as before roles existed.
pub fn resolved(store: &Store, bot: &str, artifact_project: Option<&str>) -> Role {
    if let Some(project) = artifact_project.map(str::trim).filter(|project| !project.is_empty()) {
        // The version names its project: only that project's role answers, or the default.
        return role(store, project, bot).unwrap_or(Role::Edit);
    }
    // A version that names no project: the shared projects this bot belongs to answer, highest first.
    let mut best: Option<Role> = None;
    for project in crate::design::projects::all(store) {
        if project.members.iter().any(|member| member == bot)
            && let Some(role) = role(store, &project.id, bot)
        {
            best = Some(best.map_or(role, |best| best.max(role)));
        }
    }
    best.unwrap_or(Role::Edit)
}

/// Refuses `action` when `bot`'s role in `project` doesn't allow it.
pub fn check(store: &Store, bot: &str, project: Option<&str>, action: Action) -> Result<()> {
    let role = resolved(store, bot, project);
    if role >= action.needed() {
        return Ok(());
    }
    let name = project.map(str::trim).filter(|project| !project.is_empty()).unwrap_or("this design project");
    bail!(
        "This bot may only view {name}: its role doesn't let it {}. Ask for a higher role in the project's settings.",
        action.wording()
    )
}

/// Refuses `action` for the bot that owns `artifact`, using the project that version records (or the
/// bot's own when it records none).
pub fn check_artifact(
    store: &Store,
    bot: &str,
    artifact: &crate::chat::artifacts::Artifact,
    action: Action,
) -> Result<()> {
    let project = artifact
        .provenance
        .as_ref()
        .and_then(|provenance| provenance.design_project.clone())
        .or_else(|| crate::design_quotas::project_of(store, bot));
    check(store, bot, project.as_deref(), action)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::temp_store;

    fn bot(store: &Store, id: &str) {
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": id, "name": id, "cwd": "/tmp", "designProject": "acme"})).unwrap();
        store.save_bot(&cfg).unwrap();
    }

    #[test]
    fn a_role_is_checked_before_the_work_and_defaults_to_edit() {
        let store = temp_store();
        bot(&store, "b1");
        assert_eq!(resolved(&store, "b1", Some("acme")), Role::Edit, "no role keeps the old behavior");
        set(&store, "acme", "b1", Role::Comment).unwrap();
        assert_eq!(resolved(&store, "b1", Some("acme")), Role::Comment);
        check(&store, "b1", Some("acme"), Action::Comment).unwrap();
        assert!(check(&store, "b1", Some("acme"), Action::Publish).is_err());
        assert!(check(&store, "b1", Some("acme"), Action::Share).is_err());

        set(&store, "acme", "b1", Role::View).unwrap();
        let refused = check(&store, "b1", Some("acme"), Action::Comment).unwrap_err().to_string();
        assert!(refused.contains("may only view acme"), "{refused}");
        assert!(check(&store, "b1", Some("acme"), Action::Publish).is_err());
        assert!(check(&store, "b1", Some("acme"), Action::Share).is_err());

        set(&store, "acme", "b1", Role::Edit).unwrap();
        for action in [Action::Comment, Action::Publish, Action::Share] {
            check(&store, "b1", Some("acme"), action).unwrap();
        }
    }

    #[test]
    fn a_role_belongs_to_one_project_and_unknown_ones_are_refused() {
        let store = temp_store();
        bot(&store, "b1");
        assert!(set(&store, "nope", "b1", Role::View).is_err(), "a project this computer doesn't have");
        set(&store, "acme", "b1", Role::View).unwrap();
        assert_eq!(resolved(&store, "b1", Some("other")), Role::Edit, "another project keeps its own roles");
        assert_eq!(resolved(&store, "b1", Some("acme")), Role::View);
        assert!(
            call(&store, "designProjectRole", &json!({"projectId": "acme"})).unwrap()["roles"]
                .as_array()
                .is_some_and(|roles| roles.len() == 1)
        );
        assert!(call(&store, "designProjectRole", &json!({"projectId": "acme", "botId": "b1"})).is_err());
        assert!(call(&store, "designProjectRole", &json!({"projectId": "acme", "role": "view"})).is_err());
    }
}
