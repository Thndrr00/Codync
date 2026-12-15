#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/recents.ts` and `lib/recent.ts` (Apache 2.0): where I was lately.
//!
//! Where a place I was opens (a thread, a task, a file, a code session, a DM with an agent or a person, or a channel), its
//! name (its title, `#channel`, or who a DM is with), what kind of place it is and where it lives, whether I wrote or read
//! there, and who its face shows; one visit to a place and when it was; "you were at…", told once (the newest place on any
//! device, unless the app opened on it or this device told that visit), the visits a device told and the stored list once
//! one was told; the conversations to load as soon as the app opens (unread first, then the latest activity); where a DM
//! sorts and how long an empty one stays; the sidebar's DMs (latest activity first, the rows my lists leave out left out);
//! and the list of people and agents with the right hand on top.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// How long a DM nobody wrote in stays in the sidebar.
pub const EMPTY_DM_SHOWN_MS: i64 = 24 * 3_600_000;

/// How many told visits a device keeps.
pub const TOLD_MAX: usize = 20;

/// A person or an agent: who a DM is with, or who wrote a place's last line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
    /// `person` or `agent`.
    pub kind: String,
    pub id: String,
    pub name: String,
}

/// A place's last line, as its face reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Last {
    pub author: Person,
    /// I wrote it.
    pub mine: bool,
}

/// A place I was.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// `thread`, `task`, `file`, `code`, `dm`, `channel` or another.
    pub kind: String,
    pub title: Option<String>,
    pub channel_id: String,
    pub thread_id: Option<String>,
    pub issue_number: Option<i64>,
    pub artifact_id: Option<String>,
    pub code_session_id: Option<String>,
    pub with: Option<Person>,
    pub channel_name: Option<String>,
    /// `wrote` or `read`.
    pub did: String,
    /// Milliseconds.
    pub at: i64,
    pub last_message: Option<Last>,
}

/// Where a place opens: the route, and the one id it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub to: &'static str,
    pub param: (&'static str, String),
}

/// A channel, as the conversations to load and the DM rows read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentChannel {
    pub id: String,
    pub is_member: bool,
    pub muted: bool,
    pub unread_count: i64,
    pub last_message_at: Option<i64>,
}

/// A DM, as its row and its list read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dm {
    /// `person` or `agent`.
    pub with_kind: String,
    pub with_id: String,
    pub unread: i64,
    pub last_message_at: Option<i64>,
    pub opened_at: Option<i64>,
}

/// Someone the DM list shows: a person or an agent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    /// `person` or `agent`.
    pub kind: String,
    pub id: String,
    pub name: String,
}

/// Where a place I was opens on the web.
pub fn recent_target(place: &Place) -> Target {
    let route = |to: &'static str, param: &'static str, value: &str| Target { to, param: (param, value.to_owned()) };
    if place.kind == "thread" {
        if let Some(thread_id) = &place.thread_id {
            return route("/org/$orgId/threads/$threadId", "threadId", thread_id);
        }
    }
    if place.kind == "task" {
        if let Some(number) = place.issue_number {
            return route("/org/$orgId/issues/$number", "number", &number.to_string());
        }
    }
    if place.kind == "file" {
        if let Some(artifact_id) = &place.artifact_id {
            return route("/org/$orgId/drive/$fileId", "fileId", artifact_id);
        }
    }
    if place.kind == "code" {
        if let Some(session_id) = &place.code_session_id {
            return route("/org/$orgId/code/$sessionId", "sessionId", session_id);
        }
    }
    if place.kind == "dm" {
        if let Some(partner) = &place.with {
            if partner.kind == "agent" {
                return route("/org/$orgId/dm/agent/$agentId", "agentId", &partner.id);
            }
            if partner.kind == "person" {
                return route("/org/$orgId/dm/person/$userId", "userId", &partner.id);
            }
        }
    }
    route("/org/$orgId/c/$channelId", "channelId", &place.channel_id)
}

/// A place's route with the org and its one id filled in.
pub fn target_path(target: &Target, org_id: &str) -> String {
    target.to.replace("$orgId", org_id).replace(&format!("${}", target.param.0), &target.param.1)
}

/// A place's name: its title, `#channel`, or who a DM is with.
pub fn recent_name(place: &Place) -> String {
    if place.kind == "channel" {
        return format!("#{}", place.title.clone().unwrap_or_default());
    }
    place.title.clone().or_else(|| place.with.as_ref().map(|with| with.name.clone())).unwrap_or_default()
}

/// What kind of place it is and where it lives: the key of its words, and the name they name.
pub fn recent_where_key(place: &Place) -> (String, Option<String>) {
    if place.kind != "thread" {
        return (format!("recents.where.{}", place.kind), None);
    }
    if let Some(channel_name) = &place.channel_name {
        return ("recents.where.thread".to_owned(), Some(channel_name.clone()));
    }
    match &place.with {
        Some(with) => ("recents.where.threadDm".to_owned(), Some(with.name.clone())),
        None => ("recents.where.dm".to_owned(), None),
    }
}

/// Whether I wrote there or read.
pub fn recent_did_key(place: &Place) -> &'static str {
    if place.did == "wrote" { "recents.wrote" } else { "recents.read" }
}

/// Who a place's face shows: the DM's other one, else whoever else wrote there last.
pub fn recent_face(place: &Place) -> Option<Person> {
    if let Some(with) = &place.with {
        return Some(with.clone());
    }
    let last = place.last_message.as_ref()?;
    if last.mine || last.author.kind == "app" || last.author.id.is_empty() {
        return None;
    }
    Some(last.author.clone())
}

/// One visit to a place: its conversation, its thread and when I was last there.
pub fn visit_key(place: &Place) -> String {
    format!("{}:{}@{}", place.channel_id, place.thread_id.clone().unwrap_or_default(), place.at)
}

/// "You were at…", once, when the app opens somewhere other than the home: my newest place on any device, unless the app
/// opened on it or this device already told that visit.
pub fn were_at(places: &[Place], opened_on: &dyn Fn(&Place) -> bool, told: &[String]) -> Option<Place> {
    let place = places.first()?;
    if opened_on(place) || told.iter().any(|visit| *visit == visit_key(place)) {
        return None;
    }
    Some(place.clone())
}

/// The visits a device told, from its storage, whatever it held.
pub fn told_places(raw: Option<&str>) -> Vec<String> {
    raw.and_then(|raw| serde_json::from_str::<Value>(raw).ok())
        .and_then(|value| {
            value.as_array().map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        })
        .unwrap_or_default()
}

/// The stored list once `place` was told: it first, the newest few.
pub fn with_told(told: &[String], place: &Place) -> String {
    let visit = visit_key(place);
    let mut list: Vec<String> = vec![visit.clone()];
    list.extend(told.iter().filter(|known| **known != visit).cloned());
    list.truncate(TOLD_MAX);
    serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_owned())
}

/// The words that say where I was: the channel, the person, or the place's name.
pub fn were_at_key(place: &Place) -> &'static str {
    if place.kind == "channel" {
        "recents.wereAt.channel"
    } else if place.kind == "dm" {
        "recents.wereAt.dm"
    } else {
        "recents.wereAt.titled"
    }
}

/// Puts a conversation in the map: the last one wins.
fn put(all: &mut Vec<(String, i64, i64)>, id: &str, at: i64, unread: i64) {
    all.retain(|(known, _, _)| known != id);
    all.push((id.to_owned(), at, unread));
}

/// The conversations to load as soon as the app opens: unread ones first, then the latest activity, at most `count`.
pub fn recent_conversations(channels: &[RecentChannel], dms: &[Dm], count: usize) -> Vec<String> {
    let mut all: Vec<(String, i64, i64)> = Vec::new();
    for channel in channels {
        if let (true, Some(last)) = (channel.is_member, channel.last_message_at) {
            put(&mut all, &channel.id, last, if channel.muted { 0 } else { channel.unread_count });
        }
    }
    for dm in dms {
        if let Some(last) = dm.last_message_at {
            put(&mut all, &format!("{}:{}", dm.with_kind, dm.with_id), last, dm.unread);
        }
    }
    all.sort_by(|a, b| (b.2 > 0).cmp(&(a.2 > 0)).then_with(|| b.1.cmp(&a.1)));
    all.into_iter().take(count).map(|(id, _, _)| id).collect()
}

/// Where a DM sorts: its latest message, or when it began while it has none, so a new DM lands on top.
pub fn dm_activity_at(dm: &Dm) -> Option<i64> {
    dm.last_message_at.or(dm.opened_at)
}

/// Whether the DM's row is one my lists leave out: an agent's, not among the hidden ones, holding nothing.
fn dm_hidden(dm: &Dm, hidden_agents: &[String]) -> bool {
    dm.with_kind == "agent"
        && hidden_agents.iter().any(|id| *id == dm.with_id)
        && dm.last_message_at.is_none()
        && dm.unread <= 0
}

/// Whether an empty DM still shows: one nobody wrote in only while it is new.
pub fn keeps_empty_dm(dm: &Dm, now: i64) -> bool {
    dm.last_message_at.is_some() || dm.opened_at.is_some_and(|opened| now - opened < EMPTY_DM_SHOWN_MS)
}

/// The sidebar's "direct messages": latest activity first, the rows my lists leave out left out, and one with no message
/// only while it is new.
pub fn recent_dms(dms: &[Dm], hidden_agents: &[String], now: i64) -> Vec<Dm> {
    let mut kept: Vec<Dm> =
        dms.iter().filter(|dm| !dm_hidden(dm, hidden_agents) && keeps_empty_dm(dm, now)).cloned().collect();
    kept.sort_by(|a, b| dm_activity_at(b).cmp(&dm_activity_at(a)));
    kept
}

/// A DM's key: who it is with.
pub fn dm_key(kind: &str, id: &str) -> String {
    format!("{kind}:{id}")
}

/// Where one of the listed people or agents sorts: its DM's activity, none when its empty DM no longer shows.
pub fn dm_at(listed: &Listed, dms: &[Dm], now: i64) -> Option<i64> {
    let key = dm_key(&listed.kind, &listed.id);
    let dm = dms.iter().find(|dm| dm_key(&dm.with_kind, &dm.with_id) == key)?;
    if dm.last_message_at.is_some() || dm.unread > 0 {
        return dm_activity_at(dm);
    }
    (dm.opened_at.is_some_and(|opened| now - opened < EMPTY_DM_SHOWN_MS)).then(|| dm_activity_at(dm)).flatten()
}

/// Direct messages with people and agents together: `first` (the right hand) on top, then by their DM's latest activity,
/// then everyone with none by name. `recent`: only the ones talked to, and anyone with something unread.
pub fn dm_list(listed: &[Listed], dms: &[Dm], recent: bool, first: Option<&str>, now: i64) -> Vec<Listed> {
    let mut kept: Vec<Listed> = listed
        .iter()
        .filter(|one| !recent || Some(one.id.as_str()) == first || dm_at(one, dms, now).is_some())
        .cloned()
        .collect();
    kept.sort_by(|a, b| {
        let first_is = |one: &Listed| Some(one.id.as_str()) == first;
        if first_is(a) || first_is(b) {
            return if first_is(a) { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
        }
        match (dm_at(a, dms, now), dm_at(b, dms, now)) {
            (Some(x), Some(y)) => y.cmp(&x),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a.name.cmp(&b.name),
        }
    });
    kept
}

/// The state the card reads.
pub fn view() -> Value {
    let nina = Person { kind: "person".to_owned(), id: "u2".to_owned(), name: "Nina".to_owned() };
    let thread = Place {
        kind: "thread".to_owned(),
        title: Some("Presupuesto".to_owned()),
        channel_id: "c1".to_owned(),
        thread_id: Some("t1".to_owned()),
        channel_name: Some("#vendas".to_owned()),
        did: "wrote".to_owned(),
        at: 1_000,
        ..Place::default()
    };
    let dm = Place {
        kind: "dm".to_owned(),
        title: None,
        channel_id: "c9".to_owned(),
        with: Some(nina.clone()),
        did: "read".to_owned(),
        at: 2_000,
        ..Place::default()
    };
    let channel = Place {
        kind: "channel".to_owned(),
        title: Some("vendas".to_owned()),
        channel_id: "c1".to_owned(),
        did: "read".to_owned(),
        at: 3_000,
        last_message: Some(Last {
            author: Person { kind: "agent".to_owned(), id: "a1".to_owned(), name: "Ada".to_owned() },
            mine: false,
        }),
        ..Place::default()
    };
    let places = vec![thread.clone(), dm.clone(), channel.clone()];
    let told = with_told(&[], &thread);
    let again = were_at(&places, &|_| false, &told_places(Some(told.as_str())));
    let opened = were_at(&places, &|place| place.kind == "thread", &[]);
    let target = recent_target(&thread);
    let channels = vec![
        RecentChannel {
            id: "c1".to_owned(),
            is_member: true,
            muted: false,
            unread_count: 2,
            last_message_at: Some(100),
        },
        RecentChannel {
            id: "c2".to_owned(),
            is_member: true,
            muted: true,
            unread_count: 5,
            last_message_at: Some(300),
        },
        RecentChannel {
            id: "c3".to_owned(),
            is_member: false,
            muted: false,
            unread_count: 9,
            last_message_at: Some(400),
        },
    ];
    let dms = vec![
        Dm {
            with_kind: "person".to_owned(),
            with_id: "u2".to_owned(),
            unread: 0,
            last_message_at: Some(150),
            opened_at: None,
        },
        Dm {
            with_kind: "agent".to_owned(),
            with_id: "a1".to_owned(),
            unread: 3,
            last_message_at: Some(250),
            opened_at: None,
        },
        Dm {
            with_kind: "agent".to_owned(),
            with_id: "a9".to_owned(),
            unread: 0,
            last_message_at: None,
            opened_at: Some(99_000_000),
        },
        Dm {
            with_kind: "agent".to_owned(),
            with_id: "a8".to_owned(),
            unread: 0,
            last_message_at: None,
            opened_at: Some(0),
        },
    ];
    let hidden = vec!["a1".to_owned()];
    let listed = vec![
        Listed { kind: "person".to_owned(), id: "u3".to_owned(), name: "Zoe".to_owned() },
        Listed { kind: "agent".to_owned(), id: "a1".to_owned(), name: "Ada".to_owned() },
        Listed { kind: "person".to_owned(), id: "u2".to_owned(), name: "Nina".to_owned() },
        Listed { kind: "agent".to_owned(), id: "a2".to_owned(), name: "Beto".to_owned() },
    ];
    let now = 100_000_000;
    json!({
        "headline": format!("{} places · {} dms", places.len(), dms.len()),
        "tone": "accent",
        "icon": "clock.arrow.circlepath",
        "limits": { "emptyDmMs": EMPTY_DM_SHOWN_MS, "toldMax": TOLD_MAX },
        "places": places.iter().map(|place| json!({
            "kind": place.kind,
            "name": recent_name(place),
            "where": { "key": recent_where_key(place).0, "name": recent_where_key(place).1 },
            "did": recent_did_key(place),
            "face": recent_face(place).map(|face| face.name),
            "visit": visit_key(place),
            "wereAt": were_at_key(place),
        })).collect::<Vec<_>>(),
        "target": { "to": target.to, "param": target.param.0, "path": target_path(&target, "o1") },
        "fallback": target_path(&recent_target(&Place { channel_id: "c7".to_owned(), ..Place::default() }), "o1"),
        "visit": {
            "told": told_places(Some(told.as_str())),
            "again": again.is_some(),
            "opened": opened.is_some(),
            "stored": with_told(&["a:b@1".to_owned(), "c:d@2".to_owned()], &thread),
            "bad": {
                "none": told_places(None).len(),
                "nope": told_places(Some("nope")).len(),
                "mixed": told_places(Some("[1,\"x\"]")),
            },
        },
        "conversations": recent_conversations(&channels, &dms, 3),
        "sidebar": {
            "recent": recent_dms(&dms, &hidden, now).iter().map(|dm| dm_key(&dm.with_kind, &dm.with_id)).collect::<Vec<_>>(),
            "kept": dms.iter().map(|dm| keeps_empty_dm(dm, now)).collect::<Vec<_>>(),
            "activity": dms.iter().map(dm_activity_at).collect::<Vec<_>>(),
        },
        "list": {
            "all": dm_list(&listed, &dms, false, Some("a1"), now).iter().map(|one| one.name.clone()).collect::<Vec<_>>(),
            "recent": dm_list(&listed, &dms, true, None, now).iter().map(|one| one.name.clone()).collect::<Vec<_>>(),
            "at": listed.iter().map(|one| dm_at(one, &dms, now)).collect::<Vec<_>>(),
        },
        "line": format!("{} · {}", recent_name(&thread), target.param.1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(kind: &str, id: &str, name: &str) -> Person {
        Person { kind: kind.to_owned(), id: id.to_owned(), name: name.to_owned() }
    }

    fn place(kind: &str) -> Place {
        Place { kind: kind.to_owned(), channel_id: "c1".to_owned(), at: 10, ..Place::default() }
    }

    fn dm(kind: &str, id: &str, unread: i64, last: Option<i64>, opened: Option<i64>) -> Dm {
        Dm { with_kind: kind.to_owned(), with_id: id.to_owned(), unread, last_message_at: last, opened_at: opened }
    }

    fn listed(kind: &str, id: &str, name: &str) -> Listed {
        Listed { kind: kind.to_owned(), id: id.to_owned(), name: name.to_owned() }
    }

    #[test]
    fn the_place() {
        // where a place opens, and its route
        let mut thread = place("thread");
        thread.thread_id = Some("t1".to_owned());
        let target = recent_target(&thread);
        assert_eq!(target.to, "/org/$orgId/threads/$threadId");
        assert_eq!(target_path(&target, "o1"), "/org/o1/threads/t1");
        let mut task = place("task");
        task.issue_number = Some(12);
        assert_eq!(target_path(&recent_target(&task), "o1"), "/org/o1/issues/12");
        let mut file = place("file");
        file.artifact_id = Some("f1".to_owned());
        assert_eq!(target_path(&recent_target(&file), "o1"), "/org/o1/drive/f1");
        let mut code = place("code");
        code.code_session_id = Some("s1".to_owned());
        assert_eq!(target_path(&recent_target(&code), "o1"), "/org/o1/code/s1");
        let mut agent_dm = place("dm");
        agent_dm.with = Some(person("agent", "a1", "Ada"));
        assert_eq!(target_path(&recent_target(&agent_dm), "o1"), "/org/o1/dm/agent/a1");
        let mut person_dm = place("dm");
        person_dm.with = Some(person("person", "u2", "Nina"));
        assert_eq!(target_path(&recent_target(&person_dm), "o1"), "/org/o1/dm/person/u2");
        assert_eq!(target_path(&recent_target(&place("channel")), "o1"), "/org/o1/c/c1");
        let mut bare_thread = place("thread");
        bare_thread.channel_id = "c7".to_owned();
        assert_eq!(target_path(&recent_target(&bare_thread), "o1"), "/org/o1/c/c7");
        // its name, its kind and where it lives, and whether I wrote or read
        let mut channel = place("channel");
        channel.title = Some("vendas".to_owned());
        assert_eq!(recent_name(&channel), "#vendas");
        assert_eq!(recent_name(&agent_dm), "Ada");
        channel.title = None;
        assert_eq!(recent_name(&channel), "#");
        let mut thread_named = place("thread");
        thread_named.channel_name = Some("#vendas".to_owned());
        assert_eq!(recent_where_key(&thread_named), ("recents.where.thread".to_owned(), Some("#vendas".to_owned())));
        let mut thread_dm = place("thread");
        thread_dm.with = Some(person("person", "u2", "Nina"));
        assert_eq!(recent_where_key(&thread_dm), ("recents.where.threadDm".to_owned(), Some("Nina".to_owned())));
        assert_eq!(recent_where_key(&place("thread")), ("recents.where.dm".to_owned(), None));
        assert_eq!(recent_where_key(&place("task")), ("recents.where.task".to_owned(), None));
        assert_eq!(recent_did_key(&Place { did: "wrote".to_owned(), ..Place::default() }), "recents.wrote");
        assert_eq!(recent_did_key(&Place { did: "read".to_owned(), ..Place::default() }), "recents.read");
        // who its face shows
        assert_eq!(recent_face(&agent_dm).map(|face| face.name), Some("Ada".to_owned()));
        let mut mine = place("channel");
        mine.last_message = Some(Last { author: person("person", "u1", "Yo"), mine: true });
        assert_eq!(recent_face(&mine), None);
        let mut theirs = place("channel");
        theirs.last_message = Some(Last { author: person("person", "u2", "Nina"), mine: false });
        assert_eq!(recent_face(&theirs).map(|face| face.id), Some("u2".to_owned()));
        let mut app = place("channel");
        app.last_message = Some(Last { author: person("app", "x", "App"), mine: false });
        assert_eq!(recent_face(&app), None);
        assert_eq!(recent_face(&place("channel")), None);
    }

    #[test]
    fn the_visit() {
        // one visit: its conversation, its thread and when
        let mut thread = place("thread");
        thread.thread_id = Some("t1".to_owned());
        assert_eq!(visit_key(&thread), "c1:t1@10");
        assert_eq!(visit_key(&place("channel")), "c1:@10");
        // told once: the newest place, unless the app opened on it or this device told it
        let places = vec![thread.clone(), place("channel")];
        assert!(were_at(&places, &|_| false, &[]).is_some());
        assert!(were_at(&places, &|place| place.kind == "thread", &[]).is_none());
        assert!(were_at(&places, &|_| false, &["c1:t1@10".to_owned()]).is_none());
        assert!(were_at(&[], &|_| false, &[]).is_none());
        // the visits a device told, whatever its storage held
        assert_eq!(told_places(Some("[\"a\",\"b\"]")), ["a", "b"]);
        assert_eq!(told_places(Some("[1,\"x\"]")), ["x"]);
        assert!(told_places(None).is_empty());
        assert!(told_places(Some("nope")).is_empty());
        assert!(told_places(Some("{}")).is_empty());
        // the stored list once one was told: it first, without duplicates, the newest few
        let stored = with_told(&["c1:t1@10".to_owned(), "x:y@1".to_owned()], &thread);
        assert_eq!(told_places(Some(stored.as_str())), ["c1:t1@10", "x:y@1"]);
        let many: Vec<String> = (0..TOLD_MAX + 5).map(|index| format!("v{index}")).collect();
        let stored = told_places(Some(with_told(&many, &thread).as_str()));
        assert_eq!(stored.len(), TOLD_MAX);
        assert_eq!(stored[0], "c1:t1@10");
        // the words that say where I was
        assert_eq!(were_at_key(&place("channel")), "recents.wereAt.channel");
        assert_eq!(were_at_key(&place("dm")), "recents.wereAt.dm");
        assert_eq!(were_at_key(&place("thread")), "recents.wereAt.titled");
    }

    #[test]
    fn the_dms() {
        // the conversations to load: unread first, then the latest activity, at most the count
        let channels = vec![
            RecentChannel {
                id: "c1".to_owned(),
                is_member: true,
                muted: false,
                unread_count: 2,
                last_message_at: Some(100),
            },
            RecentChannel {
                id: "c2".to_owned(),
                is_member: true,
                muted: true,
                unread_count: 5,
                last_message_at: Some(300),
            },
            RecentChannel {
                id: "c3".to_owned(),
                is_member: false,
                muted: false,
                unread_count: 9,
                last_message_at: Some(400),
            },
            RecentChannel {
                id: "c4".to_owned(),
                is_member: true,
                muted: false,
                unread_count: 0,
                last_message_at: None,
            },
        ];
        let dms = vec![
            dm("person", "u2", 0, Some(150), None),
            dm("agent", "a1", 3, Some(250), None),
            dm("agent", "a9", 0, None, Some(9_000)),
        ];
        assert_eq!(recent_conversations(&channels, &dms, 3), ["agent:a1", "c2", "person:u2"]);
        assert_eq!(recent_conversations(&channels, &dms, 1).len(), 1);
        // where a DM sorts, and how long an empty one stays
        let d = dm("person", "u2", 0, None, Some(50));
        assert_eq!(dm_activity_at(&d), Some(50));
        assert_eq!(dm_activity_at(&dm("person", "u2", 0, Some(70), Some(50))), Some(70));
        assert_eq!(dm_activity_at(&dm("person", "u2", 0, None, None)), None);
        assert!(keeps_empty_dm(&dm("person", "u2", 0, None, Some(9_000)), 10_000));
        assert!(!keeps_empty_dm(&dm("person", "u2", 0, None, Some(0)), 100_000_000));
        assert!(!keeps_empty_dm(&dm("person", "u2", 0, None, None), 10_000));
        assert!(keeps_empty_dm(&dm("person", "u2", 0, Some(1), None), 10_000));
        // the sidebar's DMs: latest activity first, hidden rows out, an empty one only while new
        let dms = vec![
            dm("person", "u2", 0, Some(150), None),
            dm("agent", "a1", 3, Some(250), None),
            dm("agent", "a9", 0, None, Some(99_000_000)),
            dm("agent", "a8", 0, None, Some(99_999_000)),
        ];
        let hidden = vec!["a1".to_owned(), "a8".to_owned()];
        let recent: Vec<String> =
            recent_dms(&dms, &hidden, 100_000_000).iter().map(|dm| dm_key(&dm.with_kind, &dm.with_id)).collect();
        assert_eq!(recent, ["agent:a9", "agent:a1", "person:u2"]);
        assert_eq!(recent_dms(&dms, &[], 100_000_000).len(), 4);
        // the list of people and agents: the right hand on top, then by activity, then by name
        let dms = vec![
            dm("person", "u2", 0, Some(150), None),
            dm("agent", "a1", 3, Some(250), None),
            dm("agent", "a9", 0, None, Some(9_000)),
        ];
        let listed = vec![
            listed("person", "u3", "Zoe"),
            listed("agent", "a1", "Ada"),
            listed("person", "u2", "Nina"),
            listed("agent", "a2", "Beto"),
        ];
        let names: Vec<&str> =
            dm_list(&listed, &dms, false, Some("a1"), 10_000).iter().map(|one| one.name.as_str()).collect();
        assert_eq!(names, ["Ada", "Nina", "Beto", "Zoe"]);
        let recent: Vec<&str> =
            dm_list(&listed, &dms, true, None, 10_000).iter().map(|one| one.name.as_str()).collect();
        assert_eq!(recent, ["Ada", "Nina"]);
        assert_eq!(dm_at(&listed[0], &dms, 10_000), None);
        assert_eq!(dm_at(&listed[1], &dms, 10_000), Some(250));
        assert_eq!(dm_key("agent", "a1"), "agent:a1");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["emptyDmMs"], 86_400_000);
        assert_eq!(state["limits"]["toldMax"], 20);
        assert_eq!(state["places"][0]["name"], "Presupuesto");
        assert_eq!(state["places"][0]["where"], json!({ "key": "recents.where.thread", "name": "#vendas" }));
        assert_eq!(state["places"][1]["name"], "Nina");
        assert_eq!(state["places"][1]["wereAt"], "recents.wereAt.dm");
        assert_eq!(state["places"][2]["face"], "Ada");
        assert_eq!(state["places"][2]["visit"], "c1:@3000");
        assert_eq!(state["target"]["path"], "/org/o1/threads/t1");
        assert_eq!(state["fallback"], "/org/o1/c/c7");
        assert_eq!(state["visit"]["again"], true);
        assert_eq!(state["visit"]["opened"], true);
        assert_eq!(state["visit"]["told"], json!(["c1:t1@1000"]));
        assert_eq!(state["visit"]["bad"]["none"], 0);
        assert_eq!(state["visit"]["bad"]["nope"], 0);
        assert_eq!(state["visit"]["bad"]["mixed"], json!(["x"]));
        assert_eq!(state["conversations"], json!(["agent:a1", "c2", "person:u2"]));
        assert_eq!(state["sidebar"]["recent"], json!(["agent:a9", "agent:a1", "person:u2"]));
        assert_eq!(state["sidebar"]["kept"], json!([true, true, true, false]));
        assert_eq!(state["list"]["all"], json!(["Ada", "Nina", "Beto", "Zoe"]));
        assert_eq!(state["list"]["recent"], json!(["Ada", "Nina"]));
        assert_eq!(state["list"]["at"], json!([null, 250, 150, null]));
        assert_eq!(state["line"], "Presupuesto · t1");
    }
}
