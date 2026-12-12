#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/usageSqlite.ts`
//! (Apache 2.0, OpenCode's reading adapted from T3 Code, MIT): which databases are read, the page
//! walk over rowids, which tables and columns are wanted, and the reads' limits. Only `botInsights` uses it.

use serde_json::{Value, json};

/// How long a read waits for a lock before giving up.
pub const BUSY_MS: u64 = 100;

/// Rows per statement.
pub const PAGE: i64 = 64;

/// The agent databases this reads.
pub const AGENTS: [&str; 2] = ["opencode", "copilot"];

/// OpenCode's main database.
pub const OPENCODE_DB: &str = "opencode.db";

/// Copilot CLI's database.
pub const COPILOT_DB: &str = "session-store.db";

/// Copilot's usage table.
pub const COPILOT_TABLE: &str = "assistant_usage_events";

/// Columns Copilot's query wants.
pub const COPILOT_COLUMNS: [&str; 9] = [
    "id",
    "session_id",
    "model",
    "input_tokens",
    "output_tokens",
    "cache_read_tokens",
    "cache_write_tokens",
    "token_details_json",
    "created_at",
];

/// Tables that may hold a session's folder.
pub const SESSION_TABLES: [&str; 2] = ["session", "session_v2"];

/// OpenCode's message tables, newest first in the walk.
pub const OPENCODE_TABLES: [&str; 2] = ["message", "session_message"];

/// Whether a file name is an OpenCode database (`opencode.db` or `opencode-<channel>.db`).
pub fn is_opencode_db(name: &str) -> bool {
    if name == OPENCODE_DB {
        return true;
    }
    let Some(rest) = name.strip_prefix("opencode-") else {
        return false;
    };
    let Some(channel) = rest.strip_suffix(".db") else {
        return false;
    };
    !channel.is_empty() && channel.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Database names ordered with `opencode.db` first, then by name.
pub fn order_databases(names: &[String]) -> Vec<String> {
    let mut out: Vec<String> = names.iter().filter(|name| is_opencode_db(name)).cloned().collect();
    out.sort_by(|a, b| match (a == OPENCODE_DB, b == OPENCODE_DB) {
        (true, true) => std::cmp::Ordering::Equal,
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        (false, false) => a.cmp(b),
    });
    out
}

/// Whether a table is one to read.
pub fn table_wanted(tables: &[String], table: &str) -> bool {
    tables.iter().any(|name| name == table)
}

/// Whether a table has a column.
pub fn column_wanted(columns: &[String], column: &str) -> bool {
    columns.iter().any(|name| name == column)
}

/// The where clauses OpenCode's read adds for a table.
pub fn opencode_where(table: &str, timed: bool) -> Vec<String> {
    let mut out = Vec::new();
    if table == "session_message" {
        out.push("type = 'assistant'".to_owned());
    }
    if timed {
        out.push("time_created >= ?".to_owned());
    }
    out
}

/// The select list OpenCode's read builds for a table.
pub fn opencode_select(has_id: bool, has_session: bool, timed: bool) -> String {
    format!(
        "{} AS id, {} AS session_id, data, {} AS created",
        if has_id { "id" } else { "NULL" },
        if has_session { "session_id" } else { "NULL" },
        if timed { "time_created" } else { "NULL" }
    )
}

/// The select list Copilot's read builds from the columns it has.
pub fn copilot_select(columns: &[String]) -> String {
    COPILOT_COLUMNS
        .iter()
        .map(
            |column| {
                if column_wanted(columns, column) { format!("\"{column}\"") } else { format!("NULL AS \"{column}\"") }
            },
        )
        .collect::<Vec<_>>()
        .join(", ")
}

/// The page bounds of a walk: the exclusive `after` and the inclusive `up_to` for one page.
pub fn page_bounds(first: i64, last: i64, after: i64) -> (i64, i64) {
    let up_to = (after + PAGE).min(last);
    (after, up_to)
}

/// The rowid after which nothing is left.
pub fn walk_done(last: i64, after: i64) -> bool {
    after >= last
}

/// A walk's first statement's `after`: one before the first rowid.
pub fn walk_start(first: i64) -> i64 {
    first.saturating_sub(1)
}

/// The where clauses of a rowid walk, with the given ones before it.
pub fn rowid_where(where_clauses: &[String]) -> Vec<String> {
    let mut out = where_clauses.to_vec();
    out.push("rowid > ?".to_owned());
    out.push("rowid <= ?".to_owned());
    out
}

/// Whether a rowid range has anything.
pub fn has_range(first: Option<i64>, last: Option<i64>) -> bool {
    matches!((first, last), (Some(first), Some(last)) if first <= last)
}

/// Whether a stored payload is a message worth parsing.
pub fn payload_ok(payload: Option<&Value>) -> bool {
    payload.is_some_and(Value::is_string)
}

/// Whether a message counts towards the summary (at or after the window's start).
pub fn in_window(created: i64, since_ms: i64) -> bool {
    created >= since_ms
}

/// A message's folder: the session's own, from the tables that have one.
pub fn session_folder<'a>(folders: &'a [(String, String)], session_id: Option<&str>) -> Option<&'a str> {
    let session_id = session_id?;
    folders.iter().find(|(id, _)| id == session_id).map(|(_, dir)| dir.as_str())
}

/// Whether a legacy storage file is worth reading at a moment.
pub fn legacy_file_fresh(mtime_ms: i64, since_ms: i64) -> bool {
    mtime_ms >= since_ms
}

/// A legacy file's message id, from its name without `.json`.
pub fn legacy_id(file_name: &str) -> Option<&str> {
    file_name.strip_suffix(".json")
}

/// The state a database read leaves behind: rows read, pages walked, whether it was skipped.
pub fn read_row(read: usize, page: usize, skipped: bool) -> Value {
    json!({"read": read, "page": page, "skipped": skipped})
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(rows: usize, databases: usize, skipped: usize) -> Vec<(&'static str, String)> {
    vec![
        ("rows", count_label(rows)),
        ("databases", count_label(databases)),
        ("skipped", count_label(skipped)),
        ("page", count_label(PAGE as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn databases() {
        assert_eq!(BUSY_MS, 100);
        assert_eq!(PAGE, 64);
        assert_eq!(AGENTS.len(), 2);
        assert_eq!(OPENCODE_DB, "opencode.db");
        assert_eq!(COPILOT_DB, "session-store.db");
        assert_eq!(COPILOT_TABLE, "assistant_usage_events");
        assert_eq!(COPILOT_COLUMNS.len(), 9);
        assert!(is_opencode_db("opencode.db"));
        assert!(is_opencode_db("opencode-beta.db"));
        assert!(is_opencode_db("opencode-a_1.db"));
        assert!(!is_opencode_db("opencode-.db"));
        assert!(!is_opencode_db("opencode.db-wal"));
        assert!(!is_opencode_db("session-store.db"));
        let names = vec!["zzz".to_owned(), "opencode-beta.db".to_owned(), "opencode.db".to_owned()];
        assert_eq!(order_databases(&names), ["opencode.db", "opencode-beta.db"]);
        assert!(order_databases(&[]).is_empty());
    }

    #[test]
    fn tables_and_columns() {
        let tables = vec!["message".to_owned(), "session".to_owned()];
        assert!(table_wanted(&tables, "message"));
        assert!(!table_wanted(&tables, "session_message"));
        let columns = vec!["id".to_owned(), "created_at".to_owned()];
        assert!(column_wanted(&columns, "id"));
        assert!(!column_wanted(&columns, "model"));
        assert_eq!(opencode_where("message", true), ["time_created >= ?"]);
        assert_eq!(opencode_where("session_message", false), ["type = 'assistant'"]);
        assert_eq!(opencode_where("session_message", true).len(), 2);
        assert_eq!(
            opencode_select(true, true, true),
            "id AS id, session_id AS session_id, data, time_created AS created"
        );
        assert_eq!(opencode_select(false, false, false), "NULL AS id, NULL AS session_id, data, NULL AS created");
        let select = copilot_select(&["id".to_owned(), "model".to_owned()]);
        assert!(select.contains("\"id\""));
        assert!(select.contains("NULL AS \"created_at\""));
        assert!(select.contains("\"model\""));
        assert_eq!(select.matches(',').count(), 8);
    }

    #[test]
    fn walk() {
        assert_eq!(page_bounds(1, 1000, 0), (0, 64));
        assert_eq!(page_bounds(1, 1000, 64), (64, 128));
        assert_eq!(page_bounds(1, 100, 64), (64, 100));
        assert_eq!(page_bounds(5, 10, 9), (9, 10));
        assert!(!walk_done(100, 64));
        assert!(walk_done(100, 100));
        assert!(walk_done(100, 120));
        assert_eq!(walk_start(1), 0);
        assert_eq!(walk_start(0), 0);
        assert_eq!(rowid_where(&["type = 'assistant'".to_owned()]).len(), 3);
        assert_eq!(rowid_where(&[])[0], "rowid > ?");
        assert!(has_range(Some(1), Some(10)));
        assert!(!has_range(Some(10), Some(1)));
        assert!(!has_range(None, Some(1)));
        assert!(!has_range(Some(1), None));
    }

    #[test]
    fn rows() {
        assert!(payload_ok(Some(&json!("{}"))));
        assert!(!payload_ok(Some(&json!(null))));
        assert!(!payload_ok(None));
        assert!(in_window(10, 5));
        assert!(in_window(5, 5));
        assert!(!in_window(4, 5));
        let folders = vec![("s1".to_owned(), "/bots/a".to_owned())];
        assert_eq!(session_folder(&folders, Some("s1")), Some("/bots/a"));
        assert_eq!(session_folder(&folders, Some("s2")), None);
        assert_eq!(session_folder(&folders, None), None);
        assert!(legacy_file_fresh(10, 5));
        assert!(!legacy_file_fresh(4, 5));
        assert_eq!(legacy_id("msg_1.json"), Some("msg_1"));
        assert_eq!(legacy_id("msg_1.txt"), None);
        let row = read_row(3, 1, false);
        assert_eq!(row["read"], 3);
        assert_eq!(row["skipped"], false);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(3, 2, 1).len(), 4);
    }
}
