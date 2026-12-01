//! Recent webhook calls, for the inspector: what each delivery sent (headers with secrets
//! redacted, body), what the host answered and how long it took. A call whose body was kept
//! whole can be replayed: with its own delivery id (a duplicate returns the run it started) or
//! with a new idempotency key (a fresh run).
use super::{Hub, LockExt, Routines, Value, hooks, json, now_ms};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::Duration;

const KEY: &str = "routines.webhookCalls.v1";
/// How many calls are kept, across every routine.
const MAX_CALLS: usize = 100;
/// How much of a body is kept; a longer one is shown cut and can't be replayed.
const MAX_BODY: usize = 16 * 1024;
/// Headers whose values prove who sent the call: never kept.
const SECRET_HEADERS: [&str; 4] = ["authorization", "x-hub-signature-256", "x-hub-signature", "cookie"];
/// The headers that name a delivery (`hooks::delivery_id`).
const DELIVERY_HEADERS: [&str; 3] = ["x-delivery-id", "x-github-delivery", "idempotency-key"];

/// Calls are read, changed and written whole: one at a time.
static LOCK: Mutex<()> = Mutex::new(());

/// Where a call came from.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    /// The local endpoint or the cloud's public one.
    Delivery,
    /// A replay from the inspector.
    Replay,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Call {
    pub id: String,
    pub routine_id: String,
    pub bot_id: String,
    pub at: i64,
    pub source: Source,
    pub headers: hooks::Headers,
    pub body: String,
    /// The body was cut, or wasn't text: it can't be replayed.
    pub truncated: bool,
    pub delivery_id: Option<String>,
    /// `ok`, or the refusal's code (`unauthorized`, `paused`, `busy`, `invalid`).
    pub outcome: String,
    pub response: Value,
    pub duration_ms: u64,
}

fn load(hub: &Hub) -> Vec<Call> {
    hub.store
        .kv_get(KEY)
        .and_then(|raw| {
            serde_json::from_str(&raw)
                .map_err(|e| tracing::warn!(error = %e, "unreadable webhook calls; starting over"))
                .ok()
        })
        .unwrap_or_default()
}

fn save(hub: &Hub, calls: &[Call]) -> Result<()> {
    hub.store.kv_set(KEY, &serde_json::to_string(calls)?)
}

/// The headers as kept: secrets redacted.
fn redacted(headers: &hooks::Headers) -> hooks::Headers {
    headers
        .iter()
        .map(|(k, v)| {
            let value = if SECRET_HEADERS.contains(&k.as_str()) { "[redacted]".to_owned() } else { v.clone() };
            (k.clone(), value)
        })
        .collect()
}

/// The body as kept, and whether it was kept whole.
fn kept_body(body: &[u8]) -> (String, bool) {
    match std::str::from_utf8(body) {
        Ok(text) if text.len() <= MAX_BODY => (text.to_owned(), false),
        Ok(text) => (super::compare::bounded(text, MAX_BODY), true),
        Err(_) => (format!("{} bytes that aren't text", body.len()), true),
    }
}

/// Records one call to routine `routine` (a known one; calls to unknown ids are not kept, so
/// probing can't fill the log).
pub(super) fn record(
    hub: &Hub,
    routine: &str,
    source: Source,
    headers: &hooks::Headers,
    body: &[u8],
    result: &Result<Value, hooks::Refused>,
    took: Duration,
) {
    let Some(bot) =
        hub.routines.state.locked().routines.iter().find(|r| r.id == routine && !r.deleted).map(|r| r.bot_id.clone())
    else {
        return;
    };
    let (body, truncated) = kept_body(body);
    let (outcome, response) = match result {
        Ok(value) => ("ok".to_owned(), value.clone()),
        Err(refused) => (refused.code().to_owned(), json!({"error": refused.to_string()})),
    };
    let call = Call {
        id: uuid::Uuid::new_v4().to_string(),
        routine_id: routine.to_owned(),
        bot_id: bot,
        at: now_ms(),
        source,
        delivery_id: hooks::delivery_id(headers).ok().flatten(),
        headers: redacted(headers),
        body,
        truncated,
        outcome,
        response,
        duration_ms: u64::try_from(took.as_millis()).unwrap_or(u64::MAX),
    };
    let _guard = LOCK.locked();
    let mut calls = load(hub);
    calls.push(call);
    let excess = calls.len().saturating_sub(MAX_CALLS);
    calls.drain(..excess);
    if let Err(error) = save(hub, &calls) {
        tracing::warn!(routine, error = format!("{error:#}"), "couldn't keep a webhook call");
    }
}

/// `bot`'s recent calls, newest first.
pub fn recent(hub: &Hub, bot: &str, limit: usize) -> Vec<Call> {
    let _guard = LOCK.locked();
    load(hub).into_iter().rev().filter(|c| c.bot_id == bot).take(limit).collect()
}

/// The headers a replay sends: the call's own, minus the secrets it never kept, with the
/// delivery id it had (`same_key`) or a new idempotency key.
fn replay_headers(call: &Call, same_key: bool) -> hooks::Headers {
    let mut headers: hooks::Headers = call
        .headers
        .iter()
        .filter(|(k, _)| !SECRET_HEADERS.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    if !same_key {
        for name in DELIVERY_HEADERS {
            headers.remove(name);
        }
        headers.insert("idempotency-key".into(), format!("replay-{}", uuid::Uuid::new_v4().simple()));
    }
    headers
}

impl Routines {
    /// Sends call `call_id` (to one of `bot`'s routines) again. The host already checked who sent
    /// it, and the user asks for the replay, so it skips the key check.
    pub fn replay(&self, hub: &Hub, bot: &str, call_id: &str, same_key: bool) -> Result<Value> {
        let call = recent(hub, bot, MAX_CALLS).into_iter().find(|c| c.id == call_id).context("call not found")?;
        ensure!(!call.truncated, "this call's body wasn't kept whole, so it can't be replayed");
        let headers = replay_headers(&call, same_key);
        let started = std::time::Instant::now();
        let result = self.deliver(hub, &call.routine_id, &headers, call.body.as_bytes());
        record(hub, &call.routine_id, Source::Replay, &headers, call.body.as_bytes(), &result, started.elapsed());
        result.map_err(|refused| anyhow::anyhow!("{refused}"))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn call(headers: &[(&str, &str)]) -> Call {
        Call {
            id: "c".into(),
            routine_id: "r".into(),
            bot_id: "b".into(),
            at: 0,
            source: Source::Delivery,
            headers: redacted(&headers.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()),
            body: "{}".into(),
            truncated: false,
            delivery_id: None,
            outcome: "ok".into(),
            response: Value::Null,
            duration_ms: 1,
        }
    }

    #[test]
    fn secrets_are_never_kept_or_replayed() {
        let c = call(&[
            ("authorization", "Bearer key"),
            ("x-hub-signature-256", "sha256=ab"),
            ("content-type", "application/json"),
        ]);
        assert_eq!(c.headers["authorization"], "[redacted]");
        assert_eq!(c.headers["content-type"], "application/json");
        let replayed = replay_headers(&c, true);
        assert!(!replayed.contains_key("authorization"));
        assert!(!replayed.contains_key("x-hub-signature-256"));
    }

    #[test]
    fn a_replay_keeps_its_delivery_id_or_takes_a_new_key() {
        let c = call(&[("x-github-delivery", "g-1")]);
        assert_eq!(replay_headers(&c, true)["x-github-delivery"], "g-1");
        let fresh = replay_headers(&c, false);
        assert!(!fresh.contains_key("x-github-delivery"));
        assert!(fresh["idempotency-key"].starts_with("replay-"));
        assert_eq!(hooks::delivery_id(&fresh).unwrap(), Some(fresh["idempotency-key"].clone()));
    }

    #[test]
    fn long_or_binary_bodies_are_kept_cut_and_not_replayable() {
        assert_eq!(kept_body(b"{\"a\":1}"), ("{\"a\":1}".to_owned(), false));
        assert!(kept_body(&vec![b'x'; MAX_BODY + 1]).1);
        assert!(kept_body(&[0xff, 0xfe]).1);
    }
}
