//! MCP servers at a session's start: what an agent says it loaded, and when to try again.
//!
//! OpenBot triage-15811: an agent that reports fewer servers than it was declared ran without
//! Codync's tools. OpenBot triage-18683: Claude gets a dropped app's tools back on the next
//! message. OpenBot triage-16316: a routine run waits about 30 seconds for a slow app instead of
//! losing its tools.

use super::Actor;
use anyhow::{Result, anyhow};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// How long a routine run waits for an MCP app that did not answer.
pub(super) const MCP_START_WAIT: Duration = Duration::from_secs(30);
/// How often that wait asks the app again.
const MCP_START_RETRY: Duration = Duration::from_secs(2);
/// The first retry of a session whose app dropped during the chat, then at most every 30 minutes.
pub(super) const MCP_TOOLS_RETRY: Duration = Duration::from_mins(1);
const MCP_TOOLS_RETRY_MAX: Duration = Duration::from_mins(30);

/// Server names a `session/new` or `session/load` reply says it loaded, when the agent reports
/// them at all. Only names are read — no tool or page content reaches here.
pub(super) fn reply_servers(reply: &Value) -> Option<Vec<String>> {
    match reply.get("mcpServers")? {
        Value::Object(map) => Some(map.keys().cloned().collect()),
        Value::Array(items) => Some(
            items
                .iter()
                .filter_map(|item| item["name"].as_str().or_else(|| item.as_str()).map(str::to_owned))
                .collect(),
        ),
        _ => None,
    }
}

/// The names Codync declared in `mcpServers` for the session.
pub(super) fn declared_servers(servers: &Value) -> Vec<String> {
    servers.as_array().into_iter().flatten().filter_map(|server| server["name"].as_str().map(str::to_owned)).collect()
}

/// Whether every declared tool was advertised as loaded. An agent that doesn't advertise its
/// servers is left alone; one that reports fewer did not load them.
pub(super) fn tools_loaded(advertised: Option<&[String]>, expected: &[String]) -> bool {
    advertised.is_none_or(|names| expected.iter().all(|name| names.contains(name)))
}

/// Whether a routine run should keep waiting for an app that has not answered yet. Chats keep
/// their behavior, and only Claude reports its servers through the adapter this waits on.
pub(super) fn waits_for_mcp_app(backend: &str, routine: bool, waited: Duration) -> bool {
    backend == "claude" && routine && waited < MCP_START_WAIT
}

/// Whether a reopened Claude session that still lacks a declared server should be opened again
/// on the next message (OpenBot triage-18683). The first retry is immediate; later ones back off
/// so an app that stays down does not reopen the session on every message.
pub(super) fn retry_tools_after_reopen(
    backend: &str,
    advertised: Option<&[String]>,
    expected: &[String],
    reopened_for_tools: bool,
    last_retry: Option<Instant>,
    now: Instant,
) -> bool {
    if backend != "claude" {
        return false;
    }
    // A report with every server loaded is proof. Without a report, only a reopen made to pick
    // up tools is worth one more try; an ordinary resume stays as it was.
    let missing = match advertised {
        Some(names) => !tools_loaded(Some(names), expected),
        None => reopened_for_tools,
    };
    if !missing {
        return false;
    }
    last_retry.is_none_or(|at| now.saturating_duration_since(at) >= MCP_TOOLS_RETRY)
}

impl Actor {
    /// Opens a routine run's session again while a declared app is missing, for about
    /// [`MCP_START_WAIT`] (OpenBot triage-16316). Returns the reply, its session id and what it
    /// reported as loaded; a chat, another agent or a complete report keeps the first reply.
    pub(super) async fn open_session_with_tools(
        &mut self,
        initial: Value,
        params: &Value,
    ) -> Result<(Value, String, Option<Vec<String>>, Vec<String>)> {
        let expected = declared_servers(&params["mcpServers"]);
        let mut res = initial;
        let mut sid = session_id(&res)?;
        let mut advertised = reply_servers(&res);
        let started = Instant::now();
        while !tools_loaded(advertised.as_deref(), &expected) {
            let waited = started.elapsed();
            if !waits_for_mcp_app(&self.cfg.backend, self.active_routine.is_some(), waited) {
                break;
            }
            // The reply's session already exists; close it before opening another.
            if self.conn.as_ref().is_some_and(|conn| conn.sessions.close) {
                let _ = self.request_with_timeout("session/close", json!({"sessionId": sid})).await;
            }
            tokio::time::sleep(MCP_START_RETRY.min(MCP_START_WAIT.saturating_sub(waited))).await;
            res = self.session_request("session/new", params.clone()).await?;
            sid = session_id(&res)?;
            advertised = reply_servers(&res);
        }
        Ok((res, sid, advertised, expected))
    }

    /// Before a routine or workflow run's session opens, ask each app that did not answer once
    /// more, for up to [`MCP_START_WAIT`] (OpenBot triage-16316). A chat is never held up, and a
    /// run whose apps are all healthy starts at once.
    pub(super) async fn settle_mcp_apps(&self) {
        if !waits_for_mcp_app(&self.cfg.backend, self.active_routine.is_some(), Duration::ZERO) {
            return;
        }
        let started = Instant::now();
        loop {
            let failed: Vec<String> = self
                .cfg
                .connectors
                .iter()
                .filter(|id| {
                    crate::market::verify::last_failure(&self.hub.store, id.as_str())
                        .is_some_and(|failure| failure["kind"] == "unreachable")
                })
                .cloned()
                .collect();
            if failed.is_empty() {
                return;
            }
            for id in &failed {
                let left = MCP_START_WAIT.saturating_sub(started.elapsed());
                if left.is_zero() {
                    return;
                }
                match tokio::time::timeout(left, crate::market::verify::verify(&self.hub.store, id, self.hub.port))
                    .await
                {
                    Ok(Ok(_)) => {
                        tracing::info!(connector = %id, "an MCP app answered before the routine run started")
                    }
                    Ok(Err(error)) => {
                        tracing::info!(connector = %id, error = format!("{error:#}"), "an MCP app still does not answer")
                    }
                    Err(_) => {
                        tracing::info!(connector = %id, "the routine run stopped waiting for an MCP app");
                        return;
                    }
                }
            }
            if !waits_for_mcp_app(&self.cfg.backend, true, started.elapsed()) {
                return;
            }
            tokio::time::sleep(MCP_START_RETRY.min(MCP_START_WAIT.saturating_sub(started.elapsed()))).await;
        }
    }
}

fn session_id(reply: &Value) -> Result<String> {
    reply["sessionId"]
        .as_str()
        .filter(|sid| !sid.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| anyhow!("agent returned no sessionId"))
}

/// The wait before another retry: one minute, doubling to at most 30 minutes. Kept pure so the
/// backoff is tested without a session.
pub(super) fn next_tools_retry(previous: Duration) -> Duration {
    (previous * 2).min(MCP_TOOLS_RETRY_MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_reply_with_every_declared_tool_is_loaded() {
        let expected = vec!["chat".to_owned(), "team".to_owned()];
        let advertised = vec!["extra".to_owned(), "team".to_owned(), "chat".to_owned()];
        assert!(tools_loaded(Some(&advertised), &expected));
        assert!(tools_loaded(None, &expected), "an agent that doesn't report isn't judged");
        assert!(tools_loaded(None, &[]), "nothing declared");
    }

    #[test]
    fn a_reply_missing_a_declared_tool_is_not_loaded() {
        let expected = vec!["chat".to_owned(), "team".to_owned()];
        assert!(!tools_loaded(Some(&["chat".to_owned()]), &expected));
        assert!(!tools_loaded(Some(&[]), &expected), "an empty report means none loaded");
        assert!(tools_loaded(Some(&[]), &[]), "no tools declared means nothing to check");
    }

    #[test]
    fn only_server_names_are_read_from_a_reply() {
        let object = json!({"sessionId": "s", "mcpServers": {"chat": {}, "team": {}}});
        assert_eq!(reply_servers(&object), Some(vec!["chat".to_owned(), "team".to_owned()]));
        let array = json!({"mcpServers": [{"name": "chat"}, {"name": "team"}]});
        assert_eq!(reply_servers(&array), Some(vec!["chat".to_owned(), "team".to_owned()]));
        assert_eq!(reply_servers(&json!({"sessionId": "s"})), None, "no report is not a failure");
        assert_eq!(
            declared_servers(&json!([{"name": "chat"}, {"name": "team"}])),
            vec!["chat".to_owned(), "team".to_owned()]
        );
    }

    #[test]
    fn only_a_routine_claude_run_waits_for_a_slow_app() {
        assert!(waits_for_mcp_app("claude", true, Duration::ZERO));
        assert!(waits_for_mcp_app("claude", true, MCP_START_WAIT - Duration::from_secs(1)));
        assert!(!waits_for_mcp_app("claude", true, MCP_START_WAIT), "about 30 seconds, then it starts");
        assert!(!waits_for_mcp_app("claude", false, Duration::ZERO), "chats do not change");
        assert!(!waits_for_mcp_app("codex", true, Duration::ZERO));
    }

    #[test]
    fn a_claude_session_that_lost_an_app_tries_again_on_the_next_message() {
        let expected = vec!["chat".to_owned(), "reports".to_owned()];
        let missing = vec!["chat".to_owned()];
        let now = Instant::now();
        assert!(retry_tools_after_reopen("claude", Some(&missing), &expected, false, None, now));
        assert!(
            !retry_tools_after_reopen(
                "claude",
                Some(&missing),
                &expected,
                false,
                Some(now - Duration::from_secs(30)),
                now
            ),
            "a retry waits a minute"
        );
        assert!(retry_tools_after_reopen("claude", Some(&missing), &expected, false, Some(now - MCP_TOOLS_RETRY), now));
        assert!(!retry_tools_after_reopen("claude", Some(&expected), &expected, true, None, now), "all loaded");
        assert!(
            !retry_tools_after_reopen("codex", Some(&missing), &expected, false, None, now),
            "only Claude reports its servers this way"
        );
        // A session opened to pick up tools and silent about its servers gets one more look.
        assert!(retry_tools_after_reopen("claude", None, &expected, true, None, now));
        assert!(!retry_tools_after_reopen("claude", None, &expected, false, None, now), "an ordinary resume");
    }

    #[test]
    fn a_stuck_app_is_retried_with_a_bounded_backoff() {
        assert_eq!(next_tools_retry(MCP_TOOLS_RETRY), Duration::from_mins(2));
        assert_eq!(next_tools_retry(Duration::from_mins(20)), MCP_TOOLS_RETRY_MAX);
        assert_eq!(next_tools_retry(Duration::from_mins(40)), MCP_TOOLS_RETRY_MAX);
    }
}
