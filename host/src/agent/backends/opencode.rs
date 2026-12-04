//! OpenCode Go's gateway takes only a plain string as the content of a tool result or a user
//! message (OpenBot triage-20046). When an earlier item of the chat carries anything else — a
//! structured tool result, a file part — it refuses every later request with the same complaint
//! about that item, so the broken session never recovers on its own: a fresh one carrying the
//! chat history does.

/// Plain words the gateway uses for the refusal, whichever of its two shapes it takes: the
/// failing field's path (`messages.3.tool.content.str`), or the sentence it sends beside it.
pub const REJECTED_SESSION_MESSAGE: &str = "The model provider refused this chat's earlier content: a tool result or a file in it is not plain text. Codync started a new OpenCode session with the chat history. Send your message again without the file, or select a different model.";

/// Whether `text` names the content of a numbered `messages.N` item as not being a string. Only
/// `.tool.` and `.user.` parts count: the gateway's complaint about any other field is a different
/// bug that a new session would repeat.
fn field_not_a_string(text: &str) -> bool {
    // `messages.<index>.<part>.content.str`, in the gateway's lowercase JSON path.
    let mut rest = text;
    while let Some(at) = rest.find("messages.") {
        rest = &rest[at + "messages.".len()..];
        let index: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if index.is_empty() {
            continue;
        }
        let after = &rest[index.len()..];
        let Some(part) = [".tool", ".user", ".assistant"].iter().find(|part| after.starts_with(**part)) else {
            continue;
        };
        if after[part.len()..].starts_with(".content.str") {
            // An assistant message is never a tool result or a person's own words, so leave it be.
            return *part != ".assistant";
        }
    }
    false
}

/// Whether `error` says OpenCode Go refused the chat because of an item it holds, rather than a
/// limit, a refusal of the request as a whole or a provider outage. Pure: only the words count, and
/// only for OpenCode — another agent saying the same words keeps its own handling.
pub fn rejected_session(backend: &str, error: &str) -> bool {
    if backend != "opencode" {
        return false;
    }
    let lower = error.to_ascii_lowercase();
    let refused = lower.contains("upstream request failed") || lower.contains("invalid_request_error");
    refused && (field_not_a_string(&lower) || lower.contains("input should be a valid string"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gateway_refusal_is_read_from_either_shape_it_takes() {
        for error in [
            "Upstream request failed: [invalid_request_error] Input should be a valid string (field messages.4.tool.content.str)",
            "invalid_request_error: messages.12.user.content.str: Input should be a valid string",
            "Upstream request failed: [invalid_request_error] Input should be a valid string",
            "MESSAGES.0.TOOL.CONTENT.STR is not valid",
        ] {
            assert!(rejected_session("opencode", error), "{error}");
        }
    }

    #[test]
    fn a_refusal_of_the_request_itself_or_another_agent_is_not_a_refused_session() {
        for error in [
            "",
            "Upstream request failed: [invalid_request_error] model is required",
            "messages.3.assistant.content.str is not a string",
            "messages.tool.content.str",
            "Input should be a valid string",
            "rate limit exceeded",
            "context length exceeded",
        ] {
            assert!(!rejected_session("opencode", error), "{error}");
        }
        assert!(!rejected_session("claude", "invalid_request_error messages.2.tool.content.str"));
    }
}
