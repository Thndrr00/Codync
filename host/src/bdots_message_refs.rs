#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/reply.ts` and `lib/message-links.ts` with
//! `tokens/message-links.ts` (Apache 2.0): how one message points at another.
//!
//! A message's permalink (`/org/<org>/c/<channel>?m=<id>`, or `/org/<org>/threads/<thread>?m=<id>` for a reply) and a
//! file's (`/org/<org>/drive?artifact=<id>`); both read back from a path or from a full address on one of this server's
//! origins, another server's left as plain text; the label a message card's pill says; a quote's excerpt (one line of
//! plain words, cut at about two hundred); `meta.replyTo` when it is well formed (its author, its media for a quoted GIF
//! or sticker, its deleted mark); a quoted message's media kind; the optimistic `meta` of a message being sent (its quote,
//! a voice message quoted by its typed words or named when it has none, its artifacts); and the words a quote shows.
//!
//! Reuses `bdots_markdown::{is_uuid, plain_line}` and `bdots_voice_notes::{listed_text, voice_of}`. Only `botInsights`
//! uses this.

use serde_json::{Value, json};

use crate::bdots_markdown::{is_uuid, plain_line};
use crate::bdots_voice_notes::{listed_text, voice_of};

/// Same rule as the server's excerpt: one line of plain words, about two hundred characters.
pub const EXCERPT_MAX: usize = 200;

/// Where a message is, for its permalink.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessagePlace {
    pub id: String,
    pub channel_id: String,
    /// The thread a reply is in; a thread's root (and any other message) has none.
    pub thread_id: Option<String>,
}

/// A message permalink read back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageLink {
    pub org_id: String,
    pub message_id: String,
    /// One of the two: where the link opens.
    pub channel_id: Option<String>,
    pub thread_id: Option<String>,
}

/// A file's link read back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileLink {
    pub org_id: String,
    pub artifact_id: String,
    /// The version it names; none for the latest.
    pub version: Option<i64>,
}

/// Who wrote a quoted message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReplyAuthor {
    /// `person`, `agent` or `app`.
    pub kind: String,
    pub id: Option<String>,
}

/// `meta.replyTo` as a card reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReplyRef {
    pub message_id: String,
    pub thread_id: Option<String>,
    pub author: ReplyAuthor,
    pub author_name: String,
    pub excerpt: String,
    /// `voice`, `image`, `gif`, `file` or `sticker`, for a quoted one.
    pub media: Option<String>,
    pub deleted: bool,
}

/// A message being quoted, as the optimistic `meta` reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quoted {
    pub id: String,
    pub thread_id: Option<String>,
    pub author: ReplyAuthor,
    pub body: String,
    pub meta: Option<Value>,
}

/// A link split into what its parser reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Href {
    /// `https://host`, when it is a full address.
    pub origin: Option<String>,
    pub path: String,
    pub query: String,
}

/// A message's permalink: a reply opens in its thread, every other message in its conversation, at that message.
pub fn message_path(org_id: &str, place: &MessagePlace) -> String {
    match &place.thread_id {
        Some(thread) if *thread != place.id => {
            format!("/org/{org_id}/threads/{thread}?m={}", place.id)
        }
        _ => format!("/org/{org_id}/c/{}?m={}", place.channel_id, place.id),
    }
}

/// A file's address in the app: the Drive with the file open, at a version when given.
pub fn file_path(org_id: &str, artifact_id: &str, version: Option<i64>) -> String {
    match version {
        Some(version) if version > 0 => format!("/org/{org_id}/drive?artifact={artifact_id}&v={version}"),
        _ => format!("/org/{org_id}/drive?artifact={artifact_id}"),
    }
}

/// A link split into its origin (when full), its path and its query; the fragment is dropped.
pub fn href_parts(href: &str) -> Option<Href> {
    let href = href.trim();
    if href.is_empty() {
        return None;
    }
    let lower: String = href.chars().take(8).collect::<String>().to_ascii_lowercase();
    let full = lower.starts_with("https://") || lower.starts_with("http://");
    let (origin, rest) = if full {
        let scheme_end = href.find("://").map(|at| at + 3).unwrap_or(0);
        let split =
            href.get(scheme_end..).and_then(|tail| tail.find('/')).map(|at| at + scheme_end).unwrap_or(href.len());
        let origin = href.get(..split)?;
        if origin.is_empty() {
            return None;
        }
        (Some(origin.to_owned()), href.get(split..).unwrap_or(""))
    } else {
        (None, href)
    };
    let (path_and_query, _fragment) = rest.split_once('#').unwrap_or((rest, ""));
    let (path, query) = path_and_query.split_once('?').unwrap_or((path_and_query, ""));
    if !path.starts_with('/') {
        return None;
    }
    Some(Href { origin, path: path.to_owned(), query: query.to_owned() })
}

/// Whether a full address is on one of this server's origins.
pub fn origin_allowed(origin: Option<&str>, origins: &[String]) -> bool {
    let Some(origin) = origin else { return true };
    let origin = origin.trim_end_matches('/').to_ascii_lowercase();
    origins.iter().any(|known| known.trim_end_matches('/').to_ascii_lowercase() == origin)
}

/// A query parameter as written, without decoding.
pub fn param_of(query: &str, name: &str) -> Option<String> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_owned())
}

/// A version from its query parameter: a whole number above zero.
pub fn version_of(value: Option<&str>) -> Option<i64> {
    value?.parse::<i64>().ok().filter(|version| *version > 0)
}

/// A message permalink in `href`: a path, or a full address on one of `origins`. None for anything else, another
/// server's address included.
pub fn parse_message_link(href: &str, origins: &[String]) -> Option<MessageLink> {
    let parts = href_parts(href)?;
    if !origin_allowed(parts.origin.as_deref(), origins) {
        return None;
    }
    let segments: Vec<&str> = parts.path.trim_start_matches('/').trim_end_matches('/').split('/').collect();
    if segments.len() != 4 || segments[0] != "org" {
        return None;
    }
    let (org_id, kind, place_id) = (segments[1], segments[2], segments[3]);
    let message_id = param_of(&parts.query, "m")?;
    if !is_uuid(org_id) || !is_uuid(place_id) || !is_uuid(&message_id) {
        return None;
    }
    match kind {
        "c" => Some(MessageLink {
            org_id: org_id.to_owned(),
            message_id,
            channel_id: Some(place_id.to_owned()),
            thread_id: None,
        }),
        "threads" => Some(MessageLink {
            org_id: org_id.to_owned(),
            message_id,
            channel_id: None,
            thread_id: Some(place_id.to_owned()),
        }),
        _ => None,
    }
}

/// A file's link in `href`: the app's, or the API's address of its bytes or its download, as a path or a full address on
/// one of `origins`. None for anything else.
pub fn parse_file_link(href: &str, origins: &[String]) -> Option<FileLink> {
    let parts = href_parts(href)?;
    if !origin_allowed(parts.origin.as_deref(), origins) {
        return None;
    }
    let segments: Vec<&str> = parts.path.trim_start_matches('/').trim_end_matches('/').split('/').collect();
    let app = segments.len() == 3 && segments[0] == "org" && segments[2] == "drive";
    let api = segments.len() == 7
        && segments[0] == "api"
        && segments[1] == "app"
        && segments[2] == "organizations"
        && segments[4] == "artifacts"
        && (segments[6] == "file" || segments[6] == "download");
    let (org_id, artifact_id, version_name) = if app {
        (segments[1], param_of(&parts.query, "artifact")?, "v")
    } else if api {
        (segments[3], segments[5].to_owned(), "version")
    } else {
        return None;
    };
    if !is_uuid(org_id) || !is_uuid(&artifact_id) {
        return None;
    }
    Some(FileLink {
        org_id: org_id.to_owned(),
        artifact_id,
        version: version_of(param_of(&parts.query, version_name).as_deref()),
    })
}

/// The words a message card's pill says: none without access, the DM's or the thread's when it has one.
pub fn message_ref_key(kind: Option<&str>, thread: bool) -> &'static str {
    match kind {
        None => "messageRefs.noAccess",
        Some("dm") => "messageRefs.dmLabel",
        Some(_) if thread => "messageRefs.threadLabel",
        Some(_) => "messageRefs.label",
    }
}

/// One line of plain words, cut at about two hundred characters.
pub fn quote_excerpt(body: &str, max: usize) -> String {
    let line = plain_line(body, 10_000);
    if line.chars().count() <= max {
        return line;
    }
    let kept: String = line.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

/// Who an author reads as: a person by default, with no id when the server named none.
pub fn reply_author(value: Option<&Value>) -> ReplyAuthor {
    let Some(value) = value.filter(|value| value.is_object()) else {
        return ReplyAuthor { kind: "person".to_owned(), id: None };
    };
    let kind = match value.get("type").and_then(Value::as_str) {
        Some("agent") => "agent",
        Some("app") => "app",
        _ => "person",
    };
    ReplyAuthor { kind: kind.to_owned(), id: value.get("id").and_then(Value::as_str).map(str::to_owned) }
}

/// A quoted message's media kind, however the server wrote it: "gif", `{ kind }` or `mediaKind`.
pub fn media_kind(value: Option<&Value>) -> Option<String> {
    let value = value?;
    let kind = match value {
        Value::String(kind) => kind.clone(),
        Value::Object(map) => map.get("kind").and_then(Value::as_str).map(str::to_owned)?,
        Value::Array(list) => list.first().and_then(|first| media_kind(Some(first)))?,
        _ => return None,
    };
    (!kind.trim().is_empty()).then_some(kind)
}

/// `meta.replyTo` when it is well formed.
pub fn reply_of(meta: Option<&Value>) -> Option<ReplyRef> {
    let reply = meta?.get("replyTo")?.as_object()?;
    let message_id = reply.get("messageId")?.as_str()?.to_owned();
    let excerpt = reply.get("excerpt")?.as_str()?.to_owned();
    Some(ReplyRef {
        message_id,
        thread_id: reply.get("threadId").and_then(Value::as_str).map(str::to_owned),
        author: reply_author(reply.get("author")),
        author_name: reply.get("authorName").and_then(Value::as_str).unwrap_or("").to_owned(),
        excerpt,
        media: media_kind(reply.get("media")).or_else(|| media_kind(reply.get("mediaKind"))),
        deleted: reply.get("deleted").and_then(Value::as_bool) == Some(true),
    })
}

/// The words a quote shows: of a voice message, only what was typed beside it, never its words; else its first artifact.
pub fn excerpt_of(quote: &Quoted) -> String {
    let listed = listed_text(&quote.body, quote.meta.as_ref());
    if !listed.trim().is_empty() {
        return quote_excerpt(&listed, EXCERPT_MAX);
    }
    let title = quote
        .meta
        .as_ref()
        .and_then(|meta| meta.get("artifacts"))
        .and_then(Value::as_array)
        .and_then(|list| list.first())
        .and_then(|first| first.get("title"))
        .and_then(Value::as_str);
    title.map(|title| quote_excerpt(title, EXCERPT_MAX)).unwrap_or_default()
}

/// The optimistic `meta` of a message being sent (the server writes the real one).
pub fn local_meta(quote: Option<&Quoted>, author_name: &str, artifacts: &[(String, String)]) -> Value {
    let mut meta = serde_json::Map::new();
    if let Some(quote) = quote {
        let voice = voice_of(quote.meta.as_ref());
        let bare = voice.as_ref().is_some_and(|voice| voice.text.as_deref().unwrap_or("").is_empty());
        let media = if voice.is_some() {
            bare.then(|| "voice".to_owned())
        } else {
            quote.meta.as_ref().and_then(|meta| media_kind(meta.get("media")))
        };
        let excerpt = if bare { String::new() } else { excerpt_of(quote) };
        let mut reply = serde_json::Map::new();
        reply.insert("messageId".to_owned(), Value::String(quote.id.clone()));
        reply.insert("threadId".to_owned(), quote.thread_id.clone().map(Value::String).unwrap_or(Value::Null));
        reply.insert("author".to_owned(), json!({ "type": quote.author.kind, "id": quote.author.id }));
        reply.insert("authorName".to_owned(), Value::String(author_name.to_owned()));
        reply.insert("excerpt".to_owned(), Value::String(excerpt));
        if let Some(media) = media {
            reply.insert("media".to_owned(), Value::String(media));
        }
        meta.insert("replyTo".to_owned(), Value::Object(reply));
    }
    if !artifacts.is_empty() {
        meta.insert(
            "artifacts".to_owned(),
            Value::Array(artifacts.iter().map(|(id, title)| json!({ "id": id, "title": title })).collect::<Vec<_>>()),
        );
    }
    Value::Object(meta)
}

/// The state the card reads.
pub fn view() -> Value {
    let org = "0192f0c8-0000-7000-8000-00000000000a";
    let channel = "0192f0c8-0000-7000-8000-00000000000b";
    let thread = "0192f0c8-0000-7000-8000-00000000000c";
    let message = "0192f0c8-0000-7000-8000-00000000000d";
    let artifact = "0192f0c8-0000-7000-8000-00000000000e";
    let place =
        MessagePlace { id: message.to_owned(), channel_id: channel.to_owned(), thread_id: Some(thread.to_owned()) };
    let root =
        MessagePlace { id: thread.to_owned(), channel_id: channel.to_owned(), thread_id: Some(thread.to_owned()) };
    let path = message_path(org, &place);
    let origins = vec!["https://codync.app/".to_owned()];
    let link = parse_message_link(&path, &[]);
    let remote = parse_message_link(&format!("https://codync.app{path}"), &origins);
    let foreign = parse_message_link(&format!("https://other.app{path}"), &origins);
    let file = parse_file_link(&file_path(org, artifact, Some(3)), &[]);
    let api = parse_file_link(&format!("/api/app/organizations/{org}/artifacts/{artifact}/download?version=7"), &[]);
    let reply_meta = json!({ "replyTo": {
        "messageId": message,
        "threadId": thread,
        "author": { "type": "agent", "id": "a1" },
        "authorName": "Ada",
        "excerpt": "Hola",
        "media": { "kind": "gif" },
        "deleted": true,
    }});
    let reply = reply_of(Some(&reply_meta)).unwrap_or_default();
    let quoted = Quoted {
        id: message.to_owned(),
        thread_id: Some(thread.to_owned()),
        author: ReplyAuthor { kind: "person".to_owned(), id: Some("u1".to_owned()) },
        body: "**Hola**\n\nEsto es lo dicho".to_owned(),
        meta: Some(json!({ "voice": { "clipId": "v1", "durationMs": 12_000, "text": "Hola" } })),
    };
    let local = local_meta(Some(&quoted), "Nina", &[(artifact.to_owned(), "Plano".to_owned())]);
    let bare = Quoted {
        body: "Esto es lo dicho".to_owned(),
        meta: Some(json!({ "voice": { "clipId": "v2", "durationMs": 3_000 } })),
        ..Quoted::default()
    };
    let bare_meta = local_meta(Some(&bare), "Nina", &[]);
    json!({
        "headline": format!("{} chars · {} refs", EXCERPT_MAX, 2),
        "tone": "accent",
        "icon": "arrowshape.turn.up.left",
        "limits": { "excerpt": EXCERPT_MAX },
        "paths": {
            "channel": message_path(org, &MessagePlace { id: message.to_owned(), channel_id: channel.to_owned(), thread_id: None }),
            "thread": path.clone(),
            "root": message_path(org, &root),
            "file": file_path(org, artifact, Some(3)),
            "latest": file_path(org, artifact, None),
        },
        "links": {
            "channel": link.as_ref().and_then(|link| link.channel_id.clone()),
            "thread": link.as_ref().and_then(|link| link.thread_id.clone()),
            "message": link.as_ref().map(|link| link.message_id.clone()),
            "remote": remote.is_some(),
            "foreign": foreign.is_some(),
            "bad": parse_message_link("/org/x/c/y?m=z", &[]).is_none(),
            "file": file.as_ref().map(|file| json!({ "artifact": file.artifact_id, "version": file.version })),
            "api": api.as_ref().and_then(|file| file.version),
        },
        "keys": [
            message_ref_key(None, false),
            message_ref_key(Some("dm"), false),
            message_ref_key(Some("channel"), true),
            message_ref_key(Some("channel"), false),
        ],
        "excerpt": {
            "short": quote_excerpt("Hola", EXCERPT_MAX),
            "long": quote_excerpt(&"palabra ".repeat(60), EXCERPT_MAX).chars().count(),
        },
        "reply": {
            "id": reply.message_id,
            "thread": reply.thread_id,
            "author": reply.author.kind,
            "authorId": reply.author.id,
            "name": reply.author_name,
            "excerpt": reply.excerpt,
            "media": reply.media,
            "deleted": reply.deleted,
            "plain": reply_of(Some(&json!({ "replyTo": { "messageId": "m", "excerpt": "" } }))).map(|reply| reply.author.kind),
            "bad": reply_of(Some(&json!({ "replyTo": {} }))).is_none(),
            "none": reply_of(None).is_none(),
        },
        "media": [media_kind(Some(&json!("gif"))), media_kind(Some(&json!({ "kind": "image" }))), media_kind(Some(&json!(["voice"]))), media_kind(Some(&json!(2)))],
        "local": {
            "excerpt": local["replyTo"]["excerpt"],
            "media": local["replyTo"]["media"],
            "artifacts": local["artifacts"],
            "bareExcerpt": bare_meta["replyTo"]["excerpt"],
            "bareMedia": bare_meta["replyTo"]["media"],
            "none": local_meta(None, "Nina", &[]),
        },
        "checks": {
            "origin": [origin_allowed(None, &origins), origin_allowed(Some("https://codync.app"), &origins), origin_allowed(Some("https://x.app"), &origins)],
            "version": [version_of(Some("3")), version_of(Some("0")), version_of(Some("x")), version_of(None)],
            "param": [param_of("a=1&m=2", "m"), param_of("a=1", "m")],
        },
        "line": format!("{} · {}", EXCERPT_MAX, reply.author.kind),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORG: &str = "0192f0c8-0000-7000-8000-00000000000a";
    const CHANNEL: &str = "0192f0c8-0000-7000-8000-00000000000b";
    const THREAD: &str = "0192f0c8-0000-7000-8000-00000000000c";
    const MESSAGE: &str = "0192f0c8-0000-7000-8000-00000000000d";
    const ARTIFACT: &str = "0192f0c8-0000-7000-8000-00000000000e";

    fn place(thread: Option<&str>) -> MessagePlace {
        MessagePlace { id: MESSAGE.to_owned(), channel_id: CHANNEL.to_owned(), thread_id: thread.map(str::to_owned) }
    }

    #[test]
    fn the_paths() {
        // a reply opens in its thread, every other message in its conversation
        assert_eq!(message_path(ORG, &place(None)), format!("/org/{ORG}/c/{CHANNEL}?m={MESSAGE}"));
        assert_eq!(message_path(ORG, &place(Some(THREAD))), format!("/org/{ORG}/threads/{THREAD}?m={MESSAGE}"));
        let mut root = place(Some(THREAD));
        root.id = THREAD.to_owned();
        assert_eq!(message_path(ORG, &root), format!("/org/{ORG}/c/{CHANNEL}?m={THREAD}"));
        assert_eq!(file_path(ORG, ARTIFACT, Some(3)), format!("/org/{ORG}/drive?artifact={ARTIFACT}&v=3"));
        assert_eq!(file_path(ORG, ARTIFACT, None), format!("/org/{ORG}/drive?artifact={ARTIFACT}"));
        assert_eq!(file_path(ORG, ARTIFACT, Some(0)), format!("/org/{ORG}/drive?artifact={ARTIFACT}"));
        // a link split into its origin, path and query
        let parts = href_parts("https://codync.app/org/x?m=1#top").unwrap_or_default();
        assert_eq!(parts.origin.as_deref(), Some("https://codync.app"));
        assert_eq!(parts.path, "/org/x");
        assert_eq!(parts.query, "m=1");
        let parts = href_parts("/org/x?m=1").unwrap_or_default();
        assert_eq!(parts.origin, None);
        assert_eq!(parts.path, "/org/x");
        assert_eq!(href_parts("https://codync.app"), None);
        assert_eq!(href_parts("nope"), None);
        assert_eq!(href_parts(""), None);
        let origins = vec!["https://codync.app/".to_owned()];
        assert!(origin_allowed(None, &origins));
        assert!(origin_allowed(Some("https://codync.app"), &origins));
        assert!(origin_allowed(Some("HTTPS://CODYNC.APP/"), &origins));
        assert!(!origin_allowed(Some("https://x.app"), &origins));
    }

    #[test]
    fn the_links() {
        let origins = vec!["https://codync.app".to_owned()];
        // a message permalink read back
        let path = format!("/org/{ORG}/c/{CHANNEL}?m={MESSAGE}");
        let link = parse_message_link(&path, &[]).unwrap_or_default();
        assert_eq!(link.org_id, ORG);
        assert_eq!(link.message_id, MESSAGE);
        assert_eq!(link.channel_id.as_deref(), Some(CHANNEL));
        assert_eq!(link.thread_id, None);
        let link = parse_message_link(&format!("https://codync.app/org/{ORG}/threads/{THREAD}?m={MESSAGE}"), &origins)
            .unwrap_or_default();
        assert_eq!(link.thread_id.as_deref(), Some(THREAD));
        assert_eq!(link.channel_id, None);
        assert!(
            parse_message_link(&format!("https://other.app/org/{ORG}/c/{CHANNEL}?m={MESSAGE}"), &origins).is_none()
        );
        assert!(parse_message_link(&format!("/org/{ORG}/c/{CHANNEL}"), &[]).is_none());
        assert!(parse_message_link(&format!("/org/x/c/{CHANNEL}?m={MESSAGE}"), &[]).is_none());
        assert!(parse_message_link(&format!("/org/{ORG}/x/{CHANNEL}?m={MESSAGE}"), &[]).is_none());
        assert!(parse_message_link(&format!("/org/{ORG}/c/{CHANNEL}?m=x"), &[]).is_none());
        assert!(parse_message_link(&format!("/org/{ORG}/c/{CHANNEL}/x?m={MESSAGE}"), &[]).is_none());
        // a file's link read back, from the app and from the API
        let link = parse_file_link(&file_path(ORG, ARTIFACT, Some(3)), &[]).unwrap_or_default();
        assert_eq!(link.org_id, ORG);
        assert_eq!(link.artifact_id, ARTIFACT);
        assert_eq!(link.version, Some(3));
        let link =
            parse_file_link(&format!("/api/app/organizations/{ORG}/artifacts/{ARTIFACT}/download?version=7"), &[])
                .unwrap_or_default();
        assert_eq!(link.version, Some(7));
        let link = parse_file_link(&format!("/api/app/organizations/{ORG}/artifacts/{ARTIFACT}/file"), &[])
            .unwrap_or_default();
        assert_eq!(link.version, None);
        assert!(parse_file_link(&format!("/org/{ORG}/drive"), &[]).is_none());
        assert!(parse_file_link(&format!("/org/{ORG}/drive?artifact=x"), &[]).is_none());
        assert!(parse_file_link(&format!("/api/app/organizations/{ORG}/artifacts/{ARTIFACT}/other"), &[]).is_none());
        // a query parameter as written, and a version
        assert_eq!(param_of("a=1&m=2", "m").as_deref(), Some("2"));
        assert_eq!(param_of("a=1", "m"), None);
        assert_eq!(param_of("m=", "m").as_deref(), Some(""));
        assert_eq!(version_of(Some("3")), Some(3));
        assert_eq!(version_of(Some("0")), None);
        assert_eq!(version_of(Some("x")), None);
        assert_eq!(version_of(None), None);
    }

    #[test]
    fn the_reply() {
        // one line of plain words, cut at about two hundred
        assert_eq!(quote_excerpt("**Hola**\n\nmundo", EXCERPT_MAX), "Hola mundo");
        assert_eq!(quote_excerpt("corta", 10), "corta");
        let cut = quote_excerpt(&"palabra ".repeat(60), EXCERPT_MAX);
        assert_eq!(cut.chars().count(), EXCERPT_MAX);
        assert!(cut.ends_with('…'));
        // the label a message card's pill says
        assert_eq!(message_ref_key(None, false), "messageRefs.noAccess");
        assert_eq!(message_ref_key(Some("dm"), false), "messageRefs.dmLabel");
        assert_eq!(message_ref_key(Some("channel"), true), "messageRefs.threadLabel");
        assert_eq!(message_ref_key(Some("channel"), false), "messageRefs.label");
        // meta.replyTo when it is well formed
        let meta = json!({ "replyTo": {
            "messageId": "m1",
            "threadId": "t1",
            "author": { "type": "agent", "id": "a1" },
            "authorName": "Ada",
            "excerpt": "Hola",
            "media": { "kind": "gif" },
            "deleted": true,
        }});
        let reply = reply_of(Some(&meta)).unwrap_or_default();
        assert_eq!(reply.message_id, "m1");
        assert_eq!(reply.thread_id.as_deref(), Some("t1"));
        assert_eq!(reply.author.kind, "agent");
        assert_eq!(reply.author.id.as_deref(), Some("a1"));
        assert_eq!(reply.author_name, "Ada");
        assert_eq!(reply.excerpt, "Hola");
        assert_eq!(reply.media.as_deref(), Some("gif"));
        assert!(reply.deleted);
        let plain = reply_of(Some(&json!({ "replyTo": { "messageId": "m", "excerpt": "" } }))).unwrap_or_default();
        assert_eq!(plain.author, ReplyAuthor { kind: "person".to_owned(), id: None });
        assert_eq!(plain.thread_id, None);
        assert_eq!(plain.author_name, "");
        assert!(!plain.deleted);
        let legacy = json!({ "replyTo": { "messageId": "m", "excerpt": "x", "mediaKind": "voice", "author": { "type": "nope" } } });
        let reply = reply_of(Some(&legacy)).unwrap_or_default();
        assert_eq!(reply.media.as_deref(), Some("voice"));
        assert_eq!(reply.author.kind, "person");
        assert!(reply_of(Some(&json!({ "replyTo": {} }))).is_none());
        assert!(reply_of(Some(&json!({ "replyTo": "nope" }))).is_none());
        assert!(reply_of(None).is_none());
        // a quoted message's media kind, however the server wrote it
        assert_eq!(media_kind(Some(&json!("gif"))).as_deref(), Some("gif"));
        assert_eq!(media_kind(Some(&json!({ "kind": "image" }))).as_deref(), Some("image"));
        assert_eq!(media_kind(Some(&json!(["voice"]))).as_deref(), Some("voice"));
        assert_eq!(media_kind(Some(&json!(""))), None);
        assert_eq!(media_kind(Some(&json!(2))), None);
        assert_eq!(media_kind(None), None);
        assert_eq!(reply_author(Some(&json!({ "type": "app" }))).kind, "app");
    }

    #[test]
    fn the_local_meta() {
        // a quote's excerpt: the listed text, else the first artifact's title
        let voice = Quoted {
            id: "m1".to_owned(),
            author: ReplyAuthor { kind: "person".to_owned(), id: Some("u1".to_owned()) },
            body: "**Hola**\n\nEsto es lo dicho".to_owned(),
            meta: Some(json!({ "voice": { "clipId": "v1", "durationMs": 1_000, "text": "Hola" } })),
            ..Quoted::default()
        };
        assert_eq!(excerpt_of(&voice), "Hola");
        let files = vec![(ARTIFACT.to_owned(), "Plano de Q4".to_owned())];
        let with_files = Quoted {
            meta: Some(json!({ "artifacts": [{ "id": ARTIFACT, "title": "Plano de Q4" }] })),
            ..Quoted::default()
        };
        assert_eq!(excerpt_of(&with_files), "Plano de Q4");
        assert_eq!(excerpt_of(&Quoted::default()), "");
        // the optimistic meta of a message being sent
        let meta = local_meta(Some(&voice), "Nina", &files);
        assert_eq!(meta["replyTo"]["messageId"], "m1");
        assert_eq!(meta["replyTo"]["excerpt"], "Hola");
        assert_eq!(meta["replyTo"]["author"]["id"], "u1");
        assert_eq!(meta["replyTo"]["authorName"], "Nina");
        assert_eq!(meta["replyTo"]["media"], Value::Null);
        assert_eq!(meta["artifacts"][0]["title"], "Plano de Q4");
        let bare = Quoted {
            id: "m2".to_owned(),
            body: "Esto es lo dicho".to_owned(),
            meta: Some(json!({ "voice": { "clipId": "v2", "durationMs": 1_000 } })),
            ..Quoted::default()
        };
        let meta = local_meta(Some(&bare), "Nina", &[]);
        assert_eq!(meta["replyTo"]["excerpt"], "");
        assert_eq!(meta["replyTo"]["media"], "voice");
        assert!(meta.get("artifacts").is_none());
        let meta = local_meta(None, "Nina", &files);
        assert!(meta.get("replyTo").is_none());
        assert_eq!(meta["artifacts"].as_array().map(Vec::len), Some(1));
        assert_eq!(local_meta(None, "Nina", &[]), json!({}));
        // a quoted GIF names it
        let gif =
            Quoted { id: "m3".to_owned(), meta: Some(json!({ "media": { "kind": "gif" } })), ..Quoted::default() };
        assert_eq!(local_meta(Some(&gif), "Nina", &[])["replyTo"]["media"], "gif");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["excerpt"], 200);
        assert_eq!(state["paths"]["channel"], format!("/org/{ORG}/c/{CHANNEL}?m={MESSAGE}"));
        assert_eq!(state["paths"]["thread"], format!("/org/{ORG}/threads/{THREAD}?m={MESSAGE}"));
        assert_eq!(state["paths"]["root"], format!("/org/{ORG}/c/{CHANNEL}?m={THREAD}"));
        assert_eq!(state["paths"]["latest"], format!("/org/{ORG}/drive?artifact={ARTIFACT}"));
        assert_eq!(state["links"]["channel"], CHANNEL);
        assert_eq!(state["links"]["thread"], THREAD);
        assert_eq!(state["links"]["remote"], true);
        assert_eq!(state["links"]["foreign"], false);
        assert_eq!(state["links"]["bad"], true);
        assert_eq!(state["links"]["file"], json!({ "artifact": ARTIFACT, "version": 3 }));
        assert_eq!(state["links"]["api"], 7);
        assert_eq!(
            state["keys"],
            json!(["messageRefs.noAccess", "messageRefs.dmLabel", "messageRefs.threadLabel", "messageRefs.label"])
        );
        assert_eq!(state["excerpt"]["short"], "Hola");
        assert_eq!(state["excerpt"]["long"], 200);
        assert_eq!(state["reply"]["author"], "agent");
        assert_eq!(state["reply"]["media"], "gif");
        assert_eq!(state["reply"]["deleted"], true);
        assert_eq!(state["reply"]["plain"], "person");
        assert_eq!(state["reply"]["bad"], true);
        assert_eq!(state["media"], json!(["gif", "image", "voice", null]));
        assert_eq!(state["local"]["excerpt"], "Hola");
        assert_eq!(state["local"]["bareExcerpt"], "");
        assert_eq!(state["local"]["bareMedia"], "voice");
        assert_eq!(state["local"]["none"], json!({}));
        assert_eq!(state["checks"]["origin"], json!([true, true, false]));
        assert_eq!(state["checks"]["version"], json!([3, null, null, null]));
        assert_eq!(state["checks"]["param"], json!(["2", null]));
        assert_eq!(state["line"], "200 · agent");
    }
}
