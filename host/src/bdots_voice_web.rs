#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/VoiceQuery.swift` (the web half): telling a
//! web search from a command, cutting the question out of "cherche sur internet …", telling a question from a
//! request, opening an app by name, and the text a model's answer may be read aloud.
//!
//! A web search needs both a web word and a search verb (or "Google" first): "ouvre Google Chrome" opens an
//! app, it does not search. The query keeps its own casing and accents, because only the request around it is
//! dropped. An answer read aloud loses its links, citations, headings, bullets and marks. Only `botInsights`
//! uses this.
//!
//! `bdots_voice_parse` cleans a command, `bdots_voice_topics` decides a question's topic, and this splits
//! the requests the other two leave alone.

use serde_json::{Value, json};

/// The words that say the search goes to the web, with a space on each side.
pub const WEB_WORDS: [&str; 8] =
    [" internet ", " web ", " google ", " googler ", " en ligne ", " online ", " look up ", " look it up "];

/// The verbs that make it a search.
pub const SEARCH_VERBS: [&str; 17] = [
    "cherche",
    "cherches",
    "chercher",
    "recherche",
    "recherches",
    "rechercher",
    "regarde",
    "regardes",
    "regarder",
    "trouve",
    "trouves",
    "trouver",
    "search",
    "look",
    "find",
    "check",
    "fais",
];

/// The phrases a query may start with, dropped from its front.
pub const HEADS: &[&[&str]] = &[
    &["est", "ce", "que", "tu", "pourrais"],
    &["est", "ce", "que", "tu", "peux"],
    &["je", "veux", "que", "tu"],
    &["i", "want", "you", "to"],
    &["tu", "pourrais"],
    &["pourrais", "tu"],
    &["tu", "peux"],
    &["peux", "tu"],
    &["can", "you"],
    &["could", "you"],
    &["would", "you"],
    &["ok"],
    &["okay"],
    &["coucou"],
    &["hey"],
    &["dis"],
    &["alors"],
    &["bon"],
    &["euh"],
    &["please"],
    &["stp"],
    &["fais", "moi", "une", "recherche"],
    &["fais", "une", "recherche"],
    &["faire", "une", "recherche"],
    &["fais", "des", "recherches"],
    &["do", "a", "web", "search"],
    &["do", "a", "search"],
    &["recherche", "internet"],
    &["recherche"],
    &["recherches"],
    &["rechercher"],
    &["cherche", "moi"],
    &["cherche"],
    &["cherches"],
    &["chercher"],
    &["regarde"],
    &["regardes"],
    &["regarder"],
    &["trouve", "moi"],
    &["trouve"],
    &["trouver"],
    &["search"],
    &["look", "it", "up"],
    &["look", "up"],
    &["google"],
    &["googler"],
    &["find", "out"],
    &["find"],
    &["check"],
    &["sur", "internet"],
    &["sur", "le", "web"],
    &["sur", "google"],
    &["en", "ligne"],
    &["internet"],
    &["on", "the", "internet"],
    &["on", "the", "web"],
    &["the", "internet"],
    &["the", "web"],
    &["online"],
    &["on", "google"],
    &["le", "web"],
    &["des", "informations", "sur"],
    &["des", "infos", "sur"],
    &["infos", "sur"],
    &["information", "about"],
    &["info", "about"],
    &["info", "on"],
    &["for", "me"],
    &["pour", "moi"],
    &["moi"],
    &["me"],
    &["for"],
    &["about"],
    &["sur"],
];

/// The phrases a query may end with, dropped from its back.
pub const TAILS: &[&[&str]] = &[
    &["sur", "internet"],
    &["sur", "le", "web"],
    &["sur", "google"],
    &["en", "ligne"],
    &["on", "the", "internet"],
    &["on", "the", "web"],
    &["on", "internet"],
    &["on", "google"],
    &["online"],
    &["internet"],
    &["s", "il", "te", "plait"],
    &["s", "il", "vous", "plait"],
    &["stp"],
    &["please"],
    &["pour", "moi"],
    &["for", "me"],
    &["merci"],
    &["thanks"],
    &["thank", "you"],
];

/// The verbs that open an app.
pub const APP_VERBS: [&str; 3] = ["ouvre", "ouvrir", "open"];

/// The words between "open" and the app's name.
pub const APP_FILLERS: [&str; 9] = ["moi", "l", "la", "le", "app", "application", "the", "appli", "une"];

/// The words dropped before deciding whether a phrase is a question.
pub const QUESTION_LEADS: [&str; 12] =
    ["ok", "okay", "coucou", "hey", "alors", "bon", "euh", "et", "and", "so", "mais", "but"];

/// The first words a question may start with.
pub const QUESTION_STARTERS: [&str; 29] = [
    "what", "who", "when", "where", "why", "how", "which", "whose", "is", "are", "was", "were", "does", "did", "qui",
    "quoi", "quand", "pourquoi", "comment", "combien", "quel", "quelle", "quels", "quelles", "explain", "explique",
    "raconte", "est", "ou",
];

/// The phrases that make a question, wherever they start it.
pub const QUESTION_PHRASES: [&str; 13] = [
    "qu est ce",
    "c est quoi",
    "c est qui",
    "est ce que",
    "est ce qu",
    "tell me",
    "dis moi",
    "parle moi",
    "ou est",
    "ou sont",
    "ou se",
    "ou en est",
    "what s",
];

/// The phrases that make it a request instead.
pub const REQUEST_PHRASES: [&str; 11] = [
    "tu peux",
    "peux tu",
    "est ce que tu peux",
    "est ce que tu pourrais",
    "tu pourrais",
    "pourrais tu",
    "can you",
    "could you",
    "would you",
    "will you",
    "please",
];

/// One word of the raw text, with its normalised form and where it sits.
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub norm: String,
    pub start: usize,
    pub end: usize,
}

/// The words of a text, split like the normaliser and keeping their place.
pub fn tokens(raw: &str) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::new();
    let mut start: Option<usize> = None;
    for (index, ch) in raw.char_indices() {
        let separator = ch.is_whitespace() || ch == '\'' || ch == '\u{2019}' || ch == '-';
        if separator {
            if let Some(from) = start.take() {
                let norm = crate::bdots_entity_resolve::normalise(&raw[from..index]);
                if !norm.is_empty() {
                    out.push(Token { norm, start: from, end: index });
                }
            }
        } else if start.is_none() {
            start = Some(index);
        }
    }
    if let Some(from) = start {
        let norm = crate::bdots_entity_resolve::normalise(&raw[from..]);
        if !norm.is_empty() {
            out.push(Token { norm, start: from, end: raw.len() });
        }
    }
    out
}

/// Whether a phrase says one of the web words.
pub fn has_web_word(raw: &str) -> bool {
    let normalized = format!(" {} ", crate::bdots_entity_resolve::normalise(raw));
    WEB_WORDS.iter().any(|word| normalized.contains(*word))
}

/// Whether a phrase starts with "google", the one word that is a search by itself.
pub fn starts_with_google(raw: &str) -> bool {
    tokens(raw).first().is_some_and(|token| matches!(token.norm.as_str(), "google" | "googler"))
}

/// Whether a phrase asks for a web search.
pub fn is_web_search(raw: &str) -> bool {
    if !has_web_word(raw) {
        return false;
    }
    let words: Vec<String> = tokens(raw).into_iter().map(|token| token.norm).collect();
    words.iter().any(|word| SEARCH_VERBS.contains(&word.as_str())) || starts_with_google(raw)
}

/// The text without the spaces and punctuation around it.
pub fn clean_query(text: &str) -> String {
    text.trim_matches(|ch: char| ch.is_whitespace() || ".,;:!?\"'".contains(ch)).to_owned()
}

/// The question inside a web search, as it was said.
pub fn web_query(raw: &str) -> Option<String> {
    if !is_web_search(raw) {
        return None;
    }
    let tokens = tokens(raw);
    let words: Vec<&str> = tokens.iter().map(|token| token.norm.as_str()).collect();
    let (mut head, mut tail) = (0usize, words.len());
    let mut changed = true;
    while changed && head < tail {
        changed = false;
        for sequence in HEADS {
            if head + sequence.len() <= tail
                && words[head..head + sequence.len()].iter().copied().eq(sequence.iter().copied())
            {
                head += sequence.len();
                changed = true;
                break;
            }
        }
        for sequence in TAILS {
            if tail >= sequence.len() + head
                && words[tail - sequence.len()..tail].iter().copied().eq(sequence.iter().copied())
            {
                tail -= sequence.len();
                changed = true;
                break;
            }
        }
    }
    if head >= tail {
        return Some(String::new());
    }
    Some(clean_query(&raw[tokens[head].start..tokens[tail - 1].end]))
}

/// A markdown link replaced by its label.
pub fn strip_links(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let Some(open) = rest.find('[') else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let label = &after[..close];
        let tail = &after[close + 1..];
        if let Some(after_open) = tail.strip_prefix('(') {
            if let Some(end) = after_open.find(')') {
                out.push_str(label);
                rest = &after_open[end + 1..];
                continue;
            }
        }
        out.push('[');
        rest = after;
    }
}

/// A line without its bullet, its number or its heading marks.
pub fn strip_bullet(line: &str) -> String {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
        return rest.to_owned();
    }
    let hashes = trimmed.chars().take_while(|ch| *ch == '#').count();
    if (1..=6).contains(&hashes) && trimmed[hashes..].starts_with(' ') {
        return trimmed[hashes + 1..].to_owned();
    }
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 {
        let rest = &trimmed[digits..];
        if let Some(after) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return after.to_owned();
        }
    }
    line.trim_start().to_owned()
}

/// The text without bare links and without citations like "[1]" or "[2, 3]".
pub fn strip_links_and_citations(text: &str) -> String {
    let without_citations = remove_citations(text);
    without_citations
        .split_whitespace()
        .filter(|word| !word.starts_with("http://") && !word.starts_with("https://"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The text without bracketed citations.
fn remove_citations(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let Some(open) = rest.find('[') else {
            out.push_str(rest);
            return out;
        };
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let inside = &after[..close];
        if !inside.is_empty() && inside.chars().all(|ch| ch.is_ascii_digit() || ch == ',' || ch == ' ') {
            out.push_str(&rest[..open]);
            rest = &after[close + 1..];
        } else {
            out.push_str(&rest[..=open]);
            rest = after;
        }
    }
}

/// The text of an answer as it may be read aloud: no links, citations, headings, bullets or marks.
pub fn spoken_text(markdown: &str) -> String {
    let linked = strip_links(markdown);
    let mut lines: Vec<String> = Vec::new();
    for line in linked.lines() {
        let line = strip_bullet(line);
        if !line.trim().is_empty() {
            lines.push(line);
        }
    }
    let mut text = lines.join(" ");
    for mark in ["**", "__", "`", "*"] {
        text = text.replace(mark, "");
    }
    let text = strip_links_and_citations(&text);
    let mut out = String::with_capacity(text.len());
    let mut last_space = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
            continue;
        }
        if ".,;:!?".contains(ch) {
            while out.ends_with(' ') {
                out.pop();
            }
        }
        out.push(ch);
        last_space = false;
    }
    out.trim().to_owned()
}

/// Whether a phrase starts like a request ("tu peux …", "can you …").
pub fn is_request(raw: &str) -> bool {
    let words: Vec<String> =
        crate::bdots_entity_resolve::normalise(raw).split_whitespace().map(str::to_owned).collect();
    let joined = words.join(" ");
    REQUEST_PHRASES.iter().any(|phrase| joined == *phrase || joined.starts_with(&format!("{phrase} ")))
}

/// Whether a phrase asks a question rather than giving a command.
pub fn looks_like_question(raw: &str) -> bool {
    let trimmed = raw.trim();
    let mut words: Vec<String> =
        crate::bdots_entity_resolve::normalise(trimmed).split_whitespace().map(str::to_owned).collect();
    while words.len() > 1 && words.first().is_some_and(|word| QUESTION_LEADS.contains(&word.as_str())) {
        words.remove(0);
    }
    let Some(first) = words.first() else {
        return false;
    };
    let joined = words.join(" ");
    if is_request(&joined) {
        return false;
    }
    if trimmed.ends_with('?') {
        return true;
    }
    if QUESTION_STARTERS.contains(&first.as_str()) {
        return true;
    }
    QUESTION_PHRASES.iter().any(|phrase| joined == *phrase || joined.starts_with(&format!("{phrase} ")))
}

/// The app a phrase asks to open, in its own spelling.
pub fn app_to_open(raw: &str) -> Option<String> {
    let tokens = tokens(raw);
    let words: Vec<&str> = tokens.iter().map(|token| token.norm.as_str()).collect();
    let index = words.iter().position(|word| APP_VERBS.contains(word))?;
    if index + 1 >= words.len() {
        return None;
    }
    let mut start = index + 1;
    while start < words.len() && APP_FILLERS.contains(&words[start]) {
        start += 1;
    }
    if start >= words.len() {
        return None;
    }
    let name = clean_query(&raw[tokens[start].start..tokens[tokens.len() - 1].end]);
    if name.is_empty() { None } else { Some(name) }
}

/// Summary rows for the card.
pub fn summary(raw: &str) -> Vec<(&'static str, String)> {
    vec![
        ("web", is_web_search(raw).to_string()),
        ("query", web_query(raw).unwrap_or_default()),
        ("question", looks_like_question(raw).to_string()),
        ("app", app_to_open(raw).unwrap_or_default()),
    ]
}

/// The state the card reads.
pub fn view(raw: &str) -> Value {
    json!({
        "web": is_web_search(raw),
        "query": web_query(raw),
        "question": looks_like_question(raw),
        "request": is_request(raw),
        "app": app_to_open(raw),
        "line": web_query(raw).unwrap_or_else(|| app_to_open(raw).unwrap_or_default()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(WEB_WORDS.len(), 8);
        assert_eq!(SEARCH_VERBS.len(), 17);
        assert_eq!(APP_VERBS.len(), 3);
        assert_eq!(QUESTION_LEADS.len(), 12);
        assert!(HEADS.contains(&&["cherche"][..]));
        assert!(TAILS.contains(&&["merci"][..]));
        assert!(REQUEST_PHRASES.contains(&"can you"));
    }

    #[test]
    fn the_tokens_keep_their_place() {
        let tokens = tokens("Cherche l'heure sur internet");
        assert_eq!(tokens.len(), 5);
        assert_eq!(tokens[0].norm, "cherche");
        assert_eq!(&"Cherche l'heure sur internet"[tokens[0].start..tokens[0].end], "Cherche");
        assert_eq!(tokens[1].norm, "l");
        // accents keep their place too
        let tokens = tokens("déjà vu");
        assert_eq!(tokens[0].norm, "deja");
        assert_eq!(tokens[0].start, 0);
        assert_eq!(tokens[1].start, 6);
        assert!(tokens("   ").is_empty());
    }

    #[test]
    fn what_counts_as_a_web_search() {
        assert!(is_web_search("cherche la meteo sur internet"));
        assert!(is_web_search("recherche sur internet le prix du bitcoin"));
        assert!(is_web_search("google the weather"));
        assert!(is_web_search("look it up online"));
        // a web word with no search verb is not a search
        assert!(!is_web_search("ouvre Google Chrome"));
        assert!(!is_web_search("combien d etoiles sur GitHub ?"));
        assert!(!is_web_search(""));
        assert!(has_web_word("sur le web"));
        assert!(!has_web_word("sur github"));
        assert!(starts_with_google("Google le prix"));
        assert!(!starts_with_google("cherche sur google"));
    }

    #[test]
    fn the_query_inside_the_search() {
        assert_eq!(web_query("cherche sur internet la meteo a Annecy").as_deref(), Some("la meteo a Annecy"));
        assert_eq!(
            web_query("tu peux me chercher sur internet le prix du bitcoin ?").as_deref(),
            Some("le prix du bitcoin")
        );
        assert_eq!(web_query("look up the weather online").as_deref(), Some("the weather"));
        assert_eq!(web_query("cherche sur le web les horaires").as_deref(), Some("les horaires"));
        // a phrase with nothing left is an empty query
        assert_eq!(web_query("cherche sur internet").as_deref(), Some(""));
        // not a search at all
        assert_eq!(web_query("ouvre Google Chrome"), None);
    }

    #[test]
    fn the_query_keeps_its_own_casing() {
        assert_eq!(web_query("cherche sur internet la Météo à Annecy").as_deref(), Some("la Météo à Annecy"));
    }

    #[test]
    fn an_app_to_open() {
        assert_eq!(app_to_open("ouvre Figma").as_deref(), Some("Figma"));
        assert_eq!(app_to_open("open Safari").as_deref(), Some("Safari"));
        assert_eq!(app_to_open("ouvre l'application Visual Studio Code").as_deref(), Some("Visual Studio Code"));
        // nothing after the verb is nothing to open
        assert_eq!(app_to_open("ouvre"), None);
        assert_eq!(app_to_open("ouvre l'application"), None);
        assert_eq!(app_to_open("mets Stripe"), None);
    }

    #[test]
    fn a_question_against_a_request() {
        assert!(looks_like_question("qui a gagne hier ?"));
        assert!(looks_like_question("what is the capital of France"));
        assert!(looks_like_question("bon alors c est quoi ce truc"));
        assert!(looks_like_question("est ce que ca marche"));
        assert!(looks_like_question("combien d etoiles"));
        // a request is not a question
        assert!(!looks_like_question("tu peux ajouter Stripe"));
        assert!(!looks_like_question("can you open Figma"));
        assert!(!looks_like_question("mets Stripe"));
        assert!(!looks_like_question(""));
        assert!(is_request("tu peux me dire"));
        assert!(is_request("could you"));
        assert!(!is_request("mets Stripe"));
    }

    #[test]
    fn the_links_and_the_bullets() {
        assert_eq!(strip_links("see [the docs](https://example.com) now"), "see the docs now");
        assert_eq!(strip_links("no link here"), "no link here");
        // a bracket that is not a link stays
        assert_eq!(strip_links("array[0] and [1]"), "array[0] and [1]");
        assert_eq!(strip_bullet("- first"), "first");
        assert_eq!(strip_bullet("* first"), "first");
        assert_eq!(strip_bullet("1. first"), "first");
        assert_eq!(strip_bullet("## Title"), "Title");
        assert_eq!(strip_bullet("plain"), "plain");
        assert_eq!(strip_bullet("##### five"), "five");
        // seven hashes is not a heading
        assert_eq!(strip_bullet("####### seven"), "####### seven");
    }

    #[test]
    fn the_text_read_aloud() {
        let markdown =
            "## Result\n\n- See [the docs](https://example.com)\n- Price: **42 €** [1]\n\n`code` and https://x.test";
        assert_eq!(spoken_text(markdown), "Result See the docs Price: 42 € code and");
        assert_eq!(spoken_text("plain text"), "plain text");
        // marks go, and the space before a punctuation mark too
        assert_eq!(spoken_text("**bold** , and *it*"), "bold, and it");
        assert_eq!(spoken_text(""), "");
        assert_eq!(strip_links_and_citations("a [1] b [2, 3] c https://x.test d"), "a b c d");
    }

    #[test]
    fn the_state() {
        let view = view("cherche sur internet la meteo");
        assert_eq!(view["web"], true);
        assert_eq!(view["query"], "la meteo");
        assert_eq!(view["question"], false);
        assert_eq!(view["line"], "la meteo");
        let app = view("ouvre Figma");
        assert_eq!(app["web"], false);
        assert_eq!(app["app"], "Figma");
        assert_eq!(app["line"], "Figma");
        assert_eq!(summary("cherche sur internet la meteo").len(), 4);
        assert_eq!(summary("cherche sur internet la meteo")[1].1, "la meteo");
    }
}
