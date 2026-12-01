//! What a person may do with one bot or group: `owner`, `editor`, `operator` or `reader`, with
//! separate powers to chat, approve, change rules, install extensions and view artifacts.
//!
//! Roles belong to a device key (the computer itself is `local`). A device with no role keeps the
//! `owner` role every paired device had before roles existed, so assigning a role is the only way
//! to take a power away. The checks run in the API before a route, never inside a view.

use super::Denied;
use crate::api::devices::Caller;
use crate::hub::Hub;
use crate::store::{BotConfig, Device, Store};
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const KV: &str = "teams.roles";
const LOCAL: &str = "local";

/// A person's place in a bot's team, ordered from most to least allowed.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Reader,
    Operator,
    Editor,
    Owner,
}

impl Role {
    fn parse(value: &str) -> Result<Self> {
        match value.trim() {
            "owner" => Ok(Self::Owner),
            "editor" => Ok(Self::Editor),
            "operator" => Ok(Self::Operator),
            "reader" => Ok(Self::Reader),
            other => bail!("a role is owner, editor, operator or reader, not {other}"),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Editor => "editor",
            Self::Operator => "operator",
            Self::Reader => "reader",
        }
    }
}

/// One power a role may or may not have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Chat,
    Approve,
    ChangeRules,
    InstallExtensions,
    ViewArtifacts,
}

impl Power {
    fn key(self) -> &'static str {
        match self {
            Self::Chat => "chat",
            Self::Approve => "approve",
            Self::ChangeRules => "changeRules",
            Self::InstallExtensions => "installExtensions",
            Self::ViewArtifacts => "viewArtifacts",
        }
    }

    fn wording(self) -> &'static str {
        match self {
            Self::Chat => "chat with it",
            Self::Approve => "approve its requests",
            Self::ChangeRules => "change its rules",
            Self::InstallExtensions => "install extensions for it",
            Self::ViewArtifacts => "see its artifacts",
        }
    }
}

impl Role {
    pub fn allows(self, power: Power) -> bool {
        match (self, power) {
            (_, Power::ViewArtifacts) => true,
            (Self::Reader, _) => false,
            (Self::Operator, Power::Chat | Power::Approve) => true,
            (Self::Operator, _) => false,
            (Self::Editor, Power::Chat | Power::Approve | Power::ChangeRules) => true,
            (Self::Editor, Power::InstallExtensions) => false,
            (Self::Owner, _) => true,
        }
    }

    fn powers(self) -> Value {
        let powers = [Power::Chat, Power::Approve, Power::ChangeRules, Power::InstallExtensions, Power::ViewArtifacts];
        Value::Object(powers.into_iter().map(|power| (power.key().to_owned(), self.allows(power).into())).collect())
    }
}

pub fn matrix() -> Value {
    let rows: Vec<Value> = [Role::Owner, Role::Editor, Role::Operator, Role::Reader]
        .into_iter()
        .map(|role| {
            let mut row = json!({"role": role.label()});
            if let Value::Object(powers) = role.powers() {
                for (key, value) in powers {
                    row[key.as_str()] = value;
                }
            }
            row
        })
        .collect();
    json!(rows)
}

/// The stored roles; an unreadable value is an error, never an empty map (which would read as
/// every device being an owner).
fn roles(store: &Store) -> Result<BTreeMap<String, BTreeMap<String, Role>>> {
    super::read(store, KV)
}

/// What a caller is told when the stored roles can't be read: nothing changes until they can.
const UNREADABLE: &str =
    "This computer can't read its team roles right now, so it won't let you change anything. Try again shortly.";

/// The caller's role with `bot`; unreadable roles deny rather than grant the owner default.
fn role_or_deny(store: &Store, bot: &str, who: &str) -> Result<Role> {
    role_of(store, bot, who).map_err(|error| {
        tracing::warn!(bot, error = format!("{error:#}"), "couldn't read team roles; refusing the call");
        anyhow::Error::new(Denied(UNREADABLE.into()))
    })
}

fn save(store: &Store, map: &BTreeMap<String, BTreeMap<String, Role>>) -> Result<()> {
    super::write(store, KV, map)
}

pub(super) fn actor(caller: &Caller) -> &str {
    match caller {
        Caller::Local => LOCAL,
        Caller::Device { key, .. } | Caller::Pairing { key } => key,
    }
}

/// The role `actor` has with `bot`; an unassigned device keeps the owner role. Roles that can't be
/// read are an error so no caller mistakes them for "everyone is an owner".
pub fn role_of(store: &Store, bot: &str, actor: &str) -> Result<Role> {
    if actor == LOCAL {
        return Ok(Role::Owner);
    }
    Ok(roles(store)?.get(bot).and_then(|actors| actors.get(actor)).copied().unwrap_or(Role::Owner))
}

fn known_bot(store: &Store, id: &str) -> Result<BotConfig> {
    store.bot(id)?.filter(|row| !row.deleted).map(|row| row.config).ok_or_else(|| anyhow::anyhow!("unknown bot"))
}

fn checked_actor(store: &Store, actor: &str) -> Result<String> {
    let actor = actor.trim();
    ensure!(!actor.is_empty(), "`actor` is required");
    if actor == LOCAL {
        return Ok(actor.to_owned());
    }
    ensure!(store.device(actor).is_some(), "that device isn't paired with this computer");
    Ok(actor.to_owned())
}

fn actors(store: &Store) -> Result<Vec<(String, String, String)>> {
    let mut rows = vec![(LOCAL.to_owned(), "This computer".to_owned(), "local".to_owned())];
    rows.extend(store.devices()?.into_iter().map(device_row));
    Ok(rows)
}

fn device_row(device: Device) -> (String, String, String) {
    (device.key, device.name, device.platform)
}

pub fn list(hub: &Hub, caller: &Caller, b: &Value) -> Result<Value> {
    let you = actor(caller).to_owned();
    if let Some(bot) = b["botId"].as_str() {
        return Ok(one(hub, bot, &you));
    }
    let bots: Vec<Value> = hub
        .store
        .bots()?
        .into_iter()
        .filter(|row| !row.deleted)
        .map(|row| one(hub, &row.config.id, &you))
        .collect::<Result<_>>()?;
    Ok(json!({"bots": bots, "matrix": matrix()}))
}

fn one(hub: &Hub, bot: &str, you: &str) -> Result<Value> {
    let config = known_bot(&hub.store, bot)?;
    let stored = roles(&hub.store)?.get(bot).cloned().unwrap_or_default();
    let rows: Vec<Value> = actors(&hub.store)?
        .into_iter()
        .map(|(key, name, platform)| {
            let role = if key == LOCAL { Role::Owner } else { stored.get(&key).copied().unwrap_or(Role::Owner) };
            let mut row = json!({
                "actor": key,
                "name": name,
                "platform": platform,
                "role": role.label(),
                "you": key == you,
                "assigned": stored.contains_key(&key),
            });
            if let Value::Object(powers) = role.powers() {
                row["powers"] = Value::Object(powers);
            }
            row
        })
        .collect();
    Ok(json!({
        "botId": config.id,
        "name": config.name,
        "kind": if config.is_group() { "group" } else { "bot" },
        "roles": rows,
        "matrix": matrix(),
    }))
}

pub fn set(hub: &Hub, caller: &Caller, b: &Value) -> Result<Value> {
    let bot = known_bot(&hub.store, b["botId"].as_str().ok_or_else(|| anyhow::anyhow!("`botId` is required"))?)?;
    let caller_key = actor(caller);
    if caller_key != LOCAL && role_or_deny(&hub.store, &bot.id, caller_key)? != Role::Owner {
        return Err(Denied("Only an owner of this bot can change its roles.".into()).into());
    }
    let who = checked_actor(&hub.store, b["actor"].as_str().unwrap_or_default())?;
    ensure!(who != LOCAL, "this computer is always the owner");
    let role = b["role"].as_str().unwrap_or_default();
    let mut all = roles(&hub.store)?;
    {
        let entry = all.entry(bot.id.clone()).or_default();
        if matches!(role, "" | "clear" | "default") {
            entry.remove(&who);
            if entry.is_empty() {
                all.remove(&bot.id);
            }
        } else {
            entry.insert(who.clone(), Role::parse(role)?);
        }
    }
    save(&hub.store, &all)?;
    let mut answer = one(hub, &bot.id, actor(caller))?;
    answer["changed"] =
        json!({"actor": who, "role": if matches!(role, "" | "clear" | "default") { "default" } else { role }});
    Ok(answer)
}

/// The bot a role check applies to, for the methods that change what a role guards.
fn target(hub: &Hub, method: &str, body: &Value) -> Option<String> {
    match method {
        "send" | "answerQuestions" | "setTokenBudget" | "stop" => body["botId"].as_str().map(str::to_owned),
        "teamAction" => {
            let task = body["taskId"].as_str().and_then(|id| super::tasks::owner(hub, id));
            // A card action is checked against the card's current owner, never the destination bot.
            match body["action"].as_str() {
                Some("reassign" | "clearBlocker") => task.and_then(local).or_else(|| lead(hub)),
                _ => body["botId"].as_str().map(str::to_owned).or(task.and_then(local)).or_else(|| lead(hub)),
            }
        }
        // The board belongs to the team: an unassigned or remote card is checked against the lead.
        "createTeamTask" => {
            body["botId"].as_str().filter(|id| !id.is_empty()).map(str::to_owned).and_then(local).or_else(|| lead(hub))
        }
        "updateTeamTask" => {
            body["taskId"].as_str().and_then(|id| super::tasks::owner(hub, id)).and_then(local).or_else(|| lead(hub))
        }
        "respondPermission" => body["entryId"].as_str().and_then(|id| hub.store.entry(id)).map(|entry| entry.bot_id),
        "updateBot" => body["id"].as_str().map(str::to_owned),
        "restoreInstructions" => body["botId"].as_str().map(str::to_owned),
        "deleteBot" | "duplicateBot" | "setLead" => body["botId"].as_str().map(str::to_owned),
        "saveRoutine"
        | "setRoutineEnabled"
        | "runRoutine"
        | "deleteRoutine"
        | "saveRoutineFlowPosition"
        | "removeRoutineFlowPosition"
        | "placeRoutineFlowBot"
        | "connectRoutineFlow"
        | "disconnectRoutineFlow"
        | "updateRoutineFlowLink" => body["botId"].as_str().map(str::to_owned),
        "handoffTask" => body["fromBotId"].as_str().map(str::to_owned).or_else(|| lead(hub)),
        // This computer keeps no role of its own, so what changes it is judged against its lead bot.
        // A terminal tab and the workspace panels are local-only methods, so no phone reaches them.
        "createBot"
        | "setConnectorEnabled"
        | "reinstallConnector"
        | "credentialUpdateConnector"
        | "removeConnector"
        | "workspaceDesignSystem" => lead(hub),
        _ => {
            if method.starts_with("artifact")
                || matches!(method, "library" | "reviewItems" | "collections" | "searchArtifacts")
            {
                return body["botId"].as_str().map(str::to_owned);
            }
            if matches!(
                method,
                "installPlugin"
                    | "installSkill"
                    | "installConnector"
                    | "installTeam"
                    | "installAgent"
                    | "approvePlugin"
            ) {
                return body["botId"].as_str().map(str::to_owned);
            }
            None
        }
    }
}

/// What a method needs, when a role can take it away: one of a role's powers, or the owner role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Guard {
    Owner,
    Power(Power),
}

impl Guard {
    fn allows(self, role: Role) -> bool {
        match self {
            Self::Owner => role == Role::Owner,
            Self::Power(power) => role.allows(power),
        }
    }

    fn wording(self) -> &'static str {
        match self {
            Self::Owner => "manage it",
            Self::Power(power) => power.wording(),
        }
    }
}

/// The fields of `updateBot` that change only a bot's rules; any other field is the owner's.
const RULE_FIELDS: &[&str] = &["approvalRules", "actionRules", "approvalRulesOn", "actionRulesOn", "instructions"];

/// Handling a bot beyond its rules (its folder, model or lifetime) is the owner's alone.
enum Update {
    Rules,
    Rest,
}

impl Update {
    fn of(body: &Value) -> Self {
        let changes_more = body
            .as_object()
            .is_some_and(|patch| patch.keys().any(|key| key != "id" && !RULE_FIELDS.contains(&key.as_str())));
        if changes_more { Self::Rest } else { Self::Rules }
    }
}

/// The guard a method puts on the caller, when a role can take that right away.
fn requirement(method: &str, body: &Value) -> Option<Guard> {
    match method {
        "send" | "handoffTask" | "createTeamTask" | "updateTeamTask" | "stop" => Some(Guard::Power(Power::Chat)),
        "answerQuestions" | "respondPermission" | "teamAction" => Some(Guard::Power(Power::Approve)),
        // A bot's rules are the editor's; its folder, model and lifetime are the owner's. Changing
        // both at once needs the owner, so one call never splits the check.
        "updateBot" => Some(match Update::of(body) {
            Update::Rules => Guard::Power(Power::ChangeRules),
            Update::Rest => Guard::Owner,
        }),
        // Routines, and the flow that runs them, are the editor's: saving, enabling, running,
        // removing or rewiring one changes what the bot does by itself.
        "saveRoutine"
        | "setRoutineEnabled"
        | "runRoutine"
        | "deleteRoutine"
        | "saveRoutineFlowPosition"
        | "removeRoutineFlowPosition"
        | "placeRoutineFlowBot"
        | "connectRoutineFlow"
        | "disconnectRoutineFlow"
        | "updateRoutineFlowLink"
        | "restoreInstructions" => Some(Guard::Power(Power::ChangeRules)),
        "installPlugin" | "installSkill" | "installConnector" | "installTeam" | "installAgent" | "approvePlugin" => {
            Some(Guard::Power(Power::InstallExtensions))
        }
        // Installing, removing or reconfiguring what this computer runs is the same right as installing it for a bot.
        "setConnectorEnabled"
        | "reinstallConnector"
        | "credentialUpdateConnector"
        | "removeConnector"
        | "workspaceDesignSystem" => Some(Guard::Power(Power::InstallExtensions)),
        // Making, deleting or duplicating a bot, and handing it the lead, are its owner's.
        "createBot" | "deleteBot" | "duplicateBot" | "setLead" => Some(Guard::Owner),
        _ if method.starts_with("artifact")
            || matches!(method, "library" | "reviewItems" | "collections" | "searchArtifacts") =>
        {
            Some(Guard::Power(Power::ViewArtifacts))
        }
        _ => None,
    }
}

fn lead(hub: &Hub) -> Option<String> {
    hub.store.bots().ok()?.into_iter().find(|row| !row.deleted && row.config.lead).map(|row| row.config.id)
}

/// A role belongs to a bot on this computer; a card assigned to `name@computer` is checked at the lead.
fn local(bot: String) -> Option<String> {
    (!bot.contains('@')).then_some(bot)
}

pub fn permit(hub: &Hub, caller: &Caller, method: &str, body: &Value) -> Result<()> {
    let Some(needed) = requirement(method, body) else { return Ok(()) };
    let Some(bot) = target(hub, method, body) else { return Ok(()) };
    let who = actor(caller);
    let role = role_or_deny(&hub.store, &bot, who)?;
    if needed.allows(role) {
        return Ok(());
    }
    let name = hub.store.bot(&bot).ok().flatten().map_or_else(|| bot.clone(), |row| row.config.name);
    Err(Denied(format!(
        "Your role with {name} is {}, so you may not {}. The computer's owner can change it in Team → Roles.",
        role.label(),
        needed.wording()
    ))
    .into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::temp_store;
    use std::path::Path;

    fn bot(store: &Store, id: &str) {
        let cfg: BotConfig = serde_json::from_value(json!({"id": id, "name": id, "cwd": "/tmp"})).unwrap();
        store.save_bot(&cfg).unwrap();
    }

    fn temp_hub() -> std::sync::Arc<Hub> {
        let dir = std::env::temp_dir().join(format!("codync-teams-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(Path::new(":memory:")).unwrap();
        let identity = crate::remote::identity::Identity::load_or_create(&dir).unwrap();
        Hub::new(store, "h".into(), identity, "t".into(), 0)
    }

    fn phone() -> Caller {
        Caller::Device { key: "phone".into(), scopes: Vec::new() }
    }

    fn assign(store: &Store, bot: &str, actor: &str, role: Role) {
        let mut all = BTreeMap::new();
        all.insert(bot.to_owned(), BTreeMap::from([(actor.to_owned(), role)]));
        save(store, &all).unwrap();
    }

    #[test]
    fn roles_take_powers_away_and_unassigned_devices_stay_owners() {
        assert!(Role::Owner.allows(Power::InstallExtensions));
        assert!(Role::Editor.allows(Power::ChangeRules));
        assert!(!Role::Editor.allows(Power::InstallExtensions));
        assert!(Role::Operator.allows(Power::Approve));
        assert!(!Role::Operator.allows(Power::ChangeRules));
        assert!(Role::Reader.allows(Power::ViewArtifacts));
        assert!(!Role::Reader.allows(Power::Chat));
        let store = temp_store();
        bot(&store, "b1");
        assert_eq!(role_of(&store, "b1", "phone").unwrap(), Role::Owner);
    }

    #[test]
    fn editing_the_board_and_handing_off_need_a_role_that_may_chat() {
        assert_eq!(requirement("createTeamTask", &json!({})), Some(Guard::Power(Power::Chat)));
        assert_eq!(requirement("updateTeamTask", &json!({})), Some(Guard::Power(Power::Chat)));
        assert_eq!(requirement("handoffTask", &json!({})), Some(Guard::Power(Power::Chat)));
        assert_eq!(requirement("teamAction", &json!({})), Some(Guard::Power(Power::Approve)));
        assert_eq!(local("builder".into()), Some("builder".into()));
        assert_eq!(local("builder@desk".into()), None, "a remote card is checked at the lead");
    }

    #[test]
    fn a_role_belongs_to_one_actor_and_clearing_restores_the_owner() {
        let store = temp_store();
        bot(&store, "b1");
        assign(&store, "b1", "phone", Role::Reader);
        assert_eq!(role_of(&store, "b1", "phone").unwrap(), Role::Reader);
        assert_eq!(role_of(&store, "b1", "tablet").unwrap(), Role::Owner, "another device keeps the default");
        let mut all = roles(&store).unwrap();
        all.get_mut("b1").unwrap().remove("phone");
        save(&store, &all).unwrap();
        assert_eq!(role_of(&store, "b1", "phone").unwrap(), Role::Owner);
    }

    #[test]
    fn unreadable_roles_deny_instead_of_making_every_device_an_owner() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        hub.store.kv_set(KV, "{ this is not roles").unwrap();
        assert!(role_of(&hub.store, "b1", "phone").is_err(), "a corrupt value is an error, not no roles");
        let denied = permit(&hub, &phone(), "send", &json!({"botId": "b1", "text": "hi"}));
        assert!(denied.is_err(), "a device must not act while the roles can't be read");
        assert!(
            permit(&hub, &Caller::Local, "deleteBot", &json!({"botId": "b1"})).is_ok(),
            "this computer is always the owner"
        );
    }

    #[test]
    fn a_reader_cannot_delete_a_bot_or_move_its_folder() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        assign(&hub.store, "b1", "phone", Role::Reader);
        assert!(
            permit(&hub, &phone(), "deleteBot", &json!({"botId": "b1"})).is_err(),
            "a reader must not delete a bot"
        );
        assert!(
            permit(&hub, &phone(), "updateBot", &json!({"id": "b1", "cwd": "/somewhere-else"})).is_err(),
            "a reader must not move a bot's folder"
        );
        assign(&hub.store, "b1", "phone", Role::Editor);
        assert!(
            permit(&hub, &phone(), "updateBot", &json!({"id": "b1", "instructions": "be brief"})).is_ok(),
            "an editor may change the rules"
        );
        assert!(
            permit(&hub, &phone(), "updateBot", &json!({"id": "b1", "model": "other"})).is_err(),
            "an editor may not swap the model"
        );
    }

    #[test]
    fn routines_belong_to_the_role_that_changes_rules() {
        for method in [
            "saveRoutine",
            "setRoutineEnabled",
            "runRoutine",
            "deleteRoutine",
            "connectRoutineFlow",
            "updateRoutineFlowLink",
            "restoreInstructions",
        ] {
            assert_eq!(requirement(method, &json!({})), Some(Guard::Power(Power::ChangeRules)), "{method}");
        }
        assert_eq!(requirement("createBot", &json!({})), Some(Guard::Owner));
        assert_eq!(requirement("deleteBot", &json!({})), Some(Guard::Owner));
        assert_eq!(
            requirement("updateBot", &json!({"id": "b1", "cwd": "/projects"})),
            Some(Guard::Owner),
            "a non-rule field is the owner's"
        );
        assert_eq!(
            requirement("updateBot", &json!({"id": "b1", "approvalRules": []})),
            Some(Guard::Power(Power::ChangeRules))
        );
    }
}
