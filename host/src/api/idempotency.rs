//! Idempotent API writes, after OpenBot's `Idempotency-Key` convention: a request with a key runs
//! once per `(caller, method, key)` and a repeat within 24 hours replays its first answer.
//!
//! A request without the header behaves exactly as before. The key is checked around
//! [`crate::api::dispatch`], so no method has to know about it; a failed call is not kept, and the
//! same key with a different body is refused.

use crate::api::devices::Caller;
use crate::store::{Begin, Store};
use anyhow::{Result, bail};
use serde_json::Value;
use std::future::Future;

/// The header every client sends for a write it means to make once.
pub const HEADER: &str = "idempotency-key";
const MAX_KEY: usize = 128;
const CONFLICT: &str = "That Idempotency-Key was used for a different request. Send a new key.";
const IN_FLIGHT: &str = "That Idempotency-Key is still being handled. Retry in a moment.";

/// A repeat the host won't run: the key belongs to another request, or is still in flight.
#[derive(Debug)]
pub struct Refused(&'static str);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for Refused {}

/// Runs `once` for `(caller, method, key)`, replaying an answer already kept for the same body.
pub async fn execute<F, Fut>(
    store: &Store,
    caller: &Caller,
    method: &str,
    key: Option<&str>,
    body: &Value,
    once: F,
) -> Result<Value>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<Value>>,
{
    let Some(key) = key.filter(|key| !key.is_empty()) else { return once().await };
    if key.len() > MAX_KEY {
        bail!("Idempotency-Key must be 1–128 bytes");
    }
    let caller = caller.device_key();
    let body_hash = hash_body(body)?;
    match store.begin_idempotent_call(caller, method, key, &body_hash)? {
        Begin::Run => match once().await {
            Ok(answer) => {
                if let Err(error) = store.finish_idempotent_call(caller, method, key, &answer) {
                    // The write happened; losing its replay is better than reporting it as failed.
                    tracing::warn!(%error, method, "could not keep an idempotent answer");
                }
                Ok(answer)
            }
            Err(error) => {
                if let Err(dropped) = store.abandon_idempotent_call(caller, method, key) {
                    tracing::warn!(%dropped, method, "could not drop a failed idempotent call");
                }
                Err(error)
            }
        },
        Begin::Replay(answer) => Ok(serde_json::from_str(&answer)?),
        Begin::Conflict => Err(Refused(CONFLICT).into()),
        Begin::InFlight => Err(Refused(IN_FLIGHT).into()),
    }
}

/// The body's hash with object keys in one order, so the same request written with its keys in
/// another order is still the same request.
fn hash_body(body: &Value) -> Result<String> {
    let mut bytes = Vec::new();
    write_canonical(body, &mut bytes)?;
    Ok(crate::agent::registry::sha256_hex(&bytes))
}

fn write_canonical(value: &Value, out: &mut Vec<u8>) -> Result<()> {
    match value {
        Value::Object(fields) => {
            let mut keys: Vec<&String> = fields.keys().collect();
            keys.sort_unstable();
            out.push(b'{');
            for (at, key) in keys.into_iter().enumerate() {
                if at > 0 {
                    out.push(b',');
                }
                serde_json::to_writer(&mut *out, key)?;
                out.push(b':');
                write_canonical(&fields[key.as_str()], out)?;
            }
            out.push(b'}');
        }
        Value::Array(items) => {
            out.push(b'[');
            for (at, item) in items.iter().enumerate() {
                if at > 0 {
                    out.push(b',');
                }
                write_canonical(item, out)?;
            }
            out.push(b']');
        }
        other => serde_json::to_writer(&mut *out, other)?,
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::Path;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn store() -> Store {
        Store::open(Path::new(":memory:")).expect("in-memory store")
    }

    #[tokio::test]
    async fn a_repeated_key_replays_the_first_answer() {
        let store = store();
        let runs = AtomicU32::new(0);
        let body = json!({"name": "Ana"});
        let first = execute(&store, &Caller::Local, "createBot", Some("k1"), &body, || async {
            let run = runs.fetch_add(1, Ordering::SeqCst) + 1;
            Ok(json!({"bot": {"id": run}}))
        })
        .await
        .expect("first");
        let second = execute(&store, &Caller::Local, "createBot", Some("k1"), &body, || async {
            runs.fetch_add(1, Ordering::SeqCst);
            Ok(json!({"bot": {"id": 2}}))
        })
        .await
        .expect("replay");
        assert_eq!(first, second);
        assert_eq!(runs.load(Ordering::SeqCst), 1, "the method ran once");
    }

    #[tokio::test]
    async fn the_same_key_with_a_different_body_is_refused() {
        let store = store();
        execute(&store, &Caller::Local, "createBot", Some("k1"), &json!({"name": "Ana"}), || async {
            Ok(json!({"bot": {"id": "b1"}}))
        })
        .await
        .expect("first");
        let refusal = execute(&store, &Caller::Local, "createBot", Some("k1"), &json!({"name": "Bea"}), || async {
            Ok(json!({"bot": {"id": "b2"}}))
        })
        .await
        .expect_err("a different body must not replay");
        assert!(refusal.is::<Refused>());
        assert_eq!(refusal.to_string(), CONFLICT);
    }

    #[tokio::test]
    async fn a_body_written_with_its_keys_in_another_order_is_the_same_request() {
        let store = store();
        execute(
            &store,
            &Caller::Local,
            "createBot",
            Some("k1"),
            &json!({"name": "Ana", "description": "x"}),
            || async { Ok(json!({"bot": {"id": "b1"}})) },
        )
        .await
        .expect("first");
        let replay = execute(
            &store,
            &Caller::Local,
            "createBot",
            Some("k1"),
            &json!({"description": "x", "name": "Ana"}),
            || async { Ok(json!({"bot": {"id": "b2"}})) },
        )
        .await
        .expect("replay");
        assert_eq!(replay["bot"]["id"], "b1");
    }

    #[tokio::test]
    async fn an_expired_key_runs_the_method_again() {
        let store = store();
        let body = json!({});
        execute(&store, &Caller::Local, "runRoutine", Some("k1"), &body, || async { Ok(json!({"run": 1})) })
            .await
            .expect("first");
        store
            .with_connection(|c| {
                c.execute("UPDATE api_idempotency SET expires_at=0", [])?;
                Ok(())
            })
            .expect("expire");
        let again =
            execute(&store, &Caller::Local, "runRoutine", Some("k1"), &body, || async { Ok(json!({"run": 2})) })
                .await
                .expect("after expiry");
        assert_eq!(again["run"], 2);
    }

    #[tokio::test]
    async fn a_request_without_a_key_always_runs() {
        let store = store();
        let runs = AtomicU32::new(0);
        for _ in 0..2 {
            execute(&store, &Caller::Local, "send", None, &json!({}), || async {
                runs.fetch_add(1, Ordering::SeqCst);
                Ok(json!({}))
            })
            .await
            .expect("ran");
        }
        assert_eq!(runs.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_failed_call_is_not_kept_so_a_retry_can_succeed() {
        let store = store();
        let body = json!({});
        let failed =
            execute(&store, &Caller::Local, "send", Some("k1"), &body, || async { Err(anyhow::anyhow!("offline")) })
                .await;
        assert!(failed.is_err());
        let retried =
            execute(&store, &Caller::Local, "send", Some("k1"), &body, || async { Ok(json!({"entry": "e1"})) })
                .await
                .expect("a retry runs");
        assert_eq!(retried["entry"], "e1");
    }
}
