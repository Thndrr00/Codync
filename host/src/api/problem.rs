//! Failed API calls answer as RFC 9457 problem details.
//!
//! Every client already shows the `error` field, so it stays beside the standard fields: a client
//! that predates this reads the same sentence, and one that reads problem details gets `title` and
//! `detail` too.

use axum::http::StatusCode;
use serde_json::{Value, json};

pub const CONTENT_TYPE: &str = "application/problem+json";

pub fn body(status: StatusCode, detail: &str) -> Value {
    json!({
        "type": "about:blank",
        "title": status.canonical_reason().unwrap_or("Request failed"),
        "status": status.as_u16(),
        "detail": detail,
        "error": detail,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_keeps_the_sentence_its_reader_already_shows() {
        let body = body(StatusCode::FORBIDDEN, "this device isn't allowed");
        assert_eq!(body["status"], 403);
        assert_eq!(body["title"], "Forbidden");
        assert_eq!(body["type"], "about:blank");
        assert_eq!(body["detail"], "this device isn't allowed");
        assert_eq!(body["error"], body["detail"], "older clients read `error`");
    }

    #[test]
    fn an_uncommon_status_still_has_a_title() {
        assert_eq!(body(StatusCode::TOO_MANY_REQUESTS, "slow down")["title"], "Too Many Requests");
    }
}
