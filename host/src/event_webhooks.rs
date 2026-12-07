//! Opt-in metadata-only event delivery for external automation: several signed subscriptions per
//! computer, each with its own address, event kinds, signing secret and delivery receipt.
use crate::{hub::Hub, store::Store};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};

/// The saved subscriptions, as `[{"id","url","events"}]`.
const SUBSCRIPTIONS: &str = "events.webhook.subscriptions";
/// The single webhook an earlier host saved; read once and kept as the `default` subscription, so
/// an upgrade never loses a configured address or its secret.
const LEGACY_CONFIG: &str = "events.webhook.config";
/// The kinds a subscription can ask for. The host names them so every client offers the same list.
const KINDS: &[&str] = &["bot", "entry", "artifact", "routine", "approval", "report"];
/// The first subscription keeps the earlier host's vault and receipt slots, so a saved secret is
/// not re-encrypted (or read) merely to upgrade. Every other one has its own `<slot>.<id>`.
const DEFAULT_ID: &str = "default";
const ATTEMPTS: u32 = 3;
const MAX_SUBSCRIPTIONS: usize = 8;

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Subscription {
    id: String,
    url: String,
    events: Vec<String>,
}

impl Subscription {
    fn wants(&self, kind: &str) -> bool {
        self.events.iter().any(|name| name == kind)
    }
}

pub(crate) async fn call(hub: &Arc<Hub>, method: &str, body: &Value) -> Result<Value> {
    match method {
        "eventWebhooks" => view(&hub.store),
        "setEventWebhook" => set(hub, body).await,
        "deleteEventWebhook" => delete(hub, body),
        other => bail!("Unknown event webhook method {other}"),
    }
}

/// The vault slot holding one subscription's signing secret.
fn secret_slot(id: &str) -> String {
    if id == DEFAULT_ID { "events.webhook.secret".into() } else { format!("events.webhook.secret.{id}") }
}

/// The receipt of one subscription's last delivery.
fn status_slot(id: &str) -> String {
    if id == DEFAULT_ID { "events.webhook.status".into() } else { format!("events.webhook.status.{id}") }
}

/// Every saved subscription, in the order the person added them. A host that upgraded from the
/// single webhook reads it as `default`; nothing is written until the next save.
fn saved(store: &Store) -> Result<Vec<Subscription>> {
    if let Some(raw) = store.kv_get(SUBSCRIPTIONS) {
        return serde_json::from_str(&raw).context("The saved event webhooks are unreadable");
    }
    let legacy = store
        .kv_get(LEGACY_CONFIG)
        .map(|raw| serde_json::from_str::<LegacyConfig>(&raw).context("The saved event webhook is unreadable"))
        .transpose()?;
    Ok(legacy
        .map(|legacy| Subscription { id: DEFAULT_ID.into(), url: legacy.url, events: legacy.events })
        .into_iter()
        .collect())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyConfig {
    url: String,
    events: Vec<String>,
}

fn write(store: &Store, subscriptions: &[Subscription]) -> Result<()> {
    store.kv_set(SUBSCRIPTIONS, &serde_json::to_string(subscriptions)?)?;
    // The single webhook an earlier host kept is now one row of this list.
    store.kv_delete(LEGACY_CONFIG)
}

/// One subscription as the apps see it: never the secret itself, only whether one is saved.
fn shown(store: &Store, subscription: &Subscription) -> Result<Value> {
    let status: Option<Value> =
        store.kv_get(&status_slot(&subscription.id)).map(|raw| serde_json::from_str(&raw)).transpose()?;
    Ok(json!({
        "id": subscription.id,
        "url": subscription.url,
        "events": subscription.events,
        "secret": store.kv_get(&secret_slot(&subscription.id)).is_some(),
        "lastDelivery": status,
    }))
}

fn view(store: &Store) -> Result<Value> {
    let subscriptions = saved(store)?;
    let shown: Vec<Value> =
        subscriptions.iter().map(|subscription| shown(store, subscription)).collect::<Result<_>>()?;
    // The first subscription is repeated flat: an app from before several webhooks read exactly
    // these fields, and it can still see (and remove) the one it saved.
    let first = shown.first().cloned().unwrap_or(Value::Null);
    Ok(json!({
        "subscriptions": shown,
        "kinds": KINDS,
        "url": first["url"].clone(),
        "events": first["events"].clone(),
        "secret": first["secret"].clone(),
        "lastDelivery": first["lastDelivery"].clone(),
    }))
}

/// `setEventWebhook {id?, url, events, secret?, create?}`: saves a subscription. With `id` it edits
/// that one; with `create` it adds a new one; with neither it edits the first saved subscription (or
/// adds the first), which is exactly what a client that knew only one webhook expects. An empty
/// `url` removes the one `id` names (or the first).
async fn set(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
    let url = body["url"].as_str().context("url is required")?.trim();
    let mut subscriptions = saved(&hub.store)?;
    let requested = body["id"].as_str().map(str::trim).filter(|id| !id.is_empty());
    let create = body["create"].as_bool() == Some(true);
    if url.is_empty() {
        // The earlier single webhook was "the" one to remove, so an app that never named an id
        // removes the subscription it was shown.
        let id = requested.map(str::to_owned).or_else(|| subscriptions.first().map(|s| s.id.clone()));
        let Some(id) = id else { return view(&hub.store) };
        ensure!(subscriptions.iter().any(|s| s.id == id), "That event webhook is not saved");
        subscriptions.retain(|s| s.id != id);
        write(&hub.store, &subscriptions)?;
        clear(&hub.store, &id)?;
        return view(&hub.store);
    }
    let (url, events) = checked(url, &body["events"])?;
    let id = match requested {
        Some(id) => {
            ensure!(subscriptions.iter().any(|s| s.id == id), "That event webhook is not saved");
            id.to_owned()
        }
        // No id and no `create`: edit the first, as a client from before several webhooks expects.
        None if !create && !subscriptions.is_empty() => subscriptions[0].id.clone(),
        None => {
            ensure!(subscriptions.len() < MAX_SUBSCRIPTIONS, "Use at most {MAX_SUBSCRIPTIONS} event webhooks");
            let id = uuid::Uuid::new_v4().to_string();
            subscriptions.push(Subscription { id: id.clone(), url: url.clone(), events: events.clone() });
            id
        }
    };
    ensure!(
        !subscriptions.iter().any(|s| s.id != id && s.url.eq_ignore_ascii_case(&url)),
        "That address already has an event webhook; edit it instead"
    );
    if let Some(secret) = body.get("secret") {
        let secret = secret.as_str().context("secret must be a string")?;
        ensure!(
            (32..=256).contains(&secret.len()) && !secret.chars().any(char::is_control),
            "Use a signing secret of 32–256 bytes without control characters"
        );
        crate::market::vault::unlock(hub.clone()).await.context("Unlocking event webhook credentials")?;
        crate::market::vault::write(&hub.store, &secret_slot(&id), secret)?;
    } else {
        ensure!(hub.store.kv_get(&secret_slot(&id)).is_some(), "A signing secret is required for a new event webhook");
    }
    if let Some(subscription) = subscriptions.iter_mut().find(|s| s.id == id) {
        subscription.url = url;
        subscription.events = events;
    }
    write(&hub.store, &subscriptions)?;
    // The address or its selection changed: the earlier receipt no longer describes it.
    hub.store.kv_delete(&status_slot(&id))?;
    view(&hub.store)
}

/// `deleteEventWebhook {id}`: removes one subscription and its secret.
fn delete(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
    let id = body["id"].as_str().context("id is required")?;
    let subscriptions = saved(&hub.store)?;
    ensure!(subscriptions.iter().any(|s| s.id == id), "That event webhook is not saved");
    let kept: Vec<Subscription> = subscriptions.into_iter().filter(|s| s.id != id).collect();
    write(&hub.store, &kept)?;
    clear(&hub.store, id)?;
    view(&hub.store)
}

fn clear(store: &Store, id: &str) -> Result<()> {
    store.kv_delete(&status_slot(id))?;
    store.kv_delete(&secret_slot(id))?;
    Ok(())
}

/// The address and kinds of one subscription, checked before it is saved.
fn checked(url: &str, events: &Value) -> Result<(String, Vec<String>)> {
    ensure!(url.len() <= 2048, "The webhook URL is too long");
    // The design checker names its own feature, so give this setting its own sentence.
    let url = crate::design::webhooks::checked_url(url).map_err(|_| {
        anyhow::anyhow!("Use an HTTPS address, or plain HTTP on this computer, without a password or #fragment")
    })?;
    let names: Vec<String> = serde_json::from_value(events.clone()).context("events must be an array of names")?;
    ensure!(!names.is_empty() && names.len() <= KINDS.len(), "Select at least one event kind");
    ensure!(names.iter().all(|name| KINDS.contains(&name.as_str())), "Select one of the event kinds this host offers");
    let events = KINDS.iter().filter(|name| names.iter().any(|n| n == **name)).map(|s| (*s).to_owned()).collect();
    Ok((url, events))
}

/// What kind a host event is for a subscription, or none when a webhook never carries it.
fn kind(event: &Value) -> Option<&'static str> {
    match event["type"].as_str()? {
        "bot" => Some("bot"),
        "artifact" => Some("artifact"),
        "routine" => Some("routine"),
        "report" => Some("report"),
        "entry" => {
            let entry = &event["entry"];
            if entry["kind"] == "permission" {
                // An approval card is its own kind: it needs a person, not a chat reader.
                match entry["data"]["status"].as_str() {
                    Some("pending" | "answered") => Some("approval"),
                    _ => None,
                }
            } else {
                Some("entry")
            }
        }
        _ => None,
    }
}

/// Never serialize the original event: it may contain messages, credentials or file paths.
fn metadata(event: &Value) -> Option<Value> {
    let kind = kind(event)?;
    let entity = match kind {
        "bot" => &event["bot"],
        "artifact" => &event["artifact"],
        "routine" => &event["routine"],
        "report" => &event["report"],
        _ => &event["entry"],
    };
    if kind == "entry" && !settled_message(entity) {
        return None;
    }
    let id = entity["id"].as_str()?;
    let rev = event["rev"].as_i64()?;
    let bot = if kind == "bot" { Some(id) } else { entity["botId"].as_str() };
    let mut payload = json!({"version":1,"id":uuid::Uuid::new_v4().to_string(),"event":kind,
        "at":crate::store::now_ms(),"rev":rev,"entityId":id,"botId":bot});
    let state = match kind {
        "approval" => entity["data"]["status"].as_str(),
        "routine" | "report" => entity["state"].as_str(),
        _ => None,
    };
    if let Some(state) = state {
        payload["state"] = state.into();
    }
    // A run belongs to its routine; the id lets a receiver read the routine's history.
    if kind == "routine"
        && let Some(routine) = entity["routineId"].as_str()
    {
        payload["routineId"] = routine.into();
    }
    Some(payload)
}

/// Chat messages once they settle: the user's, a final reply, and call or decision notices.
/// Streaming updates, tools, thoughts and internal entries would flood a receiver with ids it
/// can't use.
fn settled_message(entry: &Value) -> bool {
    let data = &entry["data"];
    if crate::store::is_internal(data) {
        return false;
    }
    match entry["kind"].as_str() {
        Some("user") => true,
        Some("agent") => data["final"] == true,
        Some("notice") => data["callSeconds"].is_u64() || data["source"] == "voice_decisions",
        _ => false,
    }
}

/// Best-effort live delivery to every subscription that wants the event, bounded by the hub's
/// broadcast buffer. No event history is exported.
pub(crate) async fn run(hub: Arc<Hub>) {
    let mut events = hub.events.subscribe();
    loop {
        let event = match events.recv().await {
            Ok(event) => event,
            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            Err(tokio::sync::broadcast::error::RecvError::Lagged(count)) => {
                tracing::warn!(count, "event webhook fell behind; use SSE catch-up to reconcile");
                continue;
            }
        };
        let Some(payload) = metadata(&event) else { continue };
        if let Err(error) = fan_out(&hub, &payload).await {
            tracing::warn!(error = format!("{error:#}"), "event webhook delivery failed");
        }
    }
}

/// Delivers one event to each subscription that selected its kind.
pub(crate) async fn fan_out(hub: &Arc<Hub>, payload: &Value) -> Result<()> {
    let store = &hub.store;
    let kind = payload["event"].as_str().unwrap_or_default();
    let wanted: Vec<Subscription> = saved(store)?.into_iter().filter(|s| s.wants(kind)).collect();
    if wanted.is_empty() {
        return Ok(());
    }
    // After a restart the vault key is not cached until something unlocks it.
    crate::market::vault::unlock(hub.clone()).await.context("Unlocking event webhook credentials")?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let delays = retry_delays();
    for subscription in wanted {
        let Some(secret) = crate::market::vault::read(store, &secret_slot(&subscription.id))
            .with_context(|| format!("Reading the signing secret of {}", subscription.url))?
        else {
            tracing::warn!(url = subscription.url.as_str(), "event webhook has no signing secret; not delivered");
            continue;
        };
        if let Err(error) = deliver(hub, &client, &subscription, &secret, payload, &delays).await {
            tracing::warn!(
                url = subscription.url.as_str(),
                error = format!("{error:#}"),
                "event webhook delivery failed"
            );
        }
    }
    Ok(())
}

async fn deliver(
    hub: &Arc<Hub>,
    client: &reqwest::Client,
    subscription: &Subscription,
    secret: &str,
    payload: &Value,
    delays: &[Duration],
) -> Result<()> {
    let store = &hub.store;
    // Disabling or replacing an endpoint stops its outstanding retries.
    let unchanged = || saved(store).is_ok_and(|rows| rows.iter().any(|row| row == subscription));
    let attempted = post(client, &subscription.url, secret, payload, delays, unchanged).await;
    if attempted.cancelled {
        // The address or the selection changed: this delivery no longer belongs to anyone.
        return Ok(());
    }
    // Keep no response body or URL in the receipt; either can contain private data.
    store.kv_set(
        &status_slot(&subscription.id),
        &json!({"id":payload["id"],"at":crate::store::now_ms(),
        "event":payload["event"],"rev":payload["rev"],"attempts":attempted.attempts,
        "state":if attempted.delivered {"delivered"} else {"failed"},"httpStatus":attempted.status})
        .to_string(),
    )?;
    if attempted.delivered {
        return Ok(());
    }
    bail!("Receiver did not accept the event (HTTP {:?})", attempted.status)
}

/// The waits between the first event and its two retries: one second, then two.
fn retry_delays() -> Vec<Duration> {
    (1..ATTEMPTS).map(|attempt| Duration::from_secs(u64::from(attempt))).collect()
}

struct Attempted {
    delivered: bool,
    status: Option<u16>,
    attempts: u32,
    /// The endpoint or its selection changed while a retry was waiting.
    cancelled: bool,
}

/// Delivers one event with the retry policy, and answers what the last attempt saw. `may_continue`
/// is asked before every attempt, so disabling or replacing the endpoint stops a retry already
/// waiting; `delays` is the wait after each failed attempt, in order.
async fn post(
    client: &reqwest::Client,
    url: &str,
    secret: &str,
    payload: &Value,
    delays: &[Duration],
    mut may_continue: impl FnMut() -> bool,
) -> Attempted {
    let body = payload.to_string();
    let signature = crate::design::webhooks::signature(secret, body.as_bytes());
    let mut status = None;
    let mut attempts = 0;
    for attempt in 1..=ATTEMPTS {
        if !may_continue() {
            return Attempted { delivered: false, status, attempts, cancelled: true };
        }
        attempts = attempt;
        let response = client
            .post(url)
            .header("Content-Type", "application/json")
            .header("X-Codync-Signature", &signature)
            .body(body.clone())
            .send()
            .await;
        status = response.as_ref().ok().map(|r| r.status().as_u16());
        if response.as_ref().is_ok_and(|r| r.status().is_success()) {
            return Attempted { delivered: true, status, attempts, cancelled: false };
        }
        if !retryable(status) {
            break;
        }
        if let Some(delay) = delays.get(attempt as usize - 1).filter(|_| attempt < ATTEMPTS) {
            tokio::time::sleep(*delay).await;
        }
    }
    Attempted { delivered: false, status, attempts, cancelled: false }
}

/// A refusal the receiver means (a bad request, a missing endpoint) is not retried; 408, 429 and
/// everything else (a 5xx, a connection error) is.
fn retryable(status: Option<u16>) -> bool {
    !status.is_some_and(|s| (400..500).contains(&s) && s != 408 && s != 429)
}

#[cfg(test)]
mod tests;
