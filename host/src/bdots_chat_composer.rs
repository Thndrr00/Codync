#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/channel-refs.ts`, `lib/composer-drafts.ts` and `lib/agent-talk.ts`
//! (Apache 2.0): what a message's text holds and what the composer keeps.
//!
//! `#channel` references: where they are in a text (words or a reference, the name lower case), which channel each one
//! means (the one stored with the message, so a renamed channel still links; else the one named so now, ignoring case),
//! the picker's rules (names containing the query, those starting with it first, the ones I'm in, then by name; a name
//! of digits only would never link), the `#que` right before the caret, and the text with `#name ` in its place.
//!
//! Composer drafts: one book per person, by conversation key (a thread's own, else its channel's); a blank text removes
//! its entry, old entries go after the book's life, and it keeps the most recent hundred.
//!
//! A long message from one agent to another: whether it talks to another agent (it answers one, or opens by mentioning
//! one), and its first paragraph with how many more lines the whole message has — the same message folds sooner on a
//! phone.
//!
//! Only `botInsights` uses this. `bdots_markdown` turns a text's first line into plain words.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// How many channels the "#" picker shows.
pub const CHANNEL_PICK_LIMIT: usize = 8;

/// How long a draft lives.
pub const DRAFT_TTL_MS: i64 = 30 * 24 * 60 * 60 * 1000;

/// How many drafts the book keeps.
pub const MAX_DRAFTS: usize = 100;

/// About how many characters fit on one line of a message on the web.
pub const TALK_LINE_WEB: usize = 96;

/// About how many characters fit on one line of a message on a phone.
pub const TALK_LINE_PHONE: usize = 40;

/// Below this many lines (as drawn) a message stays whole.
const FOLD_MIN_LINES: i64 = 12;

/// What the fold hides must be worth a click.
const FOLD_MIN_MORE: i64 = 4;

/// A first paragraph longer than this is cut at a word.
const LEAD_MAX_CHARS: usize = 360;

/// A channel, as the picker and the references read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub is_member: bool,
}

/// A piece of text: words, or a `#name` reference (the name lower case, as channels are named).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefPart {
    pub text: String,
    pub name: Option<String>,
}

/// The `#que` being typed right before the caret.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelToken {
    pub start: i64,
    pub query: String,
}

/// What a person typed in a composer and didn't send.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComposerDraft {
    pub text: String,
    pub at: i64,
}

/// The drafts of a person, by conversation key.
pub type DraftBook = BTreeMap<String, ComposerDraft>;

/// A long message folded to its first paragraph.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TalkFold {
    pub lead: String,
    pub more: i64,
}

fn is_name_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ch == '-'
}

/// A text split around its `#name` references ("see #Eng." → "see ", "#Eng" (eng), ".").
pub fn split_channel_refs(text: &str) -> Vec<RefPart> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<RefPart> = Vec::new();
    let mut plain = String::new();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        let boundary =
            index == 0 || !(chars[index - 1].is_alphanumeric() || matches!(chars[index - 1], '_' | '#' | '&' | '/'));
        if ch == '#' && boundary {
            let start = index + 1;
            if start < chars.len() && chars[start].is_ascii_alphanumeric() {
                let mut end = start + 1;
                while end < chars.len() && end - start < 80 && is_name_char(chars[end]) {
                    end += 1;
                }
                let name: String = chars[start..end].iter().collect();
                let after = end >= chars.len() || !is_name_char(chars[end]);
                if after && name.chars().any(|ch| ch.is_ascii_alphabetic()) {
                    if !plain.is_empty() {
                        out.push(RefPart { text: std::mem::take(&mut plain), name: None });
                    }
                    out.push(RefPart { text: format!("#{name}"), name: Some(name.to_lowercase()) });
                    index = end;
                    continue;
                }
            }
        }
        plain.push(ch);
        index += 1;
    }
    if !plain.is_empty() {
        out.push(RefPart { text: plain, name: None });
    }
    out
}

/// `meta.channelRefs` of a message: the channel each lower-case name meant when it was written.
pub fn channel_refs_of(meta: &Value) -> BTreeMap<String, String> {
    let Some(refs) = meta.get("channelRefs").and_then(Value::as_object) else { return BTreeMap::new() };
    let mut out = BTreeMap::new();
    for (name, id) in refs {
        if let Some(id) = id.as_str() {
            out.insert(name.clone(), id.to_owned());
        }
    }
    out
}

/// Which channel `#name` means: the one stored with the message, else the one named so now (ignoring case).
pub fn resolve_channel_ref(
    name: &str,
    refs: &BTreeMap<String, String>,
    channels: &[Channel],
) -> Option<(String, Option<Channel>)> {
    let key = name.to_lowercase();
    if let Some(id) = refs.get(&key) {
        let known = channels.iter().find(|channel| &channel.id == id).cloned();
        return Some((id.clone(), known));
    }
    let known = channels.iter().find(|channel| channel.name.to_lowercase() == key).cloned();
    known.map(|channel| (channel.id.clone(), Some(channel)))
}

/// Which channels "#query" can mean: names containing it, those starting with it first, then the ones I'm in, then by
/// name.
pub fn channel_options(query: &str, channels: &[Channel], limit: usize) -> Vec<Channel> {
    let query = query.to_lowercase();
    let mut options: Vec<Channel> = channels
        .iter()
        .filter(|channel| channel.name.to_lowercase().contains(&query))
        .filter(|channel| channel.name.chars().any(|ch| ch.is_ascii_alphabetic()))
        .cloned()
        .collect();
    options.sort_by(|left, right| {
        let rank = |channel: &Channel| usize::from(!channel.name.to_lowercase().starts_with(&query));
        rank(left)
            .cmp(&rank(right))
            .then_with(|| right.is_member.cmp(&left.is_member))
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    options.truncate(limit);
    options
}

/// The `#que` right before the caret (after a space or a bracket); none when not typing one.
pub fn channel_query(text: &str, caret: usize) -> Option<ChannelToken> {
    let head: String = text.chars().take(caret).collect();
    let at = head.rfind('#')?;
    let before = head[..at].chars().next_back();
    let allowed_before = at == 0 || before.is_some_and(|ch| ch.is_whitespace() || ch == '(');
    if !allowed_before {
        return None;
    }
    let query = &head[at + 1..];
    if query.chars().count() > 80 || !query.chars().all(is_name_char) {
        return None;
    }
    Some(ChannelToken { start: at as i64, query: query.to_owned() })
}

/// The text with `#name ` in place of the `#que` being typed, and where the caret goes.
pub fn insert_channel_ref(text: &str, start: i64, query: &str, name: &str) -> (String, i64) {
    let chars: Vec<char> = text.chars().collect();
    let start = usize::try_from(start.max(0)).unwrap_or(0).min(chars.len());
    let end = (start + 1 + query.chars().count()).min(chars.len());
    let tail: String = chars[end..].iter().collect();
    let tail = tail.strip_prefix(' ').unwrap_or(&tail).to_owned();
    let head: String = chars[..start].iter().collect();
    let inserted = format!("#{name} ");
    let caret = start as i64 + inserted.chars().count() as i64;
    (format!("{head}{inserted}{tail}"), caret)
}

/// The conversation a composer writes to: a thread's own, else its channel's (a DM is a channel).
pub fn draft_key_of(channel_id: &str, thread_id: Option<&str>) -> String {
    match thread_id.filter(|thread| !thread.is_empty()) {
        Some(thread) => format!("thread:{thread}"),
        None => format!("channel:{channel_id}"),
    }
}

/// The book saved as that raw text (nothing, broken or anything else: empty), without expired entries.
pub fn read_draft_book(raw: Option<&str>, now: i64) -> DraftBook {
    let Some(raw) = raw else { return DraftBook::new() };
    let Ok(parsed) = serde_json::from_str::<Value>(raw) else { return DraftBook::new() };
    let Some(book) = parsed.as_object() else { return DraftBook::new() };
    let mut out = DraftBook::new();
    for (key, value) in book {
        let Some(entry) = value.as_object() else { continue };
        let (Some(text), Some(at)) =
            (entry.get("text").and_then(Value::as_str), entry.get("at").and_then(Value::as_i64))
        else {
            continue;
        };
        if text.trim().is_empty() || now - at > DRAFT_TTL_MS {
            continue;
        }
        out.insert(key.clone(), ComposerDraft { text: text.to_owned(), at });
    }
    out
}

/// The book with that key's text set (or removed when blank), trimmed to the most recent hundred.
pub fn with_draft(book: &DraftBook, key: &str, text: &str, now: i64) -> DraftBook {
    let mut next = book.clone();
    if text.trim().is_empty() {
        next.remove(key);
    } else {
        next.insert(key.to_owned(), ComposerDraft { text: text.to_owned(), at: now });
    }
    if next.len() <= MAX_DRAFTS {
        return next;
    }
    let mut keys: Vec<&String> = next.keys().collect();
    keys.sort_by(|left, right| next[*right].at.cmp(&next[*left].at));
    keys.truncate(MAX_DRAFTS);
    keys.into_iter().map(|key| (key.clone(), next[key].clone())).collect()
}

/// An agent's message to another agent: it answers one, or it opens by mentioning one.
pub fn talks_to_agent(
    author_is_agent: bool,
    author_id: &str,
    body: &str,
    to_agent: Option<&str>,
    joined: bool,
    agents: &[(String, String)],
) -> bool {
    if !author_is_agent {
        return false;
    }
    if let Some(to) = to_agent.filter(|to| !to.is_empty()) {
        if to != author_id {
            return true;
        }
    }
    if joined {
        return true;
    }
    let handle = opening_handle(body);
    let Some(handle) = handle else { return false };
    agents.iter().find(|(known, _)| known.eq_ignore_ascii_case(&handle)).is_some_and(|(_, id)| id != author_id)
}

fn opening_handle(body: &str) -> Option<String> {
    let text = body.trim_start();
    let rest = text.strip_prefix('@')?;
    let mut end = 0;
    let mut count = 0;
    for (at, ch) in rest.char_indices() {
        if count >= 32 {
            break;
        }
        if at == 0 {
            if !ch.is_ascii_alphanumeric() {
                return None;
            }
        } else if !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '-') {
            break;
        }
        end = at + ch.len_utf8();
        count += 1;
    }
    if count < 2 {
        return None;
    }
    let after = rest[end..].chars().next();
    if after.is_some_and(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '@' | '-')) {
        return None;
    }
    Some(rest[..end].to_owned())
}

fn lines_of(text: &str, per_line: usize) -> i64 {
    text.split('\n').map(|line| ((line.trim().chars().count() + per_line - 1) / per_line).max(1) as i64).sum()
}

/// Cut at the last word before that many characters, with "…".
fn cut_talk(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let head: String = text.chars().take(max).collect();
    match head.rfind(' ') {
        Some(at) if at as f64 > max as f64 * 0.6 => format!("{}…", head[..at].trim_end()),
        _ => format!("{head}…"),
    }
}

/// A long text folded to its first paragraph, or none when it is short enough to read whole.
pub fn fold_talk(source: &str, per_line: usize) -> Option<TalkFold> {
    let per_line = per_line.max(1);
    let mut total = 0_i64;
    let mut fenced = false;
    for line in source.split('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            total += 1;
            fenced = !fenced;
            continue;
        }
        if fenced {
            total += 1;
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        total += ((trimmed.chars().count() + per_line - 1) / per_line).max(1) as i64;
    }
    if total < FOLD_MIN_LINES {
        return None;
    }
    let mut lead = String::new();
    let mut fenced = false;
    for line in source.split('\n') {
        let trimmed = line.trim_end();
        let start = trimmed.trim_start();
        if start.starts_with("```") {
            fenced = !fenced;
            if !lead.is_empty() {
                break;
            }
            continue;
        }
        if fenced {
            continue;
        }
        if trimmed.is_empty() {
            if !lead.is_empty() {
                break;
            }
            continue;
        }
        if !lead.is_empty() {
            lead.push('\n');
        }
        lead.push_str(trimmed);
    }
    let prose = lead.trim();
    let opens_marked = prose.starts_with('#')
        || prose.starts_with('-')
        || prose.starts_with('*')
        || prose.starts_with('>')
        || prose.chars().next().is_some_and(|ch| ch.is_ascii_digit());
    let prose = if opens_marked {
        crate::bdots_markdown::plain_lines(source).first().cloned().unwrap_or_default()
    } else {
        prose.to_owned()
    };
    if prose.trim().is_empty() {
        return None;
    }
    let shown = cut_talk(prose.trim(), LEAD_MAX_CHARS);
    let more = total - lines_of(&shown, per_line);
    if more < FOLD_MIN_MORE { None } else { Some(TalkFold { lead: shown, more }) }
}

fn channel_json(channel: &Channel) -> Value {
    json!({ "id": channel.id, "name": channel.name, "isMember": channel.is_member })
}

/// The state the card reads.
pub fn view() -> Value {
    let channels = vec![
        Channel { id: "c1".to_owned(), name: "engineering".to_owned(), is_member: true },
        Channel { id: "c2".to_owned(), name: "eng-ops".to_owned(), is_member: false },
        Channel { id: "c3".to_owned(), name: "Design".to_owned(), is_member: true },
        Channel { id: "c4".to_owned(), name: "2026".to_owned(), is_member: true },
    ];
    let parts = split_channel_refs("see #Eng. and #eng-ops, call me at x@y");
    let mut refs = BTreeMap::new();
    refs.insert("eng".to_owned(), "c2".to_owned());
    let resolved = resolve_channel_ref("Eng", &refs, &channels);
    let renamed = resolve_channel_ref("design", &BTreeMap::new(), &channels);
    let unknown = resolve_channel_ref("nope", &BTreeMap::new(), &channels);
    let options = channel_options("eng", &channels, CHANNEL_PICK_LIMIT);
    let token = channel_query("ask #eng", 8);
    let (inserted, caret) = insert_channel_ref("ask #eng now", 4, "eng", "engineering");
    let mut book = DraftBook::new();
    book.insert("channel:c1".to_owned(), ComposerDraft { text: "hello".to_owned(), at: 1_000 });
    let refreshed = with_draft(&book, "thread:t1", "  a draft  ", 2_000);
    let blanked = with_draft(&book, "channel:c1", "   ", 2_000);
    let read = read_draft_book(
        Some(r#"{"channel:c1":{"text":"hi","at":1000},"old":{"text":"bye","at":1},"bad":{"text":" ","at":2000}}"#),
        2_592_001_000,
    );
    let agents = vec![("iris".to_owned(), "a1".to_owned())];
    let long = "This is the first paragraph of a long message to another agent, written to explain what happened and what comes next in detail.\n\nAnd here a second paragraph that goes on and on and on, line after line, so that the whole message is longer than twelve lines on a phone and must be folded before it is read.\n\nAnd a third one, with more words that fill the space and keep the message long enough to fold.";
    let fold = fold_talk(long, TALK_LINE_PHONE);
    json!({
        "headline": format!("{} refs · {} drafts", parts.len(), read.len()),
        "tone": "accent",
        "icon": "number",
        "pickLimit": CHANNEL_PICK_LIMIT,
        "draftTtl": DRAFT_TTL_MS,
        "maxDrafts": MAX_DRAFTS,
        "talkLines": { "web": TALK_LINE_WEB, "phone": TALK_LINE_PHONE },
        "parts": parts.iter().map(|part| json!({ "text": part.text, "name": part.name })).collect::<Vec<_>>(),
        "refs": refs,
        "resolved": resolved.as_ref().map(|(id, known)| json!({ "id": id, "known": known.as_ref().map(channel_json) })),
        "renamed": renamed.as_ref().map(|(id, known)| json!({ "id": id, "known": known.as_ref().map(channel_json) })),
        "unknown": unknown,
        "options": options.iter().map(channel_json).collect::<Vec<_>>(),
        "query": token.as_ref().map(|token| json!({ "start": token.start, "query": token.query })),
        "queryNone": channel_query("ask #eng", 3),
        "inserted": { "text": inserted, "caret": caret },
        "drafts": {
            "key": draft_key_of("c1", None),
            "thread": draft_key_of("c1", Some("t1")),
            "refreshed": refreshed.get("thread:t1").map(|draft| json!({ "text": draft.text, "at": draft.at })),
            "blanked": blanked.keys().cloned().collect::<Vec<_>>(),
            "read": read.keys().cloned().collect::<Vec<_>>(),
        },
        "talks": {
            "answers": talks_to_agent(true, "a2", "hi", Some("a1"), false, &agents),
            "opens": talks_to_agent(true, "a2", "@Iris, look", None, false, &agents),
            "selfTalk": talks_to_agent(true, "a1", "@Iris, look", None, false, &agents),
            "person": talks_to_agent(false, "u1", "@Iris", None, false, &agents),
            "joined": talks_to_agent(true, "a1", "hi", None, true, &agents),
            "plain": talks_to_agent(true, "a2", "hello", None, false, &agents),
        },
        "fold": fold.as_ref().map(|fold| json!({ "lead": fold.lead, "more": fold.more })),
        "short": fold_talk("Hello there", TALK_LINE_PHONE),
        "line": format!("{} · {}", parts.len(), options.len()),
        "summary": [
            { "key": "refs", "value": parts.len().to_string() },
            { "key": "drafts", "value": read.len().to_string() },
            { "key": "options", "value": options.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(id: &str, name: &str, member: bool) -> Channel {
        Channel { id: id.to_owned(), name: name.to_owned(), is_member: member }
    }

    #[test]
    fn the_refs() {
        // a text split around its references
        let parts = split_channel_refs("see #Eng. and #eng-ops, call x@y");
        assert_eq!(parts.len(), 5);
        assert_eq!(parts[0].text, "see ");
        assert_eq!(parts[0].name, None);
        assert_eq!(parts[1].text, "#Eng");
        assert_eq!(parts[1].name.as_deref(), Some("eng"));
        assert_eq!(parts[2].text, ". and ");
        assert_eq!(parts[4].text, ", call x@y");
        assert_eq!(parts[3].name.as_deref(), Some("eng-ops"));
        // what isn't one: digits only, after a word, an email's @
        assert_eq!(split_channel_refs("#2026").len(), 1);
        assert_eq!(split_channel_refs("#2026")[0].name, None);
        assert_eq!(split_channel_refs("a#eng").len(), 1);
        assert_eq!(split_channel_refs("x@y").len(), 1);
        assert_eq!(split_channel_refs("#eng,")[0].name.as_deref(), Some("eng"));
        assert!(split_channel_refs("").is_empty());
        // which channel each means: stored first, else the one named so now
        let channels = vec![channel("c1", "engineering", true), channel("c2", "eng-ops", false)];
        let mut refs = BTreeMap::new();
        refs.insert("eng".to_owned(), "c2".to_owned());
        let resolved = resolve_channel_ref("Eng", &refs, &channels).unwrap_or_default();
        assert_eq!(resolved.0, "c2");
        assert_eq!(resolved.1.map(|channel| channel.name), Some("eng-ops".to_owned()));
        let renamed = resolve_channel_ref("Engineering", &BTreeMap::new(), &channels).unwrap_or_default();
        assert_eq!(renamed.0, "c1");
        assert!(renamed.1.is_some());
        assert_eq!(resolve_channel_ref("nope", &BTreeMap::new(), &channels), None);
        // the picker: starting with the query first, then members, then by name
        let channels = vec![
            channel("c1", "engineering", false),
            channel("c2", "eng-ops", false),
            channel("c3", "more eng", true),
            channel("c4", "2026", true),
        ];
        let options = channel_options("eng", &channels, 8);
        assert_eq!(
            options.iter().map(|channel| channel.name.as_str()).collect::<Vec<_>>(),
            ["eng-ops", "engineering", "more eng"]
        );
        assert_eq!(channel_options("eng", &channels, 1).len(), 1);
        assert!(channel_options("zzz", &channels, 8).is_empty());
        // what is typed right before the caret
        let token = channel_query("ask #eng", 8).unwrap_or_default();
        assert_eq!(token.start, 4);
        assert_eq!(token.query, "eng");
        assert_eq!(channel_query("ask #eng", 5).map(|token| token.query), Some(String::new()));
        assert_eq!(channel_query("#eng", 0), None);
        assert_eq!(channel_query("(#eng", 5).map(|token| token.query), Some("eng".to_owned()));
        // what it becomes, and where the caret goes
        let (text, caret) = insert_channel_ref("ask #eng now", 4, "eng", "engineering");
        assert_eq!(text, "ask #engineering now");
        assert_eq!(caret, 17);
        let (tight, _) = insert_channel_ref("#eng", 0, "eng", "eng-ops");
        assert_eq!(tight, "#eng-ops ");
    }

    #[test]
    fn the_drafts() {
        // one book per conversation
        assert_eq!(draft_key_of("c1", None), "channel:c1");
        assert_eq!(draft_key_of("c1", Some("t1")), "thread:t1");
        assert_eq!(draft_key_of("c1", Some("")), "channel:c1");
        // the book read safely, without expired entries
        let raw = r#"{"channel:c1":{"text":"hi","at":1000},"old":{"text":"bye","at":1},"bad":{"text":" ","at":2000},"odd":1}"#;
        let read = read_draft_book(Some(raw), 1_000_000);
        assert_eq!(read.len(), 1);
        assert_eq!(read.get("channel:c1").map(|draft| draft.text.as_str()), Some("hi"));
        assert!(read_draft_book(None, 1_000_000).is_empty());
        assert!(read_draft_book(Some("nope"), 1_000_000).is_empty());
        assert!(read_draft_book(Some("[1]"), 1_000_000).is_empty());
        // the book with a text set, or removed when blank
        let mut book = DraftBook::new();
        book.insert("channel:c1".to_owned(), ComposerDraft { text: "hello".to_owned(), at: 1_000 });
        let next = with_draft(&book, "thread:t1", "  a draft  ", 2_000);
        assert_eq!(next.len(), 2);
        assert_eq!(next.get("thread:t1").map(|draft| draft.at), Some(2_000));
        let blanked = with_draft(&book, "channel:c1", "   ", 2_000);
        assert!(blanked.is_empty());
        // the most recent hundred
        let mut many = DraftBook::new();
        for index in 0..120 {
            many.insert(format!("c{index}"), ComposerDraft { text: "x".to_owned(), at: index });
        }
        let kept = with_draft(&many, "new", "y", 1_000);
        assert_eq!(kept.len(), MAX_DRAFTS);
        assert!(kept.contains_key("new"));
        assert!(!kept.contains_key("c0"));
    }

    #[test]
    fn the_talk() {
        let agents = vec![("iris".to_owned(), "a1".to_owned()), ("me".to_owned(), "a2".to_owned())];
        assert!(talks_to_agent(true, "a2", "hi", Some("a1"), false, &agents));
        assert!(!talks_to_agent(true, "a1", "hi", Some("a1"), false, &agents));
        assert!(talks_to_agent(true, "a2", "@Iris, look", None, false, &agents));
        assert!(!talks_to_agent(true, "a1", "@Iris, look", None, false, &agents));
        assert!(!talks_to_agent(true, "a2", "@Nobody, look", None, false, &agents));
        assert!(!talks_to_agent(false, "u1", "@Iris, look", None, false, &agents));
        assert!(talks_to_agent(true, "a1", "hi", None, true, &agents));
        assert!(!talks_to_agent(true, "a2", "a mail to x@Iris", None, false, &agents));
        assert!(!talks_to_agent(true, "a2", "@I", None, false, &agents));
        // a long message folded to its first paragraph
        let long = "First paragraph, long enough to matter and then some.\n\nSecond paragraph, also long, that keeps going for a while so the whole message is longer than twelve lines on a phone and has more than four lines left to hide.\n\nThird paragraph with more words to fill the space and keep it long.";
        let fold = fold_talk(long, TALK_LINE_PHONE).unwrap_or_default();
        assert!(fold.lead.starts_with("First paragraph"));
        assert!(fold.more >= 4);
        assert_eq!(fold_talk("Hello there", TALK_LINE_PHONE), None);
        // a marked-up opening falls back to its first line of prose
        let marked = format!("# Title\n\n{}", "word ".repeat(200));
        assert_eq!(fold_talk(&marked, TALK_LINE_PHONE).map(|fold| fold.lead), Some("Title".to_owned()));
        // a first paragraph longer than the lead is cut at a word
        let giant = "word ".repeat(120);
        let fold = fold_talk(&format!("{giant}\n\n{}", "more ".repeat(200)), TALK_LINE_WEB).unwrap_or_default();
        assert!(fold.lead.ends_with('…'));
        assert!(fold.lead.chars().count() <= LEAD_MAX_CHARS + 1);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["parts"].as_array().unwrap().len(), 5);
        assert_eq!(state["resolved"]["id"], "c2");
        assert_eq!(state["renamed"]["known"]["name"], "Design");
        assert_eq!(state["unknown"], null);
        assert_eq!(state["options"].as_array().unwrap().len(), 2);
        assert_eq!(state["query"]["query"], "eng");
        assert_eq!(state["queryNone"], null);
        assert_eq!(state["inserted"]["text"], "ask #engineering now");
        assert_eq!(state["drafts"]["key"], "channel:c1");
        assert_eq!(state["drafts"]["thread"], "thread:t1");
        assert_eq!(state["drafts"]["refreshed"]["text"], "  a draft  ");
        assert_eq!(state["drafts"]["blanked"], json!([]));
        assert_eq!(state["drafts"]["read"], json!(["channel:c1"]));
        assert_eq!(state["talks"]["answers"], true);
        assert_eq!(state["talks"]["selfTalk"], false);
        assert_eq!(state["talks"]["person"], false);
        assert_eq!(state["talks"]["plain"], false);
        assert!(state["fold"]["lead"].as_str().unwrap_or("").starts_with("This is the first paragraph"));
        assert_eq!(state["short"], null);
        assert_eq!(state["summary"][2]["key"], "options");
    }
}
