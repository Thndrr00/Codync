//! Conversation outline: one row per turn with the tools, artifacts, approvals and errors that turn carried.
//! Clients use it to jump, fold and see where a conversation's time went.

use super::{Entry, Store, visibility::PUBLIC};
use crate::LockExt;
use anyhow::Result;
use rusqlite::params;

impl Store {
    /// Every visible entry of `bot`'s chat (or side conversation `thread`) in its newest `limit` entries,
    /// oldest first; all kinds, so tools and cards are part of the outline.
    pub fn outline_entries(&self, bot_id: &str, thread: Option<&str>, limit: i64) -> Result<Vec<Entry>> {
        let c = self.db.locked();
        let mut st = c.prepare(&format!(
            "SELECT {ENTRY_COLS} FROM entries WHERE bot_id = ?1 AND {PUBLIC} AND thread_id IS ?2
             ORDER BY seq DESC LIMIT ?3",
            ENTRY_COLS = super::entries::ENTRY_COLS
        ))?;
        let mut rows: Vec<Entry> = st
            .query_map(params![bot_id, thread, limit.clamp(1, 4000)], super::entries::row_entry)?
            .collect::<rusqlite::Result<_>>()?;
        rows.reverse();
        Ok(rows)
    }
}
