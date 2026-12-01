//! Opt-in metadata-only event delivery for external automation.
use crate::{hub::Hub, store::Store};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};

const CONFIG: &str = "events.webhook.config";
const SECRET: &str = "events.webhook.secret";
const STATUS: &str = "events.webhook.status";
const KINDS: &[&str] = &["bot", "entry", "artifact"];
const ATTEMPTS: u32 = 3;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    url: String,
    events: Vec<String>,
}

pub(crate) async fn call(hub: &Arc<Hub>, method: &str, body: &Value) -> Result<Value> {
    if method == "eventWebhooks" {
        return view(&hub.store);
    }
    ensure!(method == "setEventWebhook", "Unknown event webhook method");
    let url = body["url"].as_str().context("url is required")?.trim();
    if url.is_empty() {
        hub.store.kv_delete(CONFIG)?;
        hub.store.kv_delete(SECRET)?;
        hub.store.kv_delete(STATUS)?;
        return view(&hub.store);
    }
    let config = checked_config(url, &body["events"])?;
    let secret = match body.get("secret") {
        Some(value) => {
            let secret = value.as_str().context("secret must be a string")?;
            ensure!(
                (32..=256).contains(&secret.len()) && !secret.chars().any(char::is_control),
                "Use a signing secret of 32–256 bytes without control characters"
            );
            Some(secret)
        }
        None => None,
    };
    if let Some(secret) = secret {
        crate::market::vault::unlock(hub.clone()).await.context("Unlocking event webhook credentials")?;
        crate::market::vault::write(&hub.store, SECRET, secret)?;
    } else {
        ensure!(hub.store.kv_get(SECRET).is_some(), "A signing secret is required");
    }
    hub.store.kv_set(CONFIG, &serde_json::to_string(&config)?)?;
    hub.store.kv_delete(STATUS)?;
    view(&hub.store)
}

fn checked_config(url: &str, events: &Value) -> Result<Config> {
    ensure!(url.len() <= 2048, "The webhook URL is too long");
    // The design checker names its own feature, so give this setting its own sentence.
    let url = crate::design::webhooks::checked_url(url).map_err(|_| {
        anyhow::anyhow!("Use an HTTPS address, or plain HTTP on this computer, without a password or #fragment")
    })?;
    let names: Vec<String> = serde_json::from_value(events.clone()).context("events must be an array of names")?;
    ensure!(!names.is_empty() && names.len() <= KINDS.len(), "Select bot, entry or artifact events");
    ensure!(names.iter().all(|name| KINDS.contains(&name.as_str())), "Select bot, entry or artifact events");
    let events = KINDS.iter().filter(|name| names.iter().any(|n| n == **name)).map(|s| (*s).to_owned()).collect();
    Ok(Config { url, events })
}

fn config(store: &Store) -> Result<Option<Config>> {
    store.kv_get(CONFIG).map(|s| serde_json::from_str(&s).context("The saved event webhook is unreadable")).transpose()
}

fn view(store: &Store) -> Result<Value> {
    let config = config(store)?;
    let status: Option<Value> = store.kv_get(STATUS).map(|s| serde_json::from_str(&s)).transpose()?;
    Ok(json!({"url":config.as_ref().map(|c| &c.url),
        "events":config.as_ref().map(|c| c.events.clone()).unwrap_or_default(),
        "secret":store.kv_get(SECRET).is_some(),"lastDelivery":status}))
}

/// Never serialize the original event: it may contain messages, credentials or file paths.
fn metadata(event: &Value) -> Option<Value> {
    let kind = event["type"].as_str()?;
    if !KINDS.contains(&kind) {
        return None;
    }
    let entity = &event[kind];
    if kind == "entry" && !settled_message(entity) {
        return None;
    }
    let id = entity["id"].as_str()?;
    let rev = event["rev"].as_i64()?;
    Some(json!({"version":1,"id":uuid::Uuid::new_v4().to_string(),"event":kind,
        "at":crate::store::now_ms(),"rev":rev,"entityId":id,
        "botId":if kind == "bot" { Some(id) } else { entity["botId"].as_str() }}))
}

/// Chat messages once they settle: the user's, a final reply, and call or decision notices.
/// Streaming updates, tools, thoughts and internal entries would flood a receiver with ids it
/// can't use.
fn settled_message(entry: &Value) -> bool {
    let data = &entry["data"];
    if crate::store::is_internal(data) {
        return false;
    }
    match entry["kind"].as_str() {
        Some("user") => true,
        Some("agent") => data["final"] == true,
        Some("notice") => data["callSeconds"].is_u64() || data["source"] == "voice_decisions",
        _ => false,
    }
}

/// Best-effort live delivery, bounded by the hub's broadcast buffer. No event history is exported.
pub(crate) async fn run(hub: Arc<Hub>) {
    let mut events = hub.events.subscribe();
    loop {
        let event = match events.recv().await {
            Ok(event) => event,
            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            Err(tokio::sync::broadcast::error::RecvError::Lagged(count)) => {
                tracing::warn!(count, "event webhook fell behind; use SSE catch-up to reconcile");
                continue;
            }
        };
        let Some(payload) = metadata(&event) else { continue };
        if let Err(error) = send(&hub, &payload).await {
            tracing::warn!(error = format!("{error:#}"), "event webhook delivery failed");
        }
    }
}

async fn send(hub: &Arc<Hub>, payload: &Value) -> Result<()> {
    let store = &hub.store;
    let Some(config) = config(store)? else { return Ok(()) };
    if !config.events.iter().any(|kind| payload["event"] == kind.as_str()) {
        return Ok(());
    }
    // After a restart the vault key is not cached until something unlocks it.
    crate::market::vault::unlock(hub.clone()).await.context("Unlocking event webhook credentials")?;
    let secret = crate::market::vault::read(store, SECRET)?.context("The event signing secret is unavailable")?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    // Disabling or replacing an endpoint stops its outstanding retries.
    let saved = serde_json::to_string(&config)?;
    let attempted =
        post(&client, &config.url, &secret, payload, || store.kv_get(CONFIG).as_deref() == Some(saved.as_str())).await;
    if attempted.cancelled {
        // The address or the selection changed: this delivery no longer belongs to anyone.
        return Ok(());
    }
    // Keep no response body or URL in the receipt; either can contain private data.
    store.kv_set(
        STATUS,
        &json!({"id":payload["id"],"at":crate::store::now_ms(),
        "event":payload["event"],"rev":payload["rev"],"attempts":attempted.attempts,
        "state":if attempted.delivered {"delivered"} else {"failed"},"httpStatus":attempted.status})
        .to_string(),
    )?;
    if attempted.delivered {
        return Ok(());
    }
    bail!("Receiver did not accept the event (HTTP {:?})", attempted.status)
}

struct Attempted {
    delivered: bool,
    status: Option<u16>,
    attempts: u32,
    /// The endpoint or its selection changed while a retry was waiting.
    cancelled: bool,
}

/// Delivers one event with the retry policy, and answers what the last attempt saw. `may_continue` is
/// asked before every attempt, so disabling or replacing the endpoint stops a retry already waiting.
async fn post(
    client: &reqwest::Client,
    url: &str,
    secret: &str,
    payload: &Value,
    mut may_continue: impl FnMut() -> bool,
) -> Attempted {
    let body = payload.to_string();
    let signature = crate::design::webhooks::signature(secret, body.as_bytes());
    let mut status = None;
    let mut attempts = 0;
    for attempt in 1..=ATTEMPTS {
        if !may_continue() {
            return Attempted { delivered: false, status, attempts, cancelled: true };
        }
        attempts = attempt;
        let response = client
            .post(url)
            .header("Content-Type", "application/json")
            .header("X-Codync-Signature", &signature)
            .body(body.clone())
            .send()
            .await;
        status = response.as_ref().ok().map(|r| r.status().as_u16());
        if response.as_ref().is_ok_and(|r| r.status().is_success()) {
            return Attempted { delivered: true, status, attempts, cancelled: false };
        }
        if !retryable(status) {
            break;
        }
        if attempt < ATTEMPTS {
            // A test does not wait three seconds for the same policy.
            let seconds = if cfg!(test) { 0 } else { u64::from(attempt) };
            tokio::time::sleep(Duration::from_secs(seconds)).await;
        }
    }
    Attempted { delivered: false, status, attempts, cancelled: false }
}

/// A refusal the receiver means (a bad request, a missing endpoint) is not retried; 408, 429 and
/// everything else (a 5xx, a connection error) is.
fn retryable(status: Option<u16>) -> bool {
    !status.is_some_and(|s| (400..500).contains(&s) && s != 408 && s != 429)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt as _;
    #[test]
    fn payloads_contain_only_approved_metadata() {
        let payload = metadata(&json!({"type":"entry","rev":4,"entry":{"id":"e","botId":"b","kind":"user",
            "data":{"text":"private message","token":"secret","path":"/private"}}}))
        .unwrap();
        assert_eq!(payload["entityId"], "e");
        assert_eq!(payload["botId"], "b");
        let text = payload.to_string();
        for private in ["private message", "secret", "/private", "data"] {
            assert!(!text.contains(private));
        }
        assert!(metadata(&json!({"type":"call","rev":4,"call":"private"})).is_none());
        assert!(
            metadata(&json!({"type":"entry","rev":4,"entry":{"id":"e","kind":"user","data":{"internal":true}}}))
                .is_none()
        );
        for (kind, data) in [("agent", json!({"text":"partial"})), ("tool", json!({})), ("notice", json!({"text":"x"}))]
        {
            let event = json!({"type":"entry","rev":5,"entry":{"id":"e","botId":"b","kind":kind,"data":data}});
            assert!(metadata(&event).is_none(), "{kind} is not a settled message");
        }
        let reply = json!({"type":"entry","rev":6,"entry":{"id":"e","botId":"b","kind":"agent","data":{"final":true}}});
        assert!(metadata(&reply).is_some());
    }
    #[test]
    fn endpoints_and_filters_are_validated_before_saving() {
        assert!(checked_config("http://127.0.0.1:9000/hook", &json!(["entry"])).is_ok());
        let config = checked_config("https://example.com", &json!(["artifact", "bot", "bot"])).unwrap();
        assert_eq!(config.events, vec!["bot", "artifact"], "each selected kind is kept once, in the catalog order");
        for url in ["http://example.com", "https://user:password@example.com", "https://example.com/#fragment"] {
            assert!(checked_config(url, &json!(["entry"])).is_err());
        }
        assert!(checked_config("https://example.com", &json!([])).is_err());
        assert!(checked_config("https://example.com", &json!(["call"])).is_err());
    }
    #[test]
    fn only_the_computer_owner_can_configure_external_delivery() {
        use crate::api::devices::{Caller, permit};
        use crate::store::Scope;
        let device = Caller::Device { key: "phone".into(), scopes: vec![Scope::Control] };
        for method in ["eventWebhooks", "setEventWebhook"] {
            assert!(permit(&Caller::Local, method).is_ok());
            assert!(permit(&device, method).is_err());
        }
    }

    #[test]
    fn a_refusal_the_receiver_means_is_not_retried() {
        assert!(!retryable(Some(400)));
        assert!(!retryable(Some(404)));
        assert!(!retryable(Some(422)));
        assert!(retryable(Some(408)));
        assert!(retryable(Some(429)));
        assert!(retryable(Some(500)));
        assert!(retryable(None), "a connection error is tried again");
    }

    /// One signed delivery, with the receiver answering 500 twice and then 200.
    #[tokio::test]
    async fn delivery_retries_the_signed_body_until_the_receiver_accepts() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/hook", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let mut requests = Vec::new();
            for status in [500, 500, 200] {
                let (mut socket, _) = listener.accept().await.unwrap();
                let request = read_request(&mut socket).await;
                let line = format!("HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                socket.write_all(line.as_bytes()).await.unwrap();
                requests.push(request);
            }
            requests
        });
        let secret = "a".repeat(32);
        let payload = json!({"version":1,"id":"e1","event":"entry","at":1,"rev":2,"entityId":"x","botId":"b"});
        let client = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
        let attempted = post(&client, &url, &secret, &payload, || true).await;
        assert!(attempted.delivered);
        assert_eq!(attempted.attempts, 3);
        assert_eq!(attempted.status, Some(200));
        for request in server.await.unwrap() {
            let (head, body) = request.split_once("\r\n\r\n").expect("a request");
            let signature = head
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("x-codync-signature").then(|| value.trim())
                })
                .expect("the signature header");
            assert_eq!(signature, crate::design::webhooks::signature(&secret, body.as_bytes()));
            assert!(body.contains("\"id\":\"e1\""), "the metadata body is unchanged");
        }
    }

    /// A 400 means the receiver will not take it: one attempt, no waiting.
    #[tokio::test]
    async fn a_definite_refusal_stops_after_one_attempt() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/hook", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            read_request(&mut socket).await;
            socket
                .write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .await
                .unwrap();
        });
        let client = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
        let payload = json!({"version":1,"id":"e2","event":"bot","at":1,"rev":1,"entityId":"b","botId":"b"});
        let attempted = post(&client, &url, &"b".repeat(32), &payload, || true).await;
        assert!(!attempted.delivered);
        assert_eq!(attempted.attempts, 1);
        assert_eq!(attempted.status, Some(400));
        server.await.unwrap();
    }

    /// Reads one HTTP request, headers and body, so the test can check the exact bytes signed.
    async fn read_request(socket: &mut tokio::net::TcpStream) -> String {
        use tokio::io::AsyncReadExt as _;
        let mut data = Vec::new();
        let mut buffer = [0_u8; 4096];
        loop {
            let read = socket.read(&mut buffer).await.unwrap();
            if read == 0 {
                break;
            }
            data.extend_from_slice(&buffer[..read]);
            let Some(start) = body_start(&data) else { continue };
            let head = String::from_utf8_lossy(&data[..start]).to_string();
            let length = head
                .lines()
                .find_map(|line| {
                    line.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(|value| value.trim().parse::<usize>().unwrap_or(0))
                })
                .unwrap_or(0);
            if data.len() >= start + length {
                break;
            }
        }
        String::from_utf8_lossy(&data).into_owned()
    }

    fn body_start(data: &[u8]) -> Option<usize> {
        data.windows(4).position(|window| window == b"\r\n\r\n").map(|at| at + 4)
    }
}
