//! The Codex config keys that decide which features a session turns on (openbot 0.85.0,
//! `triage-19982`). Kept apart from `session` because that file is already long and these rules are
//! pure: a version in, a decision out.

use serde_json::Value;

/// openbot 0.85.0 (`triage-19982`): `features.mcp_tool_list_changed` needs Codex CLI 0.164.0 or
/// later; an unknown version gets it, as OpenBot's own rule does. Pure.
fn takes_mcp_tool_list_changed(version: Option<&str>) -> bool {
    let Some(version) = version else { return true };
    let mut parts = version.trim().trim_start_matches('v').split('.').map_while(|part| part.parse::<u32>().ok());
    for required in [0, 164, 0] {
        let part = parts.next().unwrap_or_default();
        if part != required {
            return part > required;
        }
    }
    true
}

/// Sets the feature keys one Codex session's config carries on top of the person's own. Codync builds
/// this env before the agent starts and reads no Codex CLI version, so OpenBot's rule for an unknown
/// version applies and the key is set. Pure: the caller edits only the in-memory `CODEX_CONFIG`.
pub(super) fn apply(config: &mut Value) {
    if takes_mcp_tool_list_changed(None) {
        config["features.mcp_tool_list_changed"] = Value::Bool(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_tool_list_change_key_needs_codex_0_164_or_later() {
        // An unknown version gets the key, as OpenBot's own rule does.
        assert!(takes_mcp_tool_list_changed(None));
        assert!(takes_mcp_tool_list_changed(Some("0.164.0")));
        assert!(takes_mcp_tool_list_changed(Some("v0.170.2")));
        assert!(takes_mcp_tool_list_changed(Some("1.0.0")));
        assert!(!takes_mcp_tool_list_changed(Some("0.163.9")));
        assert!(!takes_mcp_tool_list_changed(Some("0.9.0")), "numeric, not textual, comparison");
        assert!(!takes_mcp_tool_list_changed(Some("not a version")));
    }

    #[test]
    fn the_key_is_flat_and_leaves_the_rest_of_the_config_alone() {
        let mut config = json!({"model_reasoning_effort": "high", "model": "gpt-6"});
        apply(&mut config);
        assert_eq!(config["features.mcp_tool_list_changed"], json!(true), "the dotted key stays one flat key");
        assert_eq!(config["model_reasoning_effort"], "high");
        assert_eq!(config["model"], "gpt-6");
    }
}
