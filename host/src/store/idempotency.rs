//! One successful answer per `(caller, method, Idempotency-Key)`.
//!
//! A claim is kept while its method runs, so a concurrent repeat waits instead of running twice.
//! Only a successful answer is replayed; a failed call drops its claim and may be retried.

use super::{Store, now_ms};
use crate::LockExt;
use anyhow::Result;
use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::Value;

/// How long a key may be replayed after its request first arrived.
pub(crate) const TTL_MS: i64 = 24 * 60 * 60 * 1000;
/// Rows kept: the oldest go first, so a busy host never grows without bound.
pub(crate) const MAX_ROWS: i64 = 2_000;
/// A claim with no answer after this long belonged to a request that never finished (the host
/// stopped mid-call), so a retry takes it over instead of waiting forever.
const CLAIM_LEASE_MS: i64 = 60_000;

/// What a request with a key should do now.
pub(crate) enum Begin {
    /// Nothing is known about this key: run the method and keep its answer.
    Run,
    /// The same request already succeeded: answer with what it said.
    Replay(String),
    /// The key belongs to a different request.
    Conflict,
    /// Another request with the same key and body is still running.
    InFlight,
}

pub(super) fn open(c: &rusqlite::Connection) -> Result<()> {
    c.execute_batch(include_str!("idempotency.sql"))?;
    Ok(())
}

impl Store {
    pub(crate) fn begin_idempotent_call(
        &self,
        caller: &str,
        method: &str,
        key: &str,
        body_hash: &str,
    ) -> Result<Begin> {
        let mut db = self.db.locked();
        let tx = db.transaction()?;
        let now = now_ms();
        tx.execute("DELETE FROM api_idempotency WHERE expires_at<=?1", [now])?;
        let existing = tx
            .query_row(
                "SELECT body_hash,answer,created_at FROM api_idempotency
                 WHERE caller=?1 AND method=?2 AND idempotency_key=?3",
                params![caller, method, key],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?, row.get::<_, i64>(2)?)),
            )
            .optional()?;
        let begin = match existing {
            None => {
                tx.execute(
                    "INSERT INTO api_idempotency
                     (caller,method,idempotency_key,body_hash,answer,created_at,expires_at)
                     VALUES(?1,?2,?3,?4,NULL,?5,?6)",
                    params![caller, method, key, body_hash, now, now + TTL_MS],
                )?;
                trim(&tx)?;
                Begin::Run
            }
            Some((hash, _, _)) if hash != body_hash => Begin::Conflict,
            Some((_, Some(answer), _)) => Begin::Replay(answer),
            Some((_, None, created_at)) if created_at + CLAIM_LEASE_MS > now => Begin::InFlight,
            Some(_) => {
                tx.execute(
                    "UPDATE api_idempotency SET body_hash=?4,created_at=?5,expires_at=?6
                     WHERE caller=?1 AND method=?2 AND idempotency_key=?3",
                    params![caller, method, key, body_hash, now, now + TTL_MS],
                )?;
                Begin::Run
            }
        };
        tx.commit()?;
        Ok(begin)
    }

    /// Keeps the answer a successful call gave, for the rest of its key's 24 hours.
    pub(crate) fn finish_idempotent_call(&self, caller: &str, method: &str, key: &str, answer: &Value) -> Result<()> {
        let answer = serde_json::to_string(answer)?;
        self.db.locked().execute(
            "UPDATE api_idempotency SET answer=?4
             WHERE caller=?1 AND method=?2 AND idempotency_key=?3 AND answer IS NULL",
            params![caller, method, key, answer],
        )?;
        Ok(())
    }

    /// A failed call leaves nothing behind: a retry with the same key runs it again.
    pub(crate) fn abandon_idempotent_call(&self, caller: &str, method: &str, key: &str) -> Result<()> {
        self.db.locked().execute(
            "DELETE FROM api_idempotency
             WHERE caller=?1 AND method=?2 AND idempotency_key=?3 AND answer IS NULL",
            params![caller, method, key],
        )?;
        Ok(())
    }
}

fn trim(tx: &Transaction<'_>) -> Result<()> {
    tx.execute(
        "DELETE FROM api_idempotency WHERE rowid NOT IN
         (SELECT rowid FROM api_idempotency ORDER BY created_at DESC, rowid DESC LIMIT ?1)",
        [MAX_ROWS],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn store() -> Store {
        Store::open(Path::new(":memory:")).expect("in-memory store")
    }

    fn rows(store: &Store) -> i64 {
        store
            .with_connection(|c| Ok(c.query_row("SELECT COUNT(*) FROM api_idempotency", [], |r| r.get(0))?))
            .expect("count")
    }

    #[test]
    fn a_key_replays_its_first_answer_and_refuses_another_body() {
        let store = store();
        assert!(matches!(store.begin_idempotent_call("local", "createBot", "k", "hash-a").expect("begin"), Begin::Run));
        store.finish_idempotent_call("local", "createBot", "k", &serde_json::json!({"id": "b1"})).expect("finish");
        match store.begin_idempotent_call("local", "createBot", "k", "hash-a").expect("begin") {
            Begin::Replay(answer) => assert_eq!(serde_json::from_str::<Value>(&answer).unwrap()["id"], "b1"),
            _ => panic!("the same request must replay"),
        }
        assert!(matches!(
            store.begin_idempotent_call("local", "createBot", "k", "hash-b").expect("begin"),
            Begin::Conflict
        ));
    }

    #[test]
    fn a_failed_call_leaves_no_answer_and_can_run_again() {
        let store = store();
        assert!(matches!(store.begin_idempotent_call("local", "send", "k", "hash").expect("begin"), Begin::Run));
        store.abandon_idempotent_call("local", "send", "k").expect("abandon");
        assert_eq!(rows(&store), 0);
    }

    #[test]
    fn an_expired_key_runs_again() {
        let store = store();
        store.begin_idempotent_call("local", "send", "k", "hash").expect("begin");
        store.finish_idempotent_call("local", "send", "k", &serde_json::json!({"entry": "e1"})).expect("finish");
        store
            .with_connection(|c| {
                c.execute("UPDATE api_idempotency SET expires_at=0", [])?;
                Ok(())
            })
            .expect("expire");
        assert!(matches!(store.begin_idempotent_call("local", "send", "k", "hash").expect("begin"), Begin::Run));
    }

    #[test]
    fn the_table_keeps_the_newest_rows_and_drops_the_oldest() {
        let store = store();
        for i in 0..=MAX_ROWS {
            let key = format!("k{i}");
            store.begin_idempotent_call("local", "send", &key, "hash").expect("begin");
        }
        assert_eq!(rows(&store), MAX_ROWS, "the table stays bounded");
        let kept: bool = store
            .with_connection(|c| {
                Ok(c.query_row(
                    "SELECT COUNT(*)>0 FROM api_idempotency WHERE idempotency_key=?1",
                    [format!("k{MAX_ROWS}")],
                    |r| r.get(0),
                )?)
            })
            .expect("newest kept");
        assert!(kept);
    }
}
