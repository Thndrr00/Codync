//! Image generation: the `chat` server's `generate_image`, backed by an OpenAI-compatible
//! `images/generations` endpoint the user connects in Settings.
//!
//! The endpoint and model live in this host's kv store; the key lives in the credential vault and
//! never reaches an agent or a client. The picture is written to the bot's working directory and
//! shared through the same path as `send_file`, so it shows in the chat as an image card.

use crate::LockExt;
use crate::api::devices::{Caller, Forbidden};
use crate::egress::Policy;
use crate::hub::Hub;
use anyhow::{Context, Result, anyhow, bail, ensure};
use base64::Engine as _;
use image::ImageReader;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Methods this module answers (see `api::dispatch`): the masked provider state and setting it.
pub const METHODS: &[&str] = &["imageProvider", "setImageProvider"];

pub const TOOLS: [&str; 1] = ["generate_image"];

const KV: &str = "image.provider";
const KEY_SLOT: &str = "image.provider.key";
/// The endpoint the image generation form starts from.
pub const DEFAULT_URL: &str = "https://api.openai.com/v1";
/// The model the image generation form starts from.
pub const DEFAULT_MODEL: &str = "gpt-image-1";

/// The one sentence a bot gets when it couldn't ask for a picture: what to fix, and where.
const SETUP: &str = "Image generation isn't set up: add an OpenAI-compatible image provider and its key in Settings.";

/// A generated image is kept at or under this size; anything larger is refused, not cut.
const MAX_IMAGE: usize = 10 * 1024 * 1024;
/// A base64 image is a third larger than the image itself, plus the rest of the answer.
const MAX_ANSWER: usize = MAX_IMAGE + (MAX_IMAGE + 2) / 3 + 1024 * 1024;
/// A provider's own error message is short; this keeps a bad host from streaming one at us.
const MAX_ERROR: usize = 64 * 1024;
/// The longest prompt sent, in characters.
const MAX_PROMPT_CHARS: usize = 4000;
const TIMEOUT: Duration = Duration::from_secs(120);

pub fn tools() -> [Value; 1] {
    [json!({
        "name": "generate_image",
        "description": "Generate one image from a text prompt, save it in your working directory and share it in your chat as an image card. Needs the image provider the user set up in Settings; without one it fails and says so. The image belongs to the conversation, so send a message that says what it shows.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "prompt": {"type": "string", "description": format!("What the image should show, in plain words, at most {MAX_PROMPT_CHARS} characters.")},
                "size": {"type": "string", "description": "Optional pixel size like 1024x1024, when the model offers more than one."},
                "model": {"type": "string", "description": "Optional model id; by default the one set in Settings."}
            },
            "required": ["prompt"]
        },
        "annotations": {"readOnlyHint": false, "idempotentHint": false}
    })]
}

/// The provider a bot's images go through: `{url, model}` from kv, the key from the vault.
#[derive(Debug)]
struct Provider {
    url: String,
    model: String,
    key: String,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Stored {
    url: String,
    model: String,
}

impl Stored {
    fn url(&self) -> &str {
        if self.url.is_empty() { DEFAULT_URL } else { &self.url }
    }

    fn model(&self) -> &str {
        if self.model.is_empty() { DEFAULT_MODEL } else { &self.model }
    }
}

/// `imageProvider`: what Settings shows; `setImageProvider`: what it saves. Never the key.
pub async fn config(hub: &Arc<Hub>, caller: &Caller, method: &str, b: &Value) -> Result<Value> {
    match method {
        "imageProvider" => status(hub).await,
        "setImageProvider" => set(hub, caller, b).await,
        other => bail!("unknown image provider method {other}"),
    }
}

async fn status(hub: &Arc<Hub>) -> Result<Value> {
    let stored = saved(hub)?;
    let (url, model) = stored.as_ref().map_or((DEFAULT_URL, DEFAULT_MODEL), |stored| (stored.url(), stored.model()));
    let configured = stored.is_some() && has_key(hub).await;
    Ok(json!({"configured": configured, "url": url, "model": model}))
}

/// Saves the endpoint and model, and the key when one is given (an empty or absent key keeps the
/// saved one). The address is checked before it is ever used with the key. Only the computer may
/// send a key: a phone changes the endpoint and model, never the secret.
async fn set(hub: &Arc<Hub>, caller: &Caller, b: &Value) -> Result<Value> {
    let previous = saved(hub)?;
    let url = match text(b, "url") {
        Some(url) => normalize(url)?,
        None => previous.as_ref().map_or(DEFAULT_URL, Stored::url).to_owned(),
    };
    let model = match text(b, "model") {
        Some(model) => checked_model(model)?.to_owned(),
        None => previous.as_ref().map_or(DEFAULT_MODEL, Stored::model).to_owned(),
    };
    if let Some(key) = text(b, "key") {
        if !matches!(caller, Caller::Local) {
            return Err(Forbidden.into());
        }
        checked_key(key)?;
        crate::market::vault::unlock(hub.clone()).await?;
        let _configuration = hub.store.connector_lock.locked();
        crate::market::vault::write(&hub.store, KEY_SLOT, key)?;
    }
    hub.store.kv_set(KV, &serde_json::to_string(&Stored { url: url.clone(), model: model.clone() })?)?;
    Ok(json!({"configured": has_key(hub).await, "url": url, "model": model}))
}

/// A trimmed, nonempty string argument; anything else is taken as absent.
fn text<'a>(b: &'a Value, name: &str) -> Option<&'a str> {
    b[name].as_str().map(str::trim).filter(|value| !value.is_empty())
}

/// The saved provider record; `None` until Settings saves one.
fn saved(hub: &Hub) -> Result<Option<Stored>> {
    let Some(saw) = hub.store.kv_read(KV)? else { return Ok(None) };
    if saw.trim().is_empty() {
        return Ok(None);
    }
    Ok(serde_json::from_str(&saw).ok())
}

async fn has_key(hub: &Arc<Hub>) -> bool {
    if crate::market::vault::unlock(hub.clone()).await.is_err() {
        return false;
    }
    crate::market::vault::read(&hub.store, KEY_SLOT).is_ok_and(|key| key.is_some_and(|key| !key.is_empty()))
}

/// The saved image endpoint and model, for a provider that reuses them when it has none of its own
/// (`chat::audio`).
pub(crate) fn endpoint(hub: &Hub) -> Result<Option<(String, String)>> {
    Ok(saved(hub)?.map(|stored| (stored.url().to_owned(), stored.model().to_owned())))
}

/// The image key, when the vault holds one, for a provider that reuses it when it has none of its
/// own (`chat::audio`).
pub(crate) async fn key(hub: &Arc<Hub>) -> Option<String> {
    if crate::market::vault::unlock(hub.clone()).await.is_err() {
        return None;
    }
    crate::market::vault::read(&hub.store, KEY_SLOT).ok().flatten().filter(|key| !key.is_empty())
}

/// The configured endpoint, model and key, or the one sentence that says what to fix.
async fn require_provider(hub: &Arc<Hub>) -> Result<Provider> {
    let Some(stored) = saved(hub)? else { bail!(SETUP) };
    crate::market::vault::unlock(hub.clone()).await?;
    let key = crate::market::vault::read(&hub.store, KEY_SLOT)?.filter(|key| !key.is_empty());
    let Some(key) = key else { bail!(SETUP) };
    Ok(Provider { url: stored.url().to_owned(), model: stored.model().to_owned(), key })
}

/// `generate_image`: one picture, saved under the bot's working directory and shared in its chat.
pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    ensure!(name == TOOLS[0], "unknown image tool: {name}");
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("Unknown bot.")?;
    let prompt = text(args, "prompt").context("prompt is required")?;
    ensure!(prompt.chars().count() <= MAX_PROMPT_CHARS, "prompt must be at most {MAX_PROMPT_CHARS} characters");
    let requested_size = text(args, "size").map(checked_size).transpose()?;
    let provider = require_provider(hub).await?;
    let model = match text(args, "model") {
        Some(model) => checked_model(model)?.to_owned(),
        None => provider.model.clone(),
    };
    // A generation counts against the bot's day before the provider is asked.
    crate::design_quotas::reserve_image(&hub.store, bot)?;
    let bytes = fetch(&provider, &hub.store, &request(&model, prompt, requested_size)).await?;
    ensure_cap(bytes.len())?;
    let size = bytes.len();
    let (width, height) = dimensions(&bytes);
    let cwd = row.config.cwd.clone();
    let path = tokio::task::spawn_blocking(move || write(&cwd, &bytes)).await??;
    let attachment =
        crate::chat::outbox::call(hub, bot, "send_file", &json!({"path": path.display().to_string()})).await;
    let mut answer = json!({"path": path.display().to_string(), "size": size, "attached": attachment.is_ok()});
    if let (Some(width), Some(height)) = (width, height) {
        answer["width"] = width.into();
        answer["height"] = height.into();
    }
    if let Err(error) = attachment {
        answer["attachmentError"] =
            format!("the image was saved, but it couldn't be shared in the chat: {error:#}").into();
    }
    Ok(answer)
}

/// The `images/generations` body: base64 back, so no second address is involved when the provider
/// supports it.
fn request(model: &str, prompt: &str, size: Option<&str>) -> Value {
    let mut body = json!({"model": model, "prompt": prompt, "response_format": "b64_json"});
    if let Some(size) = size {
        body["size"] = size.into();
    }
    body
}

/// Asks the provider for one image and returns its bytes, from `b64_json` or from an https url.
async fn fetch(provider: &Provider, store: &crate::store::Store, body: &Value) -> Result<Vec<u8>> {
    let endpoint = format!("{}/images/generations", provider.url.trim_end_matches('/'));
    let client = crate::security::client(store, &endpoint).await?;
    let answer = client
        .post(&endpoint)
        .bearer_auth(&provider.key)
        .timeout(TIMEOUT)
        .json(body)
        .send()
        .await
        .map_err(|error| anyhow!("Can't reach the image provider: {}", error.without_url()))?;
    let status = answer.status();
    if !status.is_success() {
        // The provider's own message ("Incorrect API key provided…") says what to fix.
        let said = crate::egress::body(answer, MAX_ERROR).await.unwrap_or_default();
        let error: Value = serde_json::from_slice(&said).unwrap_or(Value::Null);
        let message = error["error"]["message"].as_str().unwrap_or_default().trim_end_matches('.');
        bail!(
            "The image provider refused the request ({status}){}",
            if message.is_empty() { ".".to_owned() } else { format!(": {message}.") }
        );
    }
    let answer: Value = serde_json::from_slice(&crate::egress::body(answer, MAX_ANSWER).await?)
        .context("The image provider returned invalid JSON.")?;
    let item =
        answer["data"].as_array().and_then(|items| items.first()).context("The image provider returned no image.")?;
    if let Some(encoded) = item["b64_json"].as_str() {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded.trim())
            .context("The image provider's image isn't valid base64.")?;
        return Ok(bytes);
    }
    match item["url"].as_str() {
        Some(url) => download(url).await,
        None => bail!("The image provider returned neither b64_json nor an image address."),
    }
}

/// A provider may answer with an address instead of the bytes; only https is followed, and its
/// host is checked like any address a remote server hands us.
async fn download(url: &str) -> Result<Vec<u8>> {
    let url = reqwest::Url::parse(url).context("The image provider returned an invalid image address.")?;
    ensure!(url.scheme() == "https", "The image provider returned an address that isn't https, which isn't followed.");
    let client = crate::egress::client(Policy::Public, url.as_str()).await?;
    let answer = client
        .get(url.clone())
        .timeout(TIMEOUT)
        .send()
        .await
        .map_err(|error| anyhow!("Downloading the generated image: {}", error.without_url()))?;
    ensure!(answer.status().is_success(), "Downloading the generated image answered {}.", answer.status());
    Ok(crate::egress::body(answer, MAX_IMAGE).await?)
}

fn ensure_cap(len: usize) -> Result<()> {
    ensure!(len <= MAX_IMAGE, "The generated image is larger than 10 MiB.");
    Ok(())
}

/// Writes `bytes` beside the bot's work as `image-<timestamp>.png`, never over another file.
fn write(cwd: &str, bytes: &[u8]) -> Result<PathBuf> {
    let dir = Path::new(cwd);
    ensure!(dir.is_dir(), "your working directory ({cwd}) doesn't exist");
    let stamp = crate::store::now_ms();
    for attempt in 0..8u32 {
        let name = if attempt == 0 { format!("image-{stamp}.png") } else { format!("image-{stamp}-{attempt}.png") };
        let path = dir.join(name);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(bytes)?;
                file.sync_all()?;
                return Ok(path);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error).with_context(|| format!("writing {}", path.display())),
        }
    }
    bail!("couldn't find a free image name in {cwd}")
}

/// The pixel size of a PNG, JPEG or WebP image, from its header alone.
fn dimensions(bytes: &[u8]) -> (Option<u32>, Option<u32>) {
    let Ok(reader) = ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format() else {
        return (None, None);
    };
    match reader.into_dimensions() {
        Ok((width, height)) => (Some(width), Some(height)),
        Err(_) => (None, None),
    }
}

/// HTTPS everywhere, except plain HTTP on this computer where a local image server lives.
fn normalize(value: &str) -> Result<String> {
    let value = value.trim().trim_end_matches('/');
    let url = reqwest::Url::parse(value)
        .map_err(|_| anyhow!("The image provider address must be an absolute HTTP(S) URL."))?;
    ensure!(
        url.username().is_empty() && url.password().is_none() && url.query().is_none() && url.fragment().is_none(),
        "The image provider address can't contain credentials, a query or a fragment."
    );
    ensure!(url.host_str().is_some(), "The image provider address needs a host.");
    let loopback = url.host_str().is_some_and(|host| {
        host.eq_ignore_ascii_case("localhost")
            || host.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
    });
    ensure!(
        url.scheme() == "https" || (url.scheme() == "http" && loopback),
        "The image provider address must use HTTPS, except HTTP on this computer."
    );
    Ok(value.to_owned())
}

/// A size the endpoint understands: two numbers joined by `x`, like `1024x1024`.
fn checked_size(value: &str) -> Result<&str> {
    let valid = value.split_once('x').is_some_and(|(width, height)| {
        !width.is_empty()
            && !height.is_empty()
            && width.len() <= 5
            && height.len() <= 5
            && width.bytes().all(|b| b.is_ascii_digit())
            && height.bytes().all(|b| b.is_ascii_digit())
    });
    ensure!(valid, "size must look like 1024x1024.");
    Ok(value)
}

/// A model id goes into the provider request: letters, digits, and the separators models use.
fn checked_model(value: &str) -> Result<&str> {
    let valid = !value.is_empty()
        && value.len() <= 200
        && value.chars().all(|c| c.is_ascii_alphanumeric() || "-._/:".contains(c));
    ensure!(valid, "`{value}` isn't an image model name.");
    Ok(value)
}

fn checked_key(value: &str) -> Result<()> {
    ensure!(value.len() <= 8192 && !value.chars().any(char::is_control), "That image provider key isn't valid.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::identity::Identity;
    use crate::store::Store;

    fn hub(name: &str) -> (Arc<Hub>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-image-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(Path::new(":memory:")).unwrap();
        let hub = Hub::new(store, "image-test".into(), Identity::load_or_create(&dir).unwrap(), "test".into(), 0);
        (hub, dir)
    }

    #[test]
    fn the_request_asks_for_base64_and_only_the_options_given() {
        assert_eq!(
            request("gpt-image-1", "a red kite over the sea", None),
            json!({"model": "gpt-image-1", "prompt": "a red kite over the sea", "response_format": "b64_json"})
        );
        let sized = request("gpt-image-1", "a red kite", Some("1024x1024"));
        assert_eq!(sized["size"], "1024x1024");
        assert_eq!(sized["response_format"], "b64_json");
    }

    #[test]
    fn an_image_over_ten_mebibytes_is_refused() {
        assert!(ensure_cap(MAX_IMAGE).is_ok(), "the cap itself is allowed");
        let error = ensure_cap(MAX_IMAGE + 1).unwrap_err();
        assert!(error.to_string().contains("10 MiB"), "{error}");
    }

    #[test]
    fn sizes_and_models_are_checked_before_the_request() {
        for good in ["1024x1024", "512x768", "1536x1024"] {
            assert_eq!(checked_size(good).unwrap(), good);
        }
        for bad in ["", "1024", "1024*1024", "x1024", "1024x", "1024x1e3", "1024x1024x1024"] {
            assert!(checked_size(bad).is_err(), "accepted {bad}");
        }
        assert_eq!(checked_model("gpt-image-1").unwrap(), "gpt-image-1");
        assert_eq!(checked_model("black-forest-labs/flux-1.1-pro").unwrap(), "black-forest-labs/flux-1.1-pro");
        assert!(checked_model("image model").is_err());
        assert!(checked_model("").is_err());
        assert!(checked_model(&"m".repeat(201)).is_err());
    }

    #[test]
    fn only_https_or_this_computer_is_saved() {
        assert_eq!(normalize("https://api.openai.com/v1/").unwrap(), "https://api.openai.com/v1");
        assert_eq!(normalize("http://127.0.0.1:8890/v1").unwrap(), "http://127.0.0.1:8890/v1");
        assert!(normalize("http://localhost:8890").is_ok());
        for bad in [
            "http://images.example.com/v1",
            "https://user:secret@images.example.com/v1",
            "https://images.example.com/v1?key=secret",
            "https://images.example.com/v1#fragment",
            "images.example.com/v1",
        ] {
            assert!(normalize(bad).is_err(), "accepted {bad}");
        }
    }

    #[tokio::test]
    async fn a_missing_provider_says_where_to_set_it_up() {
        let (hub, dir) = hub("missing");
        let error = require_provider(&hub).await.unwrap_err();
        assert!(error.to_string().contains("Settings"), "{error}");
        // Nothing was saved, so the masked state still offers the defaults.
        let status = status(&hub).await.unwrap();
        assert_eq!(status, json!({"configured": false, "url": DEFAULT_URL, "model": DEFAULT_MODEL}));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn a_phone_sets_the_endpoint_but_never_the_key() {
        let (hub, dir) = hub("phone");
        let phone = Caller::Device { key: "k".into(), scopes: vec![crate::store::Scope::Control] };
        let saved =
            set(&hub, &phone, &json!({"url": "https://images.example.com/v1", "model": "flux-1.1-pro"})).await.unwrap();
        assert_eq!(
            saved,
            json!({"configured": false, "url": "https://images.example.com/v1", "model": "flux-1.1-pro"})
        );

        let error = set(&hub, &phone, &json!({"key": "sk-test"})).await.unwrap_err();
        assert!(error.is::<Forbidden>(), "{error}");
        // The endpoint from before is untouched, and still no key came from the phone.
        assert_eq!(status(&hub).await.unwrap()["configured"], false);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
