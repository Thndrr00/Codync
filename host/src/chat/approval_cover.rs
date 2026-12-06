//! When "approve always" applies (agentes.chat ADR 0015 + addendum). A remembered rule skips only
//! the question: access and argument checks still run. The host owns the gateway and its rules.

use serde_json::{Value, json};

pub const MAX_OWN_ACTIONS: usize = 20;
pub const COMMAND_TOOL: &str = "command";

/// `[]` means the whole tool; otherwise every wanted action must be in the remembered set.
pub fn covers(
    remembered_tool: &str,
    wanted_tool: &str,
    remembered: &[String],
    wanted: &[String],
    same_connection: bool,
) -> bool {
    remembered_tool == wanted_tool
        && same_connection
        && (remembered.is_empty() || wanted.iter().all(|action| remembered.contains(action)))
}

pub fn from_body(body: &Value) -> Value {
    let remembered = body["remembered"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect::<Vec<_>>())
        .unwrap_or_default();
    let wanted = body["wanted"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect::<Vec<_>>())
        .unwrap_or_default();
    json!({"covered": covers(
        body["rememberedTool"].as_str().unwrap_or(""),
        body["wantedTool"].as_str().unwrap_or(""),
        &remembered,
        &wanted,
        body["sameConnection"] == true,
    )})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_tool_rule_covers_every_action() {
        assert!(covers("command", "command", &[], &["gh issue create".to_owned()], true));
    }

    #[test]
    fn an_action_rule_must_cover_all_wanted_actions() {
        let remembered = ["read".to_owned(), "list".to_owned()];
        assert!(covers("sql", "sql", &remembered, &["list".to_owned()], true));
        assert!(!covers("sql", "sql", &remembered, &["write".to_owned()], true));
    }

    #[test]
    fn a_different_tool_or_connection_never_matches() {
        assert!(!covers("sql", "command", &[], &[], true));
        assert!(!covers("command", "command", &[], &[], false));
    }
}
