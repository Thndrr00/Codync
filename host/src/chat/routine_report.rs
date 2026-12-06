//! A routine's repeated report appends to today's first post instead of making new unread messages
//! (agentes.chat ADR 0053). A pull-request routine can also be driven by a one-minute poll when no
//! webhook reaches it.

use serde_json::{Value, json};

pub const POLL_MS: i64 = 60_000;

/// `today_post` is the id of this routine's first post today, if it made one.
pub fn delivery(today_post: Option<&str>, text: &str, day: i64) -> Value {
    match today_post {
        Some(id) => json!({"appendTo": id, "unread": false, "day": day}),
        None => json!({"appendTo": Value::Null, "post": text, "unread": true, "day": day}),
    }
}

pub fn poll_due(last_at: i64, now: i64) -> bool {
    now.saturating_sub(last_at) >= POLL_MS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_report_today_appends_without_a_new_unread() {
        let d = delivery(Some("post-1"), "new finding", 10);
        assert_eq!(d["appendTo"], "post-1");
        assert_eq!(d["unread"], false);
    }

    #[test]
    fn the_first_report_of_a_day_posts_and_is_unread() {
        let d = delivery(None, "first finding", 10);
        assert!(d["appendTo"].is_null());
        assert_eq!(d["unread"], true);
        assert_eq!(d["post"], "first finding");
    }

    #[test]
    fn a_pull_request_poll_is_due_after_a_minute() {
        assert!(!poll_due(1000, 1000 + POLL_MS - 1));
        assert!(poll_due(1000, 1000 + POLL_MS));
    }
}
