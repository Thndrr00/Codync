//! Team work on this computer: who may do what with a bot, the team's task board, work handed
//! to another bot or computer, and the lead bot's control room.
//!
//! These are the host-side pieces of the team surface that every client renders (`teamOverview`,
//! `teamTasks`, `teamHandoffs`, `teamControls` and `teamAction`). Roles restrict what a paired
//! device may do with one bot or group; a device with no role keeps the owner role it had before
//! roles existed. Tasks and handoffs are kept in kv so a host without the new SQLite tables still
//! serves them, and every handoff rides the existing `message_bot` transport: its reply returns to
//! the origin's own chat as before.

pub mod audit;
pub mod board;
pub mod handoff;
pub mod roles;
pub mod room;
pub mod tasks;

use crate::api::devices::Caller;
use crate::hub::Hub;
use crate::store::Store;
use anyhow::Result;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::sync::Arc;

/// Reads a JSON value kept under `key`; a missing key is the value's default.
pub(crate) fn read<T: DeserializeOwned + Default>(store: &Store, key: &str) -> Result<T> {
    match store.kv_read(key)? {
        Some(raw) if !raw.trim().is_empty() => Ok(serde_json::from_str(&raw)?),
        _ => Ok(T::default()),
    }
}

pub(crate) fn write<T: Serialize>(store: &Store, key: &str, value: &T) -> Result<()> {
    store.kv_set(key, &serde_json::to_string(value)?)
}

pub const METHODS: &[&str] = &[
    "teamOverview",
    "teamRoles",
    "setTeamRole",
    "setTeamRoles",
    "teamTasks",
    "createTeamTask",
    "updateTeamTask",
    "teamHandoffs",
    "handoffTask",
    "handoffClose",
    "teamControls",
    "teamAction",
    "teamAudit",
    "teamBoardViews",
    "saveTeamBoardView",
    "deleteTeamBoardView",
];

/// A caller may not do this with this bot (403), separate from "only at the computer".
#[derive(Debug)]
pub struct Denied(pub String);

impl std::fmt::Display for Denied {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Denied {}

/// Runs one team method.
pub async fn call(hub: &Arc<Hub>, caller: &Caller, method: &str, b: &Value) -> Result<Value> {
    match method {
        "teamRoles" => roles::list(hub, caller, b),
        "setTeamRole" => roles::set(hub, caller, b),
        "setTeamRoles" => roles::set_many(hub, caller, b),
        "teamTasks" => tasks::list(hub, b),
        "createTeamTask" => tasks::create(hub, caller, b),
        "updateTeamTask" => tasks::update(hub, caller, b),
        "teamHandoffs" => handoff::list(hub, b),
        "handoffTask" => handoff::send(hub, caller, b).await,
        "handoffClose" => {
            handoff::close_handoff(hub, b)?;
            // Every client reloads the team after a close; answer with the new room.
            room::overview(hub, caller, &json!({}))
        }
        "teamOverview" => room::overview(hub, caller, b),
        "teamControls" => room::controls(hub, caller),
        "teamAction" => room::action(hub, caller, b),
        "teamAudit" => Ok(audit::list(hub, b)),
        "teamBoardViews" => board::list(hub, caller, b),
        "saveTeamBoardView" => board::save(hub, caller, b),
        "deleteTeamBoardView" => board::remove(hub, caller, b),
        _ => anyhow::bail!("unknown team method {method}"),
    }
}

/// Refuses an action a device's role doesn't allow before the route runs it.
pub fn permit(hub: &Hub, caller: &Caller, method: &str, body: &Value) -> Result<()> {
    roles::permit(hub, caller, method, body)
}
