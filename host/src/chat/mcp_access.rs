//! An operator's local MCP servers are opt-in per agent, and every tool still goes through approval
//! (agentes.chat ADR 0032). Dangerous tools can be hidden and a Vault key is linked by name, never printed.

use serde_json::{Value, json};

/// The decision for one tool call on an agent's local MCP server.
pub fn decision(enabled: bool, hidden: bool, approved: bool, key: Option<&str>) -> Value {
    let reason = if !enabled {
        "agent_opt_out"
    } else if hidden {
        "hidden"
    } else if !approved {
        "needs_approval"
    } else {
        "ok"
    };
    json!({
        "allowed": reason == "ok",
        "reason": reason,
        "vaultKey": if reason == "ok" { key } else { None::<&str> },
    })
}

/// Only tools that are not hidden are offered. The agent's opt-in is checked when one is called.
pub fn visible_tools(tools: &[Value], hidden: &[String]) -> Vec<String> {
    tools
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .filter(|name| !hidden.iter().any(|h| h == name))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_tool_uses_the_agents_opt_in_and_still_needs_approval() {
        assert_eq!(decision(false, false, true, None)["reason"], "agent_opt_out");
        assert_eq!(decision(true, false, false, None)["reason"], "needs_approval");
        let ok = decision(true, false, true, Some("API_KEY"));
        assert_eq!(ok["allowed"], true);
        assert_eq!(ok["vaultKey"], "API_KEY");
    }

    #[test]
    fn a_hidden_dangerous_tool_is_never_offered_or_linked() {
        assert_eq!(decision(true, true, true, Some("KEY"))["reason"], "hidden");
        assert!(decision(true, true, true, Some("KEY"))["vaultKey"].is_null());
        let tools = [json!({"name": "read"}), json!({"name": "wipe"})];
        assert_eq!(visible_tools(&tools, &["wipe".to_owned()]), ["read"]);
    }
}
