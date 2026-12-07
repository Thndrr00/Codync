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

/// What a replay answered differently from the last call of the same routine with the same body:
/// the responses line by line, `−` the earlier answer and `+` this one. `None` when this is the
/// first such call or the answer is unchanged. Only kept (redacted) headers and the stored bodies
/// are read, so nothing secret can reach the comparison.
pub fn response_changes(hub: &Hub, bot: &str, call: &Call) -> Option<String> {
    let previous = recent(hub, bot, MAX_CALLS)
        .into_iter()
        .filter(|c| c.id != call.id && c.routine_id == call.routine_id && c.body == call.body)
        .filter(|c| c.at <= call.at)
        .max_by_key(|c| c.at)?;
    let before = serde_json::to_string_pretty(&previous.response).unwrap_or_default();
    let after = serde_json::to_string_pretty(&call.response).unwrap_or_default();
    super::compare::line_diff(&before, &after)
}

impl Routines {
    /// Sends call `call_id` (to one of `bot`'s routines) again. The host already checked who sent
    /// it, and the user asks for the replay, so it skips the key check. The routine must still be
    /// this bot's: a call from before it moved can't run another bot's routine.
    pub fn replay(&self, hub: &Hub, bot: &str, call_id: &str, same_key: bool) -> Result<Value> {
        let call = recent(hub, bot, MAX_CALLS).into_iter().find(|c| c.id == call_id).context("call not found")?;
        ensure!(!call.truncated, "this call's body wasn't kept whole, so it can't be replayed");
        ensure!(self.owns(bot, &call.routine_id), "this call's routine isn't on this bot anymore");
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
    use crate::remote::identity::Identity;
    use crate::store::{BotConfig, Store};
    use std::path::PathBuf;
    use std::sync::Arc;

    /// A hub with two agent bots and one webhook routine (`routine`) on `bot`.
    fn hub(name: &str) -> (Arc<Hub>, PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-webhook-log-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        for (id, bot) in [("bot", "Mika"), ("other", "Nori")] {
            let cfg: BotConfig =
                serde_json::from_value(json!({"id": id, "name": bot, "cwd": dir.display().to_string()})).unwrap();
            store.save_bot(&cfg).unwrap();
        }
        let hub =
            Hub::new(store, format!("webhook-log-{name}"), Identity::load_or_create(&dir).unwrap(), "t".into(), 0);
        let mut routine = super::super::tests::routine();
        routine.triggers = vec![super::super::Trigger::Webhook];
        hub.routines
            .change(&hub.store, |s| {
                s.routines.push(routine);
                Ok(())
            })
            .unwrap();
        (hub, dir)
    }

    fn headers(pairs: &[(&str, &str)]) -> hooks::Headers {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }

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

    #[test]
    fn a_delivery_is_kept_redacted_newest_first_for_its_bot() {
        let (hub, dir) = hub("record");
        let sent = headers(&[
            ("authorization", "Bearer secret"),
            ("content-type", "application/json"),
            ("idempotency-key", "d-1"),
        ]);
        hub.routines.receive(&hub, "routine", &sent, b"{\"source\":\"test\"}").unwrap();
        // Probing with an unknown routine id fills nothing.
        hub.routines.receive(&hub, "missing", &sent, b"{}").unwrap_err();
        let calls = recent(&hub, "bot", 10);
        assert_eq!(calls.len(), 1, "a call to an unknown routine is not kept");
        assert_eq!(calls[0].headers["authorization"], "[redacted]");
        assert_eq!(calls[0].headers["content-type"], "application/json");
        assert_eq!(calls[0].delivery_id.as_deref(), Some("d-1"));
        assert_eq!(calls[0].source, Source::Delivery);
        assert_eq!(calls[0].outcome, "ok");
        assert!(recent(&hub, "other", 10).is_empty(), "each bot sees only its own calls");

        // A refused call to a known routine is kept with its reason, newest first.
        let wrong = headers(&[("authorization", "Bearer nope")]);
        assert_eq!(hub.routines.receive(&hub, "routine", &wrong, b"{}").unwrap_err(), hooks::Refused::Unauthorized);
        let calls = recent(&hub, "bot", 10);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].outcome, "unauthorized");
        assert!(calls[0].response["error"].as_str().unwrap().contains("invalid webhook key"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_replay_returns_the_first_run_with_its_key_or_starts_one_with_a_new_key() {
        let (hub, dir) = hub("replay");
        let sent = headers(&[("authorization", "Bearer secret"), ("idempotency-key", "d-1")]);
        hub.routines.receive(&hub, "routine", &sent, b"{\"text\":\"one\"}").unwrap();
        let call = recent(&hub, "bot", 10)[0].clone();
        let first = hub.routines.state.locked().runs[0].id.clone();
        let same = hub.routines.replay(&hub, "bot", &call.id, true).unwrap();
        assert_eq!(same["run"]["id"], first.as_str(), "the same key returns its first run");
        // A routine runs one turn at a time: finish it before the new-key replay.
        hub.routines
            .change(&hub.store, |s| {
                s.runs[0].status = super::super::Status::Succeeded;
                s.runs[0].finished_at = Some(now_ms());
                Ok(())
            })
            .unwrap();
        let fresh = hub.routines.replay(&hub, "bot", &call.id, false).unwrap();
        assert_ne!(fresh["run"]["id"], first.as_str());
        assert!(fresh["run"]["deliveryId"].as_str().unwrap().starts_with("replay-"));
        let calls = recent(&hub, "bot", 10);
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[0].source, Source::Replay, "the replayed call is recorded too");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_replay_shows_what_its_response_changed_from_the_last_call() {
        let (hub, dir) = hub("response-diff");
        let sent = headers(&[("authorization", "Bearer secret"), ("idempotency-key", "d-1")]);
        hub.routines.receive(&hub, "routine", &sent, b"{\"text\":\"one\"}").unwrap();
        let first = recent(&hub, "bot", 10)[0].clone();
        assert_eq!(response_changes(&hub, "bot", &first), None, "the first call has nothing to compare");
        // The same body again, after the first run finished, starts a second run: the answer
        // names a different run, which the diff shows.
        hub.routines
            .change(&hub.store, |s| {
                s.runs[0].status = super::super::Status::Succeeded;
                s.runs[0].finished_at = Some(now_ms());
                Ok(())
            })
            .unwrap();
        let again = headers(&[("authorization", "Bearer secret"), ("idempotency-key", "d-2")]);
        hub.routines.receive(&hub, "routine", &again, b"{\"text\":\"one\"}").unwrap();
        let last = recent(&hub, "bot", 10)[0].clone();
        let diff = response_changes(&hub, "bot", &last).expect("the two answers differ");
        assert!(diff.contains('\u{2212}'), "{diff}");
        assert!(diff.contains('+'), "{diff}");
        assert!(!diff.contains("secret"), "a body's own text is what is compared, not a key: {diff}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_response_diff_never_reads_a_secret_header() {
        let (hub, dir) = hub("response-redaction");
        let sent = headers(&[("authorization", "Bearer secret-key-value"), ("content-type", "application/json")]);
        hub.routines.receive(&hub, "routine", &sent, b"{\"text\":\"x\"}").unwrap();
        let call = recent(&hub, "bot", 10)[0].clone();
        assert_eq!(call.headers["authorization"], "[redacted]", "the kept call redacts it");
        assert!(!serde_json::to_string(&call).unwrap().contains("secret-key-value"));
        // Nothing a diff could show comes from the secret: the kept call, and the page built from
        // it, carry `[redacted]` where the header was.
        let page = super::super::workbench_pages::webhooks(&hub, "bot");
        let text = serde_json::to_string(&page).unwrap();
        assert!(!text.contains("secret-key-value"), "the inspector page never shows the key");
        assert!(text.contains("[redacted]"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_replay_needs_the_routine_to_still_belong_to_the_bot() {
        let (hub, dir) = hub("moved");
        let sent = headers(&[("authorization", "Bearer secret"), ("idempotency-key", "d-1")]);
        hub.routines.receive(&hub, "routine", &sent, b"{}").unwrap();
        let call = recent(&hub, "bot", 10)[0].clone();
        hub.routines
            .change(&hub.store, |s| {
                s.routines.iter_mut().find(|r| r.id == "routine").unwrap().bot_id = "other".into();
                Ok(())
            })
            .unwrap();
        let refused = hub.routines.replay(&hub, "bot", &call.id, false).unwrap_err().to_string();
        assert!(refused.contains("isn't on this bot anymore"), "{refused}");
        assert_eq!(hub.routines.state.locked().runs.len(), 1, "no run starts on the bot that lost it");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_call_whose_body_was_cut_cannot_be_replayed() {
        let (hub, dir) = hub("cut");
        let sent = headers(&[("authorization", "Bearer secret"), ("idempotency-key", "d-1")]);
        let body = vec![b'x'; MAX_BODY + 1];
        hub.routines.receive(&hub, "routine", &sent, &body).unwrap_err();
        let call = recent(&hub, "bot", 10)[0].clone();
        assert!(call.truncated);
        let refused = hub.routines.replay(&hub, "bot", &call.id, false).unwrap_err().to_string();
        assert!(refused.contains("kept whole"), "{refused}");
        let _ = std::fs::remove_dir_all(dir);
    }
}
