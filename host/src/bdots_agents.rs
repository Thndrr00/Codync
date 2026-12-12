#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/island/agents.ts`: known agents, permission-card
//! rules and name/color resolution. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Agents Coucou knows by id, name and color (KNOWN_AGENTS).
pub const KNOWN_AGENTS: [(&str, &str, &str); 10] = [
    ("cursor", "Cursor", "#C0C4CC"),
    ("antigravity", "Antigravity", "#E879F9"),
    ("codex", "Codex", "#2DD4BF"),
    ("gemini", "Gemini CLI", "#8AB4F8"),
    ("copilot", "Copilot CLI", "#818CF8"),
    ("muse", "Muse Code", "#38BDF8"),
    ("opencode", "OpenCode", "#4ADE80"),
    ("amp", "Amp", "#F59E0B"),
    ("hermes", "Hermes", "#C084FC"),
    ("claude-desktop", "Claude Desktop", "#D97757"),
];

/// Agents whose permission requests get a card (APPROVAL_AGENTS).
pub const APPROVAL_AGENTS: [&str; 5] = ["codex", "copilot", "muse", "claude-desktop", "opencode"];

/// Kind of Antigravity's synthesized approval card (AGY_CARD_KIND).
pub const AGY_CARD_KIND: &str = "agy_pre_tool";

/// Fallback colors for unknown agents.
pub const FALLBACK_COLORS: [&str; 4] = ["#22C55E", "#EAB308", "#60A5FA", "#E879F9"];

/// Longest accepted custom agent id.
pub const MAX_AGENT_ID: usize = 24;

/// Whether the island shows a card for this agent's permission request (takesCard).
pub fn takes_card(agent: Option<&str>, kind: Option<&str>) -> bool {
    match agent {
        None => true,
        Some(id) if APPROVAL_AGENTS.contains(&id) => true,
        Some("antigravity") => kind == Some(AGY_CARD_KIND),
        _ => false,
    }
}

/// Same rule as HookServer.validateAgent; "claude" is reserved (validateAgent).
pub fn validate_agent(raw: Option<&str>) -> Option<&str> {
    let value = raw?;
    if value.is_empty() || value.len() > MAX_AGENT_ID || value == "claude" {
        return None;
    }
    if !value.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-') {
        return None;
    }
    Some(value)
}

/// The name of a known agent, or its id (agentName).
pub fn agent_name(id: &str) -> &str {
    KNOWN_AGENTS.iter().find(|(candidate, _, _)| *candidate == id).map_or(id, |(_, name, _)| *name)
}

/// The color of a known agent, or a stable fallback (agentColor).
pub fn agent_color(id: &str) -> &'static str {
    if let Some((_, _, color)) = KNOWN_AGENTS.iter().find(|(candidate, _, _)| *candidate == id) {
        return color;
    }
    let mut hash: i64 = 0;
    for byte in id.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(i64::from(byte));
    }
    FALLBACK_COLORS[hash.unsigned_abs() as usize % FALLBACK_COLORS.len()]
}

/// Whether an agent is in the known catalog.
pub fn is_known(id: &str) -> bool {
    KNOWN_AGENTS.iter().any(|(candidate, _, _)| *candidate == id)
}

/// Whether an agent can answer permission cards.
pub fn takes_approvals(id: &str) -> bool {
    APPROVAL_AGENTS.contains(&id)
}

/// Pill id for an agent, as in the catalog (agent_<id>).
pub fn pill_id(id: &str) -> String {
    format!("agent_{id}")
}

/// Agent id from a pill id, when it has the prefix.
pub fn from_pill_id(pill: &str) -> Option<&str> {
    pill.strip_prefix("agent_").filter(|id| !id.is_empty())
}

/// The catalog entry of an agent as a value.
pub fn agent_entry(id: &str) -> Value {
    json!({"id": id, "name": agent_name(id), "color": agent_color(id), "known": is_known(id)})
}

/// All known agents as values.
pub fn catalog() -> Vec<Value> {
    KNOWN_AGENTS.iter().map(|(id, _, _)| agent_entry(id)).collect()
}

/// One line describing an agent (agentLine).
pub fn agent_line(id: &str) -> String {
    format!("{} · {}", agent_name(id), agent_color(id))
}

/// Whether an agent id is a valid custom one (not reserved, not known).
pub fn is_custom(id: Option<&str>) -> bool {
    validate_agent(id).is_some() && !is_known(id.unwrap_or(""))
}

/// Ids of the agents that get approval cards.
pub fn approval_ids() -> Vec<&'static str> {
    APPROVAL_AGENTS.to_vec()
}

/// Names of the known agents in catalog order.
pub fn agent_names() -> Vec<&'static str> {
    KNOWN_AGENTS.iter().map(|(_, name, _)| *name).collect()
}

/// The card kind for an agent: synthetic Antigravity or an ordinary approval.
pub fn card_kind(id: &str) -> Option<&'static str> {
    if id == "antigravity" {
        Some(AGY_CARD_KIND)
    } else if takes_approvals(id) {
        Some("approval")
    } else {
        None
    }
}

/// Whether an agent id is one of the reserved ones.
pub fn is_reserved(id: &str) -> bool {
    id == "claude" || id == "coucou"
}

/// Agent id lowercased and trimmed for comparison.
pub fn normalize_agent(raw: Option<&str>) -> Option<String> {
    validate_agent(raw).map(|value| value.trim().to_ascii_lowercase())
}

/// The first approval agent in catalog order.
pub fn first_approval() -> &'static str {
    APPROVAL_AGENTS[0]
}

/// Whether a card kind is Antigravity's synthetic one.
pub fn is_agy_kind(kind: Option<&str>) -> bool {
    kind == Some(AGY_CARD_KIND)
}

/// The color of an agent by its pill id.
pub fn color_for_pill(pill: &str) -> &'static str {
    from_pill_id(pill).map_or(FALLBACK_COLORS[0], agent_color)
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(known: usize, approvals: usize, fallbacks: usize, claude: bool) -> Vec<(&'static str, String)> {
    vec![
        ("known", count_label(known)),
        ("approvals", count_label(approvals)),
        ("fallbacks", count_label(fallbacks)),
        ("claude", if claude { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_cards() {
        assert_eq!(KNOWN_AGENTS.len(), 10);
        assert_eq!(APPROVAL_AGENTS.len(), 5);
        assert_eq!(AGY_CARD_KIND, "agy_pre_tool");
        assert_eq!(FALLBACK_COLORS.len(), 4);
        assert_eq!(MAX_AGENT_ID, 24);
        assert!(takes_card(None, None));
        assert!(takes_card(Some("codex"), None));
        assert!(takes_card(Some("antigravity"), Some(AGY_CARD_KIND)));
        assert!(!takes_card(Some("antigravity"), None));
        assert!(!takes_card(Some("cursor"), None));
    }

    #[test]
    fn validation() {
        assert_eq!(validate_agent(Some("codex")), Some("codex"));
        assert_eq!(validate_agent(Some("a-1")), Some("a-1"));
        assert_eq!(validate_agent(Some("claude")), None);
        assert_eq!(validate_agent(Some("Bad")), None);
        assert_eq!(validate_agent(Some("a_b")), None);
        assert_eq!(validate_agent(Some(&"x".repeat(25))), None);
        assert_eq!(validate_agent(None), None);
    }

    #[test]
    fn names_and_colors() {
        assert_eq!(agent_name("cursor"), "Cursor");
        assert_eq!(agent_name("custom"), "custom");
        assert_eq!(agent_color("codex"), "#2DD4BF");
        assert!(FALLBACK_COLORS.contains(&agent_color("custom")));
        assert!(is_known("hermes"));
        assert!(!is_known("custom"));
        assert!(takes_approvals("opencode"));
        assert!(!takes_approvals("cursor"));
        assert_eq!(pill_id("codex"), "agent_codex");
        assert_eq!(from_pill_id("agent_codex"), Some("codex"));
        assert_eq!(from_pill_id("codex"), None);
    }

    #[test]
    fn presentation() {
        assert_eq!(agent_entry("codex")["name"], "Codex");
        assert_eq!(catalog().len(), KNOWN_AGENTS.len());
        assert!(agent_line("cursor").contains("Cursor"));
        assert!(is_reserved("claude"));
        assert!(!is_reserved("codex"));
        assert_eq!(normalize_agent(Some("codex")).as_deref(), Some("codex"));
        assert_eq!(normalize_agent(Some("Codex")), None);
        assert_eq!(first_approval(), "codex");
        assert!(is_agy_kind(Some(AGY_CARD_KIND)));
        assert_eq!(color_for_pill("agent_codex"), "#2DD4BF");
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(10, 5, 4, true).len(), 4);
    }
}
