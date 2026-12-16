#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/channel-refs.ts` and `tokens/channel-refs.ts` (Apache 2.0): `#channel`
//! references in chat, where they are in a text, which channel each one means, and the "#" picker's rules.
//!
//! A text split around its `#name` references ("veja #Eng." becomes "veja ", "#Eng" (eng), "."); the rules for a name
//! (a letter in it, so `PR #123` and `#42` stay numbers; never after a letter, `#`, `&` or `/`; at most eighty
//! characters); whether a name can link; a name lower case; what `meta.channelRefs` stores (each name's channel when the
//! message was written); which channel a name means (the stored one, else the channel named so now, ignoring case; only
//! its id when the viewer's list doesn't have it); the "#que" right before the caret; the text with "#name " in its place
//! and where the caret goes; which channels the "#" picker shows (names containing it, those starting with it first, then
//! the ones I'm in, then by name) and how each ranks; the ref under a byte; and a channel card's line of facts.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// How many channels the "#" picker shows.
pub const PICK_LIMIT: usize = 8;

/// The most characters of a channel's name in a reference.
pub const NAME_MAX: usize = 80;

/// A piece of text: words, or a `#name` reference.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Part {
    pub text: String,
    /// Lower case, as channels are named; none for plain words.
    pub name: Option<String>,
}

/// The "#que" being typed: where it starts, and what follows the `#`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Token {
    pub start: usize,
    pub query: String,
}

/// A channel, as a reference and the picker read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub is_member: bool,
}

/// Which channel a `#name` means: its id, and the channel when the viewer's list has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    pub id: String,
    pub known: Option<Channel>,
}

/// A text after inserting a reference, and where the caret goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub text: String,
    pub caret: usize,
}

/// Whether a byte may be part of a channel's name.
fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

/// Whether a `#` at `at` may start a reference: at the start, or after anything but a letter, digit, `_`, `#`, `&` or
/// `/`.
fn ref_may_start(chars: &[char], at: usize) -> bool {
    if at == 0 {
        return true;
    }
    let before = chars[at - 1];
    !(before.is_alphanumeric() || before == '_' || before == '#' || before == '&' || before == '/')
}

/// The name a reference holds from `from`, and where it ends: a letter in it, a letter or digit first, up to the
/// longest, and nothing name-like right after.
fn ref_name(chars: &[char], from: usize) -> Option<(String, usize)> {
    let first = *chars.get(from)?;
    if !first.is_ascii_alphanumeric() {
        return None;
    }
    let mut name = String::new();
    let mut index = from;
    while let Some(ch) = chars.get(index) {
        if !(ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-') || name.chars().count() >= NAME_MAX {
            break;
        }
        name.push(*ch);
        index += 1;
    }
    if chars.get(index).is_some_and(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-') {
        return None;
    }
    if !name.chars().any(|ch| ch.is_ascii_alphabetic()) {
        return None;
    }
    Some((name, index))
}

/// The text split around its `#name` references: "veja #Eng." becomes "veja ", "#Eng" (eng), ".".
pub fn split_refs(text: &str) -> Vec<Part> {
    let chars: Vec<char> = text.chars().collect();
    let mut parts: Vec<Part> = Vec::new();
    let mut last = 0;
    let mut index = 0;
    while index < chars.len() {
        if chars[index] != '#' || !ref_may_start(&chars, index) {
            index += 1;
            continue;
        }
        let Some((name, end)) = ref_name(&chars, index + 1) else {
            index += 1;
            continue;
        };
        if index > last {
            parts.push(Part { text: chars[last..index].iter().collect(), name: None });
        }
        parts.push(Part { text: format!("#{name}"), name: Some(name.to_lowercase()) });
        last = end;
        index = end;
    }
    if last < chars.len() {
        parts.push(Part { text: chars[last..].iter().collect(), name: None });
    }
    parts
}

/// Whether a name is one a reference can hold: a letter or digit first, letters, digits, `_` and `-` after, up to the
/// longest, and a letter somewhere so numbers stay numbers.
pub fn is_valid_name(name: &str) -> bool {
    let chars: Vec<char> = name.chars().collect();
    let Some(first) = chars.first() else { return false };
    if chars.len() > NAME_MAX || !first.is_ascii_alphanumeric() {
        return false;
    }
    chars.iter().all(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-') && name_links(name)
}

/// Whether a channel's name can become a link at all: a name of digits only never does.
pub fn name_links(name: &str) -> bool {
    name.chars().any(|ch| ch.is_ascii_alphabetic())
}

/// A name as references store and compare it.
pub fn normalized(name: &str) -> String {
    name.to_lowercase()
}

/// What `meta.channelRefs` stores: the channel each lower-case name meant when the message was written.
pub fn channel_refs_of(meta: Option<&Value>) -> Vec<(String, String)> {
    let Some(refs) = meta.and_then(|meta| meta.get("channelRefs")).filter(|refs| refs.is_object()) else {
        return Vec::new();
    };
    let Some(map) = refs.as_object() else { return Vec::new() };
    if !map.values().all(Value::is_string) {
        return Vec::new();
    }
    map.iter().map(|(name, id)| (name.clone(), id.as_str().unwrap_or_default().to_owned())).collect()
}

/// The channel id `meta.channelRefs` stores for a name, ignoring case.
pub fn stored_id(name: &str, refs: &[(String, String)]) -> Option<String> {
    let key = normalized(name);
    refs.iter().find(|(known, _)| *known == key).map(|(_, id)| id.clone())
}

/// Which channel a `#name` means: the one stored with the message, else the channel named so now (ignoring case). Only
/// its id when the viewer's list doesn't have it; none when neither knows it.
pub fn resolve_ref(name: &str, refs: &[(String, String)], channels: &[Channel]) -> Option<Resolved> {
    let key = normalized(name);
    if let Some(id) = stored_id(&key, refs) {
        let known = channels.iter().find(|channel| channel.id == id).cloned();
        return Some(Resolved { id, known });
    }
    let known = channels.iter().find(|channel| normalized(&channel.name) == key)?.clone();
    Some(Resolved { id: known.id.clone(), known: Some(known) })
}

/// The byte before `caret` that is a character boundary, so slicing never splits one.
fn boundary_of(text: &str, caret: usize) -> usize {
    let caret = caret.min(text.len());
    (0..=caret).rev().find(|index| text.is_char_boundary(*index)).unwrap_or(0)
}

/// "#que" right before the caret (at the start or after a space or a bracket); none when not typing one.
pub fn channel_query(text: &str, caret: usize) -> Option<Token> {
    let caret = boundary_of(text, caret);
    let bytes = text.as_bytes();
    let mut from = caret;
    while from > 0 && is_name_byte(bytes[from - 1]) && caret - from < NAME_MAX {
        from -= 1;
    }
    if from == 0 || bytes[from - 1] != b'#' {
        return None;
    }
    let start = from - 1;
    if let Some(before) = text.get(..start).and_then(|head| head.chars().next_back()) {
        if !(before.is_whitespace() || before == '(') {
            return None;
        }
    }
    Some(Token { start, query: text.get(from..caret).unwrap_or_default().to_owned() })
}

/// Where a query token starts, given the caret and what follows its `#`.
pub fn token_start(caret: usize, query: &str) -> usize {
    caret.saturating_sub(query.len() + 1)
}

/// The text with "#name " in place of the "#que" being typed, and where the caret goes.
pub fn insert_channel_ref(text: &str, token: &Token, name: &str) -> Written {
    let end = token.start + 1 + token.query.len();
    if token.start > text.len()
        || end > text.len()
        || !text.is_char_boundary(token.start)
        || !text.is_char_boundary(end)
    {
        return Written { text: text.to_owned(), caret: boundary_of(text, token.start) };
    }
    let inserted = format!("#{name} ");
    let rest = text.get(end..).unwrap_or_default();
    let rest = rest.strip_prefix(' ').unwrap_or(rest);
    let head = format!("{}{inserted}", text.get(..token.start).unwrap_or_default());
    Written { caret: head.len(), text: format!("{head}{rest}") }
}

/// How a channel ranks for a query: 0 when its name starts with it, 1 when it only contains it.
pub fn option_rank(channel: &Channel, query: &str) -> u8 {
    u8::from(!normalized(&channel.name).starts_with(&normalized(query)))
}

/// Which channels "#<query>" can mean: names containing it and able to link, those starting with it first, then the ones
/// I'm in, then by name, up to `limit`.
pub fn channel_options(query: &str, channels: &[Channel], limit: usize) -> Vec<Channel> {
    let wanted = normalized(query);
    let mut options: Vec<Channel> = channels
        .iter()
        .filter(|channel| normalized(&channel.name).contains(&wanted) && name_links(&channel.name))
        .cloned()
        .collect();
    options.sort_by(|a, b| {
        option_rank(a, query)
            .cmp(&option_rank(b, query))
            .then_with(|| b.is_member.cmp(&a.is_member))
            .then_with(|| normalized(&a.name).cmp(&normalized(&b.name)))
    });
    options.truncate(limit);
    options
}

/// A channel card's line of facts, as the keys its words come from: how many people, how many agents, and whether I'm in.
pub fn card_facts(people: i64, agents: i64, is_member: bool) -> Vec<(&'static str, i64)> {
    vec![
        ("channelRefs.people", people),
        ("channelRefs.agents", agents),
        (if is_member { "channelRefs.member" } else { "channelRefs.notMember" }, 1),
    ]
}

/// The reference under a byte: where it starts, and its name lower case.
pub fn ref_at(text: &str, at: usize) -> Option<(usize, String)> {
    let at = boundary_of(text, at);
    let mut start = 0;
    for part in split_refs(text) {
        let end = start + part.text.len();
        if let Some(name) = part.name {
            if at >= start && at < end {
                return Some((start, name));
            }
        }
        start = end;
    }
    None
}

/// The state the card reads.
pub fn view() -> Value {
    let text = "Veja #Eng. e #Geral-2, mas #123 e a#b e ##x nao.";
    let parts = split_refs(text);
    let channels = vec![
        Channel { id: "e1".to_owned(), name: "Eng".to_owned(), is_member: true },
        Channel { id: "e2".to_owned(), name: "Engenharia".to_owned(), is_member: false },
        Channel { id: "g1".to_owned(), name: "Geral-2".to_owned(), is_member: true },
        Channel { id: "n1".to_owned(), name: "123".to_owned(), is_member: true },
    ];
    let refs = channel_refs_of(Some(&json!({ "channelRefs": { "eng": "e2" } })));
    let token = channel_query("Oi #eng", 7).unwrap_or_default();
    let written = insert_channel_ref("Oi #eng", &token, "Engenharia");
    let options = channel_options("en", &channels, PICK_LIMIT);
    let resolved = resolve_ref("Eng", &refs, &channels);
    let by_name = resolve_ref("eng", &[], &channels);
    let unknown = resolve_ref("eng", &[("eng".to_owned(), "gone".to_owned())], &channels);
    let facts = card_facts(2, 1, true);
    json!({
        "headline": format!("{} parts · {} channels", parts.len(), channels.len()),
        "tone": "accent",
        "icon": "number",
        "limits": { "pick": PICK_LIMIT, "nameMax": NAME_MAX },
        "parts": parts.iter().map(|part| json!({ "text": part.text, "name": part.name })).collect::<Vec<_>>(),
        "names": parts.iter().filter_map(|part| part.name.clone()).collect::<Vec<_>>(),
        "query": { "start": token.start, "query": token.query },
        "written": { "text": written.text, "caret": written.caret },
        "options": options.iter().map(|channel| channel.name.clone()).collect::<Vec<_>>(),
        "ranks": [option_rank(&channels[0], "en"), option_rank(&channels[2], "en")],
        "refs": refs.iter().map(|(name, id)| json!({ "name": name, "id": id })).collect::<Vec<_>>(),
        "stored": stored_id("ENG", &refs),
        "resolved": {
            "stored": resolved.as_ref().map(|resolved| json!({ "id": resolved.id, "known": resolved.known.as_ref().map(|known| known.name.clone()) })),
            "byName": by_name.as_ref().map(|resolved| resolved.id.clone()),
            "unknown": unknown.as_ref().map(|resolved| json!({ "id": resolved.id, "known": resolved.known.is_some() })),
        },
        "at": ref_at(text, 6).map(|(start, name)| json!({ "start": start, "name": name })),
        "facts": facts.iter().map(|(key, count)| json!({ "key": key, "count": count })).collect::<Vec<_>>(),
        "checks": {
            "valid": [is_valid_name("Eng-2"), is_valid_name("123"), is_valid_name("-e"), is_valid_name("e 2")],
            "links": [name_links("Eng"), name_links("123")],
            "start": token_start(7, "eng"),
        },
        "line": format!("{} · {}", parts.len(), options.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(id: &str, name: &str, is_member: bool) -> Channel {
        Channel { id: id.to_owned(), name: name.to_owned(), is_member }
    }

    fn channels() -> Vec<Channel> {
        vec![
            channel("e1", "Eng", true),
            channel("e2", "Engenharia", false),
            channel("g1", "Geral-2", true),
            channel("n1", "123", true),
        ]
    }

    #[test]
    fn the_parts_and_the_names() {
        // a text split around its references
        let parts = split_refs("Veja #Eng. e #Geral-2, mas #123 e a#b e ##x nao.");
        assert_eq!(
            parts.iter().map(|part| part.text.as_str()).collect::<Vec<_>>(),
            ["Veja ", "#Eng", ". e ", "#Geral-2", ", mas #123 e a#b e ##x nao."]
        );
        assert_eq!(parts[1].name.as_deref(), Some("eng"));
        assert_eq!(parts[3].name.as_deref(), Some("geral-2"));
        assert_eq!(parts[0].name, None);
        assert_eq!(split_refs("#Eng"), [Part { text: "#Eng".to_owned(), name: Some("eng".to_owned()) }]);
        assert_eq!(split_refs("sin refs"), [Part { text: "sin refs".to_owned(), name: None }]);
        assert!(split_refs("").is_empty());
        // a letter in it, so numbers stay numbers; never after a letter, #, & or /
        assert_eq!(split_refs("#42").len(), 1);
        assert_eq!(split_refs("#42").first().and_then(|part| part.name.clone()), None);
        assert_eq!(split_refs("PR #123").first().and_then(|part| part.name.clone()), None);
        assert_eq!(split_refs("a#b").first().and_then(|part| part.name.clone()), None);
        assert_eq!(split_refs("&#39;").first().and_then(|part| part.name.clone()), None);
        assert_eq!(split_refs("/#x").first().and_then(|part| part.name.clone()), None);
        assert_eq!(split_refs("(#sala)")[1].name.as_deref(), Some("sala"));
        // the rules for a name
        assert!(is_valid_name("Eng-2"));
        assert!(is_valid_name("e"));
        assert!(is_valid_name("42abc"));
        assert!(!is_valid_name("123"));
        assert!(!is_valid_name("-e"));
        assert!(!is_valid_name("e 2"));
        assert!(!is_valid_name(""));
        assert!(!is_valid_name(&"a".repeat(NAME_MAX + 1)));
        assert!(is_valid_name(&"a".repeat(NAME_MAX)));
        assert!(name_links("Eng"));
        assert!(!name_links("123"));
        assert_eq!(normalized("Eng-2"), "eng-2");
        // too long a name is no reference at all
        let long = format!("#{}", "a".repeat(NAME_MAX + 1));
        assert_eq!(split_refs(&long).first().and_then(|part| part.name.clone()), None);
    }

    #[test]
    fn the_query_and_the_insert() {
        // "#que" right before the caret
        assert_eq!(channel_query("Oi #eng", 7), Some(Token { start: 3, query: "eng".to_owned() }));
        assert_eq!(channel_query("#", 1), Some(Token { start: 0, query: String::new() }));
        assert_eq!(channel_query("(#sa", 4), Some(Token { start: 1, query: "sa".to_owned() }));
        assert_eq!(channel_query("e#sa", 4), None);
        assert_eq!(channel_query("Oi #eng", 3), None);
        assert_eq!(channel_query("Oi ", 3), None);
        assert_eq!(channel_query("#eng", 0), None);
        assert_eq!(channel_query("Oi #eng.mais", 13), None);
        assert_eq!(token_start(7, "eng"), 3);
        assert_eq!(token_start(1, ""), 0);
        // the text with "#name " in its place, and the caret
        let token = Token { start: 3, query: "eng".to_owned() };
        let written = insert_channel_ref("Oi #eng", &token, "Engenharia");
        assert_eq!(written.text, "Oi #Engenharia ");
        assert_eq!(written.caret, written.text.len());
        let written = insert_channel_ref("Oi #eng resto", &token, "Eng");
        assert_eq!(written.text, "Oi #Eng resto");
        let written = insert_channel_ref("#", &Token { start: 0, query: String::new() }, "Eng");
        assert_eq!(written.text, "#Eng ");
        let out_of_bounds = insert_channel_ref("Oi", &Token { start: 9, query: "x".to_owned() }, "Eng");
        assert_eq!(out_of_bounds.text, "Oi");
    }

    #[test]
    fn the_channels_and_the_refs() {
        let channels = channels();
        // names containing it and able to link, those starting with it first, then the ones I'm in, then by name
        let options = channel_options("en", &channels, PICK_LIMIT);
        assert_eq!(options.iter().map(|channel| channel.name.as_str()).collect::<Vec<_>>(), ["Eng", "Engenharia"]);
        let options = channel_options("er", &channels, PICK_LIMIT);
        assert_eq!(options.iter().map(|channel| channel.name.as_str()).collect::<Vec<_>>(), ["Geral-2"]);
        assert!(channel_options("12", &channels, PICK_LIMIT).is_empty());
        assert_eq!(channel_options("en", &channels, 1).len(), 1);
        assert_eq!(channel_options("", &channels, PICK_LIMIT).len(), 3);
        assert_eq!(option_rank(&channels[0], "en"), 0);
        assert_eq!(option_rank(&channels[2], "en"), 1);
        // what meta.channelRefs stores
        let refs = channel_refs_of(Some(&json!({ "channelRefs": { "eng": "e2", "geral": "g1" } })));
        assert_eq!(refs.len(), 2);
        assert_eq!(stored_id("ENG", &refs).as_deref(), Some("e2"));
        assert_eq!(stored_id("nope", &refs), None);
        assert!(channel_refs_of(None).is_empty());
        assert!(channel_refs_of(Some(&json!({ "channelRefs": { "eng": 2 } }))).is_empty());
        assert!(channel_refs_of(Some(&json!({ "channelRefs": ["e2"] }))).is_empty());
        // which channel a name means
        let resolved = resolve_ref("Eng", &refs, &channels).unwrap_or_default();
        assert_eq!(resolved.id, "e2");
        assert_eq!(resolved.known.as_ref().map(|known| known.name.as_str()), Some("Engenharia"));
        let by_name = resolve_ref("eng", &[], &channels).unwrap_or_default();
        assert_eq!(by_name.id, "e1");
        assert_eq!(resolve_ref("nope", &[], &channels), None);
        let gone = resolve_ref("eng", &[("eng".to_owned(), "gone".to_owned())], &channels).unwrap_or_default();
        assert_eq!(gone.id, "gone");
        assert_eq!(gone.known, None);
        // the ref under a byte
        let text = "Veja #Eng. e #Geral-2";
        let (start, name) = ref_at(text, 6).unwrap_or_default();
        assert_eq!((start, name.as_str()), (5, "eng"));
        assert_eq!(ref_at(text, 14).map(|(_, name)| name), Some("geral-2".to_owned()));
        assert_eq!(ref_at(text, 0), None);
        assert_eq!(ref_at(text, 4), None);
        // a channel card's line of facts
        let facts = card_facts(2, 1, true);
        assert_eq!(facts, [("channelRefs.people", 2), ("channelRefs.agents", 1), ("channelRefs.member", 1)]);
        assert_eq!(card_facts(0, 0, false)[2].0, "channelRefs.notMember");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["pick"], 8);
        assert_eq!(state["limits"]["nameMax"], 80);
        assert_eq!(state["names"], json!(["eng", "geral-2"]));
        assert_eq!(state["query"], json!({ "start": 3, "query": "eng" }));
        assert_eq!(state["written"], json!({ "text": "Oi #Engenharia ", "caret": 16 }));
        assert_eq!(state["options"], json!(["Eng", "Engenharia"]));
        assert_eq!(state["ranks"], json!([0, 1]));
        assert_eq!(state["stored"], "e2");
        assert_eq!(state["resolved"]["stored"], json!({ "id": "e2", "known": "Engenharia" }));
        assert_eq!(state["resolved"]["byName"], "e1");
        assert_eq!(state["resolved"]["unknown"], json!({ "id": "gone", "known": false }));
        assert_eq!(state["at"], json!({ "start": 5, "name": "eng" }));
        assert_eq!(state["checks"]["valid"], json!([true, false, false, false]));
        assert_eq!(state["checks"]["links"], json!([true, false]));
        assert_eq!(state["checks"]["start"], 3);
        assert_eq!(state["line"], "5 · 2");
    }
}
