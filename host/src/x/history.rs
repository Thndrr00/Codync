//! What X delivered to this computer, kept so an agent can read an earlier conversation after a
//! restart.
//!
//! X has one account, so it keeps its own table and its own retention: the same 90 days and row
//! count the other channels use, and a disconnect clears it. The post's id is unique, so a post seen
//! twice leaves one row, and `answered` is what keeps a second reply off the same post.

use crate::store::Store;
use anyhow::Result;
use rusqlite::params;
use serde_json::{Value, json};
use std::fmt::Write as _;

const KEEP_MS: i64 = 90 * 24 * 60 * 60 * 1000;
const MAX_KEPT: i64 = 20_000;

/// One mention to keep, named after the account it reached.
pub(super) struct Incoming<'a> {
    /// The post's id; the same post twice leaves one row.
    pub id: &'a str,
    /// `@handle` of the person who wrote it.
    pub sender: &'a str,
    /// Their display name.
    pub name: &'a str,
    /// The conversation the post is in (`conversation_id`), or the post's own id.
    pub conversation: &'a str,
    pub text: &'a str,
    pub at: i64,
}

fn open(c: &rusqlite::Connection) -> Result<()> {
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS x_history(
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            chat TEXT NOT NULL,
            sender TEXT NOT NULL,
            name TEXT NOT NULL,
            text TEXT NOT NULL,
            post_id TEXT NOT NULL UNIQUE,
            answered INTEGER NOT NULL DEFAULT 0 CHECK(answered IN (0, 1)),
            at INTEGER NOT NULL);
         CREATE INDEX IF NOT EXISTS x_history_at ON x_history(at);",
    )?;
    Ok(())
}

/// Keeps one delivered mention before it becomes a bot turn. Answers whether it was a new row.
pub(super) fn remember(store: &Store, mention: &Incoming<'_>) -> Result<bool> {
    if mention.id.is_empty() {
        return Ok(false);
    }
    let conversation = if mention.conversation.is_empty() { mention.id } else { mention.conversation };
    store.with_connection(|c| {
        open(c)?;
        let inserted = c.execute(
            "INSERT OR IGNORE INTO x_history(chat, sender, name, text, post_id, at)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                format!("x:{conversation}"),
                mention.sender,
                mention.name,
                mention.text.trim(),
                mention.id,
                mention.at
            ],
        )? > 0;
        c.execute(
            "DELETE FROM x_history WHERE at < ?1
             OR id NOT IN (SELECT id FROM x_history ORDER BY id DESC LIMIT ?2)",
            params![mention.at.saturating_sub(KEEP_MS), MAX_KEPT],
        )?;
        Ok(inserted)
    })
}

/// Whether this post already got its reply, so a restart cannot answer it twice.
pub(super) fn answered(store: &Store, post_id: &str) -> Result<bool> {
    if post_id.is_empty() {
        return Ok(false);
    }
    store.with_connection(|c| {
        open(c)?;
        Ok(c.query_row("SELECT EXISTS(SELECT 1 FROM x_history WHERE post_id = ?1 AND answered = 1)", [post_id], |row| {
            row.get(0)
        })?)
    })
}

/// Notes that the post's reply went out.
pub(super) fn mark_answered(store: &Store, post_id: &str) -> Result<()> {
    store.with_connection(|c| {
        open(c)?;
        c.execute("UPDATE x_history SET answered = 1 WHERE post_id = ?1", [post_id])?;
        Ok(())
    })
}

/// The kept mentions holding every word of `words` (already lowercased), at or after `since` and at
/// or before `before`, newest first.
pub(crate) fn search(store: &Store, words: &[String], since: i64, before: i64, limit: usize) -> Result<Vec<Value>> {
    store.with_connection(|c| {
        open(c)?;
        let mut sql = "SELECT chat, sender, name, text, at FROM x_history WHERE at >= ?1 AND at <= ?2".to_owned();
        let mut bound: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(since), Box::new(before)];
        for word in words {
            // The word is matched as text: its own `%` and `_` must not become wildcards.
            bound.push(Box::new(format!("%{}%", word.replace(['%', '_'], ""))));
            let _ = write!(sql, " AND lower(text) LIKE ?{}", bound.len());
        }
        let _ = write!(sql, " ORDER BY id DESC LIMIT {limit}");
        let mut statement = c.prepare(&sql)?;
        let refs: Vec<&dyn rusqlite::ToSql> = bound.iter().map(|value| value.as_ref()).collect();
        let rows = statement.query_map(refs.as_slice(), |row| {
            Ok(json!({
                "chat": row.get::<_, String>(0)?,
                "from": row.get::<_, String>(1)?,
                "name": row.get::<_, String>(2)?,
                "text": row.get::<_, String>(3)?,
                "at": row.get::<_, i64>(4)?,
            }))
        })?;
        let mut out = Vec::with_capacity(limit);
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    })
}

/// Disconnecting the account deletes the mentions it kept.
pub(super) fn forget(store: &Store) -> Result<()> {
    store.with_connection(|c| {
        open(c)?;
        c.execute("DELETE FROM x_history", [])?;
        Ok(())
    })
}
