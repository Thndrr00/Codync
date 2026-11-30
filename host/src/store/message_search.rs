//! Searchable chat content shared by roster search and memory tools.

use super::entries::{ENTRY_COLS, row_entry};
use super::visibility::PUBLIC;
use super::{Entry, Store};
use crate::LockExt;
use anyhow::Result;
use std::fmt::Write as _;

impl Store {
    /// Chat-visible messages (the user's, final replies) in `bot_id`'s chat that
    /// contain every term (case-insensitive for ASCII), newest first, from `from` (a `seq`) back.
    // ponytail: substring scan, no index (CJK needs no tokenizer this way): 0.6 s over 180k messages of one bot.
    // An FTS5 trigram table once a bot's search passes a second.
    pub fn search_messages(&self, bot_id: &str, terms: &[String], from: Option<i64>, limit: i64) -> Result<Vec<Entry>> {
        let mut sql = format!(
            "SELECT {ENTRY_COLS} FROM entries WHERE bot_id = ?1 AND {PUBLIC} AND seq <= ?3 AND
               (kind = 'user' OR (kind = 'agent' AND json_extract(data, '$.final') = 1))"
        );
        for i in 0..terms.len() {
            let _ = write!(
                sql,
                " AND instr(codync_lower(CAST(COALESCE(json_extract(data, '$.text'), '') AS TEXT)), ?{}) > 0",
                i + 4
            );
        }
        sql.push_str(" ORDER BY seq DESC LIMIT ?2");
        let mut args: Vec<rusqlite::types::Value> =
            vec![bot_id.to_owned().into(), limit.into(), from.unwrap_or(i64::MAX).into()];
        args.extend(terms.iter().map(|t| t.to_lowercase().into()));
        let c = self.db.locked();
        let mut st = c.prepare(&sql)?;
        Ok(st.query_map(rusqlite::params_from_iter(args), row_entry)?.collect::<rusqlite::Result<_>>()?)
    }
}
