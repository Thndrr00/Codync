#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/MailTriage.swift`: the rules, the banned
//! words and the VIPs a mail section decides with, the search of its pill, and the quick filters.
//!
//! `bdots_mail` covers accounts, levels and send policies; neither applies a rule. Only `botInsights`
//! uses this.

use serde_json::{Value, json};

/// What a rule may look at.
pub const FIELDS: [&str; 5] = ["sender", "domain", "subject", "text", "account"];

/// What a rule may do (a message is never deleted).
pub const ACTIONS: [&str; 4] = ["junk", "important", "markRead", "move"];

/// The quick filters of the pill.
pub const FILTERS: [&str; 4] = ["all", "unread", "flagged", "today"];

/// The prefixes that name a sender in a search.
pub const FROM_KEYS: [&str; 4] = ["de:", "from:", "von:", "da:"];

/// The prefixes that name a subject in a search.
pub const SUBJECT_KEYS: [&str; 6] = ["objet:", "subject:", "asunto:", "betreff:", "assunto:", "oggetto:"];

/// What the triage knows about a message when it decides.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    pub sender: String,
    pub subject: String,
    pub account: String,
    /// The text, when it was read (banned words and text rules need it).
    pub text: Option<String>,
}

/// A rule: if every condition matches, do this.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub name: String,
    pub enabled: bool,
    /// Field and value of each condition.
    pub conditions: Vec<(String, String)>,
    /// The action and, for a move, its mailbox.
    pub action: String,
    pub mailbox: Option<String>,
}

/// Everything the section lets a person set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub banned: Vec<String>,
    pub vip: Vec<String>,
    pub rules: Vec<Rule>,
}

/// Why a message was sorted the way it was.
pub fn decision(action: &str, reason: &str, detail: &str) -> Value {
    json!({ "action": action, "reason": reason, "detail": crate::bdots_agent_input::clip(detail, 120) })
}

/// Lowercased, without accents, trimmed: "Réunion" and "reunion" are the same word.
pub fn normalize(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect::<String>()
        .to_lowercase()
        .trim()
        .to_owned()
}

/// Whether a character is part of a word.
fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric()
}

/// Whether `needle` is in `haystack` as a whole word or phrase ("sale" is not in "salesforce").
/// An address, or anything with `@` or `.`, is matched as plain text.
pub fn contains_word(haystack: &str, needle: &str) -> bool {
    let haystack = normalize(haystack);
    let needle = normalize(needle);
    if needle.is_empty() {
        return false;
    }
    if needle.contains('@') || needle.contains('.') {
        return haystack.contains(&needle);
    }
    let hay: Vec<char> = haystack.chars().collect();
    let want: Vec<char> = needle.chars().collect();
    if want.len() > hay.len() {
        return false;
    }
    for start in 0..=(hay.len() - want.len()) {
        if hay[start..start + want.len()] != want[..] {
            continue;
        }
        let before_ok = start == 0 || !is_word_char(hay[start - 1]);
        let after = start + want.len();
        let after_ok = after == hay.len() || !is_word_char(hay[after]);
        if before_ok && after_ok {
            return true;
        }
    }
    false
}

/// The address alone, from "Name <address>".
pub fn address_of(sender: &str) -> String {
    let raw = sender.trim();
    if let (Some(open), Some(close)) = (raw.find('<'), raw.rfind('>')) {
        if open < close {
            return raw[open + 1..close].trim().to_owned();
        }
    }
    raw.to_owned()
}

/// Whether a condition matches the facts.
pub fn matches(field: &str, value: &str, facts: &Facts) -> bool {
    let value = normalize(value);
    if value.is_empty() {
        return false;
    }
    match field {
        "sender" => normalize(&facts.sender).contains(&value),
        "domain" => {
            let domain = value.strip_prefix('@').unwrap_or(&value).to_owned();
            let address = normalize(&address_of(&facts.sender));
            address.ends_with(&format!("@{domain}")) || address.ends_with(&format!(".{domain}"))
        }
        "subject" => normalize(&facts.subject).contains(&value),
        "text" => facts.text.as_deref().is_some_and(|text| normalize(text).contains(&value)),
        "account" => normalize(&facts.account).contains(&value),
        _ => false,
    }
}

/// The VIP entry that names this message (a whole address, or a domain), when one does.
pub fn vip_hit(facts: &Facts, vip: &[String]) -> Option<String> {
    let address = normalize(&address_of(&facts.sender));
    for entry in vip {
        let wanted = normalize(entry);
        if wanted.is_empty() {
            continue;
        }
        if wanted.contains('@') && !wanted.starts_with('@') {
            if address == wanted {
                return Some(entry.clone());
            }
        } else {
            let domain = wanted.strip_prefix('@').unwrap_or(&wanted).to_owned();
            if address.ends_with(&format!("@{domain}")) || address.ends_with(&format!(".{domain}")) {
                return Some(entry.clone());
            }
        }
    }
    None
}

/// The first banned word found in the sender, the subject or the text.
pub fn banned_hit(facts: &Facts, banned: &[String]) -> Option<String> {
    for word in banned.iter().filter(|word| !normalize(word).is_empty()) {
        if contains_word(&facts.sender, word)
            || contains_word(&facts.subject, word)
            || facts.text.as_deref().is_some_and(|text| contains_word(text, word))
        {
            return Some(word.clone());
        }
    }
    None
}

/// Whether deciding needs the message's text (a banned word, or a rule that looks at it).
pub fn needs_text(settings: &Settings) -> bool {
    !settings.banned.is_empty()
        || settings.rules.iter().any(|rule| rule.enabled && rule.conditions.iter().any(|(field, _)| field == "text"))
}

/// VIPs first (never moved), then banned words, then the rules in order. `None`: left alone.
pub fn decide(facts: &Facts, settings: &Settings) -> Option<Value> {
    if let Some(vip) = vip_hit(facts, &settings.vip) {
        return Some(decision("important", "vip", &vip));
    }
    if let Some(word) = banned_hit(facts, &settings.banned) {
        return Some(decision("junk", "banned", &word));
    }
    for rule in settings.rules.iter().filter(|rule| rule.enabled && !rule.conditions.is_empty()) {
        if rule.conditions.iter().all(|(field, value)| matches(field, value, facts)) {
            return Some(decision(&rule.action, "rule", &rule.name));
        }
    }
    None
}

/// The line a decision reads for a person.
pub fn decision_line(decision: Option<&Value>) -> String {
    let Some(decision) = decision else {
        return "Left alone".to_owned();
    };
    let action = decision["action"].as_str().unwrap_or("");
    let detail = decision["detail"].as_str().unwrap_or("");
    match decision["reason"].as_str().unwrap_or("") {
        "vip" => format!("Important: {detail}"),
        "banned" => format!("Junk: it says \"{detail}\""),
        "rule" => format!("{}: {detail}", action_label(action)),
        _ => action_label(action).to_owned(),
    }
}

/// How an action reads.
pub fn action_label(action: &str) -> &'static str {
    match action {
        "junk" => "Moved to junk",
        "important" => "Marked important",
        "markRead" => "Marked read",
        "move" => "Moved",
        _ => "Left alone",
    }
}

/// A search as the pill reads it: senders, subjects and free words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    pub from: Vec<String>,
    pub subject: Vec<String>,
    pub words: Vec<String>,
}

impl Query {
    /// Whether it asks for nothing.
    pub fn is_empty(&self) -> bool {
        self.from.is_empty() && self.subject.is_empty() && self.words.is_empty()
    }
}

/// `de:dupont objet:"devis mai" facture` → from dupont, subject "devis mai", word facture.
pub fn parse_query(text: &str) -> Query {
    let mut tokens: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for ch in text.chars() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if ch.is_whitespace() && !quoted {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    let mut query = Query::default();
    let mut pending: Option<bool> = None;
    for token in tokens {
        let lower = token.to_lowercase();
        let key = FROM_KEYS
            .iter()
            .find(|key| lower.starts_with(**key))
            .map(|key| (*key, false))
            .or_else(|| SUBJECT_KEYS.iter().find(|key| lower.starts_with(**key)).map(|key| (*key, true)));
        if let Some((key, is_subject)) = key {
            let rest = &token[key.len()..];
            let list = if is_subject { &mut query.subject } else { &mut query.from };
            if rest.is_empty() {
                pending = Some(is_subject);
            } else {
                list.push(rest.to_owned());
            }
            continue;
        }
        if let Some(is_subject) = pending.take() {
            if is_subject {
                query.subject.push(token)
            } else {
                query.from.push(token)
            }
            continue;
        }
        query.words.push(token);
    }
    query
}

/// Whether a message passes a query and a quick filter (the caller passes whether it is today).
pub fn search_matches(
    sender: &str,
    subject: &str,
    is_read: bool,
    is_flagged: bool,
    is_today: bool,
    query: &Query,
    filter: &str,
) -> bool {
    match filter {
        "unread" if is_read => return false,
        "flagged" if !is_flagged => return false,
        "today" if !is_today => return false,
        _ => {}
    }
    let sender = normalize(sender);
    let subject = normalize(subject);
    if query.words.iter().map(|word| normalize(word)).any(|word| !sender.contains(&word) && !subject.contains(&word)) {
        return false;
    }
    if query.from.iter().map(|from| normalize(from)).any(|from| !sender.contains(&from)) {
        return false;
    }
    if query.subject.iter().map(|part| normalize(part)).any(|part| !subject.contains(&part)) {
        return false;
    }
    true
}

/// The line a card shows: what it would do and how a search reads.
pub fn triage_line(decision: Option<&Value>, query: &Query) -> String {
    let search = if query.is_empty() {
        "no search".to_owned()
    } else {
        format!("{} from, {} about, {} words", query.from.len(), query.subject.len(), query.words.len())
    };
    format!("{} · {search}", decision_line(decision))
}

/// Summary rows for the card.
pub fn summary(banned: usize, vip: usize, rules: usize) -> Vec<(&'static str, String)> {
    vec![
        ("banned", crate::bdots_desk::compact_count(banned as u64)),
        ("vip", crate::bdots_desk::compact_count(vip as u64)),
        ("rules", crate::bdots_desk::compact_count(rules as u64)),
        ("filters", crate::bdots_desk::compact_count(FILTERS.len() as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> Facts {
        Facts {
            sender: "Ana Réunion <ana@client.fr>".to_owned(),
            subject: "Devis mai".to_owned(),
            account: "work".to_owned(),
            text: Some("our sale starts now".to_owned()),
        }
    }

    fn rule(name: &str, conditions: &[(&str, &str)], action: &str) -> Rule {
        Rule {
            name: name.to_owned(),
            enabled: true,
            conditions: conditions.iter().map(|(field, value)| ((*field).to_owned(), (*value).to_owned())).collect(),
            action: action.to_owned(),
            mailbox: None,
        }
    }

    #[test]
    fn constants() {
        assert_eq!(FIELDS.len(), 5);
        assert_eq!(ACTIONS.len(), 4);
        assert_eq!(FILTERS.len(), 4);
        assert_eq!(FROM_KEYS.len(), 4);
        assert_eq!(SUBJECT_KEYS.len(), 6);
    }

    #[test]
    fn normalising() {
        assert_eq!(normalize("  Réunion  "), "reunion");
        assert_eq!(normalize("CAFÉ"), "cafe");
        assert_eq!(normalize("España"), "espana");
        assert_eq!(normalize(""), "");
    }

    #[test]
    fn whole_words() {
        assert!(contains_word("a big sale today", "sale"));
        assert!(!contains_word("salesforce is hiring", "sale"));
        assert!(contains_word("salesforce", "salesforce"));
        assert!(contains_word("RÉUNION demain", "reunion"));
        assert!(!contains_word("anything", ""));
        // an address is plain text
        assert!(contains_word("write to ana@client.fr", "ana@client.fr"));
        assert!(contains_word("a client.fr domain", "client.fr"));
        assert!(!contains_word("clientxfr", "client.fr"));
        assert!(!contains_word("short", "considerably longer"));
    }

    #[test]
    fn addresses() {
        assert_eq!(address_of("Ana <ana@client.fr>"), "ana@client.fr");
        assert_eq!(address_of("  plain@x.com  "), "plain@x.com");
        assert_eq!(address_of("no brackets"), "no brackets");
        assert_eq!(address_of("bad <unclosed"), "bad <unclosed");
    }

    #[test]
    fn conditions() {
        let facts = facts();
        assert!(matches("sender", "ana", &facts));
        assert!(matches("subject", "devis", &facts));
        assert!(matches("domain", "@client.fr", &facts));
        assert!(matches("domain", "client.fr", &facts));
        assert!(!matches("domain", "other.fr", &facts));
        assert!(matches("text", "sale", &facts));
        assert!(!matches("text", "nothing", &facts));
        assert!(matches("account", "work", &facts));
        assert!(!matches("account", "home", &facts));
        assert!(!matches("sender", "", &facts));
        assert!(!matches("nonsense", "ana", &facts));
        // a text condition without the text never matches
        let no_text = Facts { text: None, ..facts };
        assert!(!matches("text", "sale", &no_text));
    }

    #[test]
    fn vips_and_banned() {
        let facts = facts();
        assert_eq!(vip_hit(&facts, &["@client.fr".to_owned()]).as_deref(), Some("@client.fr"));
        assert_eq!(vip_hit(&facts, &["ana@client.fr".to_owned()]).as_deref(), Some("ana@client.fr"));
        assert!(vip_hit(&facts, &["@other.fr".to_owned()]).is_none());
        assert!(vip_hit(&facts, &[String::new()]).is_none());
        assert_eq!(banned_hit(&facts, &["sale".to_owned()]).as_deref(), Some("sale"));
        assert!(banned_hit(&facts, &["salesforce".to_owned()]).is_none());
        assert_eq!(banned_hit(&facts, &["devis".to_owned()]).as_deref(), Some("devis"));
        assert!(banned_hit(&facts, &[String::new()]).is_none());
    }

    #[test]
    fn when_the_text_is_needed() {
        let mut settings = Settings::default();
        assert!(!needs_text(&settings));
        settings.banned = vec!["sale".to_owned()];
        assert!(needs_text(&settings));
        let mut settings = Settings { banned: Vec::new(), ..Settings::default() };
        settings.rules = vec![rule("r", &[("text", "x")], "junk")];
        assert!(needs_text(&settings));
        // a disabled rule does not need it
        settings.rules[0].enabled = false;
        assert!(!needs_text(&settings));
    }

    #[test]
    fn deciding() {
        let facts = facts();
        // a VIP wins over everything
        let settings = Settings {
            banned: vec!["devis".to_owned()],
            vip: vec!["@client.fr".to_owned()],
            rules: vec![rule("junk all", &[("sender", "ana")], "junk")],
        };
        let decision = decide(&facts, &settings).unwrap();
        assert_eq!(decision["action"], "important");
        assert_eq!(decision["reason"], "vip");
        // then a banned word
        let settings = Settings { banned: vec!["devis".to_owned()], vip: Vec::new(), rules: vec![] };
        let decision = decide(&facts, &settings).unwrap();
        assert_eq!(decision["action"], "junk");
        assert_eq!(decision["reason"], "banned");
        // then the rules, in order
        let settings = Settings {
            banned: Vec::new(),
            vip: Vec::new(),
            rules: vec![rule("first", &[("subject", "devis")], "move"), rule("second", &[("sender", "ana")], "junk")],
        };
        assert_eq!(decide(&facts, &settings).unwrap()["detail"], "first");
        // an enabled rule whose conditions all match; one that doesn't match falls through
        let settings =
            Settings { banned: Vec::new(), vip: Vec::new(), rules: vec![rule("no", &[("subject", "other")], "junk")] };
        assert!(decide(&facts, &settings).is_none());
        // nothing set: left alone
        assert!(decide(&facts, &Settings::default()).is_none());
    }

    #[test]
    fn queries() {
        let query = parse_query(r#"de:dupont objet:"devis mai" facture"#);
        assert_eq!(query.from, ["dupont"]);
        assert_eq!(query.subject, ["devis mai"]);
        assert_eq!(query.words, ["facture"]);
        // the prefix alone takes the next word
        let spaced = parse_query("from: ana subject: report");
        assert_eq!(spaced.from, ["ana"]);
        assert_eq!(spaced.subject, ["report"]);
        assert!(spaced.words.is_empty());
        assert!(parse_query("").is_empty());
        assert_eq!(parse_query("plain words here").words.len(), 3);
        assert_eq!(parse_query("VON:ana").from, ["ana"]);
        assert_eq!(parse_query("asunto:x").subject, ["x"]);
    }

    #[test]
    fn searching() {
        let query = parse_query("de:ana devis");
        assert!(search_matches("Ana <ana@x.fr>", "Devis mai", true, false, false, &query, "all"));
        // the word is in neither the sender nor the subject
        assert!(!search_matches("Bob", "Other", true, false, false, &query, "all"));
        // a quick filter
        assert!(!search_matches("Ana", "Devis", true, false, false, &query, "unread"));
        assert!(search_matches("Ana", "Devis", false, false, false, &query, "unread"));
        assert!(!search_matches("Ana", "Devis", true, false, false, &query, "flagged"));
        assert!(search_matches("Ana", "Devis", true, true, false, &query, "flagged"));
        assert!(!search_matches("Ana", "Devis", true, true, false, &query, "today"));
        assert!(search_matches("Ana", "Devis", true, true, true, &query, "today"));
    }

    #[test]
    fn words() {
        assert_eq!(decision_line(None), "Left alone");
        assert_eq!(decision_line(Some(&decision("important", "vip", "@x.fr"))), "Important: @x.fr");
        assert_eq!(decision_line(Some(&decision("junk", "banned", "sale"))), "Junk: it says \"sale\"");
        assert_eq!(decision_line(Some(&decision("move", "rule", "Receipts"))), "Moved: Receipts");
        assert_eq!(action_label("markRead"), "Marked read");
        assert_eq!(action_label("weird"), "Left alone");
        let query = parse_query("de:a objet:b word");
        assert_eq!(triage_line(None, &query), "Left alone · 1 from, 1 about, 1 words");
        assert_eq!(triage_line(None, &Query::default()), "Left alone · no search");
        assert_eq!(summary(2, 1, 3).len(), 4);
    }
}
