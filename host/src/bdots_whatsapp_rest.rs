#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from the REST half of Coucou's `NotchBuddy/Sources/App/WhatsAppGateway.swift`: what
//! GOWA and OpenWA answer when they are asked about their device, their QR, their chats and their messages,
//! and which GOWA release fits this Mac.
//!
//! A device is the logged-in one when there is one, else the first; a link with no JID is waiting for its QR.
//! The QR is fetched from the gateway itself, never from another host the link may name. A release's checksum
//! comes from the checksums file when it has the asset, else from GitHub's own digest, and only GitHub may
//! serve the download. Only `botInsights` uses this.
//!
//! `bdots_whatsapp_gateway` reads the deliveries; this reads the answers to the calls around them.

use crate::bdots_whatsapp_gateway::{Incoming, Media, is_group, mentions_user};
use serde_json::{Value, json};

/// Where GOWA publishes its releases.
pub const GOWA_RELEASES_URL: &str =
    "https://api.github.com/repos/aldinokemal/go-whatsapp-web-multidevice/releases/latest";

/// How long a QR lasts when the answer does not say.
pub const DEFAULT_QR_SECONDS: i64 = 30;

/// The port GOWA listens on when nothing was chosen.
pub const DEFAULT_PORT: u16 = 3000;

/// The macOS checksums file a release carries.
pub const CHECKSUMS_NAME: &str = "checksums-macos.txt";

/// The hosts that may serve a GOWA download; any `.githubusercontent.com` may too.
pub const ALLOWED_HOSTS: [&str; 2] = ["github.com", "api.github.com"];

/// How a link reads.
pub const LINKS: [&str; 3] = ["connected", "needsQR", "connecting"];

/// The states an OpenWA session may be in.
pub const OPENWA_STATUSES: [&str; 8] =
    ["created", "initializing", "qr_ready", "authenticating", "ready", "disconnected", "action_required", "failed"];

/// The OpenWA states that must be started before a QR can come.
pub const OPENWA_NEEDS_START: [&str; 3] = ["created", "disconnected", "failed"];

/// One file of a GOWA release.
#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: i64,
    /// "sha256:<hex>" when GitHub gives it.
    pub digest: Option<String>,
}

/// A stored message, with the chat's name when it is a group.
#[derive(Clone, Debug, PartialEq)]
pub struct Stored {
    pub message: Incoming,
    pub chat_name: Option<String>,
}

/// The `results` of GOWA's envelope.
pub fn results(value: &Value) -> Option<&Value> {
    value.get("results")
}

/// The path of an address, without its host or its query.
pub fn url_path(link: &str) -> Option<&str> {
    let rest = link.split_once("://").map_or(link, |(_, rest)| rest);
    let slash = rest.find('/')?;
    let path = &rest[slash..];
    let end = path.find(|ch: char| ch == '?' || ch == '#').unwrap_or(path.len());
    let path = &path[..end];
    if path.is_empty() || path == "/" { None } else { Some(path) }
}

/// The device Coucou uses: the logged-in one first, else the first one.
pub fn device(value: &Value) -> Option<(String, &'static str, Option<String>)> {
    let list = results(value)?.as_array()?;
    let pick = list
        .iter()
        .find(|entry| entry.get("state").and_then(Value::as_str) == Some("logged_in"))
        .or_else(|| list.first())?;
    let id = pick.get("id").and_then(Value::as_str).filter(|id| !id.is_empty())?;
    let jid = pick.get("jid").and_then(Value::as_str).filter(|jid| !jid.is_empty()).map(str::to_owned);
    let state = pick.get("state").and_then(Value::as_str);
    let link = if state == Some("logged_in") {
        "connected"
    } else if jid.is_none() {
        "needsQR"
    } else {
        "connecting"
    };
    Some((id.to_owned(), link, jid))
}

/// The QR's path, to fetch from the gateway itself, and how long it lasts.
pub fn qr_path(value: &Value) -> Option<(String, i64)> {
    let result = results(value)?;
    let link = result.get("qr_link").and_then(Value::as_str)?;
    let path = url_path(link)?;
    let seconds = result.get("qr_duration").and_then(Value::as_i64).unwrap_or(DEFAULT_QR_SECONDS);
    Some((path.to_owned(), seconds))
}

/// The arguments GOWA is started with: on this Mac only, on that port, no media kept.
pub fn launch_arguments(port: u16) -> Vec<String> {
    vec![
        "rest".to_owned(),
        "--host=127.0.0.1".to_owned(),
        format!("--port={port}"),
        "--auto-download-media=false".to_owned(),
    ]
}

/// The error code of a refused call.
pub fn error_code(value: &Value) -> Option<String> {
    value.get("code").and_then(Value::as_str).filter(|code| !code.is_empty()).map(str::to_owned)
}

/// The chats of an answer: their JID, their name and when they last spoke.
pub fn chats(value: &Value) -> Vec<(String, String, String)> {
    let Some(list) = results(value).and_then(|result| result.get("data")).and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|chat| {
            let jid = chat.get("jid").and_then(Value::as_str).filter(|jid| !jid.is_empty())?;
            let name = chat.get("name").and_then(Value::as_str).unwrap_or("").to_owned();
            let last = chat.get("last_message_time").and_then(Value::as_str).unwrap_or("").to_owned();
            Some((jid.to_owned(), name, last))
        })
        .collect()
}

/// The stored media a message declares.
pub fn stored_media(kind: Option<&str>, filename: Option<&str>) -> Media {
    let media = match kind.unwrap_or("") {
        "" => "none",
        "image" => "image",
        "video" | "video_note" => "video",
        "audio" => "voice",
        "document" => "document",
        "sticker" => "sticker",
        _ => "other",
    };
    Media { kind: media.to_owned(), filename: filename.map(str::to_owned) }
}

/// The stored messages of an answer, newest first as the gateway sends them.
pub fn messages(value: &Value, me: Option<&str>) -> Vec<Stored> {
    let Some(result) = results(value) else {
        return Vec::new();
    };
    let chat_name = result
        .get("chat_info")
        .and_then(|info| info.get("name"))
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .map(str::to_owned);
    let Some(list) = result.get("data").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|message| {
            let id = message.get("id").and_then(Value::as_str)?;
            let chat = message.get("chat_jid").and_then(Value::as_str)?;
            let text = message.get("content").and_then(Value::as_str).unwrap_or("").to_owned();
            let sender = message
                .get("sender_jid")
                .and_then(Value::as_str)
                .filter(|sender| !sender.is_empty())
                .unwrap_or(chat)
                .to_owned();
            let sender_name = message
                .get("sender_display_name")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
                .unwrap_or("")
                .to_owned();
            let media = stored_media(
                message.get("media_type").and_then(Value::as_str),
                message.get("filename").and_then(Value::as_str).filter(|name| !name.is_empty()),
            );
            let group = is_group(chat);
            Some(Stored {
                message: Incoming {
                    id: id.to_owned(),
                    chat: chat.to_owned(),
                    sender,
                    sender_name,
                    text: text.clone(),
                    media,
                    from_me: message.get("is_from_me").and_then(Value::as_bool).unwrap_or(false),
                    mentions_me: group && me.is_some_and(|me| mentions_user(&text, me)),
                },
                chat_name: if group { chat_name.clone() } else { None },
            })
        })
        .collect()
}

/// The version of a GOWA release and its files.
pub fn release(value: &Value) -> Option<(String, Vec<Asset>)> {
    let tag = value.get("tag_name").and_then(Value::as_str)?;
    let list = value.get("assets").and_then(Value::as_array)?;
    let assets: Vec<Asset> = list
        .iter()
        .filter_map(|asset| {
            let name = asset.get("name").and_then(Value::as_str)?;
            let url = asset.get("browser_download_url").and_then(Value::as_str)?;
            Some(Asset {
                name: name.to_owned(),
                url: url.to_owned(),
                size: asset.get("size").and_then(Value::as_i64).unwrap_or(0),
                digest: asset.get("digest").and_then(Value::as_str).map(str::to_owned),
            })
        })
        .collect();
    let version = tag.strip_prefix('v').unwrap_or(tag).to_owned();
    Some((version, assets))
}

/// The zip for this Mac, and the checksums file when the release carries one.
pub fn pick<'a>(assets: &'a [Asset], arch: &str) -> Option<(&'a Asset, Option<&'a Asset>)> {
    let suffix = format!("_darwin_{arch}.zip");
    let zip = assets.iter().find(|asset| asset.name.starts_with("whatsapp_") && asset.name.ends_with(&suffix))?;
    let checksums = assets.iter().find(|asset| asset.name == CHECKSUMS_NAME);
    Some((zip, checksums))
}

/// The binary's name inside the zip.
pub fn binary_name(arch: &str) -> String {
    format!("darwin-{arch}")
}

/// Whether a text is 64 lowercase hex characters.
fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.chars().all(|ch| ch.is_ascii_hexdigit())
}

/// The SHA-256 of an asset: from the checksums file, else from GitHub's own digest.
pub fn expected_sha256(asset: &Asset, checksums: Option<&str>) -> Option<String> {
    for line in checksums.unwrap_or("").lines() {
        let mut parts = line.split_whitespace();
        let (Some(hash), Some(name)) = (parts.next(), parts.next()) else {
            continue;
        };
        if name == asset.name.as_str() && parts.next().is_none() && is_sha256_hex(hash) {
            return Some(hash.to_lowercase());
        }
    }
    let digest = asset.digest.as_deref()?;
    digest.strip_prefix("sha256:").filter(|hash| is_sha256_hex(hash)).map(str::to_lowercase)
}

/// Whether only GitHub may serve the download.
pub fn allowed_host(host: Option<&str>) -> bool {
    let Some(host) = host else {
        return false;
    };
    let host = host.to_lowercase();
    ALLOWED_HOSTS.contains(&host.as_str()) || host.ends_with(".githubusercontent.com")
}

/// An OpenWA session: its id, its status and its phone.
pub fn openwa_session(value: &Value) -> Option<(String, String, Option<String>)> {
    let id = value.get("id").and_then(Value::as_str).filter(|id| !id.is_empty())?;
    let status = value.get("status").and_then(Value::as_str).unwrap_or("").to_owned();
    let phone = value.get("phone").and_then(Value::as_str).filter(|phone| !phone.is_empty()).map(str::to_owned);
    Some((id.to_owned(), status, phone))
}

/// How an OpenWA session's status reads, and who it is.
pub fn openwa_status(status: &str, phone: Option<&str>) -> (&'static str, Option<String>) {
    match status {
        "ready" => ("connected", phone.map(str::to_owned)),
        "qr_ready" => ("needsQR", None),
        _ => ("connecting", phone.map(str::to_owned)),
    }
}

/// Whether an OpenWA session must be started before a QR can come.
pub fn openwa_needs_start(status: &str) -> bool {
    OPENWA_NEEDS_START.contains(&status)
}

/// The base64 PNG of an OpenWA QR, when the answer carries one.
pub fn openwa_qr_payload(value: &Value) -> Option<String> {
    let code = value.get("qrCode").and_then(Value::as_str)?;
    let payload = code.strip_prefix("data:image/png;base64,")?;
    if payload.is_empty() { None } else { Some(payload.to_owned()) }
}

/// Summary rows for the card.
pub fn summary(link: &str, chats: usize, assets: usize) -> Vec<(&'static str, String)> {
    vec![
        ("link", link.to_owned()),
        ("chats", chats.to_string()),
        ("assets", assets.to_string()),
        ("arch", "arm64".to_owned()),
    ]
}

/// The state the card reads.
pub fn view(device_answer: &Value, release_answer: &Value) -> Value {
    let device = device(device_answer);
    let release = release(release_answer);
    json!({
        "device": device.as_ref().map(|(id, _, _)| id.clone()),
        "link": device.as_ref().map(|(_, link, _)| *link),
        "me": device.and_then(|(_, _, jid)| jid),
        "chats": chats(device_answer).len(),
        "version": release.as_ref().map(|(version, _)| version.clone()),
        "assets": release.as_ref().map(|(_, assets)| assets.len()),
        "line": device_answer.get("results").and_then(Value::as_array).map_or(0, Vec::len),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device_answer(state: &str, jid: Option<&str>) -> Value {
        json!({
            "results": [
                {"id": "first", "state": "connecting", "jid": "111@s.whatsapp.net"},
                {"id": "second", "state": state, "jid": jid}
            ]
        })
    }

    fn release_answer() -> Value {
        json!({
            "tag_name": "v8.5.0",
            "assets": [
                {"name": "whatsapp_8.5.0_darwin_arm64.zip", "browser_download_url": "https://github.com/a/b.zip", "size": 1234, "digest": "sha256:aaaa"},
                {"name": "whatsapp_8.5.0_darwin_amd64.zip", "browser_download_url": "https://github.com/a/c.zip", "size": 1200},
                {"name": "checksums-macos.txt", "browser_download_url": "https://github.com/a/d.txt", "size": 90}
            ]
        })
    }

    #[test]
    fn constants() {
        assert_eq!(DEFAULT_QR_SECONDS, 30);
        assert_eq!(DEFAULT_PORT, 3000);
        assert_eq!(CHECKSUMS_NAME, "checksums-macos.txt");
        assert_eq!(ALLOWED_HOSTS, ["github.com", "api.github.com"]);
        assert_eq!(LINKS.len(), 3);
        assert_eq!(OPENWA_STATUSES.len(), 8);
        assert_eq!(OPENWA_NEEDS_START.len(), 3);
    }

    #[test]
    fn the_path_of_an_address() {
        assert_eq!(url_path("http://127.0.0.1:3000/qr/abc.png"), Some("/qr/abc.png"));
        assert_eq!(url_path("https://host:3000/devices/1/login?x=2"), Some("/devices/1/login"));
        assert_eq!(url_path("http://host:3000/"), None);
        assert_eq!(url_path("http://host:3000"), None);
        assert_eq!(url_path("nonsense"), None);
    }

    #[test]
    fn the_device() {
        // the logged-in one wins over the first
        let answer = device_answer("logged_in", Some("222@s.whatsapp.net"));
        let (id, link, jid) = device(&answer).unwrap();
        assert_eq!(id, "second");
        assert_eq!(link, "connected");
        assert_eq!(jid.as_deref(), Some("222@s.whatsapp.net"));
        // connecting without a JID is waiting for its QR
        assert_eq!(device(&device_answer("connecting", None)).unwrap().1, "needsQR");
        // logged in without a JID is still waiting (a stale answer)
        assert_eq!(device(&device_answer("logged_in", None)).unwrap().1, "connected");
        assert_eq!(device(&device_answer("weird", Some("1@s.whatsapp.net"))).unwrap().1, "connecting");
        // no list, or a device without an id
        assert!(device(&json!({"results": []})).is_none());
        assert!(device(&json!({"results": [{"state": "logged_in"}]})).is_none());
        assert!(device(&json!({})).is_none());
    }

    #[test]
    fn the_qr_and_the_call() {
        let answer =
            json!({"results": {"device_id": "1", "qr_link": "http://127.0.0.1:3000/qr/abc.png", "qr_duration": 45}});
        assert_eq!(qr_path(&answer), Some(("/qr/abc.png".to_owned(), 45)));
        // the duration falls back, and a link with no path is nothing
        let answer = json!({"results": {"qr_link": "http://127.0.0.1:3000/qr.png"}});
        assert_eq!(qr_path(&answer), Some(("/qr.png".to_owned(), DEFAULT_QR_SECONDS)));
        assert!(qr_path(&json!({"results": {"qr_link": "http://host:3000"}})).is_none());
        assert_eq!(error_code(&json!({"code": "ALREADY_LOGGED_IN"})), Some("ALREADY_LOGGED_IN".to_owned()));
        assert_eq!(error_code(&json!({"code": ""})), None);
        // the arguments keep it local, on the port, and keep no media
        assert_eq!(launch_arguments(3001), ["rest", "--host=127.0.0.1", "--port=3001", "--auto-download-media=false"]);
        assert_eq!(launch_arguments(DEFAULT_PORT)[2], "--port=3000");
    }

    #[test]
    fn the_chats() {
        let answer = json!({"results": {"data": [
            {"jid": "1@s.whatsapp.net", "name": "Tana", "last_message_time": "2026-12-10T10:00:00Z"},
            {"name": "no jid"},
            {"jid": "", "name": "empty"},
            {"jid": "2@g.us"}
        ]}});
        let chats = chats(&answer);
        assert_eq!(chats.len(), 2);
        assert_eq!(chats[0], ("1@s.whatsapp.net".to_owned(), "Tana".to_owned(), "2026-12-10T10:00:00Z".to_owned()));
        assert_eq!(chats[1].1, "");
        assert!(chats(&json!({})).is_empty());
    }

    #[test]
    fn the_stored_messages() {
        let answer = json!({"results": {
            "chat_info": {"name": "Team"},
            "data": [
                {"id": "m1", "chat_jid": "1@g.us", "sender_jid": "2@s.whatsapp.net", "sender_display_name": "Tana", "content": "hi @3", "media_type": "document", "filename": "a.pdf"},
                {"id": "m2", "chat_jid": "4@s.whatsapp.net", "content": "direct", "is_from_me": true}
            ]
        }});
        let stored = messages(&answer, Some("3@s.whatsapp.net"));
        assert_eq!(stored.len(), 2);
        assert_eq!(stored[0].message.sender_name, "Tana");
        assert_eq!(stored[0].message.media.kind, "document");
        assert_eq!(stored[0].message.media.filename.as_deref(), Some("a.pdf"));
        assert_eq!(stored[0].chat_name.as_deref(), Some("Team"));
        assert!(stored[0].message.mentions_me);
        // a direct chat has no chat name, and "from me" is read
        assert!(stored[1].chat_name.is_none());
        assert!(stored[1].message.from_me);
        assert!(!stored[1].message.mentions_me);
        assert!(messages(&json!({}), None).is_empty());
    }

    #[test]
    fn the_media_of_a_stored_message() {
        assert_eq!(stored_media(None, None).kind, "none");
        assert_eq!(stored_media(Some(""), None).kind, "none");
        assert_eq!(stored_media(Some("video_note"), None).kind, "video");
        assert_eq!(stored_media(Some("audio"), None).kind, "voice");
        assert_eq!(stored_media(Some("document"), Some("x.pdf")).filename.as_deref(), Some("x.pdf"));
        assert_eq!(stored_media(Some("call"), None).kind, "other");
    }

    #[test]
    fn the_release() {
        let (version, assets) = release(&release_answer()).unwrap();
        assert_eq!(version, "8.5.0");
        assert_eq!(assets.len(), 3);
        assert_eq!(assets[0].size, 1234);
        assert_eq!(assets[0].digest.as_deref(), Some("sha256:aaaa"));
        // the tag without a v stays as it is
        assert_eq!(release(&json!({"tag_name": "1.0.0", "assets": []})).unwrap().0, "1.0.0");
        assert!(release(&json!({"assets": []})).is_none());
        // this Mac's zip and the checksums file
        let (zip, checksums) = pick(&assets, "arm64").unwrap();
        assert_eq!(zip.name, "whatsapp_8.5.0_darwin_arm64.zip");
        assert_eq!(checksums.unwrap().name, CHECKSUMS_NAME);
        assert!(pick(&assets, "riscv64").is_none());
        assert_eq!(binary_name("arm64"), "darwin-arm64");
    }

    #[test]
    fn the_checksum_of_a_download() {
        let (_, assets) = release(&release_answer()).unwrap();
        let zip = &assets[0];
        // from the checksums file, when the line names it
        let hash = "b".repeat(64);
        let checksums = format!("{hash}  {}\n{}  other.zip\n", zip.name, "c".repeat(64));
        assert_eq!(expected_sha256(zip, Some(&checksums)).as_deref(), Some(hash.as_str()));
        // a line that does not name it, or a short hash, is not it
        assert_eq!(expected_sha256(zip, Some("abc  other.zip")), None);
        assert_eq!(expected_sha256(zip, Some(&format!("abc  {}", zip.name))), None);
        // else GitHub's own digest
        let mut with_digest = zip.clone();
        with_digest.digest = Some(format!("sha256:{}", "d".repeat(64)));
        assert_eq!(expected_sha256(&with_digest, None).as_deref(), Some("d".repeat(64).as_str()));
        // a digest that is not a SHA-256 is not trusted
        assert_eq!(expected_sha256(&Asset { digest: Some("sha256:short".to_owned()), ..zip.clone() }, None), None);
        assert_eq!(expected_sha256(&Asset { digest: None, ..zip.clone() }, None), None);
    }

    #[test]
    fn the_hosts() {
        assert!(allowed_host(Some("github.com")));
        assert!(allowed_host(Some("API.GitHub.com")));
        assert!(allowed_host(Some("objects.githubusercontent.com")));
        assert!(!allowed_host(Some("githubusercontent.com")));
        assert!(!allowed_host(Some("evil.test")));
        assert!(!allowed_host(None));
    }

    #[test]
    fn the_openwa_session() {
        let session = openwa_session(&json!({"id": "uuid", "status": "ready", "phone": "33612345678"})).unwrap();
        assert_eq!(session.0, "uuid");
        assert_eq!(session.1, "ready");
        assert_eq!(session.2.as_deref(), Some("33612345678"));
        assert!(openwa_session(&json!({"status": "ready"})).is_none());
        assert_eq!(openwa_status("ready", Some("1")), ("connected", Some("1".to_owned())));
        assert_eq!(openwa_status("qr_ready", Some("1")), ("needsQR", None));
        assert_eq!(openwa_status("initializing", None), ("connecting", None));
        assert!(openwa_needs_start("created"));
        assert!(openwa_needs_start("failed"));
        assert!(!openwa_needs_start("ready"));
        // the QR's PNG bytes, without the data URL prefix
        assert_eq!(openwa_qr_payload(&json!({"qrCode": "data:image/png;base64,AAAA"})).as_deref(), Some("AAAA"));
        assert_eq!(openwa_qr_payload(&json!({"qrCode": "data:image/png;base64,"})), None);
        assert_eq!(openwa_qr_payload(&json!({"qrCode": "plain"})), None);
    }

    #[test]
    fn the_state() {
        let state = view(&device_answer("logged_in", Some("222@s.whatsapp.net")), &release_answer());
        assert_eq!(state["device"], "second");
        assert_eq!(state["link"], "connected");
        assert_eq!(state["me"], "222@s.whatsapp.net");
        assert_eq!(state["chats"], 0);
        assert_eq!(state["version"], "8.5.0");
        assert_eq!(state["assets"], 3);
        assert_eq!(state["line"], 2);
        assert_eq!(summary("connected", 3, 3).len(), 4);
        assert_eq!(summary("connected", 3, 3)[1].1, "3");
    }
}
