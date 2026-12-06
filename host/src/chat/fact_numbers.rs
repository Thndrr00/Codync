//! A model-written lead may not invent numbers: every number it names must appear in the facts
//! (agentes.chat, HASH 4c32ee7fc3). This is a pure post-check before the host stores or shows text.

use std::collections::HashSet;

pub const LEAD_MAX: usize = 600;

fn numbers(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_numeric() || matches!(ch, '.' | ',' | ' ' | '\u{00a0}') {
            current.push(ch);
        } else if !current.is_empty() {
            if current.chars().any(|c| c.is_numeric()) {
                out.push(current.trim().to_owned());
            }
            current.clear();
        }
    }
    if current.chars().any(|c| c.is_numeric()) {
        out.push(current.trim().to_owned());
    }
    out
}

fn known(facts: &str) -> HashSet<String> {
    numbers(facts).into_iter().collect()
}

pub fn holds_up(sentence: &str, facts: &str) -> bool {
    let known = known(facts);
    numbers(sentence).iter().all(|n| known.contains(n))
}

fn sentences(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut start = 0;
    for (at, ch) in chars.iter().enumerate() {
        if matches!(ch, '.' | '!' | '?') && chars.get(at + 1).is_none_or(|c| c.is_whitespace()) {
            out.push(chars[start..=at].iter().collect::<String>().trim().to_owned());
            start = at + 1;
        }
    }
    if start < chars.len() {
        out.push(chars[start..].iter().collect::<String>().trim().to_owned());
    }
    out
}

/// Short lead made only of sentences whose numbers the facts contain. `None` if nothing survives.
pub fn lead(text: &str, facts: &str) -> Option<String> {
    let mut out = String::new();
    for sentence in sentences(text) {
        if !holds_up(&sentence, facts) {
            continue;
        }
        let next = if out.is_empty() { sentence.len() } else { out.len() + 1 + sentence.len() };
        if next > LEAD_MAX {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&sentence);
    }
    if out.is_empty() || out.len() > LEAD_MAX { None } else { Some(out) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_the_facts_have_is_allowed() {
        assert!(holds_up("We closed 12 tasks.", "12 tasks were closed."));
    }

    #[test]
    fn an_invented_number_drops_its_sentence() {
        let text = "We closed 12 tasks. We saved 40 hours.";
        assert_eq!(lead(text, "12 tasks"), Some("We closed 12 tasks.".to_owned()));
    }

    #[test]
    fn a_lead_with_only_invented_numbers_is_rejected() {
        assert_eq!(lead("We saved 40 hours.", "12 tasks"), None);
    }

    #[test]
    fn the_lead_is_bounded() {
        let text = "Good. ".repeat(200);
        assert!(lead(&text, "none").is_some_and(|s| s.len() <= LEAD_MAX));
    }
}
