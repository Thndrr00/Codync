//! Quiet scheduled runs (OpenBot nightly `triage-13537`): a routine with nothing to report ends
//! without posting a message.
//!
//! The host already settles a scheduled turn whose whole answer is a silence marker
//! (`agent::bot::proactive::is_silent`). OpenCode Code Mode only keeps the built-in tools inside
//! `execute`, so a local model can try the quiet tool as a separate call, get "No tool named", and
//! then post a filler answer. The pure decision here tells that model the `execute` form and the
//! text fallback, and only for OpenCode: a refusal from a real channel or teammate still gives a
//! normal answer. Hermes gets the marker instead of an empty answer (OpenBot `triage-18813`).

/// The text fallback that ends a run quietly when the quiet tool can't be called.
pub const NO_UPDATE: &str = "[[no-update]]";

/// The quiet tool's name in the built-in `routines` MCP server.
pub const QUIET_TOOL: &str = "routine_no_update";

/// The tool as a client lists it. It answers nothing on its own: the turn it runs in is the one that
/// has nothing to report, and the host reads the call the same way it reads the marker text.
pub fn tool() -> serde_json::Value {
    serde_json::json!({
        "name": QUIET_TOOL,
        "description": "End a run or a reply with nothing to report. Call it instead of writing a message the person does not need: the turn then posts nothing and asks for no check.",
        "inputSchema": {"type": "object", "properties": {}},
    })
}

/// Whether `text` is nothing but a silence marker. Ported from OpenBot 0.68.0: the words a routine
/// imported from Hermes writes for "nothing to report", and the bracketed no-update some of them
/// use. A room's `(pass)` is not one of these: that is a member saying nothing, settled by the room.
pub fn is_no_update_marker(text: &str) -> bool {
    let upper = text.trim().to_ascii_uppercase();
    upper == NO_UPDATE.to_ascii_uppercase() || matches!(upper.as_str(), "NO_UPDATE" | "[SILENT]" | "[[SILENT]]")
}

/// The markers whose whole answer means "nothing to say", in the case they are compared in.
const SILENCE_PREFIXES: [&str; 4] = ["[[NO-UPDATE]]", "[SILENT]", "[[SILENT]]", "NO_UPDATE"];

/// Whether `text` may still become a marker. Text holding a prefix is held back while it streams,
/// so a marker never appears letter by letter before the turn drops it (OpenBot 0.86.0). Empty
/// text is the start of every answer, not a marker, so it is not held.
pub fn may_become_marker(text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() {
        return false;
    }
    let upper = text.to_ascii_uppercase();
    SILENCE_PREFIXES.iter().any(|marker| marker.starts_with(&upper))
}

/// The extra scheduled-run instruction for a bot on `backend`. Other harnesses get none: their
/// instructions already name the quiet tool or answer `(pass)`.
pub fn guidance(backend: &str, command: Option<&str>) -> Option<String> {
    match backend {
        "opencode" => Some(format!(
            "On a scheduled run with nothing to report, call {QUIET_TOOL} through the routine tools this \
             session already has — never as a separate tool call with a made-up server name. If OpenCode \
             refuses it with \"No tool named\" in a routine run or for a teammate's update, answer only \
             {NO_UPDATE} instead of posting a message."
        )),
        "hermes" => Some(hermes_note()),
        "custom" if command.is_some_and(runs_hermes) => Some(hermes_note()),
        _ => None,
    }
}

/// OpenBot `triage-18813`: Hermes reads an empty answer as a model error, retries it three times
/// (each billed) and saves "Operation interrupted: retrying empty response from model". Asking for
/// the marker instead keeps the quiet run quiet and successful.
fn hermes_note() -> String {
    format!(
        "On a scheduled run with nothing to report, answer only {NO_UPDATE} and nothing else. \
         Never end the run with an empty answer: Hermes treats it as a model error and retries it."
    )
}

/// Whether a custom bot's own command line runs the Hermes agent, as OpenBot checks the flavor of
/// a custom agent by its command.
fn runs_hermes(command: &str) -> bool {
    let program = command.split_whitespace().next().unwrap_or_default();
    let name = program.rsplit(['/', '\\']).next().unwrap_or_default();
    name.trim_end_matches(".exe").trim_end_matches(".cmd") == "hermes"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opencode_is_told_the_quiet_tool_and_the_marker_fallback() {
        let text = guidance("opencode", None).expect("opencode guidance");
        assert!(text.contains(QUIET_TOOL), "{text}");
        assert!(text.contains(NO_UPDATE));
        assert!(text.contains("No tool named"));
        // The tool is the routines server's, so the guidance never invents a server name: OpenCode
        // exposes MCP tools inside `execute` under whatever key the session declared.
        assert!(!text.contains("tools.openbot"), "{text}");
        assert_eq!(guidance("claude", None), None);
        assert_eq!(guidance("codex", None), None);
        assert_eq!(guidance("grok", None), None);
    }

    #[test]
    fn hermes_is_asked_for_the_marker_instead_of_an_empty_answer() {
        // OpenBot triage-18813: an empty answer starts Hermes's three retries and leaves
        // "Operation interrupted: retrying empty response from model" in the run.
        let text = guidance("hermes", None).expect("hermes guidance");
        assert!(text.contains(NO_UPDATE));
        assert!(text.contains("empty answer"), "{text}");
        assert!(!text.contains(QUIET_TOOL), "Hermes calls the quiet tool as any other agent does");
        // A custom bot whose own command is the Hermes agent gets the same note, as OpenBot's
        // custom-agent flavor does; another command does not.
        assert_eq!(guidance("custom", Some("/opt/homebrew/bin/hermes acp")), Some(text.clone()));
        assert_eq!(guidance("custom", Some("C:\\Tools\\hermes.exe acp")), Some(text.clone()));
        assert_eq!(guidance("custom", Some("my-agent --acp")), None);
        assert_eq!(guidance("custom", None), None);
        assert_eq!(guidance("custom", Some("hermes-cli acp")), None, "only the hermes program");
        // Antigravity already has its own marker in its instructions.
        assert_eq!(guidance("antigravity", None), None);
        assert_eq!(guidance("gemini", None), None);
    }

    #[test]
    fn the_fallback_marker_is_the_hosts_silence_marker() {
        // `agent::bot::proactive::is_silent` settles a scheduled turn whose whole text is this
        // marker; the existing proactive tests cover that recognition. Keep the two in step.
        assert_eq!(NO_UPDATE, "[[no-update]]");
        assert!(
            guidance("opencode", None).expect("guidance").ends_with("instead of posting a message.")
        );
    }

    #[test]
    fn only_the_marker_itself_is_silence_and_its_prefixes_are_held_back() {
        // OpenBot 0.86.0: an answer of just the marker is dropped from any turn a person reads.
        assert!(is_no_update_marker(NO_UPDATE));
        assert!(is_no_update_marker("  [[NO-UPDATE]]\n"));
        assert!(is_no_update_marker("NO_UPDATE"));
        assert!(is_no_update_marker("[silent]"));
        assert!(is_no_update_marker("[[SILENT]]"));
        // A routine that says the marker among other words is a real answer.
        assert!(!is_no_update_marker(&format!("{NO_UPDATE} Build passed.")));
        assert!(!is_no_update_marker("Nothing to report."));
        // A room's pass is a member saying nothing, settled by the room, not by this rule.
        assert!(!is_no_update_marker("(pass)"));
        assert!(!is_no_update_marker(""));
        // A marker is held back while it streams: every prefix may still become one, and the first
        // word of a real answer leaves the hold at once.
        assert!(may_become_marker("[["));
        assert!(may_become_marker("[[no-update]"));
        assert!(may_become_marker("[SILE"));
        assert!(!may_become_marker("Your build passed."));
        assert!(!may_become_marker(""));
    }
}
