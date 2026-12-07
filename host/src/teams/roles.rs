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
/// One batch call changes at most this many actors: a team is small, and every save rewrites the map.
const MAX_BATCH: usize = 50;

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

/// The four roles a batch may apply to several devices at once, most to least allowed, with what
/// each grants: a client's "apply this preset to everyone I pick".
pub fn presets() -> Value {
    let rows: Vec<Value> = [Role::Owner, Role::Editor, Role::Operator, Role::Reader]
        .into_iter()
        .map(|role| {
            let mut row = json!({"role": role.label(), "label": role.label(), "powers": role.powers()});
            row["summary"] = match role {
                Role::Owner => json!("Everything, including installing extensions."),
                Role::Editor => json!("Chat, approve, change rules and see artifacts."),
                Role::Operator => json!("Chat, approve and see artifacts."),
                Role::Reader => json!("See artifacts only."),
            };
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
        return one(hub, bot, &you);
    }
    let bots: Vec<Value> = hub
        .store
        .bots()?
        .into_iter()
        .filter(|row| !row.deleted)
        .map(|row| one(hub, &row.config.id, &you))
        .collect::<Result<_>>()?;
    Ok(json!({"bots": bots, "matrix": matrix(), "presets": presets()}))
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
        "presets": presets(),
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

/// One actor and the role to give it (or `clear` to restore the owner default).
struct Assignment {
    actor: String,
    role: Option<Role>,
}

/// The assignments a batch asks for, either as `assignments: [{actor, role}]` or as one `preset`
/// role over `actors: [key]` (a preset with no `actors` covers every paired device).
fn assignments(hub: &Hub, b: &Value) -> Result<Vec<Assignment>> {
    let mut rows: Vec<Assignment> = Vec::new();
    if let Some(list) = b["assignments"].as_array() {
        for row in list {
            let actor = checked_actor(&hub.store, row["actor"].as_str().unwrap_or_default())?;
            let role = row["role"].as_str().unwrap_or_default();
            let role = if matches!(role, "" | "clear" | "default") { None } else { Some(Role::parse(role)?) };
            rows.push(Assignment { actor, role });
        }
    } else if let Some(preset) = b["preset"].as_str() {
        // A preset names one of the four roles: the batch gives that same role to each actor.
        let role = Some(Role::parse(preset)?);
        let actors = match b["actors"].as_array() {
            Some(list) => list
                .iter()
                .filter_map(Value::as_str)
                .map(|actor| checked_actor(&hub.store, actor))
                .collect::<Result<Vec<_>>>()?,
            None => hub.store.devices()?.into_iter().map(|device| device.key).collect(),
        };
        rows.extend(actors.into_iter().map(|actor| Assignment { actor: actor.clone(), role }));
    }
    ensure!(!rows.is_empty(), "`assignments` or `preset` is required");
    ensure!(rows.len() <= MAX_BATCH, "a batch changes at most {MAX_BATCH} roles at once");
    for row in &rows {
        ensure!(row.actor != LOCAL, "this computer is always the owner");
    }
    Ok(rows)
}

/// What a person may do with several paired devices at once: the same checks as `set`, one save.
pub fn set_many(hub: &Hub, caller: &Caller, b: &Value) -> Result<Value> {
    let bot = known_bot(&hub.store, b["botId"].as_str().ok_or_else(|| anyhow::anyhow!("`botId` is required"))?)?;
    let caller_key = actor(caller);
    if caller_key != LOCAL && role_or_deny(&hub.store, &bot.id, caller_key)? != Role::Owner {
        return Err(Denied("Only an owner of this bot can change its roles.".into()).into());
    }
    let rows = assignments(hub, b)?;
    let mut all = roles(&hub.store)?;
    {
        let entry = all.entry(bot.id.clone()).or_default();
        for row in &rows {
            match row.role {
                Some(role) => {
                    entry.insert(row.actor.clone(), role);
                }
                None => {
                    entry.remove(&row.actor);
                }
            }
        }
    }
    // A batch that only cleared roles leaves no entry behind.
    if all.get(&bot.id).is_some_and(|entry| entry.is_empty()) {
        all.remove(&bot.id);
    }
    save(&hub.store, &all)?;
    let mut answer = one(hub, &bot.id, actor(caller))?;
    answer["changed"] = json!(
        rows.iter()
            .map(|row| json!({"actor": row.actor, "role": row.role.map_or("default", Role::label)}))
            .collect::<Vec<_>>()
    );
    Ok(answer)
}

/// Where a role check lands: one bot, or every bot when this computer has no lead yet.
enum Target {
    Bot(String),
    /// What belongs to the computer as a whole, with no lead bot to judge it against.
    EveryBot,
}

/// The lead bot on this computer; an unreadable roster is an error, never "no lead".
fn lead(hub: &Hub) -> Result<Option<String>> {
    Ok(hub.store.bots()?.into_iter().find(|row| !row.deleted && row.config.lead).map(|row| row.config.id))
}

/// A card's own bot when it lives on this computer; a board that can't be read is an error.
fn card(hub: &Hub, body: &Value) -> Result<Option<String>> {
    let Some(id) = body["taskId"].as_str() else { return Ok(None) };
    Ok(super::tasks::owner(hub, id)?.and_then(local))
}

/// The lead bot, or every bot when this computer has no lead yet.
fn lead_target(hub: &Hub) -> Result<Target> {
    Ok(match lead(hub)? {
        Some(bot) => Target::Bot(bot),
        None => Target::EveryBot,
    })
}

/// The bot a role check applies to, for the methods that change what a role guards.
fn target(hub: &Hub, method: &str, body: &Value) -> Result<Option<Target>> {
    let named = |key: &str| body[key].as_str().map(|id| Target::Bot(id.to_owned()));
    Ok(match method {
        "send" | "answerQuestions" | "setTokenBudget" | "stop" => named("botId"),
        "teamAction" => {
            // A card action is checked against the card's current owner, never the destination bot.
            let owned = card(hub, body)?;
            let target = match body["action"].as_str() {
                Some("reassign" | "clearBlocker") => owned,
                _ => body["botId"].as_str().map(str::to_owned).or(owned),
            };
            Some(match target {
                Some(bot) => Target::Bot(bot),
                None => lead_target(hub)?,
            })
        }
        // The board belongs to the team: an unassigned or remote card is checked against the lead.
        "createTeamTask" => {
            Some(match body["botId"].as_str().filter(|id| !id.is_empty()).map(str::to_owned).and_then(local) {
                Some(bot) => Target::Bot(bot),
                None => lead_target(hub)?,
            })
        }
        "updateTeamTask" => Some(match card(hub, body)? {
            Some(bot) => Target::Bot(bot),
            None => lead_target(hub)?,
        }),
        // An entry is a bot's data: the role check goes to the bot the entry belongs to.
        "respondPermission" | "deleteEntry" => {
            body["entryId"].as_str().and_then(|id| hub.store.entry(id)).map(|entry| Target::Bot(entry.bot_id))
        }
        "updateBot" => named("id"),
        "restoreInstructions"
        | "deleteBot"
        | "duplicateBot"
        | "setLead"
        | "setBrowserProxy"
        | "clearBrowserProxy"
        | "markRead"
        | "runComputerCommand"
        | "openTerminalTab"
        | "writeTerminalTab"
        | "resolveComputerAction"
        | "prepareComputerAction"
        | "uploadWorkspaceFile"
        | "createWorkspaceSnapshot"
        | "setSnapshotRetention"
        | "saveRoutine"
        | "setRoutineEnabled"
        | "runRoutine"
        | "cancelRoutineRun"
        | "deleteRoutine"
        | "saveRoutineFlowPosition"
        | "removeRoutineFlowPosition"
        | "placeRoutineFlowBot"
        | "connectRoutineFlow"
        | "disconnectRoutineFlow"
        | "updateRoutineFlowLink" => named("botId"),
        "handoffTask" => Some(match body["fromBotId"].as_str() {
            Some(bot) => Target::Bot(bot.to_owned()),
            None => lead_target(hub)?,
        }),
        // Closing a handoff is checked against the bot it was handed to: its assignee ends it. An
        // unreadable ledger is an error, never a silent fallback to the lead.
        "handoffClose" => {
            let handed_to = match body["handoffId"].as_str() {
                Some(id) => super::handoff::target(hub, id)?,
                None => None,
            };
            Some(match handed_to {
                Some(bot) => Target::Bot(bot),
                None => lead_target(hub)?,
            })
        }
        // This computer keeps no role of its own, so what changes it is judged against its lead bot,
        // or every bot when it has none yet.
        "createBot"
        | "setConnectorEnabled"
        | "reinstallConnector"
        | "credentialUpdateConnector"
        | "removeConnector"
        | "workspaceDesignSystem"
        | "saveTeamBoardView"
        | "deleteTeamBoardView" => Some(lead_target(hub)?),
        _ => {
            if method.starts_with("artifact")
                || matches!(method, "library" | "reviewItems" | "collections" | "searchArtifacts")
            {
                return Ok(named("botId"));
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
                return Ok(named("botId"));
            }
            None
        }
    })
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
        "send" | "handoffTask" | "handoffClose" | "createTeamTask" | "updateTeamTask" | "stop" => {
            Some(Guard::Power(Power::Chat))
        }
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
        | "cancelRoutineRun"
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
        // Applying one role preset to several devices is the same owner's decision as one role.
        "setTeamRoles" => Some(Guard::Owner),
        // Running a command on this computer, typing in a bot's terminal and answering what it asks
        // to do with the bot's folder all act as that bot on the machine: its owner's alone.
        "runComputerCommand"
        | "openTerminalTab"
        | "writeTerminalTab"
        | "resolveComputerAction"
        | "prepareComputerAction"
        | "setBrowserProxy"
        | "clearBrowserProxy" => Some(Guard::Owner),
        // Writing a file into a bot's workspace, or snapshotting it, changes what the bot works on.
        "uploadWorkspaceFile" | "createWorkspaceSnapshot" | "setSnapshotRetention" => {
            Some(Guard::Power(Power::ChangeRules))
        }
        // Deleting a message throws away a bot's data; reading a chat only moves its badge.
        "deleteEntry" => Some(Guard::Owner),
        "markRead" => Some(Guard::Power(Power::Chat)),
        _ if method.starts_with("artifact")
            || matches!(method, "library" | "reviewItems" | "collections" | "searchArtifacts") =>
        {
            Some(Guard::Power(Power::ViewArtifacts))
        }
        _ => None,
    }
}

/// A role belongs to a bot on this computer; a card assigned to `name@computer` is checked at the lead.
fn local(bot: String) -> Option<String> {
    (!bot.contains('@')).then_some(bot)
}

pub fn permit(hub: &Hub, caller: &Caller, method: &str, body: &Value) -> Result<()> {
    let Some(needed) = requirement(method, body) else { return Ok(()) };
    let Some(target) = target(hub, method, body)? else { return Ok(()) };
    let who = actor(caller);
    match target {
        Target::Bot(bot) => permit_bot(hub, needed, &bot, who),
        Target::EveryBot => permit_every_bot(hub, needed, who),
    }
}

fn permit_bot(hub: &Hub, needed: Guard, bot: &str, who: &str) -> Result<()> {
    let role = role_or_deny(&hub.store, bot, who)?;
    if needed.allows(role) {
        return Ok(());
    }
    let name = hub.store.bot(bot).ok().flatten().map_or_else(|| bot.to_owned(), |row| row.config.name);
    Err(Denied(format!(
        "Your role with {name} is {}, so you may not {}. The computer's owner can change it in Team → Roles.",
        role.label(),
        needed.wording()
    ))
    .into())
}

/// No bot leads this computer yet, so what belongs to the computer as a whole is judged against the
/// bots it has: this computer, or a device that owns one of them, may do it.
fn permit_every_bot(hub: &Hub, needed: Guard, who: &str) -> Result<()> {
    if owns_a_bot(hub, who)? {
        return Ok(());
    }
    Err(Denied(format!(
        "No bot on this computer leads it yet, so only an owner of one of its bots may {}. The computer's owner can change it in Team → Roles.",
        needed.wording()
    ))
    .into())
}

fn owns_a_bot(hub: &Hub, who: &str) -> Result<bool> {
    if who == LOCAL {
        return Ok(true);
    }
    let stored = roles(&hub.store).map_err(|error| {
        tracing::warn!(error = format!("{error:#}"), "couldn't read team roles; refusing the call");
        anyhow::Error::new(Denied(UNREADABLE.into()))
    })?;
    let bots = hub.store.bots()?;
    // Before the first bot exists no role can have taken the owner default away from this device.
    if bots.iter().all(|row| row.deleted) {
        return Ok(true);
    }
    Ok(bots.iter().filter(|row| !row.deleted).any(|row| {
        stored.get(&row.config.id).and_then(|actors| actors.get(who)).copied().unwrap_or(Role::Owner) == Role::Owner
    }))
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
        assert_eq!(requirement("handoffClose", &json!({})), Some(Guard::Power(Power::Chat)));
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
            "cancelRoutineRun",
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

    /// A message in `b1`'s chat, for the methods that act on one entry.
    fn entry(hub: &Hub) -> String {
        hub.add_entry(&crate::store::Lane::main("b1"), crate::store::EntryKind::Notice, 0, &json!({"text": "hi"}))
            .expect("an entry")
            .id
    }

    #[test]
    fn a_reader_cannot_use_the_computer_or_write_its_workspace() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        assign(&hub.store, "b1", "phone", Role::Reader);
        let owner_only = [
            "runComputerCommand",
            "openTerminalTab",
            "writeTerminalTab",
            "resolveComputerAction",
            "prepareComputerAction",
            "setBrowserProxy",
            "clearBrowserProxy",
        ];
        let editor_only = ["uploadWorkspaceFile", "createWorkspaceSnapshot", "setSnapshotRetention"];
        for method in owner_only.into_iter().chain(editor_only) {
            assert!(permit(&hub, &phone(), method, &json!({"botId": "b1"})).is_err(), "a reader must not {method}");
        }
        assign(&hub.store, "b1", "phone", Role::Editor);
        for method in editor_only {
            assert!(permit(&hub, &phone(), method, &json!({"botId": "b1"})).is_ok(), "an editor may {method}");
        }
        for method in owner_only {
            assert!(permit(&hub, &phone(), method, &json!({"botId": "b1"})).is_err(), "an editor must not {method}");
        }
        assign(&hub.store, "b1", "phone", Role::Owner);
        for method in owner_only.into_iter().chain(editor_only) {
            assert!(permit(&hub, &phone(), method, &json!({"botId": "b1"})).is_ok(), "an owner may {method}");
        }
    }

    #[test]
    fn a_reader_cannot_delete_a_message_or_read_its_chat_up() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        let id = entry(&hub);
        assign(&hub.store, "b1", "phone", Role::Reader);
        assert!(
            permit(&hub, &phone(), "deleteEntry", &json!({"entryId": id})).is_err(),
            "a reader must not delete a bot's message"
        );
        assert!(
            permit(&hub, &phone(), "markRead", &json!({"botId": "b1"})).is_err(),
            "a reader must not read a chat it may not chat in"
        );
        assign(&hub.store, "b1", "phone", Role::Operator);
        assert!(
            permit(&hub, &phone(), "markRead", &json!({"botId": "b1"})).is_ok(),
            "someone who may chat may mark it read"
        );
        assert!(
            permit(&hub, &phone(), "deleteEntry", &json!({"entryId": id})).is_err(),
            "an operator is not the owner"
        );
        assign(&hub.store, "b1", "phone", Role::Owner);
        assert!(
            permit(&hub, &phone(), "deleteEntry", &json!({"entryId": id})).is_ok(),
            "an owner may delete a message"
        );
    }

    #[test]
    fn with_no_lead_bot_a_device_must_own_one_to_change_the_computer() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        assign(&hub.store, "b1", "phone", Role::Reader);
        assert!(
            permit(&hub, &phone(), "createBot", &json!({"name": "builder"})).is_err(),
            "a reader owns no bot to change the computer with"
        );
        assert!(
            permit(&hub, &Caller::Local, "createBot", &json!({"name": "builder"})).is_ok(),
            "this computer always may"
        );
        assign(&hub.store, "b1", "phone", Role::Owner);
        assert!(
            permit(&hub, &phone(), "createBot", &json!({"name": "builder"})).is_ok(),
            "an owner of a bot on this computer may"
        );
    }

    #[test]
    fn before_the_first_bot_an_unassigned_device_may_still_create_one() {
        let hub = temp_hub();
        assert!(
            permit(&hub, &phone(), "createBot", &json!({"name": "builder"})).is_ok(),
            "with no bot there is no role that could have taken the owner default away"
        );
    }

    #[test]
    fn an_unreadable_board_denies_instead_of_falling_back_to_the_lead() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        hub.store.kv_set("teams.tasks", "{ this is not a board").unwrap();
        assert!(super::super::tasks::owner(&hub, "t1").is_err(), "an unreadable board is an error");
        assert!(
            permit(&hub, &phone(), "updateTeamTask", &json!({"taskId": "t1", "state": "done"})).is_err(),
            "a card whose owner can't be read must not fall through to the lead bot"
        );
    }

    /// A paired device, so the batch can assign roles to it.
    fn pair(store: &Store, key: &str) {
        store
            .put_device(&crate::store::Device {
                key: key.into(),
                name: key.into(),
                platform: "ios".into(),
                source: crate::store::DeviceSource::Local,
                grant_id: None,
                scopes: Vec::new(),
                lease_until: None,
                created_at: 0,
                last_seen_at: None,
                account: None,
            })
            .unwrap();
    }

    fn role_rows(hub: &Hub, bot: &str) -> BTreeMap<String, String> {
        one(hub, bot, LOCAL).unwrap()["roles"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|row| Some((row["actor"].as_str()?.to_owned(), row["role"].as_str()?.to_owned())))
            .collect()
    }

    #[test]
    fn a_batch_gives_several_devices_one_preset_and_clears_one() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        pair(&hub.store, "phone");
        pair(&hub.store, "tablet");
        // One owner picks "reader" and applies it to two devices at once.
        let answer =
            set_many(&hub, &Caller::Local, &json!({"botId": "b1", "preset": "reader", "actors": ["phone", "tablet"]}))
                .unwrap();
        assert_eq!(role_rows(&hub, "b1").get("phone").map(String::as_str), Some("reader"));
        assert_eq!(role_rows(&hub, "b1").get("tablet").map(String::as_str), Some("reader"));
        assert_eq!(answer["changed"].as_array().unwrap().len(), 2);

        // A second batch with assignments clears the tablet and promotes the phone, in one save.
        set_many(
            &hub,
            &Caller::Local,
            &json!({"botId": "b1", "assignments": [
                {"actor": "phone", "role": "editor"},
                {"actor": "tablet", "role": "clear"},
            ]}),
        )
        .unwrap();
        assert_eq!(role_rows(&hub, "b1").get("phone").map(String::as_str), Some("editor"));
        assert_eq!(role_rows(&hub, "b1").get("tablet"), None, "the cleared device keeps the owner default");
        assert_eq!(role_of(&hub.store, "b1", "tablet").unwrap(), Role::Owner);
    }

    #[test]
    fn a_batch_with_no_actors_covers_every_paired_device_but_never_the_computer() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        pair(&hub.store, "phone");
        pair(&hub.store, "tablet");
        set_many(&hub, &Caller::Local, &json!({"botId": "b1", "preset": "operator"})).unwrap();
        let rows = role_rows(&hub, "b1");
        assert_eq!(rows.get("phone").map(String::as_str), Some("operator"));
        assert_eq!(rows.get("tablet").map(String::as_str), Some("operator"));
        assert_eq!(rows.get("local").map(String::as_str), Some("owner"), "this computer stays the owner");
    }

    #[test]
    fn only_an_owner_may_apply_a_batch_and_the_computer_is_refused() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        pair(&hub.store, "phone");
        assign(&hub.store, "b1", "phone", Role::Editor);
        // An editor may not batch-assign roles, even to itself.
        assert!(
            set_many(&hub, &phone(), &json!({"botId": "b1", "preset": "owner", "actors": ["phone"]})).is_err(),
            "an editor must not make itself an owner"
        );
        assign(&hub.store, "b1", "phone", Role::Owner);
        assert!(
            set_many(&hub, &phone(), &json!({"botId": "b1", "preset": "reader", "actors": ["phone"]})).is_ok(),
            "an owner may batch-assign"
        );
        // The computer itself is never a row a batch can change.
        assert!(
            set_many(&hub, &Caller::Local, &json!({"botId": "b1", "preset": "reader", "actors": ["local"]})).is_err(),
            "this computer is always the owner"
        );
    }

    #[test]
    fn a_batch_needs_an_assignment_and_refuses_a_bad_role() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        pair(&hub.store, "phone");
        assert!(set_many(&hub, &Caller::Local, &json!({"botId": "b1"})).is_err(), "no assignments");
        assert!(
            set_many(&hub, &Caller::Local, &json!({"botId": "b1", "preset": "superuser"})).is_err(),
            "a preset names one of the four roles"
        );
        assert!(
            set_many(
                &hub,
                &Caller::Local,
                &json!({"botId": "b1", "assignments": [{"actor": "ghost", "role": "reader"}]})
            )
            .is_err(),
            "an unpaired device can't get a role"
        );
    }

    #[test]
    fn a_reader_may_not_escalate_a_device_even_through_a_preset() {
        let hub = temp_hub();
        bot(&hub.store, "b1");
        pair(&hub.store, "phone");
        assign(&hub.store, "b1", "phone", Role::Reader);
        // The dispatch guard refuses the batch before `set_many` would run.
        assert!(
            permit(&hub, &phone(), "setTeamRoles", &json!({"botId": "b1", "preset": "owner"})).is_err(),
            "a reader must not escalate a device through a preset"
        );
        // Calling the route directly checks the same thing: no role is granted.
        assert!(set_many(&hub, &phone(), &json!({"botId": "b1", "preset": "owner"})).is_err());
        assert_eq!(role_of(&hub.store, "b1", "phone").unwrap(), Role::Reader);
        // An owner of the bot may batch-assign, and the guard still names it the owner's alone.
        assign(&hub.store, "b1", "phone", Role::Owner);
        assert!(permit(&hub, &phone(), "setTeamRoles", &json!({"botId": "b1", "preset": "reader"})).is_ok());
        assert_eq!(requirement("setTeamRoles", &json!({})), Some(Guard::Owner));
    }

    #[test]
    fn the_presets_read_the_same_as_the_role_matrix() {
        let presets = presets();
        let rows = presets.as_array().unwrap();
        assert_eq!(rows.len(), 4);
        let owner = rows.iter().find(|row| row["role"] == "owner").unwrap();
        assert_eq!(owner["powers"]["installExtensions"], true);
        let reader = rows.iter().find(|row| row["role"] == "reader").unwrap();
        assert_eq!(reader["powers"]["chat"], false);
        assert_eq!(reader["powers"]["viewArtifacts"], true);
        assert_eq!(rows[0]["role"], "owner", "most allowed first");
    }
}
