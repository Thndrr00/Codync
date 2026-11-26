//! The `OpenDesign` studio's own MCP server, as the host observes it: which HTTP endpoint answers a
//! handshake, every tool it lists, and which of those tools write.
//!
//! MCP has no call that turns tools on or off: a client asks `tools/list` and every listed tool may
//! be called. "Requesting the write tools" is therefore reading the list the daemon really serves and
//! recording the writers in the connector's policy catalog ([`request_writes`]). Only names the
//! server actually lists are recorded; a build that renames one is never guessed at, and the
//! policy's name-based check ([`crate::mcp::policy::is_write`]) keeps every writer at Ask whether or
//! not the server annotated it read-only.

use crate::egress::{self, Policy};
use crate::mcp::policy::{DESIGN_CONNECTOR, is_write};
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::time::Duration;

/// Each handshake or listing is a local request; five seconds is generous for one.
const TIMEOUT: Duration = Duration::from_secs(5);
/// A tool catalog larger than this is not the studio, and is refused rather than buffered.
const MAX_BODY: usize = 2 * 1024 * 1024;
/// Events read from one SSE answer before giving up on the reply.
const MAX_EVENTS: usize = 200;

/// What a studio's MCP endpoint said: the path that handshook, and the tools it listed (`None` when
/// the listing itself failed, so a caller can tell "no writers" from "couldn't ask").
pub struct Surface {
    pub path: String,
    pub tools: Option<Vec<String>>,
}

/// The endpoint that answers an MCP handshake, `/api/mcp` first then `/mcp` (neither path is pinned
/// by an upstream release yet). `Ok(None)` means the daemon answered but speaks no MCP; an error means
/// the probe couldn't ask.
pub async fn surface(base: &str, token: &str) -> Result<Option<Surface>> {
    let mut answered = false;
    let mut failure = None;
    for path in ["/api/mcp", "/mcp"] {
        let url = format!("{base}{path}");
        match handshake(&url, token).await {
            Ok(Some(session)) => {
                let tools = match list_tools(&url, token, session.0.as_deref()).await {
                    Ok(tools) => Some(tools),
                    Err(error) => {
                        tracing::warn!(error = format!("{error:#}"), "listing the studio's MCP tools");
                        None
                    }
                };
                return Ok(Some(Surface { path: path.to_owned(), tools }));
            }
            Ok(None) => answered = true,
            Err(error) => failure = Some(error),
        }
    }
    match failure {
        Some(error) if !answered => Err(error),
        _ => Ok(None),
    }
}

/// Records the studio's own write tools in `open-design`'s policy catalog: each then appears under
/// Tools & requests and waits for the owner's approval (the default is Ask; a server annotation
/// never auto-approves one). Answers the names that were recorded, so the caller can log what the
/// daemon really offers.
pub fn request_writes(store: &Store, surface: &Surface) -> Result<Vec<String>> {
    let Some(tools) = &surface.tools else { bail!("the studio listed no tools, so its write tools stay unknown") };
    let writers: Vec<Value> = tools
        .iter()
        .filter(|name| is_write(DESIGN_CONNECTOR, name.as_str()))
        .map(|name| json!({"name": name, "annotations": {"readOnlyHint": false}}))
        .collect();
    let names: Vec<String> = writers.iter().filter_map(|tool| tool["name"].as_str()).map(str::to_owned).collect();
    if !names.is_empty() {
        store.observe_mcp_tools(DESIGN_CONNECTOR, &writers)?;
        tracing::info!(tools = ?names, "OpenDesign write tools wait for an approval");
    }
    Ok(names)
}

/// A handshake that succeeded; the session is the id the server issued, when it issued one.
struct Session(Option<String>);

/// The endpoint answered, but not as a streamable-HTTP MCP server (a plain 404 or 405).
#[derive(Debug)]
struct NoEndpoint;

impl std::fmt::Display for NoEndpoint {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the endpoint speaks no MCP")
    }
}

impl std::error::Error for NoEndpoint {}

/// One `initialize` request. Anything that isn't a JSON-RPC result with a server identity means the
/// endpoint isn't an MCP server.
async fn handshake(url: &str, token: &str) -> Result<Option<Session>> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": crate::mcp::PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": {"name": "codync", "version": env!("CARGO_PKG_VERSION")},
        },
    });
    let (session, replies) = match send(url, token, None, &body).await {
        Ok(answer) => answer,
        Err(error) if error.downcast_ref::<NoEndpoint>().is_some() => return Ok(None),
        Err(error) => return Err(error),
    };
    let answered = replies.iter().any(|reply| {
        reply.get("result").is_some_and(|result| {
            result.get("serverInfo").is_some_and(Value::is_object)
                || result.get("protocolVersion").is_some_and(Value::is_string)
        })
    });
    Ok(answered.then_some(Session(session)))
}

/// Completes the handshake and answers every tool name the server lists.
async fn list_tools(url: &str, token: &str, session: Option<&str>) -> Result<Vec<String>> {
    // The spec's `notifications/initialized`; a server that doesn't need it still lists its tools.
    let (session, _) =
        send(url, token, session, &json!({"jsonrpc":"2.0","method":"notifications/initialized"})).await?;
    let request = json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}});
    let (_, replies) = send(url, token, session.as_deref(), &request).await?;
    let tools =
        replies.iter().find_map(|reply| reply["result"]["tools"].as_array()).context("the studio listed no tools")?;
    ensure!(tools.len() <= 1000, "the studio's tool catalog is larger than this host reads");
    Ok(tools.iter().filter_map(|tool| tool["name"].as_str()).map(str::to_owned).collect())
}

/// One JSON-RPC message over streamable HTTP, answering the session id the server handed back and
/// every message of the reply (a JSON body, or the events of an SSE stream).
async fn send(url: &str, token: &str, session: Option<&str>, message: &Value) -> Result<(Option<String>, Vec<Value>)> {
    let client = egress::client(Policy::UserChosen, url).await?;
    let mut request = client
        .post(url)
        .bearer_auth(token)
        .header("accept", "application/json, text/event-stream")
        .json(message)
        .timeout(TIMEOUT);
    if let Some(session) = session {
        request = request.header("mcp-session-id", session);
    }
    let response = request.send().await.context("talking to the studio's MCP endpoint")?;
    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND || status == reqwest::StatusCode::METHOD_NOT_ALLOWED {
        return Err(NoEndpoint.into());
    }
    ensure!(status.is_success(), "the studio's MCP endpoint answered {status}");
    let next = response
        .headers()
        .get("mcp-session-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        .or_else(|| session.map(str::to_owned));
    if super::is_sse(&response) {
        let id = message.get("id").filter(|id| !id.is_null()).cloned();
        let mut replies = Vec::new();
        let mut events = super::Events::new(response);
        while replies.len() < MAX_EVENTS {
            let Some(event) = events.next().await? else { break };
            let Some(value) = super::sse_data(&event) else { continue };
            let done = id.as_ref().is_some_and(|id| value.get("id") == Some(id) && value.get("method").is_none());
            replies.push(value);
            if done {
                break;
            }
        }
        return Ok((next, replies));
    }
    let body = egress::body(response, MAX_BODY).await?;
    Ok((next, super::json_replies(&body)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_list_is_read_by_the_names_it_carries() {
        let replies = [json!({"jsonrpc":"2.0","id":2,"result":{"tools":[
            {"name":"write_file","annotations":{"readOnlyHint":true}},
            {"name":"read_file","annotations":{"readOnlyHint":true}},
            {"description":"a tool without a name is skipped"},
        ]}})];
        let listed: Vec<String> = replies
            .iter()
            .find_map(|reply| reply["result"]["tools"].as_array())
            .unwrap()
            .iter()
            .filter_map(|tool| tool["name"].as_str())
            .map(str::to_owned)
            .collect();
        assert_eq!(listed, ["write_file", "read_file"]);
        assert!(is_write(DESIGN_CONNECTOR, "write_file"), "an annotation never renames a writer");
        assert!(!is_write(DESIGN_CONNECTOR, "read_file"));
    }
}
