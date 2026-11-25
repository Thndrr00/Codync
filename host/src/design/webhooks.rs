//! Design webhooks: one HTTPS endpoint this computer calls when an artifact is published, approved,
//! commented on or exported. The secret lives in the credential vault and never leaves it; every
//! delivery carries the JSON event body and, when a secret is set, an
//! `X-Codync-Signature: sha256=<hex HMAC-SHA256(secret, body)>`.
//!
//! A delivery is spawned, not awaited: a slow or missing receiver never holds the publish, and a
//! failed attempt is retried twice with backoff before it is dropped. `designWebhooks` reports the
//! configuration, `setDesignWebhook` replaces it (a webhook URL is the computer owner's choice, so
//! only this computer may make it).

use crate::hub::Hub;
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use hmac::{KeyInit as _, Mac as _};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

/// Methods this module answers (see `api::route`).
pub const METHODS: &[&str] = &["designWebhooks", "setDesignWebhook"];

const KV_URL: &str = "design.webhook.url";
const KV_EVENTS: &str = "design.webhook.events";
/// The signing secret, in the credential vault like every other key.
const KV_SECRET: &str = "design.webhook.secret";

/// How long one attempt may take.
const TIMEOUT: Duration = Duration::from_secs(5);
/// One delivery and its two retries.
const ATTEMPTS: usize = 3;
/// The longest secret a signing key may be.
const MAX_SECRET: usize = 256;

/// What a delivery reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Publish,
    Approve,
    Comment,
    Export,
}

/// Every event, in the order a listing shows them.
const ALL: [Event; 4] = [Event::Publish, Event::Approve, Event::Comment, Event::Export];

impl Event {
    pub fn name(self) -> &'static str {
        match self {
            Self::Publish => "publish",
            Self::Approve => "approve",
            Self::Comment => "comment",
            Self::Export => "export",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        let value = value.trim().to_ascii_lowercase();
        ALL.into_iter().find(|event| event.name() == value.as_str())
    }

    fn order(self) -> usize {
        match self {
            Self::Publish => 0,
            Self::Approve => 1,
            Self::Comment => 2,
            Self::Export => 3,
        }
    }
}

/// Where deliveries go and which events they carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub url: String,
    pub events: Vec<Event>,
}

impl Config {
    pub fn wants(&self, event: Event) -> bool {
        self.events.contains(&event)
    }
}

/// `designWebhooks {}` reads the configuration; `setDesignWebhook {url, events, secret?}` replaces it.
/// An empty `url` clears it.
pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "designWebhooks" => view(&hub.store),
        "setDesignWebhook" => set(hub, b).await,
        other => bail!("unknown design webhook method {other}"),
    }
}

fn view(store: &Store) -> Result<Value> {
    let config = config(store)?;
    let (url, events) = match &config {
        Some(config) => (Some(config.url.clone()), config.events.iter().map(|event| event.name()).collect::<Vec<_>>()),
        None => (None, Vec::new()),
    };
    Ok(json!({
        "url": url,
        "events": events,
        "secret": store.kv_get(KV_SECRET).is_some(),
    }))
}

async fn set(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let url = b.get("url").and_then(Value::as_str).context("`url` is required")?.trim();
    if url.is_empty() {
        hub.store.kv_delete(KV_URL)?;
        hub.store.kv_delete(KV_EVENTS)?;
        hub.store.kv_delete(KV_SECRET)?;
        return view(&hub.store);
    }
    let url = checked_url(url)?;
    let events = parse_events(b.get("events"))?;
    if let Some(secret) = b.get("secret") {
        let secret = secret.as_str().context("`secret` must be a string")?;
        if secret.is_empty() {
            hub.store.kv_delete(KV_SECRET)?;
        } else {
            ensure!(secret.len() <= MAX_SECRET, "`secret` must be at most {MAX_SECRET} bytes");
            ensure!(!secret.chars().any(char::is_control), "`secret` can't hold control characters");
            crate::market::vault::unlock(hub.clone())
                .await
                .context("unlocking credential storage for the design webhook")?;
            crate::market::vault::write(&hub.store, KV_SECRET, secret)?;
        }
    }
    let names: Vec<&str> = events.iter().map(|event| event.name()).collect();
    hub.store.kv_set(KV_URL, &url)?;
    hub.store.kv_set(KV_EVENTS, &serde_json::to_string(&names)?)?;
    view(&hub.store)
}

/// The saved webhook, when this computer has one.
pub fn config(store: &Store) -> Result<Option<Config>> {
    let Some(url) = store.kv_get(KV_URL) else { return Ok(None) };
    let events = match store.kv_get(KV_EVENTS) {
        Some(saved) => match serde_json::from_str::<Vec<String>>(&saved) {
            Ok(names) => names.iter().filter_map(|name| Event::parse(name)).collect(),
            Err(error) => {
                tracing::warn!(error = format!("{error:#}"), "the saved design webhook events aren't readable");
                Vec::new()
            }
        },
        None => Vec::new(),
    };
    let events = if events.is_empty() { ALL.to_vec() } else { events };
    Ok(Some(Config { url, events }))
}

/// HTTPS everywhere, or plain HTTP on this computer where a receiver often runs.
fn checked_url(value: &str) -> Result<String> {
    let url =
        reqwest::Url::parse(value).map_err(|_| anyhow::anyhow!("the design webhook must be an absolute HTTPS URL"))?;
    ensure!(
        url.username().is_empty() && url.password().is_none() && url.fragment().is_none(),
        "the design webhook URL can't contain credentials or a fragment"
    );
    ensure!(url.host_str().is_some(), "the design webhook URL needs a host");
    let loopback = url.host_str().is_some_and(|host| {
        host.eq_ignore_ascii_case("localhost")
            || host.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|ip| ip.to_canonical().is_loopback())
    });
    ensure!(
        url.scheme() == "https" || (url.scheme() == "http" && loopback),
        "the design webhook must use HTTPS, except HTTP on this computer"
    );
    Ok(url.to_string())
}

/// The events a call asks for: at least one of `publish`, `approve`, `comment` and `export`.
fn parse_events(value: Option<&Value>) -> Result<Vec<Event>> {
    let requested = value.and_then(Value::as_array).context("`events` must be an array")?;
    let mut events = Vec::new();
    for value in requested {
        let name = value.as_str().context("each event must be a string")?;
        let event = Event::parse(name)
            .with_context(|| format!("unknown design webhook event {name}: use publish, approve, comment or export"))?;
        if !events.contains(&event) {
            events.push(event);
        }
    }
    ensure!(!events.is_empty(), "`events` needs at least one of publish, approve, comment or export");
    events.sort_by_key(|event| event.order());
    Ok(events)
}

/// Tells the saved webhook about an event, without waiting for it. Called from the publish, approval,
/// comment and export paths; no webhook, a filter that doesn't include `event`, or a call outside a
/// runtime is simply nothing to do.
pub fn notify(store: &Store, event: Event, bot: &str, artifact: &str) {
    let Ok(Some(config)) = config(store) else { return };
    if !config.wants(event) {
        return;
    }
    let secret = match crate::market::vault::read(store, KV_SECRET) {
        Ok(secret) => secret,
        Err(error) => {
            tracing::info!(error = format!("{error:#}"), "the design webhook secret is unavailable; sending unsigned");
            None
        }
    };
    let body = payload(event, bot, artifact, crate::store::now_ms()).to_string();
    let signature = secret.map(|secret| signature(&secret, body.as_bytes()));
    let Ok(runtime) = tokio::runtime::Handle::try_current() else { return };
    runtime.spawn(deliver(config.url, body, signature));
}

/// The body every delivery carries.
pub fn payload(event: Event, bot: &str, artifact: &str, at: i64) -> Value {
    json!({"event": event.name(), "botId": bot, "artifactId": artifact, "at": at})
}

/// `sha256=<hex HMAC-SHA256(secret, body)>`, the value of `X-Codync-Signature`.
pub fn signature(secret: &str, body: &[u8]) -> String {
    let Ok(mut mac) = hmac::Hmac::<sha2::Sha256>::new_from_slice(secret.as_bytes()) else { return String::new() };
    mac.update(body);
    let bytes = mac.finalize().into_bytes();
    let mut out = String::from("sha256=");
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

async fn deliver(url: String, body: String, signature: Option<String>) {
    for attempt in 0..ATTEMPTS {
        let mut request = crate::http()
            .post(url.as_str())
            .header("content-type", "application/json")
            .timeout(TIMEOUT)
            .body(body.clone());
        if let Some(signature) = &signature {
            request = request.header("X-Codync-Signature", signature.as_str());
        }
        match request.send().await {
            Ok(response) if response.status().is_success() => return,
            Ok(response) => {
                tracing::info!(url = url.as_str(), status = %response.status(), "the design webhook answered");
            }
            Err(error) => tracing::info!(url = url.as_str(), error = format!("{error:#}"), "the design webhook failed"),
        }
        if attempt + 1 < ATTEMPTS {
            tokio::time::sleep(backoff(attempt)).await;
        }
    }
}

/// Half a second, then one: the two retries after the first attempt.
fn backoff(attempt: usize) -> Duration {
    Duration::from_millis(500 * (1_u64 << attempt.min(4)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LockExt;
    use crate::remote::identity::Identity;
    use zeroize::Zeroizing;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("codync-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn hub(dir: &std::path::Path) -> Arc<Hub> {
        let store = Store::open(&dir.join("codync.db")).unwrap();
        *store.secret_key.locked() = Some(Zeroizing::new(vec![0; 32]));
        Hub::new(store, "design-webhook-test".into(), Identity::load_or_create(dir).unwrap(), "token".into(), 19225)
    }

    #[test]
    fn a_signature_is_the_hmac_of_the_exact_body() {
        // RFC 4231's first HMAC-SHA256 vector.
        assert_eq!(
            signature("key", b"The quick brown fox jumps over the lazy dog"),
            "sha256=f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
        );
        assert_ne!(signature("key", b"a"), signature("key", b"b"));
        assert_ne!(signature("one", b"a"), signature("two", b"a"));
        assert!(signature("key", b"a").starts_with("sha256="));
        assert_eq!(signature("key", b"a").len(), 71);
    }

    #[test]
    fn a_filter_names_only_the_events_it_wants() {
        let events = parse_events(Some(&json!(["export", "publish", "publish"]))).unwrap();
        assert_eq!(events, vec![Event::Publish, Event::Export], "canonical order, named once");
        let config = Config { url: "https://example.test/hook".into(), events };
        assert!(config.wants(Event::Publish));
        assert!(config.wants(Event::Export));
        assert!(!config.wants(Event::Approve), "an event outside the filter is not called");
        assert!(!config.wants(Event::Comment));
        assert!(parse_events(Some(&json!([]))).is_err());
        assert!(parse_events(Some(&json!(["deploy"]))).is_err());
        assert!(parse_events(None).is_err());
    }

    #[test]
    fn a_webhook_is_https_or_loopback_only() {
        assert!(checked_url("https://example.test/hook").is_ok());
        assert!(checked_url("http://localhost:8080/hook").is_ok());
        assert!(checked_url("http://127.0.0.1:8080/hook").is_ok());
        assert!(checked_url("http://[::1]:8080/hook").is_ok());
        assert!(checked_url("http://example.test/hook").is_err());
        assert!(checked_url("ftp://example.test/hook").is_err());
        assert!(checked_url("https://user:pass@example.test/hook").is_err());
        assert!(checked_url("not a url").is_err());
    }

    #[tokio::test]
    async fn setting_a_webhook_keeps_its_secret_in_the_vault() {
        let dir = temp_dir("webhook-set");
        let hub = hub(&dir);
        let answer = set(
            &hub,
            &json!({
                "url": "https://example.test/hook",
                "events": ["publish", "export"],
                "secret": "s3cret",
            }),
        )
        .await
        .unwrap();
        assert_eq!(answer["url"], "https://example.test/hook");
        assert_eq!(answer["events"], json!(["publish", "export"]));
        assert_eq!(answer["secret"], true);
        assert_eq!(crate::market::vault::read(&hub.store, KV_SECRET).unwrap().as_deref(), Some("s3cret"));
        let saved = config(&hub.store).unwrap().unwrap();
        assert_eq!(saved.url, "https://example.test/hook");
        assert_eq!(saved.events, vec![Event::Publish, Event::Export]);

        // A later call without a secret keeps it; an empty one clears it.
        set(&hub, &json!({"url": "https://example.test/hook", "events": ["publish"]})).await.unwrap();
        assert_eq!(crate::market::vault::read(&hub.store, KV_SECRET).unwrap().as_deref(), Some("s3cret"));
        let cleared =
            set(&hub, &json!({"url": "https://example.test/hook", "events": ["publish"], "secret": ""})).await.unwrap();
        assert_eq!(cleared["secret"], false);
        assert!(crate::market::vault::read(&hub.store, KV_SECRET).unwrap().is_none());

        // An empty URL forgets the webhook whole.
        let gone = set(&hub, &json!({"url": ""})).await.unwrap();
        assert!(gone["url"].is_null());
        assert_eq!(gone["events"], json!([]));
        assert!(config(&hub.store).unwrap().is_none());
        drop(hub);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
