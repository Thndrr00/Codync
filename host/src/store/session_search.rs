//! Session search corresponding to Hermes' `runtime_session_store.py/session_persistence.py`.
//! Adaptation: FTS5 candidates over Codync entries; existing visibility and substring rules stay authoritative.

use super::entries::NOT_REMOVED;
use super::entries::{ENTRY_COLS, row_entry};
use super::visibility::PUBLIC;
use super::{Entry, Store};
use crate::LockExt;
use anyhow::Result;
use rusqlite::{Connection, OptionalExtension};
use std::fmt::Write as _;

/// Marks the index as still filling, so an interrupted or failed backfill runs again at the next start.
const PENDING: &str = "session-search.backfill";

/// The notice row that says why a turn failed. openbot 0.85.0 #18249: it is a row of the chat,
/// so the agent reads it in its history and finds it by a search, not only the person.
const FAILED_NOTICE: &str = "(kind = 'notice' AND json_extract(data, '$.style') = 'error')";

/// Rowids per backfill transaction: a start never holds the write lock for one long statement.
const BATCH: i64 = 500;

const NOTE: &str = "INSERT INTO kv(k, v) VALUES('session-search.backfill', 'pending')
    ON CONFLICT(k) DO UPDATE SET v = 'pending'";

/// Creates the index and its triggers and starts its own backfill; entry inserts keep it current.
pub(super) fn open(c: &Connection) -> Result<()> {
    let exists: bool = c.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='session_search')",
        [],
        |r| r.get(0),
    )?;
    // openbot 0.85.0 conversation-search-worker: an index an earlier release left behind catches
    // up in its own task after open, and a failed fill is retried at the next start.
    let tx = c.unchecked_transaction()?;
    tx.execute_batch(
        "CREATE VIRTUAL TABLE IF NOT EXISTS session_search USING fts5(text, tokenize='trigram');
         CREATE TRIGGER IF NOT EXISTS session_search_insert AFTER INSERT ON entries
         WHEN new.kind = 'user' OR (new.kind = 'agent' AND json_extract(new.data, '$.final') = 1) BEGIN
           INSERT INTO session_search(rowid, text) VALUES(new.seq, CAST(COALESCE(json_extract(new.data, '$.text'), '') AS TEXT));
         END;
         CREATE TRIGGER IF NOT EXISTS session_search_update AFTER UPDATE OF data, kind ON entries
         WHEN old.kind = 'user' OR (old.kind = 'agent' AND json_extract(old.data, '$.final') = 1)
           OR new.kind = 'user' OR (new.kind = 'agent' AND json_extract(new.data, '$.final') = 1) BEGIN
           DELETE FROM session_search WHERE rowid=old.seq;
           INSERT INTO session_search(rowid, text)
             SELECT new.seq, CAST(COALESCE(json_extract(new.data, '$.text'), '') AS TEXT)
             WHERE new.kind = 'user' OR (new.kind = 'agent' AND json_extract(new.data, '$.final') = 1);
         END;
         CREATE TRIGGER IF NOT EXISTS session_search_delete AFTER DELETE ON entries BEGIN
           DELETE FROM session_search WHERE rowid=old.seq;
         END;",
    )?;
    if !exists {
        tx.execute(
            "INSERT INTO session_search(rowid, text)
             SELECT seq, CAST(COALESCE(json_extract(data, '$.text'), '') AS TEXT)
             FROM entries WHERE kind = 'user' OR (kind = 'agent' AND json_extract(data, '$.final') = 1)",
            [],
        )?;
    }
    tx.commit()?;
    if exists && can_index(c)? {
        // An earlier release indexed inside `open`; from here the index catches up on its own.
        c.execute(NOTE, [])?;
    }
    Ok(())
}

fn can_index(c: &Connection) -> Result<bool> {
    Ok(c.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='entries')", [], |r| r.get(0))?)
}

fn pending(c: &Connection) -> Result<bool> {
    Ok(c.query_row("SELECT v FROM kv WHERE k = ?1", [PENDING], |r| r.get::<_, String>(0)).optional()?.is_some())
}

/// One step of the backfill: indexes the next [`BATCH`] visible entries and returns whether it
/// finished. It replaces the one pass that only moved the index forward once, so an error now
/// leaves the pending marker and the next start continues. openbot 0.85.0 conversation-search-worker.ts
pub fn backfill_step(c: &Connection) -> Result<bool> {
    if !can_index(c)? || !pending(c)? {
        return Ok(true);
    }
    let from: Option<i64> = c
        .query_row(
            "SELECT rowid FROM entries
             WHERE (kind = 'user' OR (kind = 'agent' AND json_extract(data, '$.final') = 1))
               AND rowid > (SELECT COALESCE(MAX(rowid), 0) FROM session_search)
             ORDER BY rowid LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let Some(from) = from else {
        c.execute("DELETE FROM kv WHERE k = ?1", [PENDING])?;
        return Ok(true);
    };
    let tx = c.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO session_search(rowid, text)
         SELECT rowid, CAST(COALESCE(json_extract(data, '$.text'), '') AS TEXT) FROM entries
         WHERE (kind = 'user' OR (kind = 'agent' AND json_extract(data, '$.final') = 1)) AND rowid >= ?1
         ORDER BY rowid LIMIT ?2",
        rusqlite::params![from, BATCH],
    )?;
    tx.execute(NOTE, [])?;
    tx.commit()?;
    Ok(false)
}

/// ASCII terms of at least three letters are safe trigram candidates. Short terms and Unicode
/// keep the existing Unicode-lowercase substring path, including CJK queries shorter than three glyphs.
fn candidates(terms: &[String]) -> Option<String> {
    let terms: Vec<String> = terms
        .iter()
        .filter(|s| s.len() >= 3 && s.bytes().all(|b| b.is_ascii_alphanumeric()))
        .map(|s| format!("\"{s}\""))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" AND "))
}

/// The message search stops after this long and asks for narrower words; the time a search waits
/// for a free thread does not count. openbot 0.85.0 conversation-search.ts
pub const SEARCH_DEADLINE: std::time::Duration = std::time::Duration::from_secs(15);

/// The pure decision behind the search deadline: a search that has spent this long searching stops.
pub fn search_expired(elapsed: std::time::Duration) -> bool {
    elapsed >= SEARCH_DEADLINE
}

/// openbot 0.85.0 route-thread-message-search.ts: the deadline's own failure, so the API answers
/// 503 with the narrower-words text instead of a generic 400.
#[derive(Debug, Clone, Copy)]
pub struct SearchTimedOut;

impl std::fmt::Display for SearchTimedOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(SEARCH_TIMED_OUT)
    }
}

impl std::error::Error for SearchTimedOut {}

/// Fails with [`SearchTimedOut`] once a search has been running for the deadline.
pub fn expired(started: std::time::Instant) -> Result<()> {
    if search_expired(started.elapsed()) {
        return Err(SearchTimedOut.into());
    }
    Ok(())
}

impl Store {
    /// One batch of the index backfill under the store lock, so other writers interleave between
    /// batches instead of waiting for the whole index. openbot 0.85.0 conversation-search-worker.ts
    pub fn backfill_messages_step(&self) -> Result<bool> {
        backfill_step(&self.db.locked())
    }

    /// Visible messages containing every term, newest first, from `from` (a seq) back.
    pub fn search_messages(&self, bot_id: &str, terms: &[String], from: Option<i64>, limit: i64) -> Result<Vec<Entry>> {
        self.search_messages_between(bot_id, terms, from, limit, i64::MIN..i64::MAX)
    }

    /// The same search within a half-open range of Unix milliseconds.
    pub fn search_messages_between(
        &self,
        bot_id: &str,
        terms: &[String],
        from: Option<i64>,
        limit: i64,
        window: std::ops::Range<i64>,
    ) -> Result<Vec<Entry>> {
        let mut sql = format!(
            "SELECT {ENTRY_COLS} FROM entries WHERE bot_id = ?1 AND {PUBLIC} AND {NOT_REMOVED} AND seq <= ?3 AND created_at >= ?4 AND created_at < ?5 AND
               (kind = 'user' OR (kind = 'agent' AND json_extract(data, '$.final') = 1) OR {FAILED_NOTICE})"
        );
        for i in 0..terms.len() {
            write!(
                sql,
                " AND instr(codync_lower(CAST(COALESCE(json_extract(data, '$.text'), '') AS TEXT)), ?{}) > 0",
                i + 6
            )?;
        }
        let mut args: Vec<rusqlite::types::Value> = vec![
            bot_id.to_owned().into(),
            limit.into(),
            from.unwrap_or(i64::MAX).into(),
            window.start.into(),
            window.end.into(),
        ];
        args.extend(terms.iter().map(|t| t.to_lowercase().into()));
        if let Some(query) = candidates(terms) {
            args.push(query.into());
            // openbot 0.85.0 #18249: the row that says why a turn failed is part of the chat the
            // agent reads, so it is found by a search too. The trigram index does not hold those
            // rows; the per-term text checks above still decide whether one matches.
            write!(
                sql,
                " AND (seq IN (SELECT rowid FROM session_search WHERE session_search MATCH ?{}) OR {FAILED_NOTICE})",
                args.len()
            )?;
        }
        sql.push_str(" ORDER BY seq DESC LIMIT ?2");
        let c = self.db.locked();
        // openbot 0.85.0 conversation-search.ts: the deadline covers the query itself, not the
        // time spent waiting for the lock this search shares with the rest of the store.
        let started = std::time::Instant::now();
        let rows = {
            let mut st = c.prepare(&sql)?;
            st.query_map(rusqlite::params_from_iter(args), row_entry)?.collect::<rusqlite::Result<Vec<_>>>()?
        };
        expired(started)?;
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{EntryKind, Lane};
    use super::*;
    use rusqlite::params;
    use serde_json::json;

    #[test]
    fn hermes_fts_search_tracks_edits_and_deletions_without_exposing_internal_messages() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let lane = Lane::main("a");
        let first =
            store.insert_entry(&lane, EntryKind::User, 1, &json!({"text":"Yesterday we shipped Codync"})).unwrap();
        store.insert_entry(&Lane::main("b"), EntryKind::User, 1, &json!({"text":"shipped secret"})).unwrap();
        store.insert_entry(&lane, EntryKind::User, 2, &json!({"text":"shipped internal", "internal":true})).unwrap();
        store.insert_entry(&lane, EntryKind::Agent, 2, &json!({"text":"shipped draft", "final":false})).unwrap();
        let search = |term: &str| store.search_messages("a", &[term.to_owned()], None, 30).unwrap();
        assert_eq!(search("SHIPPED").iter().map(|e| &e.id).collect::<Vec<_>>(), [&first.id]);
        store.update_entry(&first.id, &json!({"text":"We released Codync"})).unwrap();
        assert!(search("shipped").is_empty());
        assert_eq!(search("released").len(), 1);
        store
            .with_connection(|c| {
                c.execute("DELETE FROM entries WHERE id=?1", params![first.id])?;
                Ok(())
            })
            .unwrap();
        assert!(search("released").is_empty());
    }

    #[test]
    fn hermes_search_preserves_short_unicode_and_literal_query_semantics() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        store
            .insert_entry(&Lane::main("a"), EntryKind::User, 1, &json!({"text":"你好 ÉCOLE alpha-beta OR done"}))
            .unwrap();
        for term in ["你好", "école", "alpha-beta", "OR", "alpha"] {
            assert_eq!(store.search_messages("a", &[term.to_owned()], None, 5).unwrap().len(), 1, "{term}");
        }
        assert!(store.search_messages("a", &["alpha OR missing".into()], None, 5).unwrap().is_empty());
    }

    #[test]
    fn the_row_that_says_why_a_turn_failed_is_part_of_the_chat_the_agent_reads() {
        // openbot 0.85.0 #18249: the agent reads the failure row in its history and finds it by a
        // search, so it knows why its turn ended without the person having to say it again.
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let lane = Lane::main("a");
        store.insert_entry(&lane, EntryKind::User, 1, &json!({"text":"run the build"})).unwrap();
        let failed = store
            .insert_entry(
                &lane,
                EntryKind::Notice,
                1,
                &json!({"text":"ChatGPT ended the turn with no answer. Send the message again.", "style":"error"}),
            )
            .unwrap();
        store.insert_entry(&lane, EntryKind::Notice, 1, &json!({"text":"a quiet note", "style":"info"})).unwrap();
        let history = store.search_messages("a", &[], None, 30).unwrap();
        assert!(history.iter().any(|e| e.id == failed.id), "the failure row is in the history");
        let found = store.search_messages("a", &["no answer".to_owned()], None, 30).unwrap();
        assert!(found.iter().any(|e| e.id == failed.id), "and a search finds it");
        assert!(
            store.search_messages("a", &["quiet".to_owned()], None, 30).unwrap().is_empty(),
            "a notice that is not a failure is not chat"
        );
    }

    #[test]
    fn hermes_fts_backfills_existing_entries_and_reopening_is_idempotent() {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE entries(seq INTEGER PRIMARY KEY, kind TEXT, data TEXT); CREATE TABLE kv(k TEXT PRIMARY KEY, v TEXT NOT NULL); INSERT INTO entries VALUES(1, 'user', '{\"text\":\"before migration\"}');").unwrap();
        open(&c).unwrap();
        open(&c).unwrap();
        let found: i64 = c
            .query_row("SELECT count(*) FROM session_search WHERE session_search MATCH 'migration'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(found, 1);
    }

    #[test]
    fn hermes_search_backfill_finishes_after_an_upgrade_and_a_timeout_stops_the_search() {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE entries(seq INTEGER PRIMARY KEY, kind TEXT, data TEXT); CREATE TABLE kv(k TEXT PRIMARY KEY, v TEXT NOT NULL);").unwrap();
        // An index an earlier release left behind never saw the rows added after it was built.
        c.execute_batch("INSERT INTO entries VALUES(1, 'user', '{\"text\":\"before\"}');").unwrap();
        open(&c).unwrap();
        c.execute_batch("INSERT INTO entries VALUES(2, 'user', '{\"text\":\"after the upgrade\"}');").unwrap();
        assert!(backfill_step(&c).unwrap(), "the pending marker finishes the index at the next start");
        let found: i64 = c
            .query_row("SELECT count(*) FROM session_search WHERE session_search MATCH 'upgrade'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(found, 1);
        assert!(search_expired(SEARCH_DEADLINE), "15 s of searching stops");
        assert!(!search_expired(SEARCH_DEADLINE - std::time::Duration::from_millis(1)));
    }

    #[test]
    fn hermes_history_date_windows_keep_both_boundaries_and_pagination() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        for (turn, at) in [(1, 10), (2, 20), (3, 30)] {
            let entry =
                store.insert_entry(&Lane::main("a"), EntryKind::User, turn, &json!({"text":"release"})).unwrap();
            store
                .with_connection(|c| {
                    c.execute("UPDATE entries SET created_at=?1 WHERE id=?2", params![at, entry.id])?;
                    Ok(())
                })
                .unwrap();
        }
        let entries = store.search_messages_between("a", &["release".into()], None, 10, 10..30).unwrap();
        assert_eq!(entries.iter().map(|e| e.created_at).collect::<Vec<_>>(), [20, 10]);
        let page = store.search_messages_between("a", &[], Some(entries[1].seq), 1, 10..30).unwrap();
        assert_eq!(page[0].created_at, 10);
    }
}
