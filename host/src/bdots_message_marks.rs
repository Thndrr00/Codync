#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/unread.ts`, `lib/seen.ts`, `lib/pins.ts` and `lib/reactions.ts`
//! (Apache 2.0): the marks over a conversation's channels, DMs and messages.
//!
//! A channel that looks unread (the pill, its name in full ink): something new I haven't muted. The number on the tab's
//! title and the phone's icon: unread DM messages (people and agents, but not the agents my lists leave out) plus mentions
//! of me in channels (muted ones too); a count as a badge shows it ("99+"), and a title with the total in front, only
//! ever taking off the prefix it put on last time. The Threads entry's marks: threads I follow with something unread, and
//! threads that wait on me. "Seen" in a DM between people: my latest message, once the other person has read it and
//! nothing of theirs came after; a read event folded into the DM's reads, the later one winning. The pins a conversation's
//! pinned bar shows: in a thread, its root and its replies; in the main timeline, all of the channel's. A message's
//! reactions with mine given or taken back, as the server will answer, and what they add up to.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// The most unread messages a channel's row counts.
pub const MAX_CHANNEL_UNREAD: i64 = 100;

/// Past this a count shows as "99+".
pub const BADGE_MAX: i64 = 99;

/// A channel, as its marks read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelMark {
    pub is_member: bool,
    pub unread_count: i64,
    pub mention_count: i64,
    pub muted: bool,
}

/// A DM, as the total and the lists read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dm {
    pub unread: i64,
    /// `person` or `agent`.
    pub with_kind: String,
    pub with_id: String,
    /// It holds something: one its agent wrote me, or a teammate's private agent that answered.
    pub holds_messages: bool,
}

/// Where one person got in a DM.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read {
    pub user_id: String,
    /// Milliseconds.
    pub last_read_at: i64,
}

/// The Threads entry's marks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreadMarks {
    pub count: i64,
    pub waiting: i64,
}

/// A pinned message, and the thread it was pinned in when it has one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pin {
    pub thread_id: Option<String>,
    pub message_id: String,
}

/// A message's reaction, with who gave it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reaction {
    pub reaction: String,
    pub count: i64,
    pub user_ids: Vec<String>,
    pub agent_ids: Vec<String>,
}

/// A message, as "seen" reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub id: String,
    /// Milliseconds.
    pub created_at: i64,
    /// `person` or `agent`.
    pub author: String,
    pub author_id: Option<String>,
    /// Still to be sent.
    pub local: bool,
}

/// A title with the total in front, and the prefix that went in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Titled {
    pub title: String,
    pub prefix: String,
}

/// A channel looks unread (the pill, its name in full ink): something new I haven't muted.
pub fn looks_unread(channel: &ChannelMark) -> bool {
    channel.is_member && !channel.muted && channel.unread_count > 0
}

/// Whether a DM's row is one my lists leave out: one of `hidden_agents` holding nothing.
pub fn dm_hidden(dm: &Dm, hidden_agents: &[String]) -> bool {
    dm.with_kind == "agent" && hidden_agents.iter().any(|id| *id == dm.with_id) && !dm.holds_messages && dm.unread <= 0
}

/// The unread DM messages the total counts: people and agents, but not the rows my lists leave out.
pub fn dms_total(dms: &[Dm], hidden_agents: &[String]) -> i64 {
    dms.iter().filter(|dm| !dm_hidden(dm, hidden_agents)).map(|dm| dm.unread.max(0)).sum()
}

/// The mentions of me the total counts: every channel I'm in, muted ones too, like their mark.
pub fn mentions_total(channels: &[ChannelMark]) -> i64 {
    channels.iter().filter(|channel| channel.is_member).map(|channel| channel.mention_count.max(0)).sum()
}

/// What the numbered marks add up to.
pub fn unread_total(channels: &[ChannelMark], dms: &[Dm], hidden_agents: &[String]) -> i64 {
    dms_total(dms, hidden_agents) + mentions_total(channels)
}

/// A count as a badge shows it: "99+" past 99.
pub fn badge_count(n: i64) -> String {
    if n > BADGE_MAX { format!("{BADGE_MAX}+") } else { n.to_string() }
}

/// A title without the "(3) " a count put on it, when it has one: only one of that shape counts as its own.
pub fn strip_counted(title: &str) -> Option<&str> {
    let rest = title.strip_prefix('(')?;
    let digits = rest.find(|ch: char| !ch.is_ascii_digit()).unwrap_or(rest.len());
    if digits == 0 {
        return None;
    }
    let rest = rest.get(digits..)?;
    let rest = rest.strip_prefix('+').unwrap_or(rest);
    rest.strip_prefix(") ")
}

/// A title with the total in front, "(3) agentes.chat" (99+ past 99). `mine` is the prefix this put on last time: only
/// that comes off, so a title that arrives with its own count keeps it, untouched.
pub fn titled_with_unread(title: &str, total: i64, mine: &str) -> Titled {
    let bare =
        if !mine.is_empty() && title.starts_with(mine) { title.get(mine.len()..).unwrap_or(title) } else { title };
    if strip_counted(bare).is_some() {
        return Titled { title: bare.to_owned(), prefix: String::new() };
    }
    let prefix = if total > 0 { format!("({}) ", badge_count(total)) } else { String::new() };
    Titled { title: format!("{prefix}{bare}"), prefix }
}

/// A number the server sends as one, a whole or not; 0 when it sends none.
fn number_of(value: Option<&Value>) -> i64 {
    value.and_then(Value::as_f64).map(|number| number.round() as i64).unwrap_or(0)
}

/// The Threads entry's marks: threads I follow with something unread, and threads that wait on me.
pub fn unread_threads_of(body: Option<&Value>) -> ThreadMarks {
    ThreadMarks {
        count: number_of(body.and_then(|body| body.get("count"))),
        waiting: number_of(body.and_then(|body| body.get("waiting"))),
    }
}

/// When the other people last read the DM (ms): the latest of their reads; 0 when none of them did.
pub fn read_at_of(reads: &[Read], me_id: &str) -> i64 {
    reads.iter().filter(|read| read.user_id != me_id).map(|read| read.last_read_at).max().unwrap_or(0).max(0)
}

/// "Seen" in a DM between people: my latest message, once the other person has read it and nothing of theirs came
/// after. None when there is none.
pub fn seen_message_id(messages: &[Line], me_id: &str, reads: &[Read]) -> Option<String> {
    let read_at = read_at_of(reads, me_id);
    if read_at == 0 {
        return None;
    }
    let last = messages.last()?;
    if last.local || last.author != "person" || last.author_id.as_deref() != Some(me_id) {
        return None;
    }
    (last.created_at <= read_at).then(|| last.id.clone())
}

/// A `channel.read` event folded into the DM's reads: the later read wins, the others stay.
pub fn with_read(reads: &[Read], read: &Read) -> Vec<Read> {
    if reads.iter().any(|known| known.user_id == read.user_id && known.last_read_at >= read.last_read_at) {
        return reads.to_vec();
    }
    let mut out: Vec<Read> = reads.iter().filter(|known| known.user_id != read.user_id).cloned().collect();
    out.push(read.clone());
    out
}

/// Whether a pin belongs in a thread's bar: pinned in it, or its root pinned itself.
pub fn is_thread_pin(pin: &Pin, thread_id: &str) -> bool {
    pin.thread_id.as_deref() == Some(thread_id) || pin.message_id == thread_id
}

/// The pins a conversation's pinned bar shows: in a thread, its root and its replies; in the main timeline, all of the
/// channel's, in the order given (the server's: the latest pin first).
pub fn pins_in(pins: &[Pin], thread_id: Option<&str>) -> Vec<Pin> {
    match thread_id {
        Some(thread_id) => pins.iter().filter(|pin| is_thread_pin(pin, thread_id)).cloned().collect(),
        None => pins.to_vec(),
    }
}

/// Whether I gave this reaction.
pub fn has_reacted(reaction: &Reaction, me_id: &str) -> bool {
    reaction.user_ids.iter().any(|id| id == me_id)
}

/// What a message's reactions add up to.
pub fn reaction_total(reactions: &[Reaction]) -> i64 {
    reactions.iter().map(|reaction| reaction.count).sum()
}

/// A message's reactions with mine given or taken back, as the server will answer: what shows before it does.
pub fn set_my_reaction(reactions: &[Reaction], reaction: &str, me_id: &str, on: bool) -> Vec<Reaction> {
    let hit = reactions.iter().find(|known| known.reaction == reaction);
    if hit.is_some_and(|hit| has_reacted(hit, me_id)) == on {
        return reactions.to_vec();
    }
    let Some(hit) = hit else {
        let mut out = reactions.to_vec();
        out.push(Reaction {
            reaction: reaction.to_owned(),
            count: 1,
            user_ids: vec![me_id.to_owned()],
            agent_ids: Vec::new(),
        });
        return out;
    };
    let mut next = hit.clone();
    if on {
        next.user_ids.push(me_id.to_owned());
        next.count += 1;
    } else {
        next.user_ids.retain(|id| id != me_id);
        next.count = (next.count - 1).max(0);
    }
    if next.count == 0 && next.agent_ids.is_empty() {
        return reactions.iter().filter(|known| known.reaction != reaction).cloned().collect();
    }
    reactions.iter().map(|known| if known.reaction == reaction { next.clone() } else { known.clone() }).collect()
}

/// The state the card reads.
pub fn view() -> Value {
    let channels = vec![
        ChannelMark { is_member: true, unread_count: 3, mention_count: 2, muted: false },
        ChannelMark { is_member: true, unread_count: 5, mention_count: 1, muted: true },
        ChannelMark { is_member: false, unread_count: 9, mention_count: 4, muted: false },
    ];
    let dms = vec![
        Dm { unread: 4, with_kind: "person".to_owned(), with_id: "u2".to_owned(), holds_messages: true },
        Dm { unread: 0, with_kind: "agent".to_owned(), with_id: "a1".to_owned(), holds_messages: false },
        Dm { unread: 1, with_kind: "agent".to_owned(), with_id: "a1".to_owned(), holds_messages: true },
    ];
    let hidden = vec!["a1".to_owned()];
    let reads = vec![
        Read { user_id: "u1".to_owned(), last_read_at: 100 },
        Read { user_id: "u2".to_owned(), last_read_at: 200 },
    ];
    let seen = seen_message_id(
        &[Line {
            id: "m1".to_owned(),
            created_at: 150,
            author: "person".to_owned(),
            author_id: Some("u1".to_owned()),
            local: false,
        }],
        "u1",
        &reads,
    );
    let pins = vec![
        Pin { thread_id: Some("t1".to_owned()), message_id: "m2".to_owned() },
        Pin { thread_id: None, message_id: "t1".to_owned() },
        Pin { thread_id: Some("t2".to_owned()), message_id: "m3".to_owned() },
    ];
    let reactions = vec![
        Reaction { reaction: "👍".to_owned(), count: 1, user_ids: vec!["u2".to_owned()], agent_ids: Vec::new() },
        Reaction {
            reaction: "🎉".to_owned(),
            count: 1,
            user_ids: vec!["u1".to_owned()],
            agent_ids: vec!["a1".to_owned()],
        },
    ];
    let given = set_my_reaction(&reactions, "👍", "u1", true);
    let taken = set_my_reaction(&reactions, "🎉", "u1", false);
    let titled = titled_with_unread("agentes.chat", unread_total(&channels, &dms, &hidden), "");
    let again = titled_with_unread(&titled.title, unread_total(&channels, &dms, &hidden), &titled.prefix);
    let own = titled_with_unread("(3) inbox", 8, "(8) ");
    json!({
        "headline": format!("{} unread · {} marks", unread_total(&channels, &dms, &hidden), channels.len() + dms.len()),
        "tone": "accent",
        "icon": "bell.badge",
        "limits": { "channelUnread": MAX_CHANNEL_UNREAD, "badgeMax": BADGE_MAX },
        "totals": {
            "dms": dms_total(&dms, &hidden),
            "mentions": mentions_total(&channels),
            "all": unread_total(&channels, &dms, &hidden),
            "badge": badge_count(unread_total(&channels, &dms, &hidden)),
            "big": badge_count(BADGE_MAX + 51),
        },
        "looks": channels.iter().map(looks_unread).collect::<Vec<_>>(),
        "hidden": dms.iter().map(|dm| dm_hidden(dm, &hidden)).collect::<Vec<_>>(),
        "threads": unread_threads_of(Some(&json!({ "count": 4, "waiting": 2 }))),
        "seen": { "id": seen, "readAt": read_at_of(&reads, "u1") },
        "reads": with_read(&reads, &Read { user_id: "u2".to_owned(), last_read_at: 300 })
            .iter()
            .map(|read| json!({ "user": read.user_id, "at": read.last_read_at }))
            .collect::<Vec<_>>(),
        "pins": {
            "thread": pins_in(&pins, Some("t1")).iter().map(|pin| pin.message_id.clone()).collect::<Vec<_>>(),
            "all": pins_in(&pins, None).len(),
        },
        "reactions": {
            "total": reaction_total(&reactions),
            "given": given.iter().map(|reaction| json!({ "reaction": reaction.reaction, "count": reaction.count, "mine": has_reacted(reaction, "u1") })).collect::<Vec<_>>(),
            "taken": taken.iter().map(|reaction| json!({ "reaction": reaction.reaction, "count": reaction.count })).collect::<Vec<_>>(),
        },
        "titles": {
            "first": titled.title,
            "prefix": titled.prefix,
            "again": again.title,
            "own": own.title,
            "ownPrefix": own.prefix,
        },
        "line": format!("{} · {}", unread_total(&channels, &dms, &hidden), seen.unwrap_or_default()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(is_member: bool, unread: i64, mentions: i64, muted: bool) -> ChannelMark {
        ChannelMark { is_member, unread_count: unread, mention_count: mentions, muted }
    }

    fn dm(unread: i64, kind: &str, id: &str, holds: bool) -> Dm {
        Dm { unread, with_kind: kind.to_owned(), with_id: id.to_owned(), holds_messages: holds }
    }

    fn read(user_id: &str, at: i64) -> Read {
        Read { user_id: user_id.to_owned(), last_read_at: at }
    }

    fn line(id: &str, at: i64, author: &str, author_id: Option<&str>, local: bool) -> Line {
        Line {
            id: id.to_owned(),
            created_at: at,
            author: author.to_owned(),
            author_id: author_id.map(str::to_owned),
            local,
        }
    }

    #[test]
    fn the_unread_marks() {
        // a channel that looks unread: a member, not muted, with something new
        assert!(looks_unread(&channel(true, 3, 0, false)));
        assert!(!looks_unread(&channel(true, 0, 0, false)));
        assert!(!looks_unread(&channel(true, 3, 0, true)));
        assert!(!looks_unread(&channel(false, 3, 0, false)));
        // the total: unread DMs (not the rows left out) plus mentions (muted ones too)
        let channels = vec![channel(true, 3, 2, false), channel(true, 5, 1, true), channel(false, 9, 4, false)];
        let dms = vec![dm(4, "person", "u2", true), dm(2, "agent", "a1", false), dm(1, "agent", "a1", true)];
        let hidden = vec!["a1".to_owned()];
        assert_eq!(dms_total(&dms, &hidden), 5);
        assert_eq!(mentions_total(&channels), 3);
        assert_eq!(unread_total(&channels, &dms, &hidden), 8);
        assert_eq!(dms_total(&[dm(-3, "person", "u2", true)], &[]), 0);
        assert!(!dm_hidden(&dms[0], &hidden));
        assert!(dm_hidden(&dm(0, "agent", "a1", false), &hidden));
        assert!(!dm_hidden(&dm(7, "agent", "a1", false), &hidden));
        // a count as a badge shows it
        assert_eq!(badge_count(0), "0");
        assert_eq!(badge_count(99), "99");
        assert_eq!(badge_count(100), "99+");
        // a title with the total in front, only taking off what it put on
        assert_eq!(strip_counted("(3) agentes.chat"), Some("agentes.chat"));
        assert_eq!(strip_counted("(3+) x"), Some("x"));
        assert_eq!(strip_counted("() x"), None);
        assert_eq!(strip_counted("(3)x"), None);
        assert_eq!(strip_counted("agentes.chat"), None);
        let titled = titled_with_unread("agentes.chat", 3, "");
        assert_eq!(titled.title, "(3) agentes.chat");
        assert_eq!(titled.prefix, "(3) ");
        let again = titled_with_unread(&titled.title, 3, &titled.prefix);
        assert_eq!(again.title, "(3) agentes.chat");
        assert_eq!(titled_with_unread("agentes.chat", 0, "").title, "agentes.chat");
        let own = titled_with_unread("(5) inbox", 8, "(8) ");
        assert_eq!(own.title, "(5) inbox");
        assert_eq!(own.prefix, "");
        // the Threads entry's marks
        assert_eq!(unread_threads_of(Some(&json!({ "count": 4, "waiting": 2 }))), ThreadMarks { count: 4, waiting: 2 });
        assert_eq!(unread_threads_of(None), ThreadMarks::default());
        assert_eq!(unread_threads_of(Some(&json!({ "count": 4.0 }))).count, 4);
    }

    #[test]
    fn the_seen_and_the_reads() {
        // when the others last read, and "seen" for my latest message
        let reads = vec![read("u1", 100), read("u2", 200)];
        assert_eq!(read_at_of(&reads, "u1"), 200);
        assert_eq!(read_at_of(&reads, "u3"), 200);
        assert_eq!(read_at_of(&[], "u1"), 0);
        let mine = vec![line("m1", 150, "person", Some("u1"), false)];
        assert_eq!(seen_message_id(&mine, "u1", &reads).as_deref(), Some("m1"));
        assert_eq!(seen_message_id(&[line("m2", 250, "person", Some("u1"), false)], "u1", &reads), None);
        assert_eq!(seen_message_id(&[line("m3", 150, "person", Some("u2"), false)], "u1", &reads), None);
        assert_eq!(seen_message_id(&[line("m4", 150, "person", Some("u1"), true)], "u1", &reads), None);
        assert_eq!(seen_message_id(&[line("m5", 150, "agent", Some("u1"), false)], "u1", &reads), None);
        assert_eq!(seen_message_id(&[], "u1", &reads), None);
        assert_eq!(seen_message_id(&mine, "u1", &[]), None);
        // a read event folded into the reads: the later one wins
        let folded = with_read(&reads, &read("u2", 300));
        assert_eq!(folded, [read("u1", 100), read("u2", 300)]);
        assert_eq!(with_read(&reads, &read("u2", 150)), reads);
        assert_eq!(with_read(&reads, &read("u3", 50)), [read("u1", 100), read("u2", 200), read("u3", 50)]);
        assert_eq!(with_read(&[], &read("u1", 10)), [read("u1", 10)]);
    }

    #[test]
    fn the_pins_and_the_reactions() {
        // the pinned bar of a thread, and all of the channel's
        let pins = vec![
            Pin { thread_id: Some("t1".to_owned()), message_id: "m2".to_owned() },
            Pin { thread_id: None, message_id: "t1".to_owned() },
            Pin { thread_id: Some("t2".to_owned()), message_id: "m3".to_owned() },
        ];
        assert_eq!(
            pins_in(&pins, Some("t1")).iter().map(|pin| pin.message_id.as_str()).collect::<Vec<_>>(),
            ["m2", "t1"]
        );
        assert_eq!(pins_in(&pins, Some("t9")).len(), 0);
        assert_eq!(pins_in(&pins, None).len(), 3);
        assert!(is_thread_pin(&pins[0], "t1"));
        assert!(is_thread_pin(&pins[1], "t1"));
        assert!(!is_thread_pin(&pins[2], "t1"));
        // a reaction given and taken back, as the server will answer
        let reactions = vec![
            Reaction { reaction: "👍".to_owned(), count: 1, user_ids: vec!["u2".to_owned()], agent_ids: Vec::new() },
            Reaction {
                reaction: "🎉".to_owned(),
                count: 1,
                user_ids: vec!["u1".to_owned()],
                agent_ids: vec!["a1".to_owned()],
            },
        ];
        assert_eq!(reaction_total(&reactions), 2);
        let given = set_my_reaction(&reactions, "👍", "u1", true);
        assert_eq!(given[0].count, 2);
        assert_eq!(given[0].user_ids, ["u2", "u1"]);
        assert!(has_reacted(&given[0], "u1"));
        assert_eq!(set_my_reaction(&given, "👍", "u1", true), given);
        let taken = set_my_reaction(&given, "👍", "u1", false);
        assert_eq!(taken[0].count, 1);
        assert_eq!(taken[0].user_ids, ["u2"]);
        let fresh = set_my_reaction(&reactions, "🔥", "u1", true);
        assert_eq!(fresh.len(), 3);
        assert_eq!(
            fresh[2],
            Reaction { reaction: "🔥".to_owned(), count: 1, user_ids: vec!["u1".to_owned()], agent_ids: vec![] }
        );
        let noop = set_my_reaction(&reactions, "🔥", "u1", false);
        assert_eq!(noop, reactions);
        let gone = set_my_reaction(&reactions, "🎉", "u1", false);
        assert_eq!(gone.iter().find(|reaction| reaction.reaction == "🎉").map(|reaction| reaction.count), Some(0));
        let plain =
            vec![Reaction {
                reaction: "❤️".to_owned(), count: 1, user_ids: vec!["u1".to_owned()], agent_ids: vec![]
            }];
        assert!(set_my_reaction(&plain, "❤️", "u1", false).is_empty());
        let kept = set_my_reaction(&reactions, "🎉", "u2", false);
        assert_eq!(kept, reactions);
        let with_agent = set_my_reaction(&[reactions[1].clone()], "🎉", "u1", false);
        assert_eq!(with_agent[0].count, 0);
        assert_eq!(with_agent[0].agent_ids, ["a1"]);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["channelUnread"], 100);
        assert_eq!(state["limits"]["badgeMax"], 99);
        assert_eq!(state["totals"]["dms"], 5);
        assert_eq!(state["totals"]["mentions"], 3);
        assert_eq!(state["totals"]["all"], 8);
        assert_eq!(state["totals"]["badge"], "8");
        assert_eq!(state["totals"]["big"], "99+");
        assert_eq!(state["looks"], json!([true, false, false]));
        assert_eq!(state["hidden"], json!([false, true, false]));
        assert_eq!(state["threads"], json!({ "count": 4, "waiting": 2 }));
        assert_eq!(state["seen"]["id"], "m1");
        assert_eq!(state["seen"]["readAt"], 200);
        assert_eq!(state["reads"], json!([{ "user": "u1", "at": 100 }, { "user": "u2", "at": 300 }]));
        assert_eq!(state["pins"]["thread"], json!(["m2", "t1"]));
        assert_eq!(state["pins"]["all"], 3);
        assert_eq!(state["reactions"]["total"], 2);
        assert_eq!(state["reactions"]["given"][0], json!({ "reaction": "👍", "count": 2, "mine": true }));
        assert_eq!(state["reactions"]["taken"][0], json!({ "reaction": "👍", "count": 1 }));
        assert_eq!(state["reactions"]["taken"][1]["count"], 0);
        assert_eq!(state["titles"]["first"], "(8) agentes.chat");
        assert_eq!(state["titles"]["again"], "(8) agentes.chat");
        assert_eq!(state["titles"]["own"], "(3) inbox");
        assert_eq!(state["titles"]["ownPrefix"], "");
        assert_eq!(state["line"], "8 · m1");
    }
}
