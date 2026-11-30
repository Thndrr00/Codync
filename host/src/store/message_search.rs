//! Searchable chat content shared by roster search and memory tools.

use super::entries::{ENTRY_COLS, row_entry};
use super::visibility::PUBLIC;
use super::{Entry, Store};
use crate::LockExt;
use anyhow::Result;
use std::fmt::Write as _;

// Only call notices join ordinary public messages; other diagnostic notices remain excluded.
pub(super) const SEARCHABLE: &str = "(kind = 'user' OR (kind = 'agent' AND json_extract(data, '$.final') = 1)
    OR (kind = 'notice' AND (json_type(data, '$.callSeconds') = 'integer'
        OR json_extract(data, '$.source') = 'voice_decisions')))";

// json_each extracts spoken text rather than matching JSON property names or escaped Unicode.
pub(super) const SEARCH_TEXT: &str = "(COALESCE(json_extract(data, '$.text'), '') || char(10) ||
    COALESCE(json_extract(data, '$.voiceTranscriptText'), '') || char(10) ||
    COALESCE(json_extract(data, '$.callSummary'), '') || char(10) ||
    COALESCE(json_extract(data, '$.callNotes'), '') || char(10) ||
    COALESCE((SELECT group_concat(json_extract(value, '$.text'), char(10))
              FROM json_each(CASE WHEN json_type(data, '$.transcript') = 'array'
                                 THEN json_extract(data, '$.transcript') ELSE '[]' END)), '') || char(10) ||
    COALESCE((SELECT group_concat(value, char(10))
              FROM json_each(CASE WHEN json_type(data, '$.callActions') = 'array'
                                 THEN json_extract(data, '$.callActions') ELSE '[]' END)), ''))";

/// Plain text for a result excerpt, from the same fields searched by SQL.
pub(crate) fn excerpt(entry: &Entry, terms: &[String]) -> String {
    let mut parts = vec![entry.data["text"].as_str().unwrap_or_default().to_owned()];
    if let Some(text) = entry.data["voiceTranscriptText"].as_str() {
        parts.push(text.to_owned());
    }
    if let Some(text) = entry.data["callSummary"].as_str() {
        parts.push(text.to_owned());
    }
    if let Some(text) = entry.data["callNotes"].as_str() {
        parts.push(text.to_owned());
    }
    if let Some(lines) = entry.data["transcript"].as_array() {
        parts.extend(lines.iter().filter_map(|line| line["text"].as_str()).map(str::to_owned));
    }
    if let Some(actions) = entry.data["callActions"].as_array() {
        parts.extend(actions.iter().filter_map(Value::as_str).map(str::to_owned));
    }
    let text = parts.join("\n");
    // Work in characters: lowercasing can change the byte length of non-ASCII text.
    let chars: Vec<char> = text.chars().collect();
    let first = (0..chars.len())
        .find(|&i| {
            let tail: String = chars[i..].iter().take(256).collect();
            terms.iter().any(|term| tail.to_lowercase().starts_with(&term.to_lowercase()))
        })
        .unwrap_or(0);
    let start = first.saturating_sub(80);
    let mut snippet: String = chars.iter().skip(start).take(400).collect();
    if start > 0 {
        snippet.insert(0, '…');
    }
    snippet
}

impl Store {
    /// Chat-visible messages (the user's, final replies) in `bot_id`'s chat that
    /// contain every term (case-insensitive for ASCII), newest first, from `from` (a `seq`) back.
    // ponytail: substring scan, no index (CJK needs no tokenizer this way): 0.6 s over 180k messages of one bot.
    // An FTS5 trigram table once a bot's search passes a second.
    pub fn search_messages(&self, bot_id: &str, terms: &[String], from: Option<i64>, limit: i64) -> Result<Vec<Entry>> {
        let mut sql = format!(
            "SELECT {ENTRY_COLS} FROM entries WHERE bot_id = ?1 AND {PUBLIC} AND seq <= ?3 AND
               {SEARCHABLE}"
        );
        for i in 0..terms.len() {
            let _ = write!(sql, " AND instr(codync_lower(CAST({SEARCH_TEXT} AS TEXT)), ?{}) > 0", i + 4);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{BotConfig, EntryKind, Lane};
    use serde_json::json;

    #[test]
    fn calls_and_confirmed_notes_are_searchable_without_exposing_internal_entries() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let config: BotConfig = serde_json::from_value(json!({"id":"bot","name":"Bot"})).unwrap();
        store.save_bot(&config).unwrap();
        let lane = Lane::main("bot");
        let call = store
            .insert_entry(
                &lane,
                EntryKind::Notice,
                0,
                &json!({"text":"Release call", "callSeconds":12, "callSummary":"Árbol launch is set", "callActions":["Árbol review"],
                    "callNotes":"Árbol owner approved", "transcript":[{"from":"user","text":"Árbol launch"}]}),
            )
            .unwrap();
        let receipt = store
            .insert_entry(
                &lane,
                EntryKind::Notice,
                0,
                &json!({"text":"Voice chat", "callSeconds":3, "voiceTranscriptText":"User: Árbol follow-up"}),
            )
            .unwrap();
        let notes = store
            .insert_entry(
                &lane,
                EntryKind::Notice,
                0,
                &json!({"source":"voice_decisions", "text":"Owner-confirmed call decisions\nÁrbol approved"}),
            )
            .unwrap();
        store.insert_entry(&lane, EntryKind::Notice, 0, &json!({"text":"Árbol diagnostic"})).unwrap();
        store
            .insert_entry(
                &lane,
                EntryKind::Notice,
                0,
                &json!({"text":"Árbol hidden", "internal":true, "callSeconds":1}),
            )
            .unwrap();
        let terms = vec!["árbol".to_owned()];
        let roster = store.roster_search(&["bot".into()], &terms, i64::MAX, 10).unwrap();
        assert_eq!(roster.iter().map(|e| &e.id).collect::<Vec<_>>(), vec![&notes.id, &receipt.id, &call.id]);
        assert_eq!(store.search_messages("bot", &terms, None, 10).unwrap().len(), 3);
        assert!(excerpt(&call, &terms).contains("Árbol"));
        assert!(excerpt(&call, &terms).contains("owner approved"), "the notes are part of the searchable text");
        assert_eq!(store.roster_search(&["bot".into()], &terms, receipt.seq, 10).unwrap()[0].id, call.id);
    }
}
