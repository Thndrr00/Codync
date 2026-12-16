#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/WhatsAppGateway.swift`: what the two local
//! WhatsApp gateways send and answer — the HMAC signature over a delivery, the delivery itself turned into a
//! message, and the media each kind carries.
//!
//! Both gateways sign the raw body with HMAC-SHA256 and send `sha256=<hex>` in their own header, so a
//! delivery is only read when it carries the signature the secret gives. GOWA names its fields one way and
//! OpenWA another; both become the same small message, and anything that is not a message (a receipt, a
//! reaction, a test ping) is ignored. Only `botInsights` uses this.
//!
//! `bdots_whatsapp` draws the app's side of the same gateway; this reads the wire.

use serde_json::Value;
use serde_json::json;
use sha2::{Digest, Sha256};

/// The two gateway kinds.
pub const KINDS: [&str; 2] = ["gowa", "openwa"];

/// Each kind's name, default URL and signature header.
pub const KIND_INFO: [(&str, &str, &str); 2] = [
    ("gowa", "http://127.0.0.1:3000", "x-hub-signature-256"),
    ("openwa", "http://127.0.0.1:2785", "x-openwa-signature"),
];

/// The media a message may carry.
pub const MEDIA: [&str; 10] =
    ["none", "image", "video", "audio", "voice", "document", "sticker", "location", "contact", "other"];

/// What every signature starts with.
pub const SIGNATURE_PREFIX: &str = "sha256=";

/// The media of a message, and the file it names when it is a document.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Media {
    pub kind: String,
    pub filename: Option<String>,
}

/// A delivered message, whichever gateway sent it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Incoming {
    pub id: String,
    pub chat: String,
    pub sender: String,
    pub sender_name: String,
    pub text: String,
    pub media: Media,
    pub from_me: bool,
    pub mentions_me: bool,
}

/// Whether a name is one of the gateways.
pub fn is_kind(kind: &str) -> bool {
    KINDS.contains(&kind)
}

/// How a gateway is named.
pub fn kind_name(kind: &str) -> &'static str {
    if kind == "openwa" { "OpenWA" } else { "GOWA" }
}

/// The URL a gateway listens on by default.
pub fn default_url(kind: &str) -> &'static str {
    KIND_INFO.iter().find(|(known, _, _)| *known == kind).map_or("", |(_, url, _)| *url)
}

/// The header that carries a delivery's signature, lowercased.
pub fn signature_header(kind: &str) -> &'static str {
    KIND_INFO.iter().find(|(known, _, _)| *known == kind).map_or("", |(_, _, header)| *header)
}

/// The HMAC-SHA256 of a body, as lowercased hex.
fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut key_block = [0u8; BLOCK];
    if key.len() > BLOCK {
        key_block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let inner_key: Vec<u8> = key_block.iter().map(|byte| byte ^ 0x36).collect();
    let mut inner = Sha256::new();
    inner.update(&inner_key);
    inner.update(message);
    let inner = inner.finalize();
    let outer_key: Vec<u8> = key_block.iter().map(|byte| byte ^ 0x5c).collect();
    let mut outer = Sha256::new();
    outer.update(&outer_key);
    outer.update(inner);
    let digest = outer.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Bytes as lowercased hex.
fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// The signature a body carries: "sha256=<hex>".
pub fn delivery_signature(body: &[u8], secret: &str) -> String {
    format!("{SIGNATURE_PREFIX}{}", hex(&hmac_sha256(secret.as_bytes(), body)))
}

/// Whether two signatures match, without stopping at the first difference.
pub fn constant_time_equal(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        difference |= a ^ b;
    }
    difference == 0
}

/// Whether a delivery carries the signature the secret gives.
pub fn verify_delivery(kind: &str, headers: &[(String, String)], body: &[u8], secret: &str) -> bool {
    if secret.is_empty() {
        return false;
    }
    let header = signature_header(kind);
    let Some(sent) = headers.iter().find(|(name, _)| name.eq_ignore_ascii_case(header)).map(|(_, value)| value) else {
        return false;
    };
    if !sent.starts_with(SIGNATURE_PREFIX) {
        return false;
    }
    constant_time_equal(sent, &delivery_signature(body, secret))
}

/// Whether a chat is a group, from its JID.
pub fn is_group(chat: &str) -> bool {
    chat.ends_with("@g.us")
}

/// Whether two JIDs are the same person, whatever the device suffix.
pub fn same_user(left: &str, right: &str) -> bool {
    let local = |jid: &str| jid.split('@').next().unwrap_or(jid).split(':').next().unwrap_or(jid).to_lowercase();
    local(left) == local(right)
}

/// Whether a text names a person: "@<their number>" appears in it.
pub fn mentions_user(text: &str, me: &str) -> bool {
    let local = me.split('@').next().unwrap_or(me);
    let local = local.split(':').next().unwrap_or(local);
    !local.is_empty() && text.contains(&format!("@{local}"))
}

/// A non-empty string from a value, if it is one.
fn text_of(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).filter(|text| !text.is_empty()).map(str::to_owned)
}

/// The media GOWA puts under its own keys.
pub fn gowa_media(payload: &Value) -> Media {
    let has = |key: &str| payload.get(key).is_some_and(|value| !value.is_null());
    if has("image") {
        return Media { kind: "image".to_owned(), filename: None };
    }
    if has("video") || has("video_note") {
        return Media { kind: "video".to_owned(), filename: None };
    }
    if has("audio") {
        return Media { kind: "voice".to_owned(), filename: None };
    }
    if has("document") {
        let name = payload
            .get("document")
            .and_then(|document| document.get("filename"))
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
            .map(str::to_owned);
        return Media { kind: "document".to_owned(), filename: name };
    }
    if has("sticker") {
        return Media { kind: "sticker".to_owned(), filename: None };
    }
    if has("location") || has("live_location") {
        return Media { kind: "location".to_owned(), filename: None };
    }
    if has("contact") || has("contacts_array") {
        return Media { kind: "contact".to_owned(), filename: None };
    }
    if has("poll") {
        return Media { kind: "other".to_owned(), filename: None };
    }
    Media { kind: "none".to_owned(), filename: None }
}

/// The media OpenWA's `type` names.
pub fn openwa_media(kind: &str, filename: Option<&str>) -> Media {
    let media = match kind {
        "text" | "" => "none",
        "image" => "image",
        "video" => "video",
        "audio" => "audio",
        "voice" => "voice",
        "document" => "document",
        "sticker" => "sticker",
        "location" => "location",
        "contact" => "contact",
        _ => "other",
    };
    Media { kind: media.to_owned(), filename: filename.map(str::to_owned) }
}

/// The message a GOWA delivery holds, when it holds one.
pub fn parse_gowa(value: &Value, me: Option<&str>) -> Option<Incoming> {
    if value.get("event").and_then(Value::as_str) != Some("message") {
        return None;
    }
    let payload = value.get("payload")?;
    let id = text_of(payload, "id")?;
    let chat = text_of(payload, "chat_id")?;
    let sender = text_of(payload, "from").unwrap_or_else(|| chat.clone());
    let sender_name =
        text_of(payload, "sender_display_name").or_else(|| text_of(payload, "from_name")).unwrap_or_default();
    let text = text_of(payload, "body").unwrap_or_default();
    let mine = me.map(str::to_owned).or_else(|| text_of(value, "device_id"));
    let mentions_me = is_group(&chat) && mine.is_some_and(|mine| mentions_user(&text, &mine));
    Some(Incoming {
        id,
        chat,
        sender,
        sender_name,
        text,
        media: gowa_media(payload),
        from_me: payload.get("is_from_me").and_then(Value::as_bool).unwrap_or(false),
        mentions_me,
    })
}

/// The message an OpenWA delivery holds, when it holds one.
pub fn parse_openwa(value: &Value, me: Option<&str>) -> Option<Incoming> {
    let event = value.get("event").and_then(Value::as_str)?;
    if event != "message.received" && event != "message.sent" {
        return None;
    }
    let data = value.get("data")?;
    let id = text_of(data, "id")?;
    let chat = text_of(data, "chatId").or_else(|| text_of(data, "from"))?;
    let kind = data.get("type").and_then(Value::as_str).unwrap_or("text");
    if kind == "revoked" {
        return None;
    }
    let from_me = data.get("fromMe").and_then(Value::as_bool).unwrap_or(event == "message.sent");
    let contact = data.get("contact");
    let sender_name = contact
        .and_then(|contact| text_of(contact, "name"))
        .or_else(|| contact.and_then(|contact| text_of(contact, "pushName")))
        .unwrap_or_default();
    let media_name = data.get("media").and_then(|media| text_of(media, "filename"));
    let text = text_of(data, "body").unwrap_or_default();
    let group = data.get("isGroup").and_then(Value::as_bool).unwrap_or_else(|| is_group(&chat));
    let mentioned = data
        .get("mentionedIds")
        .and_then(Value::as_array)
        .is_some_and(|ids| ids.iter().filter_map(Value::as_str).any(|id| me.is_some_and(|me| same_user(id, me))));
    let mentions_me = group && me.is_some_and(|me| mentioned || mentions_user(&text, me));
    Some(Incoming {
        id,
        chat: chat.clone(),
        sender: text_of(data, "author").or_else(|| text_of(data, "from")).unwrap_or(chat),
        sender_name,
        text,
        media: openwa_media(kind, media_name.as_deref()),
        from_me,
        mentions_me,
    })
}

/// The message a delivery of that kind holds, when it holds one.
pub fn parse(kind: &str, value: &Value, me: Option<&str>) -> Option<Incoming> {
    match kind {
        "gowa" => parse_gowa(value, me),
        "openwa" => parse_openwa(value, me),
        _ => None,
    }
}

/// Summary rows for the card.
pub fn summary(incoming: &Incoming) -> Vec<(&'static str, String)> {
    vec![
        ("chat", incoming.chat.clone()),
        ("sender", incoming.sender_name.clone()),
        ("media", incoming.media.kind.clone()),
        ("fromMe", incoming.from_me.to_string()),
        ("mentions", incoming.mentions_me.to_string()),
    ]
}

/// The state the card reads.
pub fn view(kind: &str, value: &Value, me: Option<&str>) -> Value {
    let incoming = parse(kind, value, me);
    json!({
        "kind": kind,
        "name": kind_name(kind),
        "url": default_url(kind),
        "header": signature_header(kind),
        "received": incoming.is_some(),
        "chat": incoming.as_ref().map(|message| message.chat.clone()),
        "sender": incoming.as_ref().map(|message| message.sender_name.clone()),
        "media": incoming.as_ref().map(|message| message.media.kind.clone()),
        "fromMe": incoming.as_ref().map(|message| message.from_me),
        "mentions": incoming.as_ref().map(|message| message.mentions_me),
        "line": incoming.as_ref().map(|message| format!("{} · {}", message.sender_name, message.text)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect()
    }

    #[test]
    fn constants() {
        assert_eq!(KINDS, ["gowa", "openwa"]);
        assert_eq!(KIND_INFO.len(), 2);
        assert_eq!(MEDIA.len(), 10);
        assert_eq!(SIGNATURE_PREFIX, "sha256=");
    }

    #[test]
    fn the_gateways() {
        assert!(is_kind("gowa"));
        assert!(is_kind("openwa"));
        assert!(!is_kind("other"));
        assert_eq!(kind_name("gowa"), "GOWA");
        assert_eq!(kind_name("openwa"), "OpenWA");
        assert_eq!(default_url("gowa"), "http://127.0.0.1:3000");
        assert_eq!(default_url("openwa"), "http://127.0.0.1:2785");
        assert_eq!(signature_header("gowa"), "x-hub-signature-256");
        assert_eq!(signature_header("openwa"), "x-openwa-signature");
        assert_eq!(default_url("other"), "");
    }

    #[test]
    fn the_hmac_matches_the_rfc_vectors() {
        // RFC 4231, case 2
        assert_eq!(
            hex(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        // RFC 4231, case 1
        let key = [0x0b; 20];
        assert_eq!(
            hex(&hmac_sha256(&key, b"Hi There")),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
        // a key longer than the block is hashed first, and still signs
        let long = [0xaa; 131];
        assert_eq!(hex(&hmac_sha256(&long, b"Test Using Larger Than Block-Size Key - Hash Key First")).len(), 64);
        assert_eq!(
            delivery_signature(b"hello", "secret"),
            format!("sha256={}", hex(&hmac_sha256(b"secret", b"hello")))
        );
    }

    #[test]
    fn a_delivery_is_only_read_with_its_signature() {
        let body = br#"{"event":"message"}"#;
        let signed = delivery_signature(body, "s3cret");
        assert!(verify_delivery("gowa", &headers(&[("x-hub-signature-256", signed.as_str())]), body, "s3cret"));
        // the header name does not care about case
        assert!(verify_delivery("openwa", &headers(&[("X-OpenWA-Signature", signed.as_str())]), body, "s3cret"));
        // a wrong secret, a wrong body, or no signature
        assert!(!verify_delivery("gowa", &headers(&[("x-hub-signature-256", signed.as_str())]), body, "other"));
        assert!(!verify_delivery("gowa", &headers(&[("x-hub-signature-256", signed.as_str())]), b"{}", "s3cret"));
        assert!(!verify_delivery("gowa", &headers(&[]), body, "s3cret"));
        // an empty secret never verifies, and a bare hex is not a signature
        assert!(!verify_delivery("gowa", &headers(&[("x-hub-signature-256", signed.as_str())]), body, ""));
        assert!(!verify_delivery("gowa", &headers(&[("x-hub-signature-256", "abc123")]), body, "s3cret"));
        assert!(constant_time_equal("same", "same"));
        assert!(!constant_time_equal("same", "diff"));
        assert!(!constant_time_equal("a", "ab"));
    }

    #[test]
    fn a_gowa_delivery() {
        let value = json!({
            "event": "message",
            "device_id": "33612345678@s.whatsapp.net",
            "payload": {
                "id": "ABC",
                "chat_id": "1203630@g.us",
                "from": "33612345678@s.whatsapp.net",
                "sender_display_name": "Tana",
                "body": "hello @33612345678",
                "image": { "caption": "look" },
                "is_from_me": false
            }
        });
        let message = parse_gowa(&value, Some("33612345678@s.whatsapp.net")).unwrap();
        assert_eq!(message.id, "ABC");
        assert_eq!(message.chat, "1203630@g.us");
        assert_eq!(message.sender_name, "Tana");
        assert_eq!(message.media.kind, "image");
        assert!(!message.from_me);
        assert!(message.mentions_me);
        // a one-to-one chat, or another event, is not a message
        let direct = json!({"event": "message", "payload": {"id": "A", "chat_id": "33612345678@s.whatsapp.net"}});
        assert!(!parse_gowa(&direct, Some("33612345678@s.whatsapp.net")).unwrap().mentions_me);
        assert!(parse_gowa(&json!({"event": "receipt", "payload": {"id": "A", "chat_id": "B"}}), None).is_none());
        assert!(parse_gowa(&json!({"event": "message", "payload": {"chat_id": "B"}}), None).is_none());
    }

    #[test]
    fn a_gowa_document_keeps_its_name() {
        let value = json!({"event": "message", "payload": {"id": "A", "chat_id": "B", "document": {"filename": "invoice.pdf"}}});
        assert_eq!(parse_gowa(&value, None).unwrap().media.filename.as_deref(), Some("invoice.pdf"));
        // the other media kinds
        let kind = |key: &str| gowa_media(&json!({ key: {} })).kind;
        assert_eq!(kind("video_note"), "video");
        assert_eq!(kind("audio"), "voice");
        assert_eq!(kind("sticker"), "sticker");
        assert_eq!(kind("live_location"), "location");
        assert_eq!(kind("contacts_array"), "contact");
        assert_eq!(kind("poll"), "other");
        assert_eq!(gowa_media(&json!({})).kind, "none");
    }

    #[test]
    fn an_openwa_delivery() {
        let value = json!({
            "event": "message.received",
            "data": {
                "id": "XYZ",
                "chatId": "1203630@g.us",
                "author": "33612345678@s.whatsapp.net",
                "body": "hi",
                "type": "document",
                "fromMe": false,
                "isGroup": true,
                "mentionedIds": ["33612345678@s.whatsapp.net"],
                "contact": { "name": "Tana" },
                "media": { "filename": "report.pdf" }
            }
        });
        let message = parse_openwa(&value, Some("33612345678@s.whatsapp.net")).unwrap();
        assert_eq!(message.id, "XYZ");
        assert_eq!(message.sender_name, "Tana");
        assert_eq!(message.media.kind, "document");
        assert_eq!(message.media.filename.as_deref(), Some("report.pdf"));
        assert!(message.mentions_me);
        // a sent event counts as from me, and a revoked message is ignored
        let sent = json!({"event": "message.sent", "data": {"id": "S", "chatId": "A", "type": "text"}});
        assert!(parse_openwa(&sent, None).unwrap().from_me);
        let revoked = json!({"event": "message.received", "data": {"id": "R", "chatId": "A", "type": "revoked"}});
        assert!(parse_openwa(&revoked, None).is_none());
        assert!(parse_openwa(&json!({"event": "presence", "data": {}}), None).is_none());
    }

    #[test]
    fn the_media_of_openwa() {
        assert_eq!(openwa_media("text", None).kind, "none");
        assert_eq!(openwa_media("", None).kind, "none");
        assert_eq!(openwa_media("voice", None).kind, "voice");
        assert_eq!(openwa_media("audio", None).kind, "audio");
        assert_eq!(openwa_media("document", Some("a.pdf")).filename.as_deref(), Some("a.pdf"));
        assert_eq!(openwa_media("something", None).kind, "other");
    }

    #[test]
    fn the_jids() {
        assert!(is_group("1203630@g.us"));
        assert!(!is_group("33612345678@s.whatsapp.net"));
        assert!(same_user("33612345678:12@s.whatsapp.net", "33612345678@s.whatsapp.net"));
        assert!(same_user("33612345678@s.whatsapp.net", "33612345678"));
        assert!(!same_user("33612345678", "33699999999"));
        assert!(mentions_user("hello @33612345678!", "33612345678:12@s.whatsapp.net"));
        assert!(!mentions_user("hello", "33612345678"));
        assert!(!mentions_user("@", ""));
    }

    #[test]
    fn the_state() {
        let value = json!({"event": "message", "payload": {"id": "A", "chat_id": "B", "body": "hi"}});
        let state = view("gowa", &value, None);
        assert_eq!(state["kind"], "gowa");
        assert_eq!(state["name"], "GOWA");
        assert_eq!(state["header"], "x-hub-signature-256");
        assert_eq!(state["media"], "none");
        assert_eq!(state["line"], " · hi");
        let message = parse("gowa", &value, None).unwrap();
        assert_eq!(summary(&message).len(), 5);
        assert_eq!(summary(&message)[2].1, "none");
        assert!(parse("other", &value, None).is_none());
    }
}
