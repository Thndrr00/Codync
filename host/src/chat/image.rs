//! Image generation: the `chat` server's `generate_image`, `edit_image` and `image_variations`,
//! backed by the OpenAI-compatible `images` endpoints the user connects in Settings.
//!
//! The endpoint and model live in this host's kv store; the key lives in the credential vault and
//! never reaches an agent or a client. A picture is written to the bot's working directory and
//! shared through the same path as `send_file`, so it shows in the chat as an image card.

mod edit;
mod variations;

use crate::LockExt;
use crate::api::devices::{Caller, Forbidden};
use crate::egress::Policy;
use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, anyhow, bail, ensure};
use base64::Engine as _;
use image::ImageReader;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Methods this module answers (see `api::dispatch`): the masked provider state and setting it.
pub const METHODS: &[&str] = &["imageProvider", "setImageProvider"];

pub const TOOLS: [&str; 3] = ["generate_image", "edit_image", "image_variations"];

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
/// The most variations one request may ask for.
const MAX_VARIATIONS: u32 = 4;
const TIMEOUT: Duration = Duration::from_secs(120);

pub fn tools() -> [Value; 3] {
    [
        json!({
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
        }),
        json!({
            "name": "edit_image",
            "description": "Change one image in your working directory from a text prompt: recolor it, add or remove something, change the style. The provider writes a new picture, saved as image-<timestamp>.png and shared in your chat; the original is left untouched. Pass an optional mask image (transparent where the change goes) when the provider offers inpainting. Needs the image provider set in Settings.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "The image to change, relative to your working directory or absolute inside it."},
                    "prompt": {"type": "string", "description": format!("What to change, in plain words, at most {MAX_PROMPT_CHARS} characters.")},
                    "maskPath": {"type": "string", "description": "Optional mask image: transparent where the change goes, inside your workspace."}
                },
                "required": ["path", "prompt"]
            },
            "annotations": {"readOnlyHint": false, "idempotentHint": false}
        }),
        json!({
            "name": "image_variations",
            "description": format!("Make 1 to {MAX_VARIATIONS} variations of one image in your working directory, where the provider supports variations. Each is saved as image-<timestamp>.png and shared in your chat, and the answer lists their paths. Needs the image provider set in Settings."),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "The image to vary, relative to your working directory or absolute inside it."},
                    "n": {"type": "integer", "description": format!("How many variations, 1 to {MAX_VARIATIONS} (default 1).")}
                },
                "required": ["path"]
            },
            "annotations": {"readOnlyHint": false, "idempotentHint": false}
        }),
    ]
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

/// A bot's own image endpoint and model, when it has an override (`chat::audio` puts it before the
/// computer's). A field the override leaves out keeps the computer's value.
pub(crate) fn bot_endpoint(hub: &Hub, cfg: &BotConfig) -> Result<Option<(String, String)>> {
    if cfg.image_provider.is_none() {
        return Ok(None);
    }
    Ok(Some(resolved(hub, cfg)?))
}

/// The endpoint and model one bot's pictures use: its own override, then the computer's provider.
fn resolved(hub: &Hub, cfg: &BotConfig) -> Result<(String, String)> {
    let stored = saved(hub)?;
    let own = cfg.image_provider.as_ref();
    let url = match own.and_then(|own| nonempty(own.url.as_deref())) {
        Some(url) => normalize(url)?,
        None => stored.as_ref().map_or(DEFAULT_URL, Stored::url).to_owned(),
    };
    let model = match own.and_then(|own| nonempty(own.model.as_deref())) {
        Some(model) => checked_model(model)?.to_owned(),
        None => stored.as_ref().map_or(DEFAULT_MODEL, Stored::model).to_owned(),
    };
    Ok((url, model))
}

/// A trimmed, nonempty value.
fn nonempty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

/// The image key, when the vault holds one, for a provider that reuses it when it has none of its
/// own (`chat::audio`).
pub(crate) async fn key(hub: &Arc<Hub>) -> Option<String> {
    if crate::market::vault::unlock(hub.clone()).await.is_err() {
        return None;
    }
    crate::market::vault::read(&hub.store, KEY_SLOT).ok().flatten().filter(|key| !key.is_empty())
}

/// The configured endpoint, model and key, or the one sentence that says what to fix. The bot's own
/// endpoint and model come first; the key is always the computer's.
async fn require_provider(hub: &Arc<Hub>, cfg: &BotConfig) -> Result<Provider> {
    let (url, model) = resolved(hub, cfg)?;
    let Some(key) = key(hub).await else { bail!(SETUP) };
    Ok(Provider { url, model, key })
}

/// The bot's workspace and its own provider settings; a group has none.
fn workspace(hub: &Arc<Hub>, bot: &str) -> Result<(String, BotConfig)> {
    crate::chat::media::bot(hub, bot, "images")
}

/// The prompt every image tool takes: what to draw or change.
fn checked_prompt<'a>(args: &'a Value) -> Result<&'a str> {
    let prompt = text(args, "prompt").context("prompt is required")?;
    ensure!(prompt.chars().count() <= MAX_PROMPT_CHARS, "prompt must be at most {MAX_PROMPT_CHARS} characters");
    Ok(prompt)
}

/// Every image tool names one file in the workspace.
fn checked_source<'a>(args: &'a Value) -> Result<&'a str> {
    text(args, "path").context("path is required")
}

/// The three image tools, chosen by name.
pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "generate_image" => generate(hub, bot, args).await,
        "edit_image" => edit::call(hub, bot, args).await,
        "image_variations" => variations::call(hub, bot, args).await,
        other => bail!("unknown image tool: {other}"),
    }
}

/// `generate_image`: one picture, saved under the bot's working directory and shared in its chat.
async fn generate(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let (cwd, config) = workspace(hub, bot)?;
    let prompt = checked_prompt(args)?;
    let requested_size = text(args, "size").map(checked_size).transpose()?;
    let provider = require_provider(hub, &config).await?;
    let model = match text(args, "model") {
        Some(model) => checked_model(model)?.to_owned(),
        None => provider.model.clone(),
    };
    // A generation counts against the bot's day before the provider is asked.
    crate::design_quotas::reserve_image(&hub.store, bot)?;
    let bytes = fetch(&provider, &hub.store, &request(&model, prompt, requested_size)).await?;
    share(hub, bot, &cwd, bytes).await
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
    let answer = json_answer(answer).await?;
    Ok(images(answer).await?.remove(0))
}

/// A multipart request to an `images` endpoint, with every image it answered with.
async fn post_form(
    provider: &Provider,
    store: &crate::store::Store,
    path: &str,
    form: reqwest::multipart::Form,
) -> Result<Vec<Vec<u8>>> {
    let endpoint = format!("{}{path}", provider.url.trim_end_matches('/'));
    let client = crate::security::client(store, &endpoint).await?;
    let answer = client
        .post(&endpoint)
        .bearer_auth(&provider.key)
        .timeout(TIMEOUT)
        .multipart(form)
        .send()
        .await
        .map_err(|error| anyhow!("Can't reach the image provider: {}", error.without_url()))?;
    let answer = json_answer(answer).await?;
    images(answer).await
}

/// One image file as a form part, named so the provider sees its type; anything over the cap is
/// refused before it is uploaded.
async fn image_part(path: &Path) -> Result<reqwest::multipart::Part> {
    // The cap is checked from the file's own length first, so a huge file is never read in.
    let meta = tokio::fs::metadata(path).await.with_context(|| format!("reading {}", path.display()))?;
    ensure!(meta.is_file(), "{} isn't a file", path.display());
    ensure_cap(usize::try_from(meta.len()).unwrap_or(usize::MAX))?;
    let bytes = tokio::fs::read(path).await.with_context(|| format!("reading {}", path.display()))?;
    ensure_cap(bytes.len())?;
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "image.png".to_owned());
    let mime = match path.extension().and_then(|extension| extension.to_str()).map(str::to_ascii_lowercase) {
        Some(extension) if extension == "jpg" || extension == "jpeg" => "image/jpeg",
        Some(extension) if extension == "webp" => "image/webp",
        Some(extension) if extension == "gif" => "image/gif",
        _ => "image/png",
    };
    reqwest::multipart::Part::bytes(bytes)
        .file_name(name)
        .mime_str(mime)
        .context("naming the image's type")
}

/// Refuses a provider's error with its own words, and parses a good answer.
async fn json_answer(answer: reqwest::Response) -> Result<Value> {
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
    serde_json::from_slice(&crate::egress::body(answer, MAX_ANSWER).await?)
        .context("The image provider returned invalid JSON.")
}

/// Every image in a provider answer, from `b64_json` or from an https address.
async fn images(answer: Value) -> Result<Vec<Vec<u8>>> {
    let items = answer["data"].as_array().context("The image provider returned no image.")?;
    ensure!(!items.is_empty(), "The image provider returned no image.");
    let mut found = Vec::with_capacity(items.len());
    for item in items {
        if let Some(encoded) = item["b64_json"].as_str() {
            found.push(decode(encoded)?);
        } else if let Some(url) = item["url"].as_str() {
            found.push(download(url).await?);
        } else {
            bail!("The image provider returned neither b64_json nor an image address.");
        }
    }
    Ok(found)
}

fn decode(encoded: &str) -> Result<Vec<u8>> {
    base64::engine::general_purpose::STANDARD
        .decode(encoded.trim())
        .context("The image provider's image isn't valid base64.")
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

/// Saves one image beside the bot's work and answers where it is, with its size and pixels and
/// whether the chat received it.
async fn share(hub: &Arc<Hub>, bot: &str, cwd: &str, bytes: Vec<u8>) -> Result<Value> {
    ensure_cap(bytes.len())?;
    let size = bytes.len();
    let (width, height) = dimensions(&bytes);
    let cwd = cwd.to_owned();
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

/// Writes `bytes` beside the bot's work as `image-<timestamp>.png`, never over another file.
fn write(cwd: &str, bytes: &[u8]) -> Result<PathBuf> {
    crate::chat::media::write_new(cwd, bytes, "image", "png")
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
#[path = "image_tests.rs"]
mod tests;
