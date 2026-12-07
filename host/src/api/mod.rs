//! HTTP API: `POST /api/<method>` commands + `GET /events` SSE for this computer's own
//! apps and helpers (loopback + `Authorization: Bearer <token>`), and `GET /channel`, the
//! direct end-to-end encrypted channel phones use (see `channel`).

mod apps_bridge;
pub mod apps_runtime;
mod attention;
mod bots;
mod branches;
mod catalog;
mod computer_activity;
pub mod devices;
mod documents;
mod events;
mod files;
mod folders;
mod host;
mod http;
mod marketplace;
mod network;
mod openapi;
mod openapi_events;
mod openapi_methods;
mod origin;
mod permission;
mod plugins;
mod rebinding;
mod recipe;
mod remote;
mod replies;
mod roster;
mod roster_views;
mod saved_searches;
mod security_center;

pub use events::{events_stream, term_events};
pub use http::router;

use crate::api::devices::{Caller, Forbidden};
use crate::hub::Hub;
use crate::market;
use anyhow::{Result, anyhow};
use axum::http::StatusCode;
use serde_json::Value;
use std::ops::ControlFlow;
use std::sync::Arc;

/// `POST /api/<method>` with a method this host doesn't know (404, not 400).
#[derive(Debug)]
struct UnknownMethod;

impl std::fmt::Display for UnknownMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("unknown method")
    }
}

impl std::error::Error for UnknownMethod {}

/// HTTP status and message for a failed call; channels send the same pair in `err`.
pub fn error_status(e: &anyhow::Error) -> (StatusCode, String) {
    if e.is::<UnknownMethod>() {
        (StatusCode::NOT_FOUND, e.to_string())
    } else if e.is::<Forbidden>() || e.is::<crate::teams::Denied>() {
        (StatusCode::FORBIDDEN, e.to_string())
    } else if e.is::<crate::remote::cloud::Conflict>() {
        (StatusCode::CONFLICT, e.to_string())
    } else {
        // `{:#}` keeps the context chain ("starting `npx …`: No such file or directory").
        (StatusCode::BAD_REQUEST, format!("{e:#}"))
    }
}

fn str_arg<'a>(b: &'a Value, k: &str) -> Result<&'a str> {
    b[k].as_str().ok_or_else(|| anyhow!("`{k}` is required"))
}

/// Runs one API method for `caller` (permissions per spec §6.6).
pub async fn dispatch(hub: &Arc<Hub>, caller: &Caller, method: &str, b: Value) -> Result<Value> {
    devices::permit(caller, method)?;
    crate::teams::permit(hub, caller, method, &b)?;
    let observed = crate::analytics::observe_call(hub, caller, method, &b);
    let audited = b.clone();
    let result = route(hub, caller, method, b).await;
    if result.is_ok() {
        crate::audit::record(hub, method, &audited, Some(caller.device_key()));
    }
    if method == "createBot" && result.as_ref().is_ok_and(|value| value["bot"]["kind"] != "group") {
        crate::analytics::setup::ready(hub);
    }
    if method == "setSlackChannel" && result.is_err() {
        crate::analytics::setup::failed(hub, true);
    }
    if let (Ok(answer), Some((event, properties))) = (&result, observed)
        && let Some(properties) = crate::analytics::answered(event, properties, answer)
    {
        crate::analytics::capture(hub, event, properties);
    }
    result
}

async fn route(hub: &Arc<Hub>, caller: &Caller, method: &str, b: Value) -> Result<Value> {
    if crate::chat::memory::workbench::METHODS.contains(&method) {
        return crate::chat::memory::workbench::call(hub, method, &b).await;
    }
    if matches!(method, "beliefs" | "beliefAction" | "undoMemoryChange") {
        return crate::chat::memory::beliefs::call(hub, method, &b).await;
    }
    if crate::teams::METHODS.contains(&method) {
        return crate::teams::call(hub, caller, method, &b).await;
    }
    // Cross-device state, global search and notification rules are their own group so
    // every client reaches them through the same names.
    if let Some(answer) = crate::sync::call(hub, caller, method, &b)? {
        return Ok(answer);
    }
    if crate::chat::artifact_fetch::METHODS.contains(&method) {
        return crate::chat::artifact_fetch::call(hub, method, &b).await;
    }
    if crate::design::links::METHODS.contains(&method) {
        return crate::design::links::call(hub, method, &b).await;
    }
    if crate::chat::artifact_view::METHODS.contains(&method) {
        return crate::chat::artifact_view::call(&hub.store, method, &b);
    }
    if crate::design::assets::METHODS.contains(&method) {
        return crate::design::assets::call(hub, method, &b).await;
    }
    if crate::design::kits::METHODS.contains(&method) {
        return crate::design::kits::call(hub, method, &b).await;
    }
    if crate::design::capabilities::METHODS.contains(&method) {
        return crate::design::capabilities::call(hub, method, &b).await;
    }
    if crate::design::manifests::METHODS.contains(&method) {
        return crate::design::manifests::call(hub, method, &b).await;
    }
    if crate::design::folder::METHODS.contains(&method) {
        return crate::design::folder::call(hub, method, &b).await;
    }
    if crate::design::source::METHODS.contains(&method) {
        return crate::design::source::call(hub, method, &b).await;
    }
    if crate::design::package::METHODS.contains(&method) {
        return crate::design::package::call(hub, method, &b).await;
    }
    if crate::design::references::METHODS.contains(&method) {
        return crate::design::references::call(hub, method, &b);
    }
    if crate::design::briefs::METHODS.contains(&method) {
        return crate::design::briefs::call(hub, method, &b);
    }
    if crate::design::projects::METHODS.contains(&method) {
        return crate::design::projects::call(&hub.store, method, &b);
    }
    if crate::design::activity::METHODS.contains(&method) {
        return crate::design::activity::call(&hub.store, method, &b);
    }
    if crate::design_roles::METHODS.contains(&method) {
        return crate::design_roles::call(&hub.store, method, &b);
    }
    if crate::design_presentation::METHODS.contains(&method) {
        return crate::design_presentation::call(&hub.store, method, &b);
    }
    if method == "reviewerLink" {
        // A guest link shares an artifact outside its chat: only a bot that may edit its project shares it.
        if let Some(artifact) = b["botId"]
            .as_str()
            .zip(b["artifactId"].as_str())
            .and_then(|(bot, id)| crate::chat::artifacts::get(&hub.store, bot, id))
        {
            crate::design_roles::check_artifact(
                &hub.store,
                &artifact.bot_id,
                &artifact,
                crate::design_roles::Action::Share,
            )?;
        }
        return crate::design::review::call(hub, method, &b);
    }
    if crate::design::review::METHODS.contains(&method) {
        return crate::design::review::call(hub, method, &b);
    }
    if method == "designTemplates" {
        // The samples a bot fills live beside the catalog, never inside it.
        let mut answer = crate::design::call(&hub.store, method, &b)?;
        crate::design_samples::apply(&mut answer);
        return Ok(answer);
    }
    if crate::design::METHODS.contains(&method) {
        return crate::design::call(&hub.store, method, &b);
    }
    if crate::design::library::METHODS.contains(&method) {
        return crate::design::library::call(hub, method, &b).await;
    }
    if crate::design::spec::METHODS.contains(&method) {
        return crate::design::spec::call(hub, method, &b);
    }
    if crate::design::ui::METHODS.contains(&method) {
        return crate::design::ui::call(hub, method, &b);
    }
    if crate::design::webhooks::METHODS.contains(&method) {
        return crate::design::webhooks::call(hub, method, &b).await;
    }
    if crate::design::handoff::METHODS.contains(&method) {
        return crate::design::handoff::call(hub, method, &b).await;
    }
    if crate::design::integrations::METHODS.contains(&method) {
        // A key goes into this computer's vault only from its own apps, never from a paired phone.
        if method == "setIntegrationKey" && !matches!(caller, Caller::Local) {
            return Err(Forbidden.into());
        }
        return crate::design::integrations::call(hub, method, &b).await;
    }
    if crate::design_quotas::METHODS.contains(&method) {
        return crate::design_quotas::call(&hub.store, method, &b);
    }
    if crate::security::METHODS.contains(&method) {
        return crate::security::call(&hub.store, method, &b);
    }
    if crate::providers::METHODS.contains(&method) {
        return crate::providers::call(&hub.store, method, &b).await;
    }
    if method == "answerQuestions" {
        return crate::chat::questions::answer(hub, &b);
    }
    if crate::chat::image::METHODS.contains(&method) {
        return crate::chat::image::config(hub, caller, method, &b).await;
    }
    if crate::chat::audio::METHODS.contains(&method) {
        return crate::chat::audio::config(hub, caller, method, &b).await;
    }
    if crate::chat::video::METHODS.contains(&method) {
        return crate::chat::video::config(hub, method, &b);
    }
    if crate::chat::assets::METHODS.contains(&method) {
        return crate::chat::assets::call(hub, method, &b);
    }
    if crate::chat::pptx::METHODS.contains(&method) {
        return crate::chat::pptx::api_call(hub, method, &b).await;
    }
    if attention::METHODS.contains(&method) {
        return attention::call(hub, caller, method, &b).await;
    }
    if branches::METHODS.contains(&method) {
        return branches::call(hub, method, &b).await;
    }
    if method == "conversationOutline" {
        return crate::chat::outline::call(hub, &b).await;
    }
    if crate::chat::slash::METHODS.contains(&method) {
        return crate::chat::slash::call(hub, method, &b);
    }
    if crate::chat::templates::METHODS.contains(&method) {
        return crate::chat::templates::call(hub, method, &b);
    }
    if crate::chat::edits::METHODS.contains(&method) {
        return crate::chat::edits::call(hub, method, &b);
    }
    if roster_views::METHODS.contains(&method) {
        return roster_views::call(hub, caller, method, &b);
    }
    if replies::METHODS.contains(&method) {
        return replies::call(hub, method, &b);
    }
    if matches!(method, "savedSearches" | "saveSearch" | "deleteSavedSearch") {
        return saved_searches::call(hub, caller, method, &b);
    }
    if crate::research::METHODS.contains(&method) {
        if method == "setResearchKey" && !matches!(caller, Caller::Local) {
            return Err(Forbidden.into());
        }
        return crate::research::call(hub, method, &b).await;
    }
    if crate::github::METHODS.contains(&method) {
        if !matches!(caller, Caller::Local) && method != "githubStatus" {
            return Err(Forbidden.into());
        }
        return crate::github::call(hub, method, b).await;
    }
    if crate::discord::METHODS.contains(&method) {
        if !matches!(caller, Caller::Local) && method != "discordStatus" {
            return Err(Forbidden.into());
        }
        return crate::discord::call(hub, method, b).await;
    }
    if crate::slack::METHODS.contains(&method) {
        if !matches!(caller, Caller::Local) && method != "slackStatus" {
            return Err(Forbidden.into());
        }
        return crate::slack::call(hub, method, b).await;
    }
    if crate::telegram::METHODS.contains(&method) {
        // A paired phone may see the channels, let someone in or out and write a channel's memory; a token is only
        // ever given on the computer.
        if !matches!(caller, Caller::Local)
            && !matches!(
                method,
                "telegramStatus" | "pairTelegram" | "setTelegramAllowed" | "setChannelMemory" | "setChannelIcon"
            )
        {
            return Err(Forbidden.into());
        }
        return crate::telegram::call(hub, method, b).await;
    }
    if matches!(method, "beginProtectedEntry" | "finishProtectedEntry") {
        return crate::screen::protected_entry::call(hub, method, b).await;
    }
    if matches!(method, "voiceDecisions" | "confirmVoiceDecisions") {
        return crate::voice::decisions::call(hub, caller, method, b);
    }
    #[cfg(windows)]
    if matches!(method, "openProtectedBrowser" | "fillProtectedLogin" | "fillProtectedCode") {
        return crate::screen::protected_browser::call(hub, method, b).await;
    }
    #[cfg(windows)]
    if method.starts_with("browserPanel") {
        return crate::screen::browser_panel::call(hub, method, &b).await;
    }
    if crate::computer::panel::METHODS.contains(&method) {
        let (kind, id) = match caller {
            Caller::Device { key, .. } => ("device", key.as_str()),
            _ => ("owner", "local"),
        };
        return crate::computer::panel::call(hub, method, &b, kind, id).await;
    }
    if crate::mcp::policy_management::METHODS.contains(&method) {
        market::vault::unlock(hub.clone()).await?;
        return crate::mcp::policy_management::call(hub, method, &b);
    }
    if crate::mcp::policy::METHODS.contains(&method) {
        return crate::mcp::policy::call(hub, caller, method, b).await;
    }
    if documents::METHODS.contains(&method) {
        return documents::call(hub, method, b);
    }
    if method == "extensionsHealth" {
        // One answer for the terminal: connector health, vault references, plugin queue and adapters.
        market::vault::unlock(hub.clone()).await?;
        return crate::connector_health::everything(hub);
    }
    if market::plugins::METHODS.contains(&method) {
        return match plugins::call(hub, method, b).await? {
            ControlFlow::Break(value) => Ok(value),
            ControlFlow::Continue(_) => Err(UnknownMethod.into()),
        };
    }
    if matches!(method, "listComputerActivity" | "exportComputerActivity") {
        return computer_activity::read(hub, method, &b);
    }
    if method == "searchMessages" {
        return roster::search(hub, &b).await;
    }
    if matches!(method, "rosterPreview" | "messageContext") {
        return roster::read(hub, method, &b).await;
    }
    if method.contains("onnector")
        || method.starts_with("composio")
        || method == "setComposioKey"
        || method.starts_with("credential")
        // Only signing in reads the vault; other computer tools work without a keyring.
        || (method == "computerCall" && b["name"] == "type_login")
        || method.starts_with("voice")
        || method == "setVoiceKey"
        || matches!(method, "agentAuth" | "agentAuthenticate" | "setAgentEnv" | "accountAuthenticate" | "agentSignOut" | "agentModels")
    {
        market::vault::unlock(hub.clone()).await?;
    }
    if matches!(method, "channelNotes" | "addChannelNote" | "removeChannelNote") {
        return crate::channels::call(hub, method, &b);
    }
    if method == "listFiles" {
        return files::list(hub, &b).await;
    }
    if method == "readFile" {
        return files::read(hub, &b).await;
    }
    // Each method group answers its own methods and hands the body back otherwise.
    let b = match host::call(hub, caller, method, b).await? {
        ControlFlow::Break(v) => return Ok(v),
        ControlFlow::Continue(b) => b,
    };
    let b = match marketplace::call(hub, caller, method, b).await? {
        ControlFlow::Break(v) => return Ok(v),
        ControlFlow::Continue(b) => b,
    };
    let b = match catalog::call(hub, method, b).await? {
        ControlFlow::Break(v) => return Ok(v),
        ControlFlow::Continue(b) => b,
    };
    let b = match network::call(hub, method, b).await? {
        ControlFlow::Break(v) => return Ok(v),
        ControlFlow::Continue(b) => b,
    };
    let b = match bots::call(hub, caller, method, b).await? {
        ControlFlow::Break(v) => return Ok(v),
        ControlFlow::Continue(b) => b,
    };
    match remote::call(hub, caller, method, b).await? {
        ControlFlow::Break(v) => Ok(v),
        ControlFlow::Continue(_) => Err(UnknownMethod.into()),
    }
}
