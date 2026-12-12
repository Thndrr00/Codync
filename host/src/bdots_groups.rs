#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `packages/chat-core/src/groups.ts` and
//! `apps/desktop/src/main/core/services/groups.ts` (Apache 2.0): bots talking with each other in
//! a room of their own — who a message names with `@Name`, who answers it, how a reply is read
//! back, what a member is told, and where the members sit in the room's tile.
//!
//! `bdots_context_blocks` has the routine's own `NO_REPLY` check (a line that is only the word);
//! this module adds the room variant, which also strips the word from a longer reply. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// The messages bots may send each other before the room pauses for the user.
pub const HOPS_MAX: u32 = 6;

/// How many of the room's latest messages a member sees with the one it answers.
pub const RECENT_FOR_PROMPT: usize = 8;

/// How many room messages a bot's own thread keeps.
pub const MESSAGES_MAX: usize = 200;

/// How many members a group's tile draws.
pub const TILE_MAX: usize = 8;

/// One turn of a group's tile, in seconds.
pub const TILE_TURN_S: u32 = 36;

/// The fragment a mention links to (the apps draw the bot's chip from it).
pub const MENTION_HREF: &str = "#appubot-mention:";

/// The longest room line a list shows.
pub const PREVIEW_MAX: usize = 200;

/// The longest group thread title made from a first message.
pub const TITLE_MAX: usize = 48;

/// Reactions that say something went wrong: answered with thanks, never mirrored back.
pub const UNHAPPY: [&str; 12] = ["👎", "😕", "🙁", "☹️", "😞", "😢", "😭", "😡", "😠", "🤔", "😬", "💔"];

/// The quiet word a member sends when the message needs nothing from it.
pub fn is_quiet_form(core: &str) -> bool {
    core.eq_ignore_ascii_case("NO_REPLY") || core.eq_ignore_ascii_case("NO-REPLY") || core == "NO REPLY"
}

/// Whether a line is only the quiet word, however it is dressed (`NO_REPLY`, `**NO_REPLY**`, `(NO REPLY)`).
fn line_is_quiet(line: &str) -> bool {
    let core: String = line
        .trim()
        .trim_matches(|ch: char| !ch.is_alphanumeric() && ch != '_' && ch != '-' && ch != ' ')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    is_quiet_form(&core)
}

/// Where a text's leading quiet word ends, when it starts with one.
fn leads_with_quiet(text: &str) -> Option<usize> {
    let trimmed = text.trim_start_matches(|ch: char| !ch.is_alphanumeric());
    let skipped = text.len() - trimmed.len();
    let end = ["NO_REPLY", "NO-REPLY", "NO REPLY"]
        .iter()
        .find(|word| {
            trimmed.len() >= word.len()
                && trimmed[..word.len()] == **word
                && trimmed[word.len()..].chars().next().is_none_or(|ch| !ch.is_alphanumeric())
        })
        .map(|word| word.len());
    end.map(|end| skipped + end)
}

/// Where a text's trailing quiet word starts, when it ends with one.
fn ends_with_quiet(text: &str) -> Option<usize> {
    let trimmed = text.trim_end_matches(|ch: char| !ch.is_alphanumeric());
    ["NO_REPLY", "NO-REPLY", "NO REPLY"].iter().find_map(|word| {
        if trimmed.len() < word.len() || &trimmed[trimmed.len() - word.len()..] != *word {
            return None;
        }
        let before = trimmed[..trimmed.len() - word.len()].chars().next_back();
        before.is_none_or(|ch| !ch.is_alphanumeric()).then(|| trimmed.len() - word.len())
    })
}

/// A reply without the quiet word: the lines that are only it go, and so does one that leads or
/// ends the text. A sentence may say "the bank sent no reply" and stays.
pub fn strip_no_reply(text: &str) -> String {
    let kept: Vec<&str> = text.split('\n').filter(|line| !line_is_quiet(line)).collect();
    let mut out = kept.join("\n");
    if let Some(end) = leads_with_quiet(&out) {
        out = out[end..].to_owned();
    }
    if let Some(start) = ends_with_quiet(&out) {
        out = out[..start].to_owned();
    }
    out.trim().to_owned()
}

/// Whether the whole reply is the quiet word, or nothing.
pub fn is_quiet(text: &str) -> bool {
    strip_no_reply(text).is_empty()
}

/// What a bot puts on the person's message when it answered an unhappy reaction with nothing.
pub fn reaction_back(emoji: &str) -> String {
    if UNHAPPY.contains(&emoji) { "🙏".to_owned() } else { emoji.to_owned() }
}

/// The group's lead: the one picked, else the first chief among its members.
pub fn group_lead(members: &[Value], lead_id: Option<&str>) -> Option<Value> {
    let picked = lead_id.and_then(|id| members.iter().find(|member| member["id"].as_str() == Some(id)));
    picked.or_else(|| members.iter().find(|member| member["chief"].as_bool().unwrap_or(false))).cloned()
}

/// The members a message names with `@Name` (the longest name that fits), `@everyone`, or `@all`.
pub fn mentioned(members: &[Value], text: &str) -> Vec<Value> {
    let mut by_length: Vec<&Value> =
        members.iter().filter(|member| member["name"].as_str().is_some_and(|name| !name.is_empty())).collect();
    by_length.sort_by(|a, b| {
        let left = a["name"].as_str().unwrap_or("").len();
        let right = b["name"].as_str().unwrap_or("").len();
        right.cmp(&left)
    });
    let mut out: Vec<Value> = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut at = 0;
    while at < bytes.len() {
        let previous_ok = at == 0 || (!bytes[at - 1].is_alphanumeric() && bytes[at - 1] != '@');
        if bytes[at] == '@' && previous_ok {
            let rest: String = bytes[at + 1..].iter().collect();
            let lower = rest.to_lowercase();
            if lower.starts_with("everyone") || lower.starts_with("all") {
                let length = if lower.starts_with("everyone") { 8 } else { 3 };
                let boundary = rest[length..].chars().next();
                if boundary.is_none_or(|ch| !ch.is_alphanumeric()) {
                    return members.to_vec();
                }
            }
            if let Some(hit) = by_length.iter().find(|member| {
                member["name"].as_str().is_some_and(|name| {
                    lower.starts_with(&name.to_lowercase())
                        && !rest[name.len()..].chars().next().is_some_and(|ch| ch.is_alphanumeric())
                })
            }) {
                if !out.iter().any(|seen| seen["id"] == (*hit)["id"]) {
                    out.push((*hit).clone());
                }
            }
        }
        at += 1;
    }
    out
}

/// A room message's `@Name` mentions as Markdown links the apps draw as chips, never inside code.
pub fn link_mentions(members: &[Value], text: &str) -> String {
    if !text.contains('@') || members.is_empty() {
        return text.to_owned();
    }
    let mut by_length: Vec<&Value> =
        members.iter().filter(|member| member["name"].as_str().is_some_and(|name| !name.is_empty())).collect();
    by_length.sort_by(|a, b| {
        let left = a["name"].as_str().unwrap_or("").len();
        let right = b["name"].as_str().unwrap_or("").len();
        right.cmp(&left)
    });
    // fenced blocks and inline spans stay as written
    let mut out = String::new();
    for (index, piece) in split_code(text).into_iter().enumerate() {
        if index % 2 == 1 {
            out.push_str(&piece);
            continue;
        }
        let chars: Vec<char> = piece.chars().collect();
        let mut last = 0;
        let mut at = 0;
        while at < chars.len() {
            let previous_ok = at == 0
                || (!chars[at - 1].is_alphanumeric() && chars[at - 1] != '@' && !matches!(chars[at - 1], '[' | ']'));
            if chars[at] != '@' || !previous_ok {
                at += 1;
                continue;
            }
            let rest: String = chars[at + 1..].iter().collect();
            let lower = rest.to_lowercase();
            let all = if lower.starts_with("everyone") {
                Some("everyone")
            } else if lower.starts_with("all") {
                Some("all")
            } else {
                None
            };
            let (word, id) = match all {
                Some(word) => {
                    let boundary = rest[word.len()..].chars().next();
                    if boundary.is_some_and(|ch| ch.is_alphanumeric()) {
                        at += 1;
                        continue;
                    }
                    (word.to_owned(), "everyone".to_owned())
                }
                None => match by_length.iter().find(|member| {
                    member["name"].as_str().is_some_and(|name| {
                        lower.starts_with(&name.to_lowercase())
                            && !rest[name.len()..].chars().next().is_some_and(|ch| ch.is_alphanumeric())
                    })
                }) {
                    Some(hit) => {
                        let name = hit["name"].as_str().unwrap_or("").to_owned();
                        (name, hit["id"].as_str().unwrap_or("").to_owned())
                    }
                    None => {
                        at += 1;
                        continue;
                    }
                },
            };
            out.extend(chars[last..at].iter());
            out.push_str(&format!("[@{word}]({MENTION_HREF}{id})"));
            last = at + 1 + word.chars().count();
            at = last;
        }
        out.extend(chars[last..].iter());
    }
    out
}

/// The text split at fenced blocks and inline code spans: odd pieces are code.
fn split_code(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    loop {
        let Some(start) = rest.find('`') else {
            plain.push_str(rest);
            break;
        };
        plain.push_str(&rest[..start]);
        let ticks = rest[start..].chars().take_while(|ch| *ch == '`').count();
        let fence = "`".repeat(ticks);
        let body_start = start + fence.len();
        match rest[body_start..].find(&fence) {
            Some(offset) => {
                let end = body_start + offset + fence.len();
                out.push(std::mem::take(&mut plain));
                out.push(rest[start..end].to_owned());
                rest = &rest[end..];
            }
            None => {
                plain.push_str(rest);
                break;
            }
        }
    }
    out.push(plain);
    out
}

/// Who answers a room message: the bots it names; else from the user, the lead (every member
/// without one); from a member, the lead; from the lead, nobody. Never the author.
pub fn recipients(
    from: &str,
    from_id: Option<&str>,
    mentions: &[Value],
    members: &[Value],
    lead: Option<&Value>,
) -> Vec<Value> {
    if from == "system" {
        return Vec::new();
    }
    let not_self = |member: &Value| !(from == "bot" && from_id.is_some_and(|id| member["id"].as_str() == Some(id)));
    if !mentions.is_empty() {
        return mentions.iter().filter(|member| not_self(member)).cloned().collect();
    }
    if from == "user" {
        return match lead {
            Some(lead) => vec![lead.clone()],
            None => members.to_vec(),
        };
    }
    if let (Some(lead), Some(id)) = (lead, from_id) {
        if lead["id"].as_str() == Some(id) {
            return Vec::new();
        }
    }
    lead.filter(|lead| not_self(lead)).cloned().into_iter().collect()
}

/// Whether the room is paused: bots have sent each other the most messages since the user's last.
pub fn is_paused(hop: u32) -> bool {
    hop >= HOPS_MAX
}

/// How a room message's author is named.
pub fn author_name(from: &str, name: Option<&str>) -> String {
    match from {
        "user" => "You".to_owned(),
        "system" => "AppuBot".to_owned(),
        _ => name.filter(|text| !text.is_empty()).unwrap_or("A bot").to_owned(),
    }
}

/// The room's last line for a list: "Ada: On it."
pub fn preview(from: &str, name: Option<&str>, text: &str) -> String {
    let squeezed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let line = format!("{}: {squeezed}", author_name(from, name));
    crate::bdots_agent_input::clip(&line, PREVIEW_MAX)
}

/// A group thread's title from the person's first message.
pub fn chat_title(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > TITLE_MAX {
        let kept: String = line.chars().take(TITLE_MAX - 1).collect();
        return format!("{}…", kept.trim_end());
    }
    line
}

/// The members list a member reads: "Ada (lead), Bo".
pub fn member_names(members: &[Value], lead: Option<&Value>) -> String {
    let names: Vec<String> = members
        .iter()
        .filter_map(|member| {
            let name = member["name"].as_str().unwrap_or("");
            if name.is_empty() {
                return None;
            }
            let is_lead = lead.is_some_and(|lead| lead["id"] == member["id"]);
            Some(if is_lead { format!("{name} (lead)") } else { name.to_owned() })
        })
        .collect();
    if names.is_empty() { "nobody else yet".to_owned() } else { names.join(", ") }
}

/// What a member is told with a room message: where it is, who speaks, and the rules.
pub fn render_prompt(
    group: &str,
    you: &Value,
    members: &[Value],
    lead: Option<&Value>,
    from: &str,
    sender: Option<&str>,
    text: &str,
) -> String {
    let you_name = you["name"].as_str().unwrap_or("");
    let others: Vec<Value> = members.iter().filter(|member| member["id"] != you["id"]).cloned().collect();
    let role = if lead.is_some_and(|lead| lead["id"] == you["id"]) {
        "You lead this group: the user's messages come to you first; hand each part to the one member it needs with @Name, then report to the user when it is done.".to_owned()
    } else if let Some(lead) = lead {
        let name = lead["name"].as_str().unwrap_or("");
        format!("{name} leads this group: a message of yours with no @Name goes to {name}.")
    } else {
        "Nobody leads this group: a message of yours with no @Name goes to the user only.".to_owned()
    };
    let who = if from == "user" {
        "The user".to_owned()
    } else if from == "system" {
        "AppuBot".to_owned()
    } else {
        format!("The bot {}", sender.unwrap_or(you_name))
    };
    format!(
        "[Group \"{group}\": you ({you_name}) work here with {}; the user reads everything. {role} Your whole reply is posted to the room, so write it as one: short, to the point, no greetings. Name a bot with @Name to hand it something; reply exactly NO_REPLY if this needs nothing from you. After {HOPS_MAX} messages between bots the room pauses until the user writes.]\n{who} wrote:\n{text}",
        member_names(&others, lead)
    )
}

/// Several room messages taken in one turn, each with its author.
pub fn join_messages(messages: &[Value]) -> String {
    if messages.len() == 1 {
        return messages[0]["text"].as_str().unwrap_or("").to_owned();
    }
    messages
        .iter()
        .map(|message| {
            let who = author_name(message["from"].as_str().unwrap_or(""), message["name"].as_str());
            format!("{who}: {}", message["text"].as_str().unwrap_or(""))
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// What a bot is told with a direct message from another bot, before the message itself.
pub fn bot_preface(from: &str, waits: bool) -> String {
    let tail = if waits {
        format!("{from} is waiting for your reply: it gets your whole answer.")
    } else {
        format!("{from} isn't waiting: your answer stays in this chat for the user.")
    };
    format!(
        "[A message from the bot {from}, not from the user. Answer it as a colleague's: do what it asks within your job and keep it short. {tail} Don't message {from} back unless you need something from it.]"
    )
}

/// A bot's answer to a bot or a room, read off its reply parts (text only, never its tools).
pub fn reply_text(parts: &[Value], error: Option<&str>) -> String {
    let text: String = parts
        .iter()
        .filter(|part| part["type"].as_str() == Some("text"))
        .filter_map(|part| part["text"].as_str())
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    if !text.is_empty() {
        return text;
    }
    error.filter(|text| !text.is_empty()).map_or_else(String::new, |error| format!("(couldn't answer: {error})"))
}

/// Where a group's members sit in its tile: on the corners of a regular shape, the first at the top.
pub fn tile_layout(count: usize, size: f64) -> Value {
    let count = count.min(TILE_MAX);
    if count <= 1 {
        return json!({
            "avatar": (size * 0.84).round(),
            "points": [{ "x": size / 2.0, "y": size / 2.0 }],
        });
    }
    let sine = (std::f64::consts::PI / count as f64).sin();
    let radius = size / 2.0 / (1.0 + 0.92 * sine);
    let avatar = (0.92 * 2.0 * radius * sine).floor();
    let start = if count == 2 { 0.0 } else { -std::f64::consts::FRAC_PI_2 };
    let points: Vec<Value> = (0..count)
        .map(|index| {
            let angle = start + 2.0 * std::f64::consts::PI * index as f64 / count as f64;
            json!({
                "x": (size / 2.0 + radius * angle.cos() * 100.0).round() / 100.0,
                "y": (size / 2.0 + radius * angle.sin() * 100.0).round() / 100.0,
            })
        })
        .collect();
    json!({ "avatar": avatar, "points": points })
}

/// How many members a room message names.
pub fn mention_count(members: &[Value], text: &str) -> usize {
    mentioned(members, text).len()
}

/// Summary rows for the card.
pub fn summary(members: usize, mentions: usize, hop: u32) -> Vec<(&'static str, String)> {
    vec![
        ("members", crate::bdots_desk::compact_count(members as u64)),
        ("mentions", crate::bdots_desk::compact_count(mentions as u64)),
        ("hops", format!("{hop}/{HOPS_MAX}")),
        ("paused", if is_paused(hop) { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(id: &str, name: &str, chief: bool) -> Value {
        json!({ "id": id, "name": name, "chief": chief })
    }

    fn room() -> Vec<Value> {
        vec![member("b1", "Ada", true), member("b2", "Bo", false), member("b3", "Lead Scout", false)]
    }

    #[test]
    fn constants() {
        assert_eq!(HOPS_MAX, 6);
        assert_eq!(RECENT_FOR_PROMPT, 8);
        assert_eq!(TILE_MAX, 8);
        assert_eq!(TILE_TURN_S, 36);
        assert_eq!(MENTION_HREF, "#appubot-mention:");
        assert_eq!(UNHAPPY.len(), 12);
        assert!(is_quiet_form("NO REPLY"));
        assert!(is_quiet_form("no_reply"));
    }

    #[test]
    fn quiet_word() {
        assert!(is_quiet("NO_REPLY"));
        assert!(is_quiet("no_reply"));
        assert!(is_quiet("**NO_REPLY**"));
        assert!(is_quiet("(NO REPLY)"));
        assert!(is_quiet("NO-REPLY."));
        assert!(is_quiet(""));
        assert!(!is_quiet("the bank sent no reply"));
        assert!(!is_quiet("hello"));
        assert_eq!(strip_no_reply("hello\nNO_REPLY"), "hello");
        assert_eq!(strip_no_reply("NO_REPLY\nhello"), "hello");
        assert_eq!(strip_no_reply("hello NO_REPLY"), "hello");
        assert_eq!(strip_no_reply("the bank sent no reply"), "the bank sent no reply");
        assert_eq!(strip_no_reply("  "), "");
        assert_eq!(strip_no_reply("a\nb"), "a\nb");
    }

    #[test]
    fn reactions() {
        assert_eq!(reaction_back("👎"), "🙏");
        assert_eq!(reaction_back("💔"), "🙏");
        assert_eq!(reaction_back("👍"), "👍");
        assert_eq!(reaction_back("🎉"), "🎉");
    }

    #[test]
    fn leads() {
        let members = room();
        assert_eq!(group_lead(&members, None).unwrap()["id"], "b1");
        assert_eq!(group_lead(&members, Some("b2")).unwrap()["id"], "b2");
        assert!(group_lead(&members, Some("nope")).is_some());
        let none = vec![member("b1", "Ada", false)];
        assert!(group_lead(&none, None).is_none());
    }

    #[test]
    fn mentions() {
        let members = room();
        let named = mentioned(&members, "hi @Bo, can you look?");
        assert_eq!(named.len(), 1);
        assert_eq!(named[0]["id"], "b2");
        let scout = mentioned(&members, "@Lead Scout please");
        assert_eq!(scout[0]["id"], "b3");
        assert_eq!(mentioned(&members, "@everyone now").len(), 3);
        assert_eq!(mentioned(&members, "@all now").len(), 3);
        assert!(mentioned(&members, "mail me at a@b.com").is_empty());
        assert!(mentioned(&members, "no one").is_empty());
        assert_eq!(mentioned(&members, "@Bo @Ada").len(), 2);
        assert_eq!(mention_count(&members, "@Bo and @Bo"), 1);
        // a longer name wins over its prefix
        let overlapping = vec![member("b1", "Lead", false), member("b2", "Lead Scout", false)];
        assert_eq!(mentioned(&overlapping, "@Lead Scout hi")[0]["id"], "b2");
    }

    #[test]
    fn linking() {
        let members = room();
        assert_eq!(link_mentions(&members, "hi @Bo"), "hi [@Bo](#appubot-mention:b2)");
        assert_eq!(link_mentions(&members, "@everyone"), "[@everyone](#appubot-mention:everyone)");
        assert_eq!(link_mentions(&members, "`@Bo` stays"), "`@Bo` stays");
        assert_eq!(link_mentions(&members, "a@b.com"), "a@b.com");
        assert_eq!(link_mentions(&[], "@Bo"), "@Bo");
        assert_eq!(link_mentions(&members, "no mentions"), "no mentions");
        assert_eq!(
            link_mentions(&members, "@Bo and @Ada"),
            "[@Bo](#appubot-mention:b2) and [@Ada](#appubot-mention:b1)"
        );
    }

    #[test]
    fn answering() {
        let members = room();
        let lead = group_lead(&members, None);
        assert!(recipients("system", None, &[], &members, lead.as_ref()).is_empty());
        let to_lead = recipients("user", None, &[], &members, lead.as_ref());
        assert_eq!(to_lead.len(), 1);
        assert_eq!(to_lead[0]["id"], "b1");
        let to_all = recipients("user", None, &[], &members, None);
        assert_eq!(to_all.len(), 3);
        let named = mentioned(&members, "@Bo");
        let picked = recipients("user", None, &named, &members, lead.as_ref());
        assert_eq!(picked.len(), 1);
        assert_eq!(picked[0]["id"], "b2");
        // a member reports up to the lead
        let from_member = recipients("bot", Some("b2"), &[], &members, lead.as_ref());
        assert_eq!(from_member[0]["id"], "b1");
        // the lead reports to the user, so nobody answers
        assert!(recipients("bot", Some("b1"), &[], &members, lead.as_ref()).is_empty());
        // nobody answers itself
        let self_named = mentioned(&members, "@Bo");
        assert!(recipients("bot", Some("b2"), &self_named, &members, lead.as_ref()).is_empty());
        // without a lead, a member's message goes to nobody
        assert!(recipients("bot", Some("b2"), &[], &members, None).is_empty());
    }

    #[test]
    fn pauses() {
        assert!(!is_paused(0));
        assert!(!is_paused(5));
        assert!(is_paused(6));
        assert!(is_paused(9));
    }

    #[test]
    fn words() {
        assert_eq!(author_name("user", None), "You");
        assert_eq!(author_name("system", None), "AppuBot");
        assert_eq!(author_name("bot", Some("Ada")), "Ada");
        assert_eq!(author_name("bot", None), "A bot");
        assert_eq!(preview("bot", Some("Ada"), "On  it.  Done"), "Ada: On it. Done");
        assert_eq!(chat_title("  a   b  "), "a b");
        assert_eq!(chat_title(&"x".repeat(60)).chars().count(), TITLE_MAX);
        assert_eq!(member_names(&room()[1..], None), "Bo, Lead Scout");
        let lead = group_lead(&room(), None);
        assert_eq!(member_names(&room(), lead.as_ref()), "Ada (lead), Bo, Lead Scout");
        assert_eq!(member_names(&[], None), "nobody else yet");
    }

    #[test]
    fn prompts() {
        let members = room();
        let lead = group_lead(&members, None);
        let text = render_prompt("Ops", &members[0], &members, lead.as_ref(), "user", None, "fix it");
        assert!(text.contains("You lead this group"));
        assert!(text.contains("Bo, Lead Scout"));
        assert!(text.contains("The user wrote:"));
        assert!(text.contains("fix it"));
        let other = render_prompt("Ops", &members[1], &members, lead.as_ref(), "bot", Some("Ada"), "report");
        assert!(other.contains("Ada leads this group"));
        assert!(other.contains("The bot Ada wrote:"));
        let free = render_prompt("Ops", &members[1], &members, None, "user", None, "hi");
        assert!(free.contains("Nobody leads this group"));
        let joined = join_messages(&[
            json!({"from": "user", "text": "one"}),
            json!({"from": "bot", "name": "Ada", "text": "two"}),
        ]);
        assert_eq!(joined, "You: one\n\nAda: two");
        assert_eq!(join_messages(&[json!({"from": "user", "text": "only"})]), "only");
        assert!(bot_preface("Ada", true).contains("Ada is waiting"));
        assert!(bot_preface("Ada", false).contains("isn't waiting"));
    }

    #[test]
    fn replies_and_tiles() {
        let parts = vec![
            json!({"type": "text", "text": " hi "}),
            json!({"type": "tool", "text": "not this"}),
            json!({"type": "text", "text": "there"}),
        ];
        assert_eq!(reply_text(&parts, None), "hi\n\nthere");
        assert_eq!(reply_text(&[], Some("boom")), "(couldn't answer: boom)");
        assert_eq!(reply_text(&[], None), "");
        let one = tile_layout(1, 100.0);
        assert_eq!(one["avatar"], 84.0);
        assert_eq!(one["points"].as_array().unwrap().len(), 1);
        let two = tile_layout(2, 100.0);
        assert_eq!(two["points"].as_array().unwrap().len(), 2);
        let many = tile_layout(40, 100.0);
        assert_eq!(many["points"].as_array().unwrap().len(), TILE_MAX);
        assert!(many["avatar"].as_f64().unwrap() > 0.0);
        assert_eq!(summary(3, 1, 2).len(), 4);
        assert_eq!(summary(3, 1, 9)[3].1, "yes");
    }
}
