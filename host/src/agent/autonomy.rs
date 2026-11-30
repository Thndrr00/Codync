//! How a turn decides between doing the work and asking (OpenBot v0.81.3): finish the whole
//! request, choose small details instead of stopping to ask, and let a short or brief reply style
//! change only the wording. The rules are fixed text with no I/O, shared by the instructions and
//! the bounded completion check so both ask for the same items and work.

/// Part of every bot's instructions (`chat::context::render`).
pub const INSTRUCTIONS: &str = "Choose small details yourself (a name, a file format, an order) and say what you chose; ask only when the answer changes the result or only the user knows it. When you are unsure, do more of the requested work, not less. A short or brief reply style changes only the wording: it never reduces the work, the items or the checks the request asks for.";

/// Added to the completion check after a turn that used tools (`agent::bot::self_check`).
pub const FINISH_CHECK: &str = "Judge the request's items, not the reply's length: a short style never makes fewer items or steps done. A small detail with a sensible default (a name, format, order) is the agent's choice: choose it, say what you chose, and go on, instead of stopping to ask.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_style_never_shrinks_the_request() {
        for rule in [INSTRUCTIONS, FINISH_CHECK] {
            assert!(rule.contains("short") && rule.contains("style"), "the rule names the reply style: {rule}");
        }
        assert!(INSTRUCTIONS.contains("never reduces the work"), "the work stays the same");
        assert!(INSTRUCTIONS.contains("items"), "the request's items stay");
        assert!(FINISH_CHECK.contains("never makes fewer items or steps done"), "the finish rule keeps them");
    }

    #[test]
    fn a_small_detail_is_the_agents_choice() {
        for rule in [INSTRUCTIONS, FINISH_CHECK] {
            assert!(rule.contains("small detail"), "the rule names minor choices: {rule}");
        }
        assert!(INSTRUCTIONS.contains("say what you chose"), "the agent reports its choice");
        assert!(FINISH_CHECK.contains("say what you chose"), "the check asks for the choice, not a question");
        assert!(FINISH_CHECK.contains("instead of stopping to ask"), "a default ends the question");
    }
}
