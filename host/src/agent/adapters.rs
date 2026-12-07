//! The ACP adapter panel: every agent Codync can drive, its version and health, the workarounds
//! the host applies to its adapter, the upstream issues those workarounds wait on, and the recent
//! failures of each agent's bots.
//!
//! The workaround rows mirror `docs/reference/acp-adapter-workarounds.md`; a change to one is a
//! change to the other. Live versions come from the ACP registry cache, and failures come from the
//! bots' existing error notices, so this panel adds no second history.

use crate::hub::Hub;
use anyhow::Result;
use serde_json::{Value, json};

struct Workaround {
    adapter: &'static str,
    defect: &'static str,
    patch: &'static str,
    /// The issue or PR as the row names it (`none` for a row with no issue).
    upstream: &'static str,
    drop_when: &'static str,
    /// The addresses the label stands for. A row with an issue names them, so a client opens the
    /// real page instead of guessing a URL from the label.
    links: &'static [&'static str],
}

const CHECKED: &str = "2026-11-02";

/// Every patch around an adapter bug. One row per table row in the workarounds doc.
const WORKAROUNDS: &[Workaround] = &[
    Workaround {
        adapter: "pi",
        defect: "Accepts session/new mcpServers and never hands them to pi",
        patch: "PI_ACP_PI_COMMAND starts Codync's pi-codync launcher, which registers the servers",
        upstream: "svkozak/pi-acp PRs #164 and #145",
        drop_when: "pi-acp forwards mcpServers itself",
        links: &[],
    },
    Workaround {
        adapter: "pi",
        defect: "Skips a registered server whose name is already in pi's mcp.json",
        patch: "Renames Codync's servers to codync-<name>",
        upstream: "",
        drop_when: "Codync's servers win over pi's config",
        links: &[],
    },
    Workaround {
        adapter: "pi",
        defect: "Gives up on a tool call after 60 s",
        patch: "Each server's timeout is set past the approval timeout",
        upstream: "",
        drop_when: "pi-acp waits for the approval card",
        links: &[],
    },
    Workaround {
        adapter: "pi",
        defect: "Sends banners and command lists after session/new",
        patch: "A fresh session waits 400 ms and drops them",
        upstream: "",
        drop_when: "pi-acp sends them before its answer",
        links: &[],
    },
    Workaround {
        adapter: "codex",
        defect: "Silently leaves out an MCP server whose name Codex's config uses",
        patch: "Renames the clashing server and tracks the new name",
        upstream: "Codync #217",
        drop_when: "Requested servers override the config",
        links: &["https://github.com/leepokai/Codync/issues/217"],
    },
    Workaround {
        adapter: "codex",
        defect: "/compact ignores its instructions",
        patch: "CODEX_CONFIG carries the compact prompt",
        upstream: "",
        drop_when: "/compact <text> uses the text",
        links: &[],
    },
    Workaround {
        adapter: "codex",
        defect: "Codex's 300 s default drops a tool call without telling the server",
        patch: "Approval timeout is 270 s",
        upstream: "",
        drop_when: "A per-server timeout, or notifications/cancelled",
        links: &[],
    },
    Workaround {
        adapter: "codex",
        defect: "Sends 429s and overloads as reply text, not as errors",
        patch: "Not patched: only usageLimitExceeded moves a bot to its fallback",
        upstream: "https://github.com/agentclientprotocol/codex-acp/issues/647",
        drop_when: "New error categories are mapped",
        links: &["https://github.com/agentclientprotocol/codex-acp/issues/647"],
    },
    Workaround {
        adapter: "codex",
        defect: "Never closes the thread it titles each new session in",
        patch: "Nothing beyond the idle stop",
        upstream: "https://github.com/agentclientprotocol/codex-acp/issues/628",
        drop_when: "Upstream fix: nothing to delete",
        links: &["https://github.com/agentclientprotocol/codex-acp/issues/628"],
    },
    Workaround {
        adapter: "codex",
        defect: "The Codex CLI deletes current credentials when a new sign-in starts",
        patch: "No Login step while signed in",
        upstream: "",
        drop_when: "The CLI keeps them until the new login succeeds",
        links: &[],
    },
    Workaround {
        adapter: "claude",
        defect: "The standard systemPrompt field drops _meta.claudeCode.options",
        patch: "Always sends _meta.systemPrompt and loads the session again after compaction",
        upstream: "",
        drop_when: "The adapter merges both fields",
        links: &[],
    },
    Workaround {
        adapter: "claude",
        defect: "An uncategorized internal error leaves the session dead",
        patch: "session/close so the next turn loads it again",
        upstream: "",
        drop_when: "The adapter restarts its query stream",
        links: &[],
    },
    Workaround {
        adapter: "claude",
        defect: "Opens a session without checking the login",
        patch: "Only _auth/status_update counts for agents with _meta.authStatus",
        upstream: "",
        drop_when: "A session fails when signed out",
        links: &[],
    },
    Workaround {
        adapter: "claude",
        defect: "Gives its own auth status only 5 s",
        patch: "Waits 8 s, then runs the check itself for 15 s",
        upstream: "",
        drop_when: "A longer budget, or it always reports",
        links: &[],
    },
    Workaround {
        adapter: "claude",
        defect: "auth status still says signed in when the token was revoked",
        patch: "A prompt refused for auth wins until a sign-in finishes",
        upstream: "",
        drop_when: "The status check notices",
        links: &[],
    },
    Workaround {
        adapter: "claude",
        defect: "The process keeps the credentials it started with",
        patch: "Restart after a turn that failed signing in",
        upstream: "",
        drop_when: "The adapter reads them again",
        links: &[],
    },
    Workaround {
        adapter: "claude",
        defect: "Killed during an OAuth refresh, it loses the new refresh token",
        patch: "Close stdin first, with a 10 s exit grace",
        upstream: "",
        drop_when: "Keep: a graceful stop costs nothing",
        links: &[],
    },
    Workaround {
        adapter: "claude",
        defect: "A usage limit arrives as rate_limit or billing_error text",
        patch: "Matches the Agent SDK's usage-limit prefixes",
        upstream: "",
        drop_when: "A distinct errorKind",
        links: &[],
    },
    Workaround {
        adapter: "claude",
        defect: "Fast mode's refusal reason is only in the option description",
        patch: "Splits on the em dash",
        upstream: "",
        drop_when: "A structured reason",
        links: &[],
    },
    Workaround {
        adapter: "claude",
        defect: "The compaction summary rides on one of several completed updates",
        patch: "Dedupes by compactionId and attaches a late summary",
        upstream: "",
        drop_when: "One update per compaction",
        links: &[],
    },
    Workaround {
        adapter: "cursor",
        defect: "session/load comes back on the last model used in any session",
        patch: "Selects the bot's model again after loading",
        upstream: "",
        drop_when: "Each session keeps its own model",
        links: &[],
    },
    Workaround {
        adapter: "cursor",
        defect: "Lists a model's options only through cursor/list_available_models",
        patch: "Reads that method",
        upstream: "",
        drop_when: "Standard configOptions per model",
        links: &[],
    },
    Workaround {
        adapter: "cursor",
        defect: "Model variants as fixed ids",
        patch: "Reads _meta.parameterizedModelPicker and splits saved ids",
        upstream: "",
        drop_when: "Plain models are the default",
        links: &[],
    },
    Workaround {
        adapter: "codebuddy",
        defect: "A failed prompt is stopReason refusal with the error in _meta",
        patch: "Turned back into an error",
        upstream: "",
        drop_when: "A JSON-RPC error",
        links: &[],
    },
    Workaround {
        adapter: "workbuddy",
        defect: "session/new succeeds with no token",
        patch: "Asks _codebuddy.ai/getUserInfo",
        upstream: "",
        drop_when: "session/new fails when signed out",
        links: &[],
    },
    Workaround {
        adapter: "workbuddy",
        defect: "Sign-in logs out a saved session and cancels the login it started",
        patch: "Moves the saved session aside first",
        upstream: "",
        drop_when: "Signing in over a saved session works",
        links: &[],
    },
    Workaround {
        adapter: "workbuddy",
        defect: "The desktop app ships only the lite bundle; --acp alone exits",
        patch: "CODEBUDDY_FORCE_LITE_WB_BUNDLE=1 and --serve --acp",
        upstream: "",
        drop_when: "The app ships an ACP bundle",
        links: &[],
    },
    Workaround {
        adapter: "hermes",
        defect: "Starts MCP servers with a filtered environment",
        patch: "CODYNC_HOME in each server's env",
        upstream: "",
        drop_when: "Keep: within the spec",
        links: &[],
    },
    Workaround {
        adapter: "kilo",
        defect: "_meta.terminal-auth names opencode",
        patch: "That method is left out",
        upstream: "",
        drop_when: "Kilo names its own CLI",
        links: &[],
    },
    Workaround {
        adapter: "qwen",
        defect: "Terminal sign-in in _meta instead of the spec's fields",
        patch: "Reads _meta",
        upstream: "",
        drop_when: "The spec's fields",
        links: &[],
    },
    Workaround {
        adapter: "omp",
        defect: "Tool call titles are prose, not the tool's name",
        patch: "Not patched; titles are matched by name only",
        upstream: "",
        drop_when: "Titles or _meta carry the name",
        links: &[],
    },
];

/// `acpAdapters {}`: every adapter, its live health, its workarounds and its bots' recent failures.
///
/// `refresh` re-detects the CLIs and fetches the ACP registry before reading the panel, so a version
/// the panel shows is the one an agent would start. Workaround issue links resolve their title
/// (`upstream` is the row's own label, kept as written) so a closed or renamed issue reads as one.
pub async fn panel_refreshed(hub: &Hub, refresh: bool) -> Result<Value> {
    if refresh {
        tokio::task::spawn_blocking(crate::agent::backends::hydrate_path).await?;
        refresh_registry().await;
    }
    panel(hub)
}

/// Fetches the ACP registry now, keeping the cached copy on a failure. The daily loop does the same.
async fn refresh_registry() {
    if let Err(error) = crate::agent::registry::refresh_now().await {
        tracing::info!(error = format!("{error:#}"), "ACP registry refresh failed; using the cached copy");
    }
}

/// `acpAdapters {}`: every adapter, its live health, its workarounds and its bots' recent failures.
pub fn panel(hub: &Hub) -> Result<Value> {
    let adapters = crate::agent::backends::list();
    let mut items = Vec::new();
    for adapter in adapters {
        let id = adapter["id"].as_str().unwrap_or_default().to_owned();
        if id.is_empty() {
            continue;
        }
        let name = adapter["name"].as_str().unwrap_or(&id).to_owned();
        let rows: Vec<&Workaround> = WORKAROUNDS.iter().filter(|row| row.adapter == group(&id)).collect();
        let upstream: Vec<Value> = rows
            .iter()
            .filter(|row| !row.upstream.is_empty())
            .map(|row| {
                json!({
                    "label": row.upstream,
                    "url": row.links.first().copied(),
                    "links": row.links,
                })
            })
            .collect();
        items.push(json!({
            "id": id.clone(),
            "name": name,
            "description": adapter["description"].as_str().unwrap_or_default(),
            "version": version(&id),
            "installed": adapter["installed"],
            "available": adapter["available"],
            "signedIn": adapter["signedIn"],
            "health": health(&adapter),
            "workarounds": rows.iter().map(|row| json!({
                "defect": row.defect,
                "patch": row.patch,
                "upstream": row.upstream,
                "links": row.links,
                "dropWhen": row.drop_when,
            })).collect::<Vec<_>>(),
            "upstreamIssues": upstream,
            "failures": failures(hub, &id),
        }));
    }
    Ok(json!({
        "adapters": items,
        "checked": CHECKED,
        "workaroundsPath": "docs/reference/acp-adapter-workarounds.md",
        "upstreamIssues": every_issue(),
    }))
}

/// Every address the workaround table cites, once each, with the adapters it belongs to: the
/// reference page a reviewer opens instead of searching the table.
fn every_issue() -> Vec<Value> {
    let mut seen: std::collections::BTreeMap<&str, Vec<&str>> = std::collections::BTreeMap::new();
    for row in WORKAROUNDS {
        for link in row.links {
            seen.entry(link).or_default().push(row.adapter);
        }
    }
    seen.into_iter()
        .map(|(url, mut adapters)| {
            adapters.sort_unstable();
            adapters.dedup();
            json!({"url": url, "adapters": adapters})
        })
        .collect()
}

fn version(id: &str) -> Value {
    crate::agent::registry::agent(id)
        .and_then(|agent| agent["version"].as_str().map(str::to_owned))
        .map_or(Value::Null, |version| json!(version))
}

fn health(adapter: &Value) -> Value {
    let available = adapter["available"].as_bool().unwrap_or(false);
    let signed_in = adapter["signedIn"].as_bool().unwrap_or(false);
    let (state, message) = if available && signed_in {
        ("ready", "Ready")
    } else if available {
        ("signedOut", "Needs sign-in")
    } else if adapter["installed"].as_bool().unwrap_or(false) {
        ("unavailable", "Not runnable on this computer")
    } else {
        ("missing", "Not installed")
    };
    json!({"state": state, "message": message})
}

/// The workaround table's group for a backend id. Registry ids and harness ids share their rows.
fn group(id: &str) -> &str {
    match id {
        "claude" | "claude-acp" => "claude",
        "codex" | "codex-acp" => "codex",
        "cursor" => "cursor",
        "pi" | "pi-acp" => "pi",
        "codebuddy" | "codebuddy-code" => "codebuddy",
        "workbuddy" => "workbuddy",
        "hermes" | "hermes-agent" => "hermes",
        "kilo" | "kilo-code" => "kilo",
        "qwen" | "qwen-code" => "qwen",
        "omp" | "oh-my-pi" => "omp",
        _ => "other",
    }
}

fn failures(hub: &Hub, backend: &str) -> Vec<Value> {
    let mut failures = Vec::new();
    let Ok(bots) = hub.store.bots() else { return failures };
    for row in bots {
        if row.deleted || row.config.backend != backend {
            continue;
        }
        let Ok(entries) = hub.store.history(&row.config.id, i64::MAX, 40) else { continue };
        for entry in entries.into_iter().rev() {
            if entry.kind != "notice" || entry.data["style"] != "error" {
                continue;
            }
            let text = entry.data["text"].as_str().unwrap_or_default().trim();
            if text.is_empty() {
                continue;
            }
            failures.push(json!({
                "botId": row.config.id,
                "botName": row.config.name,
                "at": entry.updated_at,
                "text": truncate(text, 280),
            }));
        }
    }
    failures.sort_by(|a, b| b["at"].as_i64().cmp(&a["at"].as_i64()));
    failures.truncate(8);
    failures
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(limit.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_and_harness_ids_share_a_group() {
        assert_eq!(group("claude"), group("claude-acp"));
        assert_eq!(group("omp"), group("oh-my-pi"));
        assert_eq!(group("unknown-adapter"), "other");
    }

    #[test]
    fn every_workaround_says_what_it_patches_and_when_it_goes() {
        for row in WORKAROUNDS {
            assert!(!row.defect.is_empty());
            assert!(!row.patch.is_empty());
            assert!(!row.drop_when.is_empty());
        }
    }

    #[test]
    fn a_row_with_an_issue_names_a_real_address_and_a_row_without_one_names_none() {
        for row in WORKAROUNDS {
            if row.upstream.is_empty() {
                assert!(row.links.is_empty(), "{} has no issue to open", row.defect);
            } else if !row.links.is_empty() {
                for link in row.links {
                    assert!(link.starts_with("https://"), "{link} in {}", row.defect);
                }
            }
        }
        // Codync's own clashing-server issue is one the panel opens directly.
        let codex = WORKAROUNDS.iter().find(|row| row.upstream == "Codync #217").expect("row");
        assert_eq!(codex.links, ["https://github.com/leepokai/Codync/issues/217"]);
    }

    #[test]
    fn every_issue_is_listed_once_with_the_adapters_it_belongs_to() {
        let issues = every_issue();
        let urls: Vec<&str> = issues.iter().filter_map(|issue| issue["url"].as_str()).collect();
        let mut unique = urls.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(urls.len(), unique.len(), "no address is listed twice");
        assert!(
            issues.iter().all(|issue| { issue["adapters"].as_array().is_some_and(|adapters| !adapters.is_empty()) })
        );
    }

    #[test]
    fn a_long_failure_is_shortened_with_an_ellipsis() {
        let text = "x".repeat(400);
        let short = truncate(&text, 20);
        assert_eq!(short.chars().count(), 20);
        assert!(short.ends_with('…'));
    }

    #[test]
    fn health_names_a_missing_and_a_ready_adapter() {
        assert_eq!(health(&json!({"available": false, "installed": false}))["state"], "missing");
        assert_eq!(health(&json!({"available": true, "signedIn": true}))["state"], "ready");
        assert_eq!(health(&json!({"available": true, "signedIn": false}))["state"], "signedOut");
    }
}
