//! Where a conversation opens and which reply it reads from its top (agentes.chat, HASH 17d0ac85bb §Rule B).
//!
//! A conversation opens at its end. A reply written just before the screen opened but delivered by a
//! cached page afterwards must not drag the reader away from the end: only a message that truly
//! arrived while the screen was open lands its first line under the bar. The host decides this once;
//! every client renders the result.

use serde_json::{Value, json};

pub const ARRIVING_SLACK_MS: i64 = 2000;
pub const STICK_TO_END_THRESHOLD: f64 = 0.15;

/// A row with no timestamp, or one written no earlier than two seconds before opening, arrived now.
pub fn arrives_now(created: Option<i64>, opened_at: i64) -> bool {
    created.is_none_or(|at| at >= opened_at - ARRIVING_SLACK_MS)
}

/// Keys after the last key of the previous page that are still present and were not there before.
/// A prepended older page, a first load or a replaced list yields none.
pub fn appended_keys(previous: &[String], next: &[String]) -> Vec<String> {
    let Some(last) = previous.last() else { return Vec::new() };
    let Some(at) = next.iter().position(|key| key == last) else { return Vec::new() };
    next[at + 1..].iter().filter(|key| !previous.contains(key)).cloned().collect()
}

/// `None` means no message arrived: whatever waited before stays.
/// `Some(None)` means nothing waits now: stay at the end. `Some(Some(key))` is the reply to read.
pub fn read_from_top(appended: &[Value], landed: &[String], opened_at: i64) -> Option<Option<String>> {
    let mut result: Option<Option<String>> = None;
    for row in appended {
        if row["kind"] == "other" {
            continue;
        }
        let key = row["key"].as_str().unwrap_or("").to_owned();
        let mine = row["mine"] == true;
        if mine || landed.contains(&key) || !arrives_now(row["at"].as_i64(), opened_at) {
            result = Some(None);
        } else {
            result = Some(Some(key));
        }
    }
    result
}

pub fn decision(appended: &[Value], landed: &[String], opened_at: i64) -> Value {
    match read_from_top(appended, landed, opened_at) {
        None => json!({"changed": false, "readFrom": Value::Null}),
        Some(None) => json!({"changed": true, "readFrom": Value::Null}),
        Some(Some(key)) => json!({"changed": true, "readFrom": key}),
    }
}

fn owned(values: &[Value]) -> Vec<String> {
    values.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect()
}

pub fn from_body(body: &Value) -> Value {
    let appended = body["appended"].as_array().cloned().unwrap_or_default();
    let landed = owned(&body["landed"].as_array().cloned().unwrap_or_default());
    decision(&appended, &landed, body["openedAt"].as_i64().unwrap_or_else(crate::store::now_ms))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_delivered_from_a_cached_page_does_not_pull_the_reader_from_the_end() {
        let rows = [json!({"key": "old", "at": 1000, "kind": "text"})];
        assert_eq!(decision(&rows, &[], 5000)["readFrom"], Value::Null);
        assert_eq!(decision(&rows, &[], 5000)["changed"], true);
    }

    #[test]
    fn a_reply_written_while_open_is_read_from_its_top() {
        let rows = [json!({"key": "new", "at": 5000, "kind": "text"})];
        assert_eq!(decision(&rows, &[], 5000)["readFrom"], "new");
    }

    #[test]
    fn nothing_new_leaves_whatever_waited_untouched() {
        assert_eq!(decision(&[], &[], 5000)["changed"], false);
    }

    #[test]
    fn an_appended_page_after_the_last_known_key_is_the_only_one_counted() {
        let previous = ["a".to_owned(), "b".to_owned()];
        let next = ["older".to_owned(), "a".to_owned(), "b".to_owned(), "c".to_owned()];
        assert_eq!(appended_keys(&previous, &next), ["c"]);
        assert!(appended_keys(&[], &next).is_empty());
    }

    #[test]
    fn own_messages_and_lands_do_not_wait_to_be_read() {
        let rows = [
            json!({"key": "mine", "at": 5000, "kind": "text", "mine": true}),
            json!({"key": "seen", "at": 5000, "kind": "text"}),
        ];
        assert_eq!(decision(&rows, &["seen".to_owned()], 5000)["readFrom"], Value::Null);
    }
}
