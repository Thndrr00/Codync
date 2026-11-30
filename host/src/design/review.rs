//! Guest review links: a person sends someone at this computer a read-only page of one artifact, and that
//! person can approve it or ask for changes without an account (`reviewerLink`).
//!
//! A link is 16 random bytes in this host's kv store, valid for seven days. It is local only: the URL names
//! `127.0.0.1`, so it works while this host runs and only from this computer. Nothing is uploaded, no account
//! is made and the cloud never sees it — share the page's URL with someone sitting at this machine.
//!
//! `reviewSla {hours}` sets how long an artifact may wait for the user's look before `reviewItems` marks it
//! overdue (`0` turns the deadline off). The deadline is a preference, not a schedule: nothing is hidden or
//! refused because of it.

use crate::chat::artifacts::{self, Approval};
use crate::hub::Hub;
use crate::store::{Store, now_ms};
use anyhow::{Context, Result, anyhow, bail, ensure};
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

pub const METHODS: &[&str] = &["reviewerLink", "reviewSla"];

/// How long a link works: seven days.
const TTL_MS: i64 = 7 * 24 * 60 * 60 * 1000;
const KEY_PREFIX: &str = "review.link.";
/// The kv key holding the review deadline, in hours (`0` is off).
const SLA_KEY: &str = "review.sla.hours";
/// The deadline an artifact waits for a review: two days.
pub const DEFAULT_SLA_HOURS: i64 = 48;
/// The longest deadline worth setting: a year.
const MAX_SLA_HOURS: i64 = 24 * 365;

/// The artifact's page, framed and made inert enough to review without changing anything: scripts may run so
/// the design renders as it does in the app, but the frame has no origin of its own and no forms.
const ARTIFACT_CSP: &str = "sandbox allow-scripts; default-src * data: blob:; \
     script-src * 'unsafe-inline' 'unsafe-eval' data: blob:; style-src * 'unsafe-inline' data:; \
     img-src * data: blob:; font-src * data:; connect-src * data: blob:;";

/// What a link points at, and when it stops working.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReviewLink {
    pub bot_id: String,
    pub artifact_id: String,
    pub created_at: i64,
    pub expires_at: i64,
}

fn key(token: &str) -> String {
    format!("{KEY_PREFIX}{token}")
}

/// Whether the link is still valid at `now` (epoch ms).
fn active(link: &ReviewLink, now: i64) -> bool {
    now < link.expires_at
}

/// The link `token` names, when it exists and hasn't expired.
fn active_at(store: &Store, token: &str, now: i64) -> Option<ReviewLink> {
    let link: ReviewLink = store.kv_get(&key(token)).and_then(|saved| serde_json::from_str(&saved).ok())?;
    active(&link, now).then_some(link)
}

/// 16 random bytes, base64url without padding: the URL-safe capability that stands in for an account.
fn new_token() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| anyhow!("could not make a review token"))?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes))
}

/// `reviewerLink {botId, artifactId}`: creates a seven-day local review link and returns its URL.
/// `reviewSla {hours?}`: reports the review deadline, and sets it when `hours` is given (`0` is off).
pub fn call(hub: &Hub, method: &str, b: &Value) -> Result<Value> {
    match method {
        "reviewSla" => {
            if let Some(requested) = b.get("hours").filter(|value| !value.is_null()) {
                let hours = requested.as_i64().context("`hours` must be a whole number of hours")?;
                ensure!((0..=MAX_SLA_HOURS).contains(&hours), "hours must be between 0 and {MAX_SLA_HOURS}");
                hub.store.kv_set(SLA_KEY, &hours.to_string())?;
            }
            Ok(json!({"hours": sla_hours(&hub.store)}))
        }
        "reviewerLink" => {
            let bot = b["botId"].as_str().context("`botId` is required")?;
            let id = b["artifactId"].as_str().context("`artifactId` is required")?;
            let (url, token, expires_at) = create(hub, bot, id)?;
            Ok(json!({"url": url, "token": token, "expiresAt": expires_at}))
        }
        other => bail!("unknown reviewer method {other}"),
    }
}

/// How long an artifact may wait for the user's look before `reviewItems` marks it overdue, in hours;
/// `0` when the deadline is off. A saved value this host doesn't understand falls back to the default.
pub fn sla_hours(store: &Store) -> i64 {
    store
        .kv_get(SLA_KEY)
        .and_then(|saved| saved.trim().parse::<i64>().ok())
        .filter(|hours| (0..=MAX_SLA_HOURS).contains(hours))
        .unwrap_or(DEFAULT_SLA_HOURS)
}

/// The seven-day local review URL for a published artifact of `bot`, made now: what `notionExport`
/// appends beside a design's summary.
pub(super) fn share_url(hub: &Hub, bot: &str, id: &str) -> Result<String> {
    Ok(create(hub, bot, id)?.0)
}

/// A new link for a published artifact: its URL, its token and when it stops working.
fn create(hub: &Hub, bot: &str, id: &str) -> Result<(String, String, i64)> {
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let artifact = artifacts::get(&hub.store, bot, id).context("unknown artifact")?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    ensure!(!artifact.is_expired(), "{}", artifacts::EXPIRED_SENTENCE);
    let token = new_token()?;
    let at = now_ms();
    let link = ReviewLink {
        bot_id: bot.to_owned(),
        artifact_id: artifact.id.clone(),
        created_at: at,
        expires_at: at.saturating_add(TTL_MS),
    };
    hub.store.kv_set(&key(&token), &serde_json::to_string(&link)?)?;
    Ok((format!("http://127.0.0.1:{}/review/{token}", hub.port), token, link.expires_at))
}

/// Forgets every link to an artifact that is going away.
pub fn forget(store: &Store, bot: &str, id: &str) -> Result<()> {
    for saved in store.kv_prefix(KEY_PREFIX) {
        let Some(link) = store.kv_get(&saved).and_then(|value| serde_json::from_str::<ReviewLink>(&value).ok()) else {
            continue;
        };
        if link.bot_id == bot && link.artifact_id == id {
            store.kv_delete(&saved)?;
        }
    }
    Ok(())
}

/// `GET /review/{token}`: the artifact, read-only, with the two decisions a guest can make.
pub async fn page(State(hub): State<Arc<Hub>>, Path(token): Path<String>) -> Response {
    let Some(link) = active_at(&hub.store, &token, now_ms()) else {
        return html(StatusCode::NOT_FOUND, error_page("This review link is unknown or has expired."));
    };
    let Ok(artifact) = artifacts::get(&hub.store, &link.bot_id, &link.artifact_id)
        .filter(artifacts::Artifact::is_public)
        .context("this artifact is gone")
    else {
        return html(StatusCode::NOT_FOUND, error_page("This artifact is gone."));
    };
    if artifact.is_expired() {
        return html(StatusCode::NOT_FOUND, error_page(artifacts::EXPIRED_SENTENCE));
    }
    html(StatusCode::OK, review_page(&token, &artifact))
}

/// `GET /review/{token}/artifact`: the artifact's own HTML, framed by the review page.
pub async fn artifact(State(hub): State<Arc<Hub>>, Path(token): Path<String>) -> Response {
    let Some(link) = active_at(&hub.store, &token, now_ms()) else {
        return (StatusCode::NOT_FOUND, "This review link is unknown or has expired.").into_response();
    };
    let Ok(artifact) = artifacts::get(&hub.store, &link.bot_id, &link.artifact_id)
        .filter(artifacts::Artifact::is_public)
        .context("this artifact is gone")
    else {
        return (StatusCode::NOT_FOUND, "This artifact is gone.").into_response();
    };
    if artifact.is_expired() {
        return (StatusCode::NOT_FOUND, artifacts::EXPIRED_SENTENCE).into_response();
    }
    let Ok(path) = artifacts::html_path(&link.bot_id, &link.artifact_id) else {
        return (StatusCode::NOT_FOUND, "This artifact is gone.").into_response();
    };
    let Ok(Ok(bytes)) = tokio::task::spawn_blocking(move || std::fs::read(path)).await else {
        return (StatusCode::NOT_FOUND, "This artifact is gone.").into_response();
    };
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    headers.insert("content-security-policy", HeaderValue::from_static(ARTIFACT_CSP));
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    (StatusCode::OK, headers, Bytes::from(bytes)).into_response()
}

/// `POST /review/{token}/decide`: `decision=approve` or `decision=changes`, from the review page's buttons.
pub async fn decide(State(hub): State<Arc<Hub>>, Path(token): Path<String>, body: Bytes) -> Response {
    let decision = match decision(&body) {
        Ok(approval) => approval,
        Err(error) => return html(StatusCode::BAD_REQUEST, error_page(&format!("{error:#}"))),
    };
    let Some(link) = active_at(&hub.store, &token, now_ms()) else {
        return html(StatusCode::NOT_FOUND, error_page("This review link is unknown or has expired."));
    };
    if artifacts::get(&hub.store, &link.bot_id, &link.artifact_id).is_some_and(|artifact| artifact.is_expired()) {
        return html(StatusCode::NOT_FOUND, error_page(artifacts::EXPIRED_SENTENCE));
    }
    match artifacts::set_approval(&hub, &link.bot_id, &link.artifact_id, decision, "Guest reviewer") {
        Ok(artifact) => {
            let verdict = match artifact.approval {
                Approval::Approved => "approved",
                Approval::InReview => "sent for review",
                Approval::ChangesRequested => "sent back for changes",
                Approval::Draft => "sent back to draft",
            };
            html(StatusCode::OK, done_page(&artifact.title, verdict))
        }
        Err(error) => html(StatusCode::NOT_FOUND, error_page(&format!("{error:#}"))),
    }
}

/// The form's `decision`: approve is the approved state, request changes sends it back for review.
fn decision(body: &[u8]) -> Result<Approval> {
    let text = std::str::from_utf8(body).context("the form body isn't text")?;
    let chosen = url::form_urlencoded::parse(text.as_bytes())
        .find(|(name, _)| name.as_ref() == "decision")
        .map(|(_, value)| value.into_owned());
    match chosen.as_deref() {
        Some("approve") => Ok(Approval::Approved),
        Some("changes") => Ok(Approval::ChangesRequested),
        Some(other) => bail!("decision must be approve or changes, not {other}"),
        None => bail!("`decision` is required"),
    }
}

/// A page of this review, never framed by another site: a guest's click can't be borrowed by a page elsewhere.
fn html(status: StatusCode, body: String) -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert("content-security-policy", HeaderValue::from_static("frame-ancestors 'none'"));
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    (status, headers, body).into_response()
}

fn review_page(token: &str, artifact: &artifacts::Artifact) -> String {
    let title = escape(&artifact.title);
    let token = escape(token);
    let status = escape(artifact.approval.label());
    format!(
        "<!doctype html><meta charset=utf-8><meta name=viewport content=\"width=device-width\">\
         <title>{title} · Codync review</title>\
         <style>\
         :root{{color-scheme:light dark}}\
         body{{margin:0;font:15px/1.45 system-ui,-apple-system,sans-serif;background:#f6f6f3;color:#17171a}}\
         header{{display:flex;gap:16px;align-items:center;justify-content:space-between;padding:14px 20px;\
         background:#fff;border-bottom:1px solid #e4e4df;flex-wrap:wrap}}\
         h1{{font-size:16px;margin:0;font-weight:600}}\
         .status{{font-size:13px;color:#6b6b70}}\
         .actions{{display:flex;gap:8px}}\
         form{{margin:0}}\
         button{{font:inherit;padding:8px 14px;border-radius:8px;border:0;cursor:pointer}}\
         .approve{{background:#17171a;color:#fff}}\
         .changes{{background:#ecece7;color:#17171a}}\
         iframe{{display:block;width:100%;height:calc(100vh - 64px);border:0;background:#fff}}\
         </style>\
         <header><div><h1>{title}</h1><div class=status>Currently: {status}</div></div>\
         <div class=actions>\
         <form method=post action=\"/review/{token}/decide\">\
         <input type=hidden name=decision value=approve><button class=approve>Approve</button></form>\
         <form method=post action=\"/review/{token}/decide\">\
         <input type=hidden name=decision value=changes><button class=changes>Request changes</button></form>\
         </div></header>\
         <iframe src=\"/review/{token}/artifact\" sandbox=\"allow-scripts\" title=\"{title}\"></iframe>"
    )
}

fn done_page(title: &str, verdict: &str) -> String {
    format!(
        "<!doctype html><meta charset=utf-8><meta name=viewport content=\"width=device-width\">\
         <title>Codync review</title>\
         <body style=\"font:16px system-ui;margin:20vh auto;max-width:30em;padding:0 16px;text-align:center\">\
         <h2>{}</h2><p>You {verdict}. You can close this tab.</p></body>",
        escape(title)
    )
}

fn error_page(message: &str) -> String {
    format!(
        "<!doctype html><meta charset=utf-8><meta name=viewport content=\"width=device-width\">\
         <title>Codync review</title>\
         <body style=\"font:16px system-ui;margin:20vh auto;max-width:30em;padding:0 16px;text-align:center\">\
         <h2>This review can't go ahead</h2><p>{}</p></body>",
        escape(message)
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::identity::Identity;
    use crate::store::BotConfig;
    use serde_json::json;
    use std::path::PathBuf;

    fn hub() -> (Arc<Hub>, PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-review-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let hub = Hub::new(
            store,
            "review-test".into(),
            Identity::load_or_create(&dir).expect("identity"),
            "token".into(),
            19222,
        );
        (hub, dir)
    }

    fn seed(hub: &Hub, id: &str, approval: &str) {
        let cfg: BotConfig = serde_json::from_value(json!({"id": "b1", "name": "Mika", "cwd": "/tmp"})).unwrap();
        hub.store.save_bot(&cfg).expect("bot");
        let artifact: artifacts::Artifact = serde_json::from_value(json!({
            "id": id, "botId": "b1", "title": "Landing page", "size": 1, "sha256": "0".repeat(64),
            "createdAt": 1, "updatedAt": 1, "approval": approval
        }))
        .unwrap();
        hub.store.kv_set(&format!("artifact.b1.{id}"), &serde_json::to_string(&artifact).unwrap()).expect("artifact");
    }

    fn put_link(store: &Store, token: &str, id: &str, expires_at: i64) {
        let link = ReviewLink { bot_id: "b1".into(), artifact_id: id.into(), created_at: 0, expires_at };
        store.kv_set(&key(token), &serde_json::to_string(&link).unwrap()).expect("link");
    }

    #[test]
    fn a_link_works_for_seven_days_and_then_stops() {
        let (hub, dir) = hub();
        let id = uuid::Uuid::new_v4().to_string();
        seed(&hub, &id, "draft");
        let answer = call(&hub, "reviewerLink", &json!({"botId": "b1", "artifactId": id})).expect("a link");
        let url = answer["url"].as_str().expect("a URL");
        assert!(url.starts_with("http://127.0.0.1:19222/review/"), "{url}");
        let token = answer["token"].as_str().expect("a token");
        let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(token).expect("base64url");
        assert_eq!(bytes.len(), 16, "a 16-byte token");
        let link = active_at(&hub.store, token, now_ms()).expect("active now");
        assert_eq!(link.expires_at - link.created_at, TTL_MS);
        assert!(active_at(&hub.store, token, link.expires_at - 1).is_some());
        assert!(active_at(&hub.store, token, link.expires_at).is_none(), "expired at its expiry");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn deciding_needs_a_live_link_and_a_known_choice() {
        let (hub, dir) = hub();
        let id = uuid::Uuid::new_v4().to_string();
        seed(&hub, &id, "in_review");
        let current = || artifacts::get(&hub.store, "b1", &id).expect("the artifact").approval;
        let decide = |token: &str, body: &'static [u8]| {
            let hub = hub.clone();
            let token = token.to_owned();
            async move { decide(State(hub), Path(token), Bytes::from_static(body)).await.status() }
        };

        assert_eq!(decide("unknown", b"decision=approve").await, StatusCode::NOT_FOUND);
        assert_eq!(current(), Approval::InReview, "an unknown link changes nothing");

        put_link(&hub.store, "expired", &id, 1);
        assert_eq!(decide("expired", b"decision=approve").await, StatusCode::NOT_FOUND);
        assert_eq!(current(), Approval::InReview, "an expired link changes nothing");

        put_link(&hub.store, "live", &id, now_ms() + TTL_MS);
        assert_eq!(decide("live", b"decision=sure").await, StatusCode::BAD_REQUEST);
        assert_eq!(decide("live", b"decision=").await, StatusCode::BAD_REQUEST);
        assert_eq!(decide("live", b"").await, StatusCode::BAD_REQUEST);
        assert_eq!(current(), Approval::InReview, "no choice changes nothing");

        assert_eq!(decide("live", b"decision=changes").await, StatusCode::OK);
        assert_eq!(current(), Approval::InReview);
        assert_eq!(decide("live", b"decision=approve").await, StatusCode::OK);
        assert_eq!(current(), Approval::Approved);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_form_accepts_only_its_two_choices() {
        assert_eq!(decision(b"decision=approve").expect("approve"), Approval::Approved);
        assert_eq!(decision(b"decision=changes").expect("changes"), Approval::ChangesRequested);
        assert!(decision(b"decision=reject").is_err());
        assert!(decision(b"x=1").is_err());
        assert!(decision(b"\xff").is_err());
    }

    fn rewrite(hub: &Hub, id: &str, change: impl FnOnce(&mut artifacts::Artifact)) {
        let mut artifact = artifacts::get(&hub.store, "b1", id).expect("the artifact");
        change(&mut artifact);
        hub.store.kv_set(&format!("artifact.b1.{id}"), &serde_json::to_string(&artifact).unwrap()).expect("artifact");
    }

    #[test]
    fn review_items_age_in_hours_and_follow_the_deadline() {
        let (hub, dir) = hub();
        let id = uuid::Uuid::new_v4().to_string();
        seed(&hub, &id, "draft");
        let at = now_ms() - 72 * 3_600_000;
        rewrite(&hub, &id, |artifact| artifact.updated_at = at);

        let listed = artifacts::review_items(&hub, Some("b1"), None, None).expect("items");
        assert_eq!(listed["slaHours"], DEFAULT_SLA_HOURS);
        let item = &listed["items"][0];
        assert_eq!(item["ageHours"], 72);
        assert_eq!(item["overdue"], json!(true));

        assert_eq!(call(&hub, "reviewSla", &json!({})).expect("the deadline")["hours"], DEFAULT_SLA_HOURS);
        let off = call(&hub, "reviewSla", &json!({"hours": 0})).expect("off");
        assert_eq!(off["hours"], 0);
        assert_eq!(
            artifacts::review_items(&hub, Some("b1"), None, None).expect("items")["items"][0]["overdue"],
            json!(false),
            "zero turns the deadline off"
        );

        call(&hub, "reviewSla", &json!({"hours": 96})).expect("a longer deadline");
        assert_eq!(
            artifacts::review_items(&hub, Some("b1"), None, None).expect("items")["items"][0]["overdue"],
            json!(false),
            "72 hours is under a four-day deadline"
        );
        assert!(call(&hub, "reviewSla", &json!({"hours": -1})).is_err());
        assert!(call(&hub, "reviewSla", &json!({"hours": 48.5})).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_share_refuses_an_artifact_whose_expiry_has_passed() {
        let (hub, dir) = hub();
        let id = uuid::Uuid::new_v4().to_string();
        seed(&hub, &id, "draft");
        rewrite(&hub, &id, |artifact| artifact.expires_at = Some(now_ms() - 1));

        let error = call(&hub, "reviewerLink", &json!({"botId": "b1", "artifactId": id})).unwrap_err().to_string();
        assert_eq!(error, artifacts::EXPIRED_SENTENCE);
        assert_eq!(share_url(&hub, "b1", &id).unwrap_err().to_string(), artifacts::EXPIRED_SENTENCE);

        rewrite(&hub, &id, |artifact| artifact.expires_at = Some(now_ms() + 60_000));
        assert!(call(&hub, "reviewerLink", &json!({"botId": "b1", "artifactId": id})).is_ok());
        rewrite(&hub, &id, |artifact| artifact.expires_at = None);
        assert!(share_url(&hub, "b1", &id).is_ok(), "clearing the expiry makes it shareable again");
        let _ = std::fs::remove_dir_all(dir);
    }
}
