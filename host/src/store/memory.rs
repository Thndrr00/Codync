//! The memory crate's tables live in this database. Each change is one transaction stamped with the next `rev`,
//! like every other mutation; see `codync_mem` and `chat::memory`.

use super::entries::{ENTRY_COLS, row_entry};
use super::visibility::PUBLIC;
use super::{Entry, Store, next_rev, now_ms};
use crate::LockExt;
use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};

impl Store {
    /// A memory change, in one transaction with its `rev`. The closure gets the time and the `rev` to stamp.
    pub fn memory_write<T>(
        &self,
        change: impl FnOnce(&Connection, i64, i64) -> codync_mem::store::Result<T>,
    ) -> Result<T> {
        let mut c = self.db.locked();
        let tx = c.transaction()?;
        let rev = next_rev(&tx)?;
        let out = change(&tx, now_ms(), rev)?;
        tx.execute("INSERT INTO kv(k, v) VALUES('memory.rev', ?1) ON CONFLICT(k) DO UPDATE SET v = ?1", [rev])?;
        tx.commit()?;
        Ok(out)
    }

    pub fn memory_read<T>(&self, read: impl FnOnce(&Connection) -> codync_mem::store::Result<T>) -> Result<T> {
        Ok(read(&self.db.locked())?)
    }

    /// The `rev` of the last memory change anywhere: clients fetch a bot's memory again when it moves.
    pub fn memory_rev(&self) -> i64 {
        self.kv_get("memory.rev").and_then(|v| v.parse().ok()).unwrap_or(0)
    }

    /// The person's last message in `bot_id`'s chat at or before `at`: what a memory written then came from.
    pub fn user_message_before(&self, bot_id: &str, at: i64) -> Result<Option<Entry>> {
        let c = self.db.locked();
        Ok(c.query_row(
            &format!(
                "SELECT {ENTRY_COLS} FROM entries WHERE bot_id = ?1 AND kind = 'user' AND {PUBLIC} AND created_at <= ?2
                 ORDER BY seq DESC LIMIT 1"
            ),
            params![bot_id, at],
            row_entry,
        )
        .optional()?)
    }

    /// The "I learned" notices about one memory note in one layer, newest first.
    pub fn memory_notices(&self, bot_id: &str, file: &str, shared: bool, limit: i64) -> Result<Vec<Entry>> {
        let c = self.db.locked();
        let mut st = c.prepare(&format!(
            "SELECT {ENTRY_COLS} FROM entries WHERE bot_id = ?1 AND kind = 'notice'
             AND json_extract(data, '$.memoryUndo.file') = ?2 AND json_extract(data, '$.memoryUndo.shared') = ?3
             ORDER BY seq DESC LIMIT ?4"
        ))?;
        Ok(st.query_map(params![bot_id, file, shared, limit], row_entry)?.collect::<rusqlite::Result<_>>()?)
    }
}
