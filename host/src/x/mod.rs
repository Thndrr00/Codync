//! X (Twitter) as a way to talk to a bot: one account, its mentions polled over the X API v2 with a
//! user-context token, and each answer posted back as a reply to the post that asked.
//!
//! The token lives in the host's vault, never on a client. Signing in is OAuth 2.0 with PKCE against
//! one X app: the browser authorizes, a loopback listener on this computer takes the code, and the
//! code becomes an access token and a refresh token. Nothing has to be reachable from the internet.
//! Every call goes out through `egress`. The watermark (`x.since`) and the kept rows decide what is
//! new and that the same post is answered once.

mod client;
pub(crate) mod history;
mod message;
mod oauth;
mod poll;
mod worker;

#[cfg(test)]
mod tests;

use crate::hub::Hub;
use crate::store::Store;
use anyhow::{Context, Result, bail};
use client::Endpoint;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

/// The one account the host answers for, tokens included. Sealed by the vault.
const SLOT: &str = "x.account";
/// The newest mention id already judged, so the next poll asks only for newer ones.
const SINCE_KEY: &str = "x.since";
/// The poller's own state, for the status a client shows.
const STATE_KEY: &str = "x.state";
/// How long before its expiry an access token is renewed.
const RENEW_AHEAD_MS: i64 = 120_000;

pub const METHODS: &[&str] = &["xStatus", "xSignIn", "xSignOut", "setXAgent"];

/// `true` while a browser sign-in is waiting for its callback: two at once would fight over one
/// account.
static SIGNING_IN: std::sync::Mutex<bool> = std::sync::Mutex::new(false);

/// The connected account: who answers, and the tokens that let it.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Account {
    /// Changes when the account is connected again, so an old turn's answer is dropped.
    generation: String,
    /// The numeric user id X gave the account.
    user_id: String,
    /// The handle, without the `@`.
    handle: String,
    /// The X app's OAuth 2.0 client id; the app must allow this loopback redirect.
    client_id: String,
    access_token: String,
    refresh_token: String,
    /// When the access token stops working, in epoch milliseconds.
    expires_at: i64,
    /// The host bot that answers here.
    bot_id: String,
}

fn load(store: &Store) -> Result<Option<Account>> {
    Ok(crate::market::vault::read(store, SLOT)?
        .filter(|s| !s.is_empty())
        .map(|s| serde_json::from_str(&s))
        .transpose()?)
}

fn save(store: &Store, account: &Account) -> Result<()> {
    crate::market::vault::write(store, SLOT, &serde_json::to_string(account)?)
}

fn clear(store: &Store) -> Result<()> {
    crate::market::vault::write(store, SLOT, "")?;
    store.kv_delete(SINCE_KEY)?;
    store.kv_delete(STATE_KEY)?;
    Ok(())
}

fn set_state(store: &Store, state: &str) {
    if let Err(error) = store.kv_set(STATE_KEY, state) {
        tracing::warn!(error = format!("{error:#}"), "X state was not saved");
    }
}

pub(crate) fn configuration_state(store: &Store) -> &'static str {
    match load(store) {
        Ok(Some(_)) => "configured",
        Ok(None) => "notConfigured",
        Err(_) => "unavailable",
    }
}

/// Runs the mention poller for as long as the host runs.
pub(crate) async fn run(hub: Arc<Hub>) {
    worker::run(hub, Endpoint::x()).await;
}

fn assigned_bot_ok(hub: &Hub, bot_id: &str) -> Result<()> {
    hub.store
        .bot(bot_id)?
        .filter(|b| !b.deleted && !b.config.is_group() && !crate::external::is_external(&b.config))
        .context("Pick one of your bots (not a group or a terminal session).")?;
    Ok(())
}

/// The access token to use now, renewed first when it is near its expiry. The account is re-read
/// under the connector lock so two callers never renew with the same refresh token.
///
/// The generation is checked before the token is used, not only before it is renewed: one mention
/// can wait ten minutes for its bot, and a sign-in or a new agent assignment in that window
/// replaces the account. Returning the batch's unexpired token would post the answer from an
/// account the person has already left.
async fn access(store: &Store, ep: &Endpoint, expected: &Account) -> Result<String> {
    {
        let current = load(store)?.context("The X account is no longer connected.")?;
        if current.generation != expected.generation {
            bail!("The X account changed before this answer was posted.");
        }
    }
    if !expected.access_token.is_empty() && crate::store::now_ms() + RENEW_AHEAD_MS < expected.expires_at {
        return Ok(expected.access_token.clone());
    }
    let tokens = client::refresh(ep, &expected.client_id, &expected.refresh_token).await?;
    let _guard = crate::LockExt::locked(&store.connector_lock);
    let mut account = load(store)?.context("The X account is no longer connected.")?;
    if account.generation != expected.generation {
        bail!("The X account changed while its token was being renewed.");
    }
    account.access_token = tokens.access_token;
    if !tokens.refresh_token.is_empty() {
        account.refresh_token = tokens.refresh_token;
    }
    account.expires_at = crate::store::now_ms() + tokens.expires_in.saturating_mul(1000);
    save(store, &account)?;
    Ok(account.access_token)
}

/// `xStatus`, `xSignIn`, `xSignOut` and `setXAgent`: what a client calls. Never a token in the answer.
pub(crate) async fn call(hub: &Arc<Hub>, method: &str, body: Value) -> Result<Value> {
    crate::market::vault::unlock(hub.clone()).await?;
    let mut result = json!({});
    match method {
        "xSignIn" => result = sign_in(hub, &body).await?,
        "xSignOut" => {
            let _guard = crate::LockExt::locked(&hub.store.connector_lock);
            clear(&hub.store)?;
            // Disconnecting deletes what this account delivered, like every other channel.
            history::forget(&hub.store)?;
        }
        "setXAgent" => {
            let bot_id = body["agentId"].as_str().context("agentId is required.")?.to_owned();
            assigned_bot_ok(hub, &bot_id)?;
            let _guard = crate::LockExt::locked(&hub.store.connector_lock);
            let mut account = load(&hub.store)?.context("Connect an X account first.")?;
            if account.bot_id != bot_id {
                account.bot_id = bot_id;
                // A new assignment closes the turns the old bot's answers belonged to.
                account.generation = uuid::Uuid::new_v4().to_string();
                save(&hub.store, &account)?;
            }
        }
        "xStatus" => {}
        other => bail!("Unknown X method `{other}`."),
    }
    let mut shown = status(hub, &hub.store);
    shown["result"] = result;
    Ok(shown)
}

/// Starts a sign-in: binds the loopback listener, opens the authorize page, and answers its address.
/// The code comes back in a task of its own, so the client's call returns at once and the status
/// later reports the account.
async fn sign_in(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
    let bot_id = body["agentId"].as_str().context("agentId is required.")?.to_owned();
    assigned_bot_ok(hub, &bot_id)?;
    let client_id = body["clientId"].as_str().unwrap_or_default().trim().to_owned();
    anyhow::ensure!(!client_id.is_empty() && client_id.len() <= 200, "Give the X app's OAuth 2.0 client id.");
    {
        let mut busy = crate::LockExt::locked(&SIGNING_IN);
        anyhow::ensure!(!*busy, "An X sign-in is already waiting for the browser.");
        *busy = true;
    }
    let ep = Endpoint::x();
    let pending = match oauth::prepare(&ep, &client_id).await {
        Ok(pending) => pending,
        Err(error) => {
            *crate::LockExt::locked(&SIGNING_IN) = false;
            return Err(error);
        }
    };
    let url = pending.url.clone();
    set_state(&hub.store, "signingIn");
    if !crate::shell::open(std::ffi::OsStr::new(&url)) {
        tracing::warn!("no browser could be opened for the X sign-in; the listener still waits for one");
    }
    let hub = hub.clone();
    tokio::spawn(async move {
        let outcome = connect(&hub, &ep, &client_id, &bot_id, pending).await;
        if let Err(error) = outcome {
            set_state(&hub.store, &format!("error: {}", worker::one_line(&error)));
            tracing::warn!(error = format!("{error:#}"), "X sign-in did not finish");
        }
        *crate::LockExt::locked(&SIGNING_IN) = false;
    });
    Ok(json!({"url": url}))
}

/// Finishes the browser flow: the code becomes tokens, the tokens name the account, and the account
/// replaces whatever was connected before.
async fn connect(hub: &Hub, ep: &Endpoint, client_id: &str, bot_id: &str, pending: oauth::Pending) -> Result<()> {
    let tokens = oauth::finish(ep, client_id, pending).await?;
    let me = client::me(ep, &tokens.access_token).await?;
    let user_id = me["data"]["id"].as_str().context("X sent no account id.")?.to_owned();
    let handle = me["data"]["username"].as_str().unwrap_or_default().trim().to_owned();
    anyhow::ensure!(poll::id_ok(&user_id), "X sent an account id the host cannot use.");
    anyhow::ensure!(!handle.is_empty(), "X sent no handle for that account.");
    let _guard = crate::LockExt::locked(&hub.store.connector_lock);
    save(
        &hub.store,
        &Account {
            generation: uuid::Uuid::new_v4().to_string(),
            user_id,
            handle,
            client_id: client_id.to_owned(),
            expires_at: crate::store::now_ms() + tokens.expires_in.saturating_mul(1000),
            access_token: tokens.access_token,
            refresh_token: tokens.refresh_token,
            bot_id: bot_id.to_owned(),
        },
    )?;
    // A different account starts its own watermark, and the old one's rows go with it.
    hub.store.kv_delete(SINCE_KEY)?;
    history::forget(&hub.store)?;
    set_state(&hub.store, "starting");
    Ok(())
}

/// What a client shows: who answers, how far the poller got, and its last state. Never a token.
fn status(hub: &Hub, store: &Store) -> Value {
    let account = load(store).ok().flatten();
    json!({
        "configured": account.is_some(),
        "handle": account.as_ref().map(|a| format!("@{}", a.handle)),
        "accountId": account.as_ref().map(|a| &a.user_id),
        "agentId": account.as_ref().map(|a| &a.bot_id),
        "agentName": account.as_ref().map(|a| hub.bot_name(&a.bot_id)),
        "sinceId": store.kv_read(SINCE_KEY).ok().flatten(),
        "state": worker::starting(store),
    })
}
