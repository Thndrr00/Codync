//! The Codex config keys that decide which features a session turns on (openbot 0.85.0,
//! `triage-19982`). Kept apart from `session` because that file is already long and these rules are
//! pure: a version in, a decision out.

use serde_json::Value;

/// Sets the feature keys one Codex session's config carries on top of the person's own. Pure: the
/// caller edits only the in-memory `CODEX_CONFIG`.
///
/// openbot 0.85.0 (`triage-19982`) gates `features.mcp_tool_list_changed` on Codex CLI 0.164.0 or
/// later, and gives an unknown version the key. Codync builds this env before the agent starts and
/// reads no CLI version here, so the unknown-version half of that rule is what runs: the key is
/// always set. Once a version is readable from this point, compare it against 0.164.0 before setting.
pub(super) fn apply(config: &mut Value) {
    config["features.mcp_tool_list_changed"] = Value::Bool(true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_key_is_flat_and_leaves_the_rest_of_the_config_alone() {
        let mut config = json!({"model_reasoning_effort": "high", "model": "gpt-6"});
        apply(&mut config);
        assert_eq!(config["features.mcp_tool_list_changed"], json!(true), "the dotted key stays one flat key");
        assert_eq!(config["model_reasoning_effort"], "high");
        assert_eq!(config["model"], "gpt-6");
    }
}
