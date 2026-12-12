#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `packages/chat-core/src/handoff.ts` and
//! `apps/desktop/src/main/core/services/handoffs.ts` (Apache 2.0): which bots a message in a bot's
//! chat names, who takes it next, how many hops the chat has taken and when AppuBot stops passing
//! them on. Only `botInsights` uses this.

use serde_json::{Value, json};

/// Bot messages after the user's last before AppuBot stops passing them on.
pub const HOPS_MAX: u64 = 6;

/// How many of the chat's latest messages a hand-off reads with the task.
pub const HANDOFF_RECENT: usize = 8;

/// How many messages the chat's own bot looks back over.
pub const LOOK_BACK: usize = 30;

/// Longest a quoted message is for another bot.
pub const WORDS_MAX: usize = 300;

/// Longest a quoted message is for the chat's own bot.
pub const CONTEXT_WORDS_MAX: usize = 4_000;

/// What AppuBot says when it stops passing messages on.
pub const PAUSED_NOTE: &str =
    "Paused: the bots have handed this to each other 6 times since you last wrote. Send a message to carry on.";

/// Whether a thread's source takes hand-offs (a bot's own chat with the user).
pub fn is_chat_source(source: &str) -> bool {
    matches!(source, "desktop" | "mobile")
}

/// Text with what is never an address taken out: code, quoted lines, links/handles and `@everyone`/`@all`.
pub fn addressable(text: &str) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in text.split('\n') {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            out.push('\n');
            continue;
        }
        if in_fence || line.trim_start().starts_with('>') {
            out.push('\n');
            continue;
        }
        out.push_str(&strip_inline_code(line));
        out.push('\n');
    }
    strip_handles(&out)
}

/// A line without its `code spans`.
fn strip_inline_code(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    loop {
        let Some(start) = rest.find('`') else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..start]);
        out.push(' ');
        let after = &rest[start + 1..];
        match after.find('`') {
            Some(end) => rest = &after[end + 1..],
            None => return out,
        }
    }
}

/// Text with links and handles blanked, and the everyone mentions.
fn strip_handles(text: &str) -> String {
    let mut out = String::new();
    for token in text.split_inclusive(char::is_whitespace) {
        let word = token.trim();
        let trailing = &token[word.len()..];
        let lower = word.to_lowercase();
        let is_link = word.contains("/@");
        let is_handle = word.starts_with('@') && word[1..].contains('@');
        let is_everyone = lower == "@everyone" || lower == "@all" || lower == "@all@all";
        if is_link || is_handle || is_everyone {
            out.push(' ');
            out.push_str(trailing);
        } else {
            out.push_str(token);
        }
    }
    out
}

/// The bots a text names as `@Name`, each once, in the order named.
pub fn named_bots(text: &str, bots: &[(String, String)]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if !text.contains('@') {
        return out;
    }
    let lowered = text.to_lowercase();
    let mut best: Vec<(usize, String)> = Vec::new();
    for (id, name) in bots {
        if name.is_empty() {
            continue;
        }
        let needle = format!("@{}", name.to_lowercase());
        if let Some(at) = lowered.find(&needle) {
            best.push((at, id.clone()));
        }
    }
    best.sort_by_key(|(at, _)| *at);
    for (_, id) in best {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// Who takes a message in a bot's chat next.
pub fn next_step(
    text: &str,
    from: &str,
    chat_bot: &str,
    bots: &[(String, String)],
    hop: u64,
    asked_by_chat_bot: bool,
) -> Value {
    let named: Vec<String> = named_bots(&addressable(text), bots).into_iter().filter(|id| id != from).collect();
    let to: Vec<String> = named.iter().filter(|id| id.as_str() != chat_bot).cloned().collect();
    let chat_bot_named = named.iter().any(|id| id == chat_bot);
    if from == "user" {
        return json!({"to": to, "chatBot": to.is_empty() || chat_bot_named, "paused": false});
    }
    let chat = from != chat_bot && (chat_bot_named || (named.is_empty() && asked_by_chat_bot));
    if to.is_empty() && !chat {
        return json!({"to": [], "chatBot": false, "paused": false});
    }
    if hop >= HOPS_MAX {
        return json!({"to": [], "chatBot": false, "paused": true});
    }
    json!({"to": to, "chatBot": chat, "paused": false})
}

/// A message's words on one line, cut at `max`.
pub fn words_of(parts: &[Value], max: usize) -> String {
    let text = parts
        .iter()
        .filter(|part| part["type"].as_str() == Some("text"))
        .filter_map(|part| part["text"].as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let squeezed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    crate::bdots_agent_input::clip(&squeezed, max)
}

/// Who said a message in a bot's chat.
pub fn speaker(role: &str, from: Option<&str>, chat_bot: &str) -> String {
    if role == "user" {
        return from.filter(|name| !name.is_empty()).unwrap_or("The user").to_owned();
    }
    from.filter(|name| !name.is_empty()).unwrap_or(chat_bot).to_owned()
}

/// The bots still to go before the cap.
pub fn room_left(bots_since_user: u64) -> u64 {
    HOPS_MAX.saturating_sub(bots_since_user).max(1)
}

/// How many bot messages since the user's last, and whether AppuBot already said it stopped.
pub fn since_user(messages: &[Value]) -> (u64, bool) {
    let mut bots = 0;
    let mut paused = false;
    for message in messages.iter().rev() {
        if message["role"].as_str() == Some("user") {
            break;
        }
        let parts = message["parts"].as_array().map_or(&[][..], Vec::as_slice);
        if parts
            .iter()
            .any(|part| part["type"].as_str() == Some("system") && part["text"].as_str() == Some(PAUSED_NOTE))
        {
            paused = true;
        }
        let status = message["status"].as_str().unwrap_or("");
        let real = parts.iter().any(|part| !matches!(part["type"].as_str(), Some("system" | "question")));
        if message["role"].as_str() == Some("agent") && (status == "streaming" || real) {
            bots += 1;
        }
    }
    (bots, paused)
}

/// Whether the chat's own bot carries on now (nothing it waits on is still on its way).
pub fn may_carry_on(hop: Option<u64>, waiting: usize) -> bool {
    hop.is_some() && waiting == 0
}

/// The lines the chat's own bot is told about what it missed; none when another bot answered nothing.
pub fn context_lines(messages: &[Value], bot_name: &str) -> Vec<String> {
    let mut unseen: Vec<&Value> = Vec::new();
    for message in messages.iter().rev() {
        let role = message["role"].as_str().unwrap_or("");
        let from = message["from"].is_object();
        let parts = message["parts"].as_array().map_or(&[][..], Vec::as_slice);
        let only_notes = parts.iter().all(|part| matches!(part["type"].as_str(), Some("system" | "question")));
        if role == "agent" && !from && only_notes {
            continue;
        }
        if role == "agent" && !from {
            break;
        }
        if role == "agent" && message["status"].as_str() == Some("streaming") {
            continue;
        }
        unseen.push(message);
    }
    unseen.reverse();
    if !unseen.iter().any(|message| message["role"].as_str() == Some("agent") && message["from"].is_object()) {
        return Vec::new();
    }
    let start = unseen.len().saturating_sub(HANDOFF_RECENT);
    unseen[start..]
        .iter()
        .filter_map(|message| {
            let parts = message["parts"].as_array().map_or(&[][..], Vec::as_slice);
            let words = words_of(parts, CONTEXT_WORDS_MAX);
            if words.is_empty() {
                return None;
            }
            let name = message["from"]["name"].as_str();
            Some(format!("- {}: {words}", speaker(message["role"].as_str().unwrap_or(""), name, bot_name)))
        })
        .collect()
}

/// Whether a status ends a chain of hand-offs (the user stopped it).
pub fn ends_chain(turn_status: &str) -> bool {
    turn_status == "cancelled"
}

/// A hand-off row for the card.
pub fn handoff_row(from: &str, to: &str, hop: u64, paused: bool) -> Value {
    json!({"from": from, "to": to, "hop": hop, "paused": paused, "label": format!("{from} → {to}")})
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(hops: u64, bots: usize, paused: bool) -> Vec<(&'static str, String)> {
    vec![
        ("hops", count_label(usize::try_from(hops).unwrap_or(usize::MAX))),
        ("bots", count_label(bots)),
        ("max", count_label(HOPS_MAX as usize)),
        ("state", if paused { "paused" } else { "passing" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bots() -> Vec<(String, String)> {
        vec![
            ("b1".to_owned(), "Ledger".to_owned()),
            ("b2".to_owned(), "Ada".to_owned()),
            ("b0".to_owned(), "Mochi".to_owned()),
        ]
    }

    #[test]
    fn addresses() {
        assert_eq!(HOPS_MAX, 6);
        assert_eq!(HANDOFF_RECENT, 8);
        assert_eq!(LOOK_BACK, 30);
        assert_eq!(WORDS_MAX, 300);
        assert!(PAUSED_NOTE.contains("6 times"));
        assert!(is_chat_source("desktop"));
        assert!(is_chat_source("mobile"));
        assert!(!is_chat_source("group"));
        assert_eq!(addressable("hi `@Ada` there"), "hi   there\n");
        assert_eq!(addressable("```\n@Ada\n```\n@Ledger").trim(), "@Ledger");
        assert_eq!(addressable("> @Ada quoted").trim(), "");
        assert_eq!(addressable("see youtube.com/@Ada").trim(), "");
        assert_eq!(addressable("@ada@mastodon.social hi").trim(), "hi");
        assert_eq!(addressable("@everyone hello").trim(), "hello");
        assert_eq!(addressable("@ALL hello").trim(), "hello");
    }

    #[test]
    fn naming() {
        assert_eq!(named_bots("@Ledger check this", &bots()), ["b1"]);
        assert_eq!(named_bots("@ledger and @ada", &bots()), ["b1", "b2"]);
        assert_eq!(named_bots("no names", &bots()), Vec::<String>::new());
        assert_eq!(named_bots("@Ledger @Ledger", &bots()), ["b1"]);
        assert_eq!(named_bots("@Ada first, @Ledger later", &bots()), ["b2", "b1"]);
    }

    #[test]
    fn steps() {
        let step = next_step("@Ledger check this", "user", "b0", &bots(), 0, false);
        assert_eq!(step["to"][0], "b1");
        assert_eq!(step["chatBot"], false);
        let alone = next_step("just talking", "user", "b0", &bots(), 0, false);
        assert_eq!(alone["chatBot"], true);
        let both = next_step("@Ledger @Mochi", "user", "b0", &bots(), 0, false);
        assert_eq!(both["chatBot"], true);
        assert_eq!(both["to"][0], "b1");
        let reply = next_step("@Ada take it", "b1", "b0", &bots(), 2, false);
        assert_eq!(reply["to"][0], "b2");
        let back = next_step("nothing named", "b1", "b0", &bots(), 2, true);
        assert_eq!(back["chatBot"], true);
        let none = next_step("nothing named", "b1", "b0", &bots(), 2, false);
        assert_eq!(none["chatBot"], false);
        assert_eq!(none["paused"], false);
        let capped = next_step("@Ada now", "b1", "b0", &bots(), HOPS_MAX, false);
        assert_eq!(capped["paused"], true);
        assert_eq!(capped["to"].as_array().map(Vec::len), Some(0));
        let self_named = next_step("@Ledger hi", "b1", "b0", &bots(), 1, false);
        assert_eq!(self_named["to"].as_array().map(Vec::len), Some(0));
    }

    #[test]
    fn words_and_speakers() {
        let parts = vec![json!({"type":"text","text":"  hello   world "}), json!({"type":"tool","text":"x"})];
        assert_eq!(words_of(&parts, 100), "hello world");
        assert_eq!(words_of(&parts, 5).chars().count(), 5);
        assert_eq!(words_of(&[], 10), "");
        assert_eq!(speaker("user", None, "Mochi"), "The user");
        assert_eq!(speaker("user", Some("Ann"), "Mochi"), "Ann");
        assert_eq!(speaker("agent", None, "Mochi"), "Mochi");
        assert_eq!(speaker("agent", Some("Ledger"), "Mochi"), "Ledger");
        assert_eq!(room_left(0), 6);
        assert_eq!(room_left(5), 1);
        assert_eq!(room_left(9), 1);
        assert!(may_carry_on(Some(2), 0));
        assert!(!may_carry_on(None, 0));
        assert!(!may_carry_on(Some(2), 1));
        assert!(ends_chain("cancelled"));
        assert!(!ends_chain("complete"));
    }

    #[test]
    fn counting() {
        let messages = vec![
            json!({"role":"user","parts":[{"type":"text","text":"hi"}]}),
            json!({"role":"agent","parts":[{"type":"text","text":"a"}],"status":"complete"}),
            json!({"role":"agent","parts":[{"type":"text","text":"b"}],"status":"streaming"}),
            json!({"role":"agent","parts":[{"type":"text","text":"c"}],"from":{"name":"Ledger"},"status":"complete"}),
        ];
        assert_eq!(since_user(&messages), (3, false));
        assert_eq!(since_user(&[]), (0, false));
        let paused = vec![
            json!({"role":"user","parts":[]}),
            json!({"role":"agent","parts":[{"type":"system","text":PAUSED_NOTE}]}),
        ];
        assert_eq!(since_user(&paused), (0, true));
        let lines = context_lines(&messages, "Mochi");
        assert_eq!(lines.len(), 2);
        assert!(lines[1].contains("Ledger"));
        assert!(context_lines(&[json!({"role":"agent","parts":[]})], "Mochi").is_empty());
        let row = handoff_row("Mochi", "Ledger", 2, false);
        assert_eq!(row["label"], "Mochi → Ledger");
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 3, false).len(), 4);
    }
}
