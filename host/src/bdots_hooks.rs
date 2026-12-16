#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/island/hooks.ts`: hook event names, approval
//! settling and prompt-step extraction. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Hook names that end a turn (TURN_OVER).
pub const TURN_OVER: [&str; 4] = ["Stop", "SessionEnd", "SubagentStop", "Notification"];

/// Tool hooks that report a completed call.
pub const POST_TOOLS: [&str; 2] = ["PostToolUse", "PostToolUseFailure"];

/// Kinds of approval card.
pub const APPROVAL_VIEWS: [&str; 2] = ["approval", "question"];

/// Whether a hook ends a turn (TURN_OVER.has).
pub fn turn_over(name: &str) -> bool {
    TURN_OVER.contains(&name)
}

/// Whether a hook reports a finished tool call.
pub fn post_tool(name: &str) -> bool {
    POST_TOOLS.contains(&name)
}

/// Whether a pending approval belongs to the same agent session.
pub fn same_session(pending: &Value, agent_id: &str, session_id: &str) -> bool {
    pending["pillId"].as_str() == Some(agent_id) && pending["sessionId"].as_str() == Some(session_id)
}

/// Whether an approval is settled by a hook event (settledElsewhere).
pub fn settled_elsewhere(pending: &Value, name: &str, agent_id: &str, session_id: &str, tool: Option<&str>) -> bool {
    if !same_session(pending, agent_id, session_id) {
        return false;
    }
    if turn_over(name) {
        return true;
    }
    if !post_tool(name) {
        return false;
    }
    tool.is_some_and(|tool| pending["tool"].as_str() == Some(tool))
}

/// Extract a tagged value from raw hook text.
pub fn tag(raw: &str, name: &str) -> Option<String> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let start = raw.find(&open)? + open.len();
    let end = raw[start..].find(&close)? + start;
    let value = raw[start..end].trim();
    (!value.is_empty()).then(|| value.to_owned())
}

/// Strip a block tag and everything it holds from raw text.
fn strip_blocks(mut text: String) -> String {
    loop {
        let Some(start) = text.find("<system-reminder>").or_else(|| text.find("<local-command-")) else {
            return text;
        };
        let Some(close) = text[start..].find('>') else {
            return text;
        };
        let tag_start = &text[start..start + close + 1];
        let name = tag_start.trim_start_matches('<').trim_end_matches('>').split_whitespace().next().unwrap_or("");
        let closing = format!("</{name}>");
        let Some(end) = text[start..].find(&closing) else {
            return text;
        };
        text.replace_range(start..start + end + closing.len(), " ");
    }
}

/// The step shown for a hook payload (promptStep).
pub fn prompt_step(raw: &str) -> Option<String> {
    if raw.contains("<task-notification>") {
        return tag(raw, "summary");
    }
    if let Some(command) = tag(raw, "command-name") {
        return Some(command);
    }
    let stripped = strip_blocks(raw.to_owned());
    let mut plain = String::new();
    let mut in_tag = false;
    for character in stripped.chars() {
        if character == '<' {
            in_tag = true;
        } else if character == '>' {
            in_tag = false;
        } else if !in_tag {
            plain.push(character);
        }
    }
    let text = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() { None } else { Some(text.chars().take(60).collect()) }
}

/// Card view for a pending approval.
pub fn approval_view(pending: &Value) -> &str {
    if pending["questions"].as_array().is_some_and(|values| !values.is_empty()) {
        APPROVAL_VIEWS[1]
    } else {
        APPROVAL_VIEWS[0]
    }
}

/// Whether an expired request matches a pending approval.
pub fn request_expired(pending: &Value, request_id: &str) -> bool {
    pending["requestId"].as_str() == Some(request_id)
}

/// Whether a hook name is a known one.
pub fn known_hook(name: &str) -> bool {
    turn_over(name) || post_tool(name) || matches!(name, "PreToolUse" | "UserPromptSubmit" | "SessionStart")
}

/// View after dropping the pending card: the next queued approval or none.
pub fn next_view(queued: &[Value]) -> Option<&'static str> {
    (!queued.is_empty()).then(|| approval_view(&queued[0]))
}

/// Whether an alert's focus can be restored to a previous pill.
pub fn can_restore_focus(previous: Option<&str>, borrowed: Option<&str>, pending: bool, exists: bool) -> bool {
    match (previous, borrowed) {
        (Some(previous), Some(borrowed)) => !pending && previous != borrowed && exists,
        _ => false,
    }
}

/// Whether a tool hook's input mentions a file path.
pub fn has_file(input: Option<&Value>) -> bool {
    input.is_some_and(|input| input["file_path"].as_str().is_some_and(|path| !path.is_empty()))
}

/// Truncate a prompt step for the island strip.
pub fn step_label(step: Option<&str>) -> String {
    step.filter(|step| !step.is_empty()).unwrap_or("Working").to_owned()
}

/// Count of settled hooks in a list.
pub fn settled_count(hooks: &[Value]) -> usize {
    hooks.iter().filter(|hook| hook["settled"] == true).count()
}

/// One line describing a hook (hookLine).
pub fn hook_line(name: &str, settled: bool) -> String {
    format!("{name} · {}", if settled { "settled" } else { "pending" })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(hooks: usize, tools: usize, views: usize, pending: bool) -> Vec<(&'static str, String)> {
    vec![
        ("hooks", count_label(hooks)),
        ("tools", count_label(tools)),
        ("views", count_label(views)),
        ("pending", if pending { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_hooks() {
        assert_eq!(TURN_OVER.len(), 4);
        assert_eq!(POST_TOOLS.len(), 2);
        assert_eq!(APPROVAL_VIEWS.len(), 2);
        assert!(turn_over("Stop"));
        assert!(!turn_over("PreToolUse"));
        assert!(post_tool("PostToolUse"));
        assert!(!post_tool("PreToolUse"));
    }

    #[test]
    fn settling() {
        let pending = json!({"pillId":"codex","sessionId":"s1","tool":"Bash"});
        assert!(same_session(&pending, "codex", "s1"));
        assert!(!same_session(&pending, "other", "s1"));
        assert!(settled_elsewhere(&pending, "Stop", "codex", "s1", None));
        assert!(settled_elsewhere(&pending, "PostToolUse", "codex", "s1", Some("Bash")));
        assert!(!settled_elsewhere(&pending, "PostToolUse", "codex", "s1", Some("Write")));
        assert!(!settled_elsewhere(&pending, "PreToolUse", "codex", "s1", Some("Bash")));
        assert!(!settled_elsewhere(&pending, "Stop", "other", "s1", None));
    }

    #[test]
    fn extracting_steps() {
        assert_eq!(tag("<summary>Hi</summary>", "summary").as_deref(), Some("Hi"));
        assert_eq!(tag("no tags", "summary"), None);
        assert_eq!(
            prompt_step("<task-notification><summary>Done</summary></task-notification>").as_deref(),
            Some("Done")
        );
        assert_eq!(prompt_step("<command-name>npm test</command-name>").as_deref(), Some("npm test"));
        assert_eq!(prompt_step("plain <b>text</b>").as_deref(), Some("plain text"));
        assert_eq!(prompt_step("<system-reminder>ignore</system-reminder>hello").as_deref(), Some("hello"));
        assert_eq!(prompt_step("   "), None);
        assert_eq!(prompt_step(&"x".repeat(100)).map_or(0, String::len), 60);
    }

    #[test]
    fn presentation() {
        let pending = json!({"requestId":"r1","questions":[{"q":"?"}]});
        assert_eq!(approval_view(&pending), "question");
        assert_eq!(approval_view(&json!({"requestId":"r2"})), "approval");
        assert!(request_expired(&pending, "r1"));
        assert!(!request_expired(&pending, "r2"));
        assert!(hook_line("Stop", true).contains("settled"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(4, 2, 2, false).len(), 4);
    }
}
