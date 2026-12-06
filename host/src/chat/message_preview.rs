//! What a list may show for a message (agentes.chat ADR 0100 / 0091).
//! Agent-facing notice text and unheard voice transcripts are never leaked into a channel preview.

use serde_json::{Value, json};

pub const CHANNEL_PREVIEW_LENGTH: usize = 140;

pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn snippet(text: &str, max: usize) -> String {
    let line = one_line(text);
    if line.chars().count() <= max {
        return line;
    }
    let cut: String = line.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

/// `notice_kind` is None for an ordinary person message. Voice text is only shown when typed.
pub fn readable(body: &str, notice_kind: Option<&str>, voice_text: Option<&str>, answer: Option<&str>) -> String {
    match notice_kind {
        None => body.to_owned(),
        Some("voice") => voice_text.unwrap_or("").to_owned(),
        Some("routine_handoff" | "talker_reply" | "github_event") => body.to_owned(),
        Some("consult_reply") => answer.unwrap_or("").to_owned(),
        Some(_) => String::new(),
    }
}

pub fn preview(body: &str, notice_kind: Option<&str>, voice_text: Option<&str>, answer: Option<&str>) -> Value {
    json!({"text": snippet(&readable(body, notice_kind, voice_text, answer), CHANNEL_PREVIEW_LENGTH)})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ordinary_message_is_shown_as_one_line() {
        assert_eq!(snippet("hello\n  world", 140), "hello world");
    }

    #[test]
    fn a_voice_without_typed_words_has_no_preview_text() {
        assert_eq!(readable("transcript", Some("voice"), None, None), "");
        assert_eq!(readable("transcript", Some("voice"), Some("hi"), None), "hi");
    }

    #[test]
    fn agent_facing_notices_are_not_shown_in_lists() {
        assert_eq!(readable("please call tool", Some("agent_notice"), None, None), "");
        assert_eq!(readable("handoff", Some("routine_handoff"), None, None), "handoff");
        assert_eq!(readable("ref", Some("consult_reply"), None, Some("answer")), "answer");
    }

    #[test]
    fn a_long_preview_is_cut_with_an_ellipsis() {
        assert_eq!(snippet("abcdef", 4), "abc…");
    }
}
