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

/// The extra scheduled-run instruction for a bot on `backend`. Other harnesses get none: their
/// instructions already say to call the quiet tool or answer `(pass)`.
pub fn guidance(backend: &str, command: Option<&str>) -> Option<String> {
    match backend {
        "opencode" => Some(format!(
            "On a scheduled run with nothing to report, call the no-update tool in execute as \
             tools.openbot.{QUIET_TOOL}({{}}) — never as a separate tool. If OpenCode refuses it with \
             \"No tool named\", answer only {NO_UPDATE} instead of posting a message."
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
    fn only_opencode_gets_the_execute_form_and_text_fallback() {
        let text = guidance("opencode", None).expect("opencode guidance");
        let execute_call = format!("tools.openbot.{QUIET_TOOL}({{}})");
        assert!(text.contains(execute_call.as_str()));
        assert!(text.contains(NO_UPDATE));
        assert!(text.contains("No tool named"));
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
}
