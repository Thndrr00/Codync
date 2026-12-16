#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/ConversationContext.swift`: the
//! last command a person gave, so a relative follow-up can be resolved — "y Vercel también" repeats
//! the same action on another target, and "deshaz eso" undoes it.
//!
//! A command is kept as `verb:target` (or just `verb`), which is all the resolution needs. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// The verbs whose last use is worth remembering (a follow-up repeats or undoes one of them).
pub const REMEMBERED: [&str; 10] = [
    "pill_add",
    "pill_add_many",
    "pill_remove",
    "pill_remove_many",
    "pill_set_main",
    "pill_replace",
    "music_play",
    "music_pause",
    "volume_up",
    "volume_down",
];

/// The words that begin "same action, another target".
pub const SAME_LEADS: [&str; 7] = ["et", "aussi", "ajoute", "pareil", "idem", "also", "same"];

/// The words that undo the last command.
pub const REVERSE_TRIGGERS: [&str; 7] =
    ["remets la", "remets le", "annule ca", "undo", "defait", "cancel that", "undo this"];

/// The words that may sit between "pareil" and the target.
pub const JOINERS: [&str; 3] = ["pour", "avec", "de"];

/// The commands a follow-up may undo.
pub const REVERSIBLE: [&str; 6] = ["pill_add", "pill_remove", "music_play", "music_pause", "volume_up", "volume_down"];

/// The verb a command names (`pill_add:vercel` → `pill_add`).
pub fn verb_of(command: &str) -> &str {
    command.split(':').next().unwrap_or(command)
}

/// The target a command names, when it has one.
pub fn target_of(command: &str) -> Option<&str> {
    command.split_once(':').map(|(_, target)| target).filter(|target| !target.is_empty())
}

/// A command written from its verb and target.
pub fn command(verb: &str, target: Option<&str>) -> String {
    match target.filter(|target| !target.is_empty()) {
        Some(target) => format!("{verb}:{target}"),
        None => verb.to_owned(),
    }
}

/// Whether a command is one worth remembering.
pub fn is_remembered(command: &str) -> bool {
    REMEMBERED.contains(&verb_of(command))
}

/// The command kept after a turn: a remembered one, else the one already kept.
pub fn remember(previous: Option<&str>, intent: &str) -> Option<String> {
    if is_remembered(intent) { Some(intent.to_owned()) } else { previous.map(str::to_owned) }
}

/// The words of a phrase, lowercased, punctuation dropped.
pub fn normalise(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|ch: char| !ch.is_alphanumeric() && ch != '\'' && ch != '-')
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The target a "same action, another target" phrase names, when it names one.
pub fn same_target(words: &[String]) -> Option<String> {
    let first = words.first().map(String::as_str)?;
    let target: Vec<&str> = match first {
        "et" => match words.iter().position(|word| word == "aussi") {
            Some(at) if at > 1 => words[1..at].iter().map(String::as_str).collect(),
            _ if words.len() > 1 => words[1..].iter().map(String::as_str).collect(),
            _ => Vec::new(),
        },
        "aussi" if words.len() > 1 => words[1..].iter().map(String::as_str).collect(),
        "ajoute" if words.len() > 2 && words[1] == "aussi" => words[2..].iter().map(String::as_str).collect(),
        "pareil" | "idem" => match words.get(1).map(String::as_str) {
            Some(next) if JOINERS.contains(&next) && words.len() > 2 => words[2..].iter().map(String::as_str).collect(),
            Some(_) => words[1..].iter().map(String::as_str).collect(),
            None => Vec::new(),
        },
        "also" if words.len() > 1 => words[1..].iter().map(String::as_str).collect(),
        "same" if words.len() > 2 && words[1] == "for" => words[2..].iter().map(String::as_str).collect(),
        _ => {
            // a trailing "aussi": "Vercel aussi"
            if words.last().is_some_and(|word| word == "aussi") && words.len() > 1 {
                words[..words.len() - 1].iter().map(String::as_str).collect()
            } else {
                Vec::new()
            }
        }
    };
    if target.is_empty() { None } else { Some(target.join(" ")) }
}

/// Whether a phrase is one of the undo triggers.
pub fn is_reverse(words: &[String]) -> bool {
    let phrase = words.join(" ");
    REVERSE_TRIGGERS.iter().any(|trigger| phrase == *trigger || phrase.starts_with(&format!("{trigger} ")))
}

/// The command that undoes `intent`, when it may be undone.
pub fn inverse_of(intent: &str) -> Option<String> {
    let verb = verb_of(intent);
    if !REVERSIBLE.contains(&verb) {
        return None;
    }
    let target = target_of(intent);
    let inverse = match verb {
        "pill_add" => "pill_remove",
        "pill_remove" => "pill_add",
        "music_play" => "music_pause",
        "music_pause" => "music_play",
        "volume_up" => "volume_down",
        _ => "volume_up",
    };
    // a pause has no target, and a play that follows it starts one again
    let target = if verb == "music_pause" { None } else { target };
    Some(command(inverse, target))
}

/// The command a follow-up means, given the last one and the targets that exist.
pub fn resolve_relative(previous: Option<&str>, text: &str, targets: &[String]) -> Option<String> {
    let words = normalise(text);
    if words.is_empty() {
        return None;
    }
    if let Some(target) = same_target(&words) {
        let found = resolve_target(&target, targets)?;
        return repeat_on(previous, &found);
    }
    if is_reverse(&words) {
        return previous.and_then(inverse_of);
    }
    // a bare target: repeat the last action on it
    let bare = resolve_target(&words.join(" "), targets)?;
    repeat_on(previous, &bare)
}

/// The target a phrase names, from the ones that exist (exact, else a word of it).
pub fn resolve_target(text: &str, targets: &[String]) -> Option<String> {
    let wanted = text.trim().to_lowercase();
    if wanted.is_empty() {
        return None;
    }
    targets
        .iter()
        .find(|target| target.to_lowercase() == wanted)
        .or_else(|| targets.iter().find(|target| target.to_lowercase().contains(&wanted)))
        .cloned()
}

/// Repeating the last command on a target: the same verb, and adds become adds even when the last one
/// was a multiple.
pub fn repeat_on(previous: Option<&str>, target: &str) -> Option<String> {
    let previous = previous?;
    let verb = match verb_of(previous) {
        "pill_add" | "pill_add_many" => "pill_add",
        "pill_remove" | "pill_remove_many" => "pill_remove",
        other => other,
    };
    if matches!(verb, "music_play" | "music_pause" | "volume_up" | "volume_down") {
        return Some(command(verb, None));
    }
    Some(command(verb, Some(target)))
}

/// Whether a phrase starts with one of the "same action" leads.
pub fn has_lead(words: &[String]) -> bool {
    words.first().is_some_and(|first| SAME_LEADS.iter().any(|lead| lead == first))
}

/// The line a card shows: the last command and whether it may be undone.
pub fn last_line(previous: Option<&str>) -> String {
    let Some(previous) = previous else {
        return "No command yet".to_owned();
    };
    let undo = if inverse_of(previous).is_some() { ", can be undone" } else { "" };
    format!("Last: {}{undo}", previous.replace('_', " "))
}

/// Summary rows for the card.
pub fn summary(remembered: usize, reversible: usize, leads: usize) -> Vec<(&'static str, String)> {
    vec![
        ("remembered", crate::bdots_desk::compact_count(remembered as u64)),
        ("reversible", crate::bdots_desk::compact_count(reversible as u64)),
        ("leads", crate::bdots_desk::compact_count(leads as u64)),
        ("targets", crate::bdots_desk::compact_count(REMEMBERED.len() as u64)),
    ]
}

/// The card of the follow-up context.
pub fn card(previous: Option<&str>, targets: &[String]) -> Value {
    let repeat =
        previous.and_then(|last| targets.first().map(|target| repeat_on(Some(last), target).unwrap_or_default()));
    json!({
        "last": previous.unwrap_or(""),
        "line": last_line(previous),
        "reversible": previous.and_then(inverse_of),
        "repeatOnFirst": repeat,
        "targets": targets.len(),
        "hasLead": has_lead(&normalise(&targets.first().cloned().unwrap_or_default())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        normalise(text)
    }

    fn pills() -> Vec<String> {
        ["Vercel".to_owned(), "Stripe".to_owned(), "Linear".to_owned()].to_vec()
    }

    #[test]
    fn constants() {
        assert_eq!(REMEMBERED.len(), 10);
        assert_eq!(SAME_LEADS.len(), 7);
        assert_eq!(REVERSE_TRIGGERS.len(), 7);
        assert_eq!(JOINERS.len(), 3);
        assert_eq!(REVERSIBLE.len(), 6);
    }

    #[test]
    fn commands() {
        assert_eq!(verb_of("pill_add:vercel"), "pill_add");
        assert_eq!(verb_of("music_pause"), "music_pause");
        assert_eq!(target_of("pill_add:vercel"), Some("vercel"));
        assert_eq!(target_of("music_pause"), None);
        assert_eq!(target_of("pill_add:"), None);
        assert_eq!(command("pill_add", Some("vercel")), "pill_add:vercel");
        assert_eq!(command("music_pause", None), "music_pause");
        assert_eq!(command("pill_add", Some("")), "pill_add");
    }

    #[test]
    fn remembering() {
        assert!(is_remembered("pill_add:vercel"));
        assert!(is_remembered("music_play"));
        assert!(!is_remembered("greet"));
        assert!(!is_remembered(""));
        assert_eq!(remember(None, "pill_add:vercel").as_deref(), Some("pill_add:vercel"));
        assert_eq!(remember(Some("music_play"), "greet").as_deref(), Some("music_play"));
        assert_eq!(remember(None, "greet"), None);
        assert_eq!(remember(Some("music_play"), "greet").as_deref(), Some("music_play"));
    }

    #[test]
    fn normalising() {
        assert_eq!(words("Et Vercel, aussi !"), ["et", "vercel", "aussi"]);
        assert_eq!(words("Pareil pour Stripe"), ["pareil", "pour", "stripe"]);
        assert!(words("  ?!  ").is_empty());
        assert_eq!(words("Same for Linear"), ["same", "for", "linear"]);
    }

    #[test]
    fn same_action_another_target() {
        assert_eq!(same_target(&words("et Vercel")), Some("vercel".to_owned()));
        assert_eq!(same_target(&words("et Vercel aussi")), Some("vercel".to_owned()));
        assert_eq!(same_target(&words("aussi Vercel")), Some("vercel".to_owned()));
        assert_eq!(same_target(&words("Vercel aussi")), Some("vercel".to_owned()));
        assert_eq!(same_target(&words("ajoute aussi Stripe")), Some("stripe".to_owned()));
        assert_eq!(same_target(&words("pareil pour Linear")), Some("linear".to_owned()));
        assert_eq!(same_target(&words("pareil avec Linear")), Some("linear".to_owned()));
        assert_eq!(same_target(&words("pareil Linear")), Some("linear".to_owned()));
        assert_eq!(same_target(&words("idem pour Vercel")), Some("vercel".to_owned()));
        assert_eq!(same_target(&words("also Stripe")), Some("stripe".to_owned()));
        assert_eq!(same_target(&words("same for Linear")), Some("linear".to_owned()));
        assert_eq!(same_target(&words("")), None);
        assert_eq!(same_target(&words("et")), None);
        assert_eq!(same_target(&words("aussi")), None);
        assert_eq!(same_target(&words("same for")), None);
    }

    #[test]
    fn undoing() {
        assert!(is_reverse(&words("undo")));
        assert!(is_reverse(&words("remets la")));
        assert!(is_reverse(&words("annule ca")));
        assert!(is_reverse(&words("cancel that")));
        assert!(is_reverse(&words("undo this")));
        assert!(is_reverse(&words("defait")));
        assert!(!is_reverse(&words("undoes")));
        assert!(!is_reverse(&words("annule")));
        assert_eq!(inverse_of("pill_add:vercel").as_deref(), Some("pill_remove:vercel"));
        assert_eq!(inverse_of("pill_remove:vercel").as_deref(), Some("pill_add:vercel"));
        assert_eq!(inverse_of("music_play").as_deref(), Some("music_pause"));
        assert_eq!(inverse_of("music_pause").as_deref(), Some("music_play"));
        assert_eq!(inverse_of("volume_up").as_deref(), Some("volume_down"));
        assert_eq!(inverse_of("volume_down").as_deref(), Some("volume_up"));
        assert_eq!(inverse_of("pill_set_main:vercel"), None);
        assert_eq!(inverse_of("greet"), None);
    }

    #[test]
    fn targets() {
        assert_eq!(resolve_target("Vercel", &pills()).as_deref(), Some("Vercel"));
        assert_eq!(resolve_target("vercel", &pills()).as_deref(), Some("Vercel"));
        assert_eq!(resolve_target("linea", &pills()).as_deref(), Some("Linear"));
        assert_eq!(resolve_target("nope", &pills()), None);
        assert_eq!(resolve_target("  ", &pills()), None);
        assert_eq!(resolve_target("Vercel", &[]), None);
    }

    #[test]
    fn repeating() {
        assert_eq!(repeat_on(Some("pill_add:stripe"), "Vercel").as_deref(), Some("pill_add:Vercel"));
        assert_eq!(repeat_on(Some("pill_add_many:stripe"), "Vercel").as_deref(), Some("pill_add:Vercel"));
        assert_eq!(repeat_on(Some("pill_remove_many:stripe"), "Vercel").as_deref(), Some("pill_remove:Vercel"));
        assert_eq!(repeat_on(Some("music_play"), "Vercel").as_deref(), Some("music_play"));
        assert_eq!(repeat_on(Some("volume_up"), "Vercel").as_deref(), Some("volume_up"));
        assert_eq!(repeat_on(None, "Vercel"), None);
    }

    #[test]
    fn resolving() {
        let last = Some("pill_add:stripe");
        assert_eq!(resolve_relative(last, "et Vercel aussi", &pills()).as_deref(), Some("pill_add:Vercel"));
        assert_eq!(resolve_relative(last, "pareil pour Linear", &pills()).as_deref(), Some("pill_add:Linear"));
        assert_eq!(resolve_relative(last, "undo", &pills()).as_deref(), Some("pill_remove:stripe"));
        assert_eq!(resolve_relative(last, "Vercel", &pills()).as_deref(), Some("pill_add:Vercel"));
        assert!(resolve_relative(last, "unknown name", &pills()).is_none());
        assert!(resolve_relative(None, "undo", &pills()).is_none());
        assert!(resolve_relative(last, "", &pills()).is_none());
        // no remembered command and a bare target: adding is the default
        assert!(resolve_relative(None, "Vercel", &pills()).is_none());
        // a bare target with a remembered command repeats it
        assert_eq!(
            resolve_relative(Some("pill_remove:stripe"), "Linear", &pills()).as_deref(),
            Some("pill_remove:Linear")
        );
    }

    #[test]
    fn words_and_card() {
        assert_eq!(last_line(None), "No command yet");
        assert_eq!(last_line(Some("pill_add:vercel")), "Last: pill add:vercel, can be undone");
        assert_eq!(last_line(Some("pill_set_main:vercel")), "Last: pill set main:vercel");
        let card = card(Some("pill_add:stripe"), &pills());
        assert_eq!(card["reversible"], "pill_remove:stripe");
        assert_eq!(card["repeatOnFirst"], "pill_add:Vercel");
        assert_eq!(card["targets"], 3);
        assert_eq!(card(None, &[])["targets"], 0);
        assert_eq!(summary(1, 2, 7).len(), 4);
        assert!(has_lead(&words("et Vercel")));
        assert!(has_lead(&words("also Stripe")));
        assert!(!has_lead(&words("Vercel aussi")));
        assert!(!has_lead(&[]));
    }
}
