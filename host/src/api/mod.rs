//! HTTP API: `POST /api/<method>` commands + `GET /events` SSE for this computer's own
//! apps and helpers (loopback + `Authorization: Bearer <token>`), and `GET /channel`, the
//! direct end-to-end encrypted channel phones use (see `channel`).

mod apps_bridge;
pub mod apps_runtime;
mod bots;
pub(crate) mod browser_fix;
mod browsing_learning;
mod catalog;
mod computer_activity;
mod custom_provider;
pub mod devices;
mod documents;
mod events;
mod feedback;
mod files;
mod folders;
mod host;
mod http;
mod island_git;
mod island_notes;
mod island_queue;
mod island_resources;
mod island_runtime;
mod island_workspace;
mod library_batch;
mod location;
mod marketplace;
mod media;
mod message_link;
mod network;
mod openai;
mod openai_keys;
mod origin;
mod rebinding;
mod remote;
mod roster;
mod routine_webhooks;
mod saved_searches;
mod tasks;
mod templates;
mod usage_reset;

pub use events::{events_stream, term_events};
pub use http::router;
pub(crate) use http::spawn_message_index_backfill;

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
    } else if e.is::<Forbidden>() {
        (StatusCode::FORBIDDEN, e.to_string())
    } else if e.is::<crate::remote::cloud::Conflict>() {
        (StatusCode::CONFLICT, e.to_string())
    } else if e.is::<crate::store::SearchTimedOut>() {
        // openbot 0.85.0 route-thread-message-search.ts: a timed-out search answers 503 so the
        // client shows the narrower-words message instead of treating it as a bad request.
        (StatusCode::SERVICE_UNAVAILABLE, e.to_string())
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
    let observed = crate::analytics::observe_call(hub, caller, method, &b);
    let audited = b.clone();
    let result = route(hub, caller, method, b).await;
    if result.is_ok() {
        crate::audit::record(hub, method, &audited);
    }
    if method == "createBot" && result.as_ref().is_ok_and(|value| value["bot"]["kind"] != "group") {
        crate::analytics::setup::ready(hub);
    }
    if method == "setSlackChannel" && result.is_err() {
        crate::analytics::setup::failed(hub, true);
    }
    let report = observed.and_then(|(event, properties)| match &result {
        Ok(answer) => crate::analytics::answered(event, properties, answer).map(|p| (event, p)),
        Err(error) => crate::analytics::failed(event, properties, error),
    });
    if let Some((event, properties)) = report {
        crate::analytics::capture(hub, event, properties);
    }
    result
}

async fn route(hub: &Arc<Hub>, caller: &Caller, method: &str, b: Value) -> Result<Value> {
    if crate::native_channels::METHODS.contains(&method) {
        return crate::native_channels::call(hub, method, &b);
    }
    match method {
        "islandRuntime" => return island_runtime::read(hub, &b),
        "islandResources" => return island_resources::read(hub, str_arg(&b, "botId")?),
        "islandGit" => return island_git::read(hub, &b).await,
        "islandGitHub" => return crate::github::island::read(hub, str_arg(&b, "botId")?).await,
        "appendBotScratchpad" => return island_notes::append(hub, &b),
        "listAgentTerminals" => return Ok(serde_json::json!({"sessions": hub.terms.snapshot(b["backend"].as_str())})),
        "islandDelegations" => {
            let bot = str_arg(&b, "botId")?;
            if hub.store.bot(bot)?.is_none_or(|row| row.deleted) {
                return Err(anyhow!("Unknown bot"));
            }
            return Ok(serde_json::json!({"requests": hub.team.pending_for(bot)}));
        }
        "islandWorkspace" => return island_workspace::read(hub, str_arg(&b, "botId")?).await,
        "queuedMessages" => {
            let bot = str_arg(&b, "botId")?;
            crate::chat::steer::ensure_bot(&hub.store, bot)?;
            return island_queue::read(hub, bot).await;
        }
        "cancelQueuedMessage" => {
            let bot = str_arg(&b, "botId")?;
            crate::chat::steer::ensure_bot(&hub.store, bot)?;
            return island_queue::cancel(hub, bot, str_arg(&b, "entryId")?).await;
        }
        "messageLink" => return message_link::call(hub, &b),
        m if routine_webhooks::METHODS.contains(&m) => {
            return routine_webhooks::call(hub, caller, m, &b);
        }
        m if m == usage_reset::METHOD => return usage_reset::call(hub, caller, &b),
        "mediaModels" => return media::models(hub, &b),
        "sunraModels" => return media::sunra_models(hub, &b).await,
        "sunraCredits" => return media::sunra_credits(hub, &b).await,
        "browserCardSignIn" => {
            return Ok(browser_fix::sign_in_card_action(
                b["serverRefused"].as_bool().unwrap_or(false),
                b["web"].as_bool().unwrap_or(false),
            ));
        }
        "browserCardTakeover" => {
            return Ok(browser_fix::takeover_card(
                &b["data"],
                b["waiting"].as_bool().unwrap_or(false),
                b["now"].as_i64().unwrap_or_default(),
            ));
        }
        "browserCardNotice" => {
            return Ok(browser_fix::browser_notice(
                b["url"].as_str().unwrap_or_default(),
                b["active"].as_bool().unwrap_or(false),
            ));
        }
        "browserCardFinishSignIn" => return browser_fix::finish_sign_in_address(b["url"].as_str().unwrap_or_default()),
        _ => {}
    }
    if custom_provider::METHODS.contains(&method) {
        return custom_provider::call(hub, caller, method, &b).await;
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
    // The secrets cross the E2E channel and stay in the host vault, so a paired phone runs the
    // channels exactly like the computer does (`permit` keeps the pairing channel out).
    if crate::github::METHODS.contains(&method) {
        return crate::github::call(hub, method, b).await;
    }
    if crate::discord::METHODS.contains(&method) {
        return crate::discord::call(hub, method, b).await;
    }
    if crate::slack::METHODS.contains(&method) {
        return crate::slack::call(hub, method, b).await;
    }
    if crate::telegram::METHODS.contains(&method) {
        return crate::telegram::call(hub, method, b).await;
    }
    if crate::x::METHODS.contains(&method) {
        return crate::x::call(hub, method, b).await;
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
    if method.starts_with("browserLive") {
        return crate::screen::browser_tools::live_call(hub, method, &b).await;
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
    if tasks::METHODS.contains(&method) {
        return tasks::call(hub, caller, method, b).await;
    }
    if matches!(method, "listComputerActivity" | "exportComputerActivity") {
        return computer_activity::read(hub, method, &b);
    }
    if method == "searchMessages" {
        return roster::search(hub, &b).await;
    }
    if crate::api::location::METHODS.contains(&method) {
        return crate::api::location::call(hub, method, &b);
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
    if method == "readFileById" {
        return files::read_by_id(hub, &b).await;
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
    if browsing_learning::METHODS.contains(&method) {
        return browsing_learning::call(hub, method, &b);
    }
    let b = match templates::call(hub, caller, method, b).await? {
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
    if matches!(method, "libraryBatchPlan" | "libraryBatchDelete") {
        return library_batch::call(hub, method, &b).await;
    }
    let b = match bots::call(hub, caller, method, b).await? {
        ControlFlow::Break(v) => return Ok(v),
        ControlFlow::Continue(b) => b,
    };
    match remote::call(hub, caller, method, b).await? {
        ControlFlow::Break(v) => Ok(v),
        ControlFlow::Continue(_) => Err(UnknownMethod.into()),
    }
}
