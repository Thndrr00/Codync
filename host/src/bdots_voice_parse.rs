#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from the prologue of Coucou's `NotchBuddy/Sources/App/Voice/IntentParser.swift`: what
//! a spoken command loses before it is understood.
//!
//! The words are normalised, then the useless parts go: a trailing "dans les pilules" or "à la place", a
//! leading "merci" or "bon alors", a politeness prefix such as "tu peux", filler words like "truc" or "peu",
//! and possessives become articles ("ma" → "la"). Infinitives become imperatives, so "mettre" and "mets" are
//! one word for the rest of the parser. Volume is read from "volume 50" but not from "volume 500". Only
//! `botInsights` uses this.
//!
//! `bdots_entity_resolve::normalise` folds the text, `bdots_voice_intents` owns the vocabulary a command
//! becomes, and this cleans the sentence before either is used.

use serde_json::{Value, json};

/// Spoken interjections dropped from the start.
pub const INTERJECTIONS: [&str; 12] =
    ["merci", "ouais", "bon", "alors", "ben", "bah", "euh", "heu", "hum", "ok", "okay", "hey"];

/// Politeness prefixes dropped from the start, longest first.
pub const POLITENESS: &[&str] = &[
    "est ce que tu pourrais",
    "est ce que tu peux",
    "s il te plait",
    "s il vous plait",
    "pourrais tu",
    "pourriez vous",
    "can you",
    "could you",
    "would you",
    "tu peux",
    "peux tu",
    "please",
    "stp",
];

/// Infinitives, and the imperative the parser keeps.
pub const INFINITIVES: [(&str, &str); 14] = [
    ("mettre", "mets"),
    ("remettre", "remets"),
    ("ajouter", "ajoute"),
    ("rajouter", "rajoute"),
    ("enlever", "enleve"),
    ("retirer", "retire"),
    ("supprimer", "supprime"),
    ("lancer", "lance"),
    ("jouer", "joue"),
    ("ouvrir", "ouvre"),
    ("envoyer", "envoie"),
    ("ecrire", "ecris"),
    ("activer", "active"),
    ("desactiver", "desactive"),
];

/// Words that only take room, including the placeholders said before a name.
pub const FILLERS: &[&str] = &[
    "un", "peu", "s", "il", "te", "plait", "moi", "truc", "chose", "machin", "bidule", "pile", "piles", "aussi", "stp",
];

/// Possessives that become articles, so "ma pilule" reads like "la pilule".
pub const SYNONYMS: [(&str, &str); 3] = [("ma", "la"), ("mon", "le"), ("mes", "les")];

/// Articles and placeholder names dropped from the front of an entity.
pub const ARTICLES: &[&str] = &[
    "du", "de", "la", "le", "les", "des", "l", "some", "the", "a", "an", "pilule", "pill", "pile", "piles", "ma",
    "mon", "mes",
];

/// The places a trailing "dans …" may name.
pub const PLACES: &[&str] = &["pilules", "pilule", "notch", "encoche", "barre", "liste"];

/// The tails that mean "instead", already normalised.
pub const INSTEAD: &[&[&str]] = &[&["a", "la", "place"], &["a", "sa", "place"], &["instead"]];

/// Verbs that start a new action inside one sentence.
pub const SEGMENT_VERBS: &[&str] = &[
    "ajoute",
    "ajouter",
    "rajoute",
    "rajouter",
    "mets",
    "met",
    "mettre",
    "remets",
    "remettre",
    "active",
    "activer",
    "enleve",
    "enlever",
    "retire",
    "retirer",
    "supprime",
    "supprimer",
    "vire",
    "virer",
    "degage",
    "degager",
    "desactive",
    "desactiver",
    "cache",
    "cacher",
    "lance",
    "lancer",
    "joue",
    "jouer",
    "add",
    "remove",
    "put",
    "enable",
    "disable",
    "play",
];

/// The words that join two actions.
pub const JOINERS: [&str; 5] = ["et", "puis", "ensuite", "and", "then"];

/// The words of a command, normalised.
pub fn words(raw: &str) -> Vec<String> {
    crate::bdots_entity_resolve::normalise(raw).split_whitespace().map(str::to_owned).collect()
}

/// Whether a word is an interjection.
pub fn is_interjection(word: &str) -> bool {
    INTERJECTIONS.contains(&word)
}

/// The words without their leading interjections, keeping the last one.
pub fn strip_interjections(words: &[String]) -> Vec<String> {
    let mut out = words.to_vec();
    while out.len() > 1 && out.first().is_some_and(|word| is_interjection(word)) {
        out.remove(0);
    }
    out
}

/// The words without a politeness prefix.
pub fn strip_politeness(words: &[String]) -> Vec<String> {
    let mut prefixes: Vec<&str> = POLITENESS.to_vec();
    prefixes.sort_by_key(|prefix| std::cmp::Reverse(prefix.split_whitespace().count()));
    for prefix in prefixes {
        let wanted: Vec<&str> = prefix.split_whitespace().collect();
        if words.len() > wanted.len() && words.iter().take(wanted.len()).map(String::as_str).eq(wanted) {
            return words[wanted.len()..].to_vec();
        }
    }
    words.to_vec()
}

/// The imperative of an infinitive, or the word itself.
pub fn to_imperative(word: &str) -> &str {
    INFINITIVES.iter().find(|(known, _)| *known == word).map_or(word, |(_, imperative)| *imperative)
}

/// The words with their infinitives turned into imperatives.
pub fn to_imperatives(words: &[String]) -> Vec<String> {
    words.iter().map(|word| to_imperative(word).to_owned()).collect()
}

/// The words without fillers, and with their possessives turned into articles.
pub fn defilter(words: &[String]) -> Vec<String> {
    words
        .iter()
        .filter_map(|word| {
            if let Some((_, article)) = SYNONYMS.iter().find(|(known, _)| *known == word.as_str()) {
                Some((*article).to_owned())
            } else if FILLERS.contains(&word.as_str()) {
                None
            } else {
                Some(word.clone())
            }
        })
        .collect()
}

/// The words without a trailing "dans les pilules" / "dans le notch" / "dans la barre".
pub fn strip_trailing_location(words: &[String]) -> Vec<String> {
    let Some(at) = words.iter().rposition(|word| word == "dans").filter(|at| *at > 0) else {
        return words.to_vec();
    };
    let tail = &words[at + 1..];
    let article = tail.first().is_some_and(|word| matches!(word.as_str(), "les" | "la" | "le" | "l"));
    let ok = (tail.len() == 1 && article)
        || (tail.len() == 2 && article && tail.get(1).is_some_and(|place| PLACES.contains(&place.as_str())));
    if ok { words[..at].to_vec() } else { words.to_vec() }
}

/// The words without a trailing "à la place" / "instead".
pub fn strip_trailing_instead(words: &[String]) -> Vec<String> {
    for tail in INSTEAD {
        if words.len() > tail.len()
            && words[words.len() - tail.len()..].iter().map(String::as_str).eq(tail.iter().copied())
        {
            return words[..words.len() - tail.len()].to_vec();
        }
    }
    words.to_vec()
}

/// A name without the articles in front of it.
pub fn strip_articles(name: &str) -> String {
    let mut out: Vec<&str> = name.split_whitespace().collect();
    while out.first().is_some_and(|word| ARTICLES.contains(&word.to_lowercase().as_str())) {
        out.remove(0);
    }
    out.join(" ")
}

/// A name split on "et" / "and".
pub fn split_by_conjunction(name: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for word in name.split_whitespace() {
        if word == "et" || word == "and" {
            if !current.is_empty() {
                parts.push(current.join(" "));
                current.clear();
            }
        } else {
            current.push(word);
        }
    }
    if !current.is_empty() {
        parts.push(current.join(" "));
    }
    parts
}

/// Whether a sequence of words appears whole somewhere in the words.
pub fn contains_sequence(words: &[String], sequence: &[&str]) -> bool {
    index_of_sequence(sequence, words).is_some()
}

/// Where a sequence of words first appears.
pub fn index_of_sequence(sequence: &[&str], words: &[String]) -> Option<usize> {
    if sequence.is_empty() || sequence.len() > words.len() {
        return None;
    }
    (0..=words.len() - sequence.len())
        .find(|start| words[*start..*start + sequence.len()].iter().map(String::as_str).eq(sequence.iter().copied()))
}

/// Whether any of several sequences appears.
pub fn matches_any(words: &[String], table: &[&[&str]]) -> bool {
    table.iter().any(|sequence| contains_sequence(words, sequence))
}

/// What follows the first of several triggers, longest first.
pub fn extract_after(words: &[String], triggers: &[&[&str]]) -> Option<String> {
    let mut sorted: Vec<&[&str]> = triggers.to_vec();
    sorted.sort_by_key(|trigger| std::cmp::Reverse(trigger.len()));
    for trigger in sorted {
        if trigger.is_empty() || trigger.len() >= words.len() {
            continue;
        }
        if let Some(at) = index_of_sequence(trigger, words) {
            let rest = words[at + trigger.len()..].join(" ");
            if !rest.is_empty() {
                return Some(rest);
            }
        }
    }
    None
}

/// The volume a command sets, from 0 to 100.
pub fn extract_volume(words: &[String]) -> Option<u32> {
    let volume = words.iter().position(|word| word == "volume")?;
    let (at, value) =
        words.iter().enumerate().rev().find_map(|(at, word)| word.parse::<u32>().ok().map(|value| (at, value)))?;
    if at > volume && value <= 100 { Some(value) } else { None }
}

/// A sentence split where a new action verb starts, once the current piece already has one.
pub fn split_on_action_verbs(segment: &str) -> Vec<String> {
    let mut parts: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut current_has_verb = false;
    for word in words(segment) {
        let verb = SEGMENT_VERBS.contains(&word.as_str());
        if verb && current_has_verb {
            parts.push(current);
            current = Vec::new();
            current_has_verb = false;
        }
        current.push(word);
        if verb {
            current_has_verb = true;
        }
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts
        .into_iter()
        .map(|mut part| {
            while part.last().is_some_and(|word| JOINERS.contains(&word.as_str())) {
                part.pop();
            }
            while part.first().is_some_and(|word| JOINERS.contains(&word.as_str())) {
                part.remove(0);
            }
            part.join(" ")
        })
        .filter(|part| !part.is_empty())
        .collect()
}

/// A command cleaned: no interjections, politeness, fillers, trailing place or infinitive.
pub fn clean(raw: &str) -> Vec<String> {
    let cleaned = defilter(&words(raw));
    let cleaned = strip_trailing_location(&cleaned);
    let cleaned = strip_trailing_instead(&cleaned);
    let cleaned = strip_interjections(&cleaned);
    let cleaned = strip_politeness(&cleaned);
    to_imperatives(&cleaned)
}

/// Summary rows for the card.
pub fn summary(raw: &str) -> Vec<(&'static str, String)> {
    let before = words(raw).len();
    let after = clean(raw).len();
    vec![
        ("words", before.to_string()),
        ("kept", after.to_string()),
        ("verbs", SEGMENT_VERBS.len().to_string()),
        ("removed", before.saturating_sub(after).to_string()),
    ]
}

/// The state the card reads.
pub fn view(raw: &str) -> Value {
    json!({
        "words": words(raw).len(),
        "cleaned": clean(raw),
        "line": clean(raw).join(" "),
        "volume": extract_volume(&words(raw)),
        "parts": split_on_action_verbs(raw),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(INTERJECTIONS.len(), 12);
        assert_eq!(INFINITIVES.len(), 14);
        assert_eq!(SYNONYMS.len(), 3);
        assert_eq!(JOINERS.len(), 5);
        assert!(SEGMENT_VERBS.contains(&"ajoute"));
        assert!(PLACES.contains(&"notch"));
        assert!(ARTICLES.contains(&"the"));
    }

    #[test]
    fn the_words_are_folded_and_split() {
        assert_eq!(words("C'est l'heure"), ["c", "est", "l", "heure"]);
        assert_eq!(words("Mets  Stripe"), ["mets", "stripe"]);
        assert!(words("   ").is_empty());
        // accents, apostrophes and hyphens all become separators
        assert_eq!(words("déjà-vu"), ["deja", "vu"]);
    }

    #[test]
    fn the_interjections() {
        assert!(is_interjection("merci"));
        assert!(!is_interjection("mets"));
        assert_eq!(strip_interjections(&words("merci bon ajoute Stripe")), ["ajoute", "stripe"]);
        // the last word is never removed, even if it is one
        assert_eq!(strip_interjections(&words("merci")), ["merci"]);
        assert_eq!(strip_interjections(&[]), Vec::<String>::new());
    }

    #[test]
    fn the_politeness() {
        assert_eq!(strip_politeness(&words("tu peux ajouter Stripe")), ["ajouter", "stripe"]);
        assert_eq!(strip_politeness(&words("est ce que tu peux ajouter Stripe")), ["ajouter", "stripe"]);
        assert_eq!(strip_politeness(&words("can you add Stripe")), ["add", "stripe"]);
        // nothing to strip
        assert_eq!(strip_politeness(&words("ajoute Stripe")), ["ajoute", "stripe"]);
    }

    #[test]
    fn the_infinitives() {
        assert_eq!(to_imperative("mettre"), "mets");
        assert_eq!(to_imperative("ajouter"), "ajoute");
        assert_eq!(to_imperative("ajoute"), "ajoute");
        assert_eq!(
            to_imperatives(&words("mettre Stripe et lancer Spotify")),
            ["mets", "stripe", "et", "lance", "spotify"]
        );
    }

    #[test]
    fn the_fillers_and_the_possessives() {
        assert_eq!(defilter(&words("mets le truc Gemini")), ["mets", "le", "gemini"]);
        assert_eq!(defilter(&words("ma pilule")), ["la", "pilule"]);
        assert_eq!(defilter(&words("mon pote")), ["le", "pote"]);
        // a whole command keeps only what matters
        assert_eq!(defilter(&words("il y a un peu de Stripe")), ["y", "a", "de", "stripe"]);
    }

    #[test]
    fn the_trailing_places() {
        assert_eq!(strip_trailing_location(&words("ajoute Stripe dans les pilules")), ["ajoute", "stripe"]);
        assert_eq!(strip_trailing_location(&words("mets GitHub dans le notch")), ["mets", "github"]);
        assert_eq!(strip_trailing_location(&words("ajoute Stripe dans la barre")), ["ajoute", "stripe"]);
        // "dans" with something else after it stays
        assert_eq!(strip_trailing_location(&words("cherche dans mes notes")), ["cherche", "dans", "mes", "notes"]);
        // "dans" first is not a place
        assert_eq!(strip_trailing_location(&words("dans les pilules")), ["dans", "les", "pilules"]);
    }

    #[test]
    fn the_trailing_instead() {
        assert_eq!(strip_trailing_instead(&words("mets Stripe a la place")), ["mets", "stripe"]);
        assert_eq!(strip_trailing_instead(&words("enleve GitHub instead")), ["enleve", "github"]);
        assert_eq!(strip_trailing_instead(&words("mets Stripe")), ["mets", "stripe"]);
        // the whole command is never emptied
        assert_eq!(strip_trailing_instead(&words("a la place")), ["a", "la", "place"]);
    }

    #[test]
    fn the_articles_and_the_conjunctions() {
        assert_eq!(strip_articles("le truc Gemini"), "truc Gemini");
        assert_eq!(strip_articles("the pill Stripe"), "Stripe");
        assert_eq!(strip_articles("Stripe"), "Stripe");
        assert_eq!(split_by_conjunction("Daft Punk et Simon"), ["Daft Punk", "Simon"]);
        assert_eq!(split_by_conjunction("Daft Punk and Simon and Garfunkel"), ["Daft Punk", "Simon", "Garfunkel"]);
        assert_eq!(split_by_conjunction("Daft Punk"), ["Daft Punk"]);
        assert_eq!(split_by_conjunction(""), Vec::<String>::new());
    }

    #[test]
    fn the_sequences_and_the_triggers() {
        let words = words("mets Daft Punk sur Spotify");
        assert_eq!(index_of_sequence(&["sur"], &words), Some(3));
        assert_eq!(index_of_sequence(&["daft", "punk"], &words), Some(1));
        assert_eq!(index_of_sequence(&["nope"], &words), None);
        assert_eq!(index_of_sequence(&[], &words), None);
        assert!(contains_sequence(&words, &["daft", "punk"]));
        assert!(matches_any(&words, &[&["nope"], &["sur"]]));
        assert!(!matches_any(&words, &[&["pause"]]));
        assert_eq!(extract_after(&words, &[&["sur"]]).as_deref(), Some("spotify"));
        // nothing after the trigger is nothing
        assert_eq!(extract_after(&words("sur"), &[&["sur"]]), None);
    }

    #[test]
    fn the_volume() {
        assert_eq!(extract_volume(&words("volume 50")), Some(50));
        assert_eq!(extract_volume(&words("mets le volume a 30")), Some(30));
        // over the range, or before the word, is not a volume
        assert_eq!(extract_volume(&words("volume 500")), None);
        assert_eq!(extract_volume(&words("50 volume")), None);
        assert_eq!(extract_volume(&words("mets 50")), None);
        assert_eq!(extract_volume(&words("volume")), None);
    }

    #[test]
    fn the_split_of_actions() {
        assert_eq!(split_on_action_verbs("ajoute Stripe enleve Vercel"), ["ajoute Stripe", "enleve Vercel"]);
        // a joining word stays out of both pieces
        assert_eq!(split_on_action_verbs("mets Gemini et enleve GitHub"), ["mets Gemini", "enleve GitHub"]);
        // one verb keeps the whole sentence
        assert_eq!(split_on_action_verbs("ajoute Notion et Stripe"), ["ajoute Notion et Stripe"]);
        assert!(split_on_action_verbs("").is_empty());
    }

    #[test]
    fn a_whole_command_cleaned() {
        assert_eq!(clean("merci tu peux ajouter Stripe dans les pilules"), ["ajoute", "stripe"]);
        assert_eq!(clean("bon alors mets GitHub a la place"), ["mets", "github"]);
        // an empty command stays empty
        assert!(clean("").is_empty());
        assert!(clean("   ").is_empty());
        // the last interjection is kept
        assert_eq!(clean("merci"), ["merci"]);
    }

    #[test]
    fn the_state() {
        let view = view("merci tu peux ajouter Stripe dans les pilules");
        assert_eq!(view["words"], 8);
        assert_eq!(view["cleaned"], json!(["ajoute", "stripe"]));
        assert_eq!(view["line"], "ajoute stripe");
        assert!(view["volume"].is_null());
        assert_eq!(view["parts"], json!(["merci tu peux ajouter stripe dans les pilules"]));
        assert_eq!(summary("merci tu peux ajouter Stripe dans les pilules").len(), 4);
        assert_eq!(summary("merci tu peux ajouter Stripe dans les pilules")[1].1, "2");
    }
}
