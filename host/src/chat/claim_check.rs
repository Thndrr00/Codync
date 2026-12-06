//! A model-proposed change may only quote a line that appears exactly once in the agent's own
//! instructions (agentes.chat, HASH ba2378e59b). The host checks the quote against what it stores
//! before offering or applying anything.

use std::collections::HashSet;

use serde_json::{Value, json};

pub const LABEL_CHARS: usize = 40;
pub const MAX_SIDES: usize = 3;

fn resolve(handle: &str, agents: &[Value]) -> Option<usize> {
    let handle = handle.trim().trim_start_matches('@').to_ascii_lowercase();
    agents.iter().position(|agent| {
        agent["name"].as_str().is_some_and(|n| n.trim().trim_start_matches('@').eq_ignore_ascii_case(&handle))
    })
}

fn exactly_once(haystack: &str, needle: &str) -> bool {
    let Some(first) = haystack.find(needle) else { return false };
    haystack[first + needle.len()..].find(needle).is_none()
}

/// Accept only well-formed, distinct sides whose quoted line exists once in one agent's instructions.
pub fn accept(sides: &[Value], agents: &[Value]) -> Option<Value> {
    if sides.len() < 2 || sides.len() > MAX_SIDES {
        return None;
    }
    let mut used = HashSet::new();
    let mut lines = HashSet::new();
    let mut accepted = Vec::new();
    for side in sides {
        let line = side["line"].as_str()?.trim();
        let label = side["label"].as_str()?;
        if line.is_empty()
            || line.contains('\n')
            || label.is_empty()
            || label.chars().count() > LABEL_CHARS
            || !line.contains(label)
            || !lines.insert(line.to_owned())
        {
            return None;
        }
        let handles = side["agents"].as_array()?;
        let mut resolved = Vec::new();
        for handle in handles.iter().filter_map(|h| h.as_str()) {
            if let Some(at) = resolve(handle, agents) {
                if !used.insert(at) {
                    return None;
                }
                resolved.push(at);
            }
        }
        if resolved.is_empty() {
            return None;
        }
        if resolved.iter().any(|at| !agents[*at]["instructions"].as_str().is_some_and(|text| exactly_once(text, line)))
        {
            return None;
        }
        accepted.push(json!({"line": line, "agents": resolved}));
    }
    Some(json!({"sides": accepted}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agents() -> Vec<Value> {
        vec![
            json!({"name": "Scout", "instructions": "Be brief.\nAlways cite numbers."}),
            json!({"name": "Scribe", "instructions": "Write clearly.\nAlways cite numbers."}),
        ]
    }

    #[test]
    fn a_quote_that_exists_once_in_each_instructions_is_accepted() {
        let sides = [
            json!({"agents": ["@scout"], "line": "Be brief.", "label": "brief"}),
            json!({"agents": ["Scribe"], "line": "Write clearly.", "label": "clearly"}),
        ];
        assert!(accept(&sides, &agents()).is_some());
    }

    #[test]
    fn an_invented_or_repeated_quote_is_rejected() {
        let invented = [
            json!({"agents": ["Scout"], "line": "Be rude.", "label": "rude"}),
            json!({"agents": ["Scribe"], "line": "Write clearly.", "label": "clearly"}),
        ];
        assert!(accept(&invented, &agents()).is_none());
        let twice = [
            json!({"agents": ["Scout"], "line": "Always cite numbers.", "label": "numbers"}),
            json!({"agents": ["Scribe"], "line": "Always cite numbers.", "label": "numbers"}),
        ];
        assert!(accept(&twice, &agents()).is_none(), "same line on two agents is not allowed");
    }

    #[test]
    fn a_label_not_in_the_line_or_too_long_is_rejected() {
        let sides = [
            json!({"agents": ["Scout"], "line": "Be brief.", "label": "absent"}),
            json!({"agents": ["Scribe"], "line": "Write clearly.", "label": "clearly"}),
        ];
        assert!(accept(&sides, &agents()).is_none());
    }
}
