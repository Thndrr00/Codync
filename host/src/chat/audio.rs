//! Audio generation: the `chat` server's `generate_audio`, backed by an OpenAI-compatible
//! `audio/speech` endpoint the person connects in Settings.
//!
//! The endpoint, model and voice live in this host's kv store; the key lives in the credential
//! vault and never reaches an agent or a client. For any field the audio provider leaves empty,
//! the image provider's endpoint, model and key stand in, so a computer with one OpenAI-compatible
//! provider configured can speak without a second form. The file is written to the bot's working
//! directory and shared through the same path as `send_file`, so it shows in the chat as an audio
//! card.

use crate::LockExt;
use crate::api::devices::{Caller, Forbidden};
use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// Methods this module answers (see `api::dispatch`): the masked provider state and setting it.
pub const METHODS: &[&str] = &["audioProvider", "setAudioProvider"];

pub const TOOLS: [&str; 1] = ["generate_audio"];

const KV: &str = "audio.provider";
const KEY_SLOT: &str = "audio.provider.key";
/// The endpoint the audio generation form starts from.
pub const DEFAULT_URL: &str = "https://api.openai.com/v1";
/// The model the audio generation form starts from.
pub const DEFAULT_MODEL: &str = "gpt-4o-mini-tts";
/// The voice used when neither the tool nor Settings names one.
pub const DEFAULT_VOICE: &str = "alloy";

/// The one sentence a bot gets when it couldn't ask for audio: what to fix, and where.
const SETUP: &str = "Audio generation isn't set up: add an OpenAI-compatible audio provider and its key in Settings.";

/// A generated file is kept at or under this size; anything larger is refused, not cut.
const MAX_AUDIO: usize = 20 * 1024 * 1024;
/// A provider's own error message is short; this keeps a bad host from streaming one at us.
const MAX_ERROR: usize = 64 * 1024;
/// The longest text sent, in characters.
const MAX_TEXT_CHARS: usize = 4000;
const TIMEOUT: Duration = Duration::from_mins(2);
const DEFAULT_FORMAT: &str = "mp3";
const FORMATS: &[&str] = &["mp3", "opus", "aac", "flac", "wav", "pcm"];

pub fn tools() -> [Value; 1] {
    [json!({
        "name": "generate_audio",
        "description": format!("Generate one spoken audio file from text, save it in your working directory and share it in your chat as an audio card. At most {MAX_TEXT_CHARS} characters, saved as audio-<timestamp>.<format> up to 20 MB. Uses the audio provider set in Settings, or the image provider's endpoint and key when none is set; without either it fails and says so."),
        "inputSchema": {
            "type": "object",
            "properties": {
                "text": {"type": "string", "description": format!("What to say, in plain words, at most {MAX_TEXT_CHARS} characters.")},
                "voice": {"type": "string", "description": "Optional voice id, when the provider offers more than one; by default the one set in Settings."},
                "format": {"type": "string", "description": format!("Audio format: {} (default {DEFAULT_FORMAT}).", FORMATS.join(", "))}
            },
            "required": ["text"]
        },
        "annotations": {"readOnlyHint": false, "idempotentHint": false}
    })]
}

/// The provider one generation goes through: the audio settings, with the image provider behind
/// them for anything the person didn't set.
#[derive(Debug)]
struct Provider {
    url: String,
    model: String,
    voice: String,
    key: String,
}

/// What Settings shows: the provider fields resolved, and whether a key is saved for either one.
struct Settings {
    url: String,
    model: String,
    voice: String,
    key: Option<String>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Stored {
    url: String,
    model: String,
    voice: String,
}

impl Stored {
    fn url(&self) -> Option<&str> {
        nonempty(&self.url)
    }

    fn model(&self) -> Option<&str> {
        nonempty(&self.model)
    }

    fn voice(&self) -> Option<&str> {
        nonempty(&self.voice)
    }
}

/// `audioProvider`: what Settings shows; `setAudioProvider`: what it saves. Never the key.
pub async fn config(hub: &Arc<Hub>, caller: &Caller, method: &str, b: &Value) -> Result<Value> {
    match method {
        "audioProvider" => status(hub).await,
        "setAudioProvider" => set(hub, caller, b).await,
        other => bail!("unknown audio provider method {other}"),
    }
}

async fn status(hub: &Arc<Hub>) -> Result<Value> {
    let settings = settings(hub, None).await?;
    Ok(json!({
        "configured": settings.key.is_some(),
        "url": settings.url,
        "model": settings.model,
        "voice": settings.voice,
    }))
}

/// Saves the endpoint, model and voice, and the key when one is given (an empty or absent value
/// keeps what was saved). An absent audio field falls back to the image provider's, so a person
/// with one provider configured needs no second form. The address is checked before it is ever
/// used with the key. Only the computer may send a key: a phone changes the fields, never the
/// secret.
async fn set(hub: &Arc<Hub>, caller: &Caller, b: &Value) -> Result<Value> {
    let previous = saved(hub)?;
    let url = match text(b, "url") {
        Some(url) => normalize(url)?,
        None => previous.as_ref().map_or_else(String::new, |stored| stored.url.clone()),
    };
    let model = match text(b, "model") {
        Some(model) => checked_model(model)?.to_owned(),
        None => previous.as_ref().map_or_else(String::new, |stored| stored.model.clone()),
    };
    let voice = match text(b, "voice") {
        Some(voice) => checked_voice(voice)?.to_owned(),
        None => previous.as_ref().map_or_else(String::new, |stored| stored.voice.clone()),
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
    hub.store.kv_set(KV, &serde_json::to_string(&Stored { url, model, voice })?)?;
    status(hub).await
}

/// The saved audio provider record; `None` until Settings saves one.
fn saved(hub: &Hub) -> Result<Option<Stored>> {
    let Some(saw) = hub.store.kv_read(KV)? else { return Ok(None) };
    if saw.trim().is_empty() {
        return Ok(None);
    }
    Ok(serde_json::from_str(&saw).ok())
}

/// The audio fields with the image provider's endpoint and model behind them, and a key from
/// either vault slot. A bot's own audio provider comes first; its own image provider (or the
/// computer's) fills the endpoint and model it leaves out.
async fn settings(hub: &Arc<Hub>, cfg: Option<&BotConfig>) -> Result<Settings> {
    let stored = saved(hub)?;
    let own = cfg.and_then(|cfg| cfg.audio_provider.as_ref());
    let bot_image = match cfg {
        Some(cfg) => crate::chat::image::bot_endpoint(hub, cfg)?,
        None => None,
    };
    let image = crate::chat::image::endpoint(hub)?;
    let image_url =
        bot_image.as_ref().map(|(url, _)| url.clone()).or_else(|| image.as_ref().map(|(url, _)| url.clone()));
    let image_model =
        bot_image.as_ref().map(|(_, model)| model.clone()).or_else(|| image.as_ref().map(|(_, model)| model.clone()));
    let bot_url = match own.and_then(|own| own.url.as_deref()).map(str::trim).filter(|url| !url.is_empty()) {
        Some(url) => Some(normalize(url)?),
        None => None,
    };
    let bot_model = match own.and_then(|own| own.model.as_deref()).map(str::trim).filter(|model| !model.is_empty()) {
        Some(model) => Some(checked_model(model)?.to_owned()),
        None => None,
    };
    let bot_voice = match own.and_then(|own| own.voice.as_deref()).map(str::trim).filter(|voice| !voice.is_empty()) {
        Some(voice) => Some(checked_voice(voice)?.to_owned()),
        None => None,
    };
    let url = bot_url
        .or_else(|| stored.as_ref().and_then(Stored::url).map(str::to_owned))
        .or(image_url)
        .unwrap_or_else(|| DEFAULT_URL.to_owned());
    let model = bot_model
        .or_else(|| stored.as_ref().and_then(Stored::model).map(str::to_owned))
        .or(image_model)
        .unwrap_or_else(|| DEFAULT_MODEL.to_owned());
    let voice = bot_voice
        .or_else(|| stored.as_ref().and_then(Stored::voice).map(str::to_owned))
        .unwrap_or_else(|| DEFAULT_VOICE.to_owned());
    let key = own_key(hub).await.or(crate::chat::image::key(hub).await);
    Ok(Settings { url, model, voice, key })
}

/// The audio key, when the vault holds one.
async fn own_key(hub: &Arc<Hub>) -> Option<String> {
    if crate::market::vault::unlock(hub.clone()).await.is_err() {
        return None;
    }
    crate::market::vault::read(&hub.store, KEY_SLOT).ok().flatten().filter(|key| !key.is_empty())
}

/// The configured endpoint, model, voice and key, or the one sentence that says what to fix.
async fn require_provider(hub: &Arc<Hub>, cfg: Option<&BotConfig>) -> Result<Provider> {
    let settings = settings(hub, cfg).await?;
    let Some(key) = settings.key else { bail!(SETUP) };
    Ok(Provider { url: settings.url, model: settings.model, voice: settings.voice, key })
}

/// A trimmed, nonempty string argument; anything else is taken as absent.
fn text<'a>(b: &'a Value, name: &str) -> Option<&'a str> {
    b[name].as_str().map(str::trim).filter(|value| !value.is_empty())
}

/// A saved string, ignoring whitespace-only values.
fn nonempty(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty()).then_some(value)
}

/// Speech for another tool: the bytes of one spoken file, using the same provider, voice rules and
/// caps as `generate_audio`, without writing or sharing anything (`chat::video`'s narration).
pub(crate) async fn synthesize(
    hub: &Arc<Hub>,
    cfg: Option<&BotConfig>,
    text: &str,
    voice: Option<&str>,
) -> Result<Vec<u8>> {
    checked_text(text)?;
    let provider = require_provider(hub, cfg).await?;
    let voice = match voice {
        Some(voice) => checked_voice(voice)?,
        None => provider.voice.as_str(),
    };
    let bytes = fetch(&provider, &hub.store, &request(&provider.model, text, voice, DEFAULT_FORMAT)).await?;
    ensure_cap(bytes.len())?;
    Ok(bytes)
}

/// `generate_audio {text, voice?, format?}`: one file, saved under the bot's working directory and
/// shared in its chat.
pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    ensure!(name == TOOLS[0], "unknown audio tool: {name}");
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("Unknown bot.")?;
    ensure!(!row.config.is_group(), "a group has no workspace to save audio in");
    let input = text(args, "text").context("text is required")?;
    checked_text(input)?;
    let format = match text(args, "format") {
        Some(format) => checked_format(format)?,
        None => DEFAULT_FORMAT,
    };
    let provider = require_provider(hub, Some(&row.config)).await?;
    let voice = match text(args, "voice") {
        Some(voice) => checked_voice(voice)?,
        None => provider.voice.as_str(),
    };
    let bytes = fetch(&provider, &hub.store, &request(&provider.model, input, voice, format)).await?;
    ensure_cap(bytes.len())?;
    let size = bytes.len();
    let cwd = row.config.cwd.clone();
    let path = tokio::task::spawn_blocking(move || write(&cwd, &bytes, format)).await??;
    let attachment =
        crate::chat::outbox::call(hub, bot, "send_file", &json!({"path": path.display().to_string()})).await;
    let mut answer = json!({
        "path": path.display().to_string(),
        "size": size,
        "format": format,
        "voice": voice,
        "attached": attachment.is_ok(),
    });
    if let Err(error) = attachment {
        answer["attachmentError"] =
            format!("the audio was saved, but it couldn't be shared in the chat: {error:#}").into();
    }
    Ok(answer)
}

/// The `audio/speech` body: the model, the text, the voice and the format asked for.
fn request(model: &str, input: &str, voice: &str, format: &str) -> Value {
    json!({"model": model, "input": input, "voice": voice, "response_format": format})
}

/// Asks the provider for one audio file and returns its bytes.
async fn fetch(provider: &Provider, store: &crate::store::Store, body: &Value) -> Result<Vec<u8>> {
    let endpoint = format!("{}/audio/speech", provider.url.trim_end_matches('/'));
    let client = crate::security::client(store, &endpoint).await?;
    let answer = client
        .post(&endpoint)
        .bearer_auth(&provider.key)
        .timeout(TIMEOUT)
        .json(body)
        .send()
        .await
        .map_err(|error| anyhow!("Can't reach the audio provider: {}", error.without_url()))?;
    let status = answer.status();
    if !status.is_success() {
        // The provider's own message ("Incorrect API key provided…") says what to fix.
        let said = crate::egress::body(answer, MAX_ERROR).await.unwrap_or_default();
        let error: Value = serde_json::from_slice(&said).unwrap_or(Value::Null);
        let message = error["error"]["message"].as_str().unwrap_or_default().trim_end_matches('.');
        bail!(
            "The audio provider refused the request ({status}){}",
            if message.is_empty() { ".".to_owned() } else { format!(": {message}.") }
        );
    }
    Ok(crate::egress::body(answer, MAX_AUDIO).await?)
}

fn ensure_cap(len: usize) -> Result<()> {
    ensure!(len <= MAX_AUDIO, "The generated audio is larger than 20 MB.");
    Ok(())
}

/// Writes `bytes` beside the bot's work as `audio-<timestamp>.<format>`, never over another file.
fn write(cwd: &str, bytes: &[u8], format: &str) -> Result<PathBuf> {
    crate::chat::media::write_new(cwd, bytes, "audio", format)
}

/// HTTPS everywhere, except plain HTTP on this computer where a local audio server lives.
fn normalize(value: &str) -> Result<String> {
    let value = value.trim().trim_end_matches('/');
    let url = reqwest::Url::parse(value)
        .map_err(|_| anyhow!("The audio provider address must be an absolute HTTP(S) URL."))?;
    ensure!(
        url.username().is_empty() && url.password().is_none() && url.query().is_none() && url.fragment().is_none(),
        "The audio provider address can't contain credentials, a query or a fragment."
    );
    ensure!(url.host_str().is_some(), "The audio provider address needs a host.");
    let loopback = url.host_str().is_some_and(|host| {
        host.eq_ignore_ascii_case("localhost")
            || host.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
    });
    ensure!(
        url.scheme() == "https" || (url.scheme() == "http" && loopback),
        "The audio provider address must use HTTPS, except HTTP on this computer."
    );
    Ok(value.to_owned())
}

/// The text is spoken once; a longer brief belongs in several files.
fn checked_text(value: &str) -> Result<&str> {
    ensure!(!value.trim().is_empty(), "text is required");
    ensure!(value.chars().count() <= MAX_TEXT_CHARS, "text must be at most {MAX_TEXT_CHARS} characters");
    Ok(value)
}

/// One of the formats the endpoint understands.
fn checked_format(value: &str) -> Result<&'static str> {
    let wanted = value.trim().to_ascii_lowercase();
    FORMATS
        .iter()
        .copied()
        .find(|format| *format == wanted.as_str())
        .ok_or_else(|| anyhow!("format must be one of {}", FORMATS.join(", ")))
}

/// A model id goes into the provider request: letters, digits, and the separators models use.
fn checked_model(value: &str) -> Result<&str> {
    let valid = !value.is_empty()
        && value.len() <= 200
        && value.chars().all(|c| c.is_ascii_alphanumeric() || "-._/:".contains(c));
    ensure!(valid, "`{value}` isn't an audio model name.");
    Ok(value)
}

/// A voice id goes into the provider request: letters, digits, and the separators voices use.
fn checked_voice(value: &str) -> Result<&str> {
    let valid =
        !value.is_empty() && value.len() <= 64 && value.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    ensure!(valid, "`{value}` isn't an audio voice name.");
    Ok(value)
}

fn checked_key(value: &str) -> Result<()> {
    ensure!(value.len() <= 8192 && !value.chars().any(char::is_control), "That audio provider key isn't valid.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::identity::Identity;
    use crate::store::Store;

    fn hub(name: &str) -> (Arc<Hub>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-audio-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(Path::new(":memory:")).unwrap();
        let hub = Hub::new(store, "audio-test".into(), Identity::load_or_create(&dir).unwrap(), "test".into(), 0);
        (hub, dir)
    }

    fn phone() -> Caller {
        Caller::Device { key: "k".into(), scopes: vec![crate::store::Scope::Control] }
    }

    #[test]
    fn the_request_names_the_model_the_text_the_voice_and_the_format() {
        assert_eq!(
            request("gpt-4o-mini-tts", "A short welcome.", "alloy", "mp3"),
            json!({
                "model": "gpt-4o-mini-tts",
                "input": "A short welcome.",
                "voice": "alloy",
                "response_format": "mp3"
            })
        );
    }

    #[test]
    fn text_over_four_thousand_characters_is_refused() {
        assert!(checked_text(&"a".repeat(MAX_TEXT_CHARS)).is_ok(), "the cap itself is allowed");
        let error = checked_text(&"a".repeat(MAX_TEXT_CHARS + 1)).unwrap_err();
        assert!(error.to_string().contains("4000 characters"), "{error}");
        assert!(checked_text("   ").is_err());
    }

    #[test]
    fn formats_voices_and_models_are_checked_before_the_request() {
        for good in ["mp3", "opus", "AAC", "flac", "wav", "pcm"] {
            assert!(checked_format(good).is_ok(), "accepted {good}");
        }
        for bad in ["", "m4a", "aiff", "mp3s"] {
            assert!(checked_format(bad).is_err(), "accepted {bad}");
        }
        assert_eq!(checked_voice("alloy").unwrap(), "alloy");
        assert!(checked_voice("a voice").is_err());
        assert!(checked_voice(&"v".repeat(65)).is_err());
        assert_eq!(checked_model("gpt-4o-mini-tts").unwrap(), "gpt-4o-mini-tts");
        assert!(checked_model("audio model").is_err());
        assert!(checked_model("").is_err());
    }

    #[test]
    fn only_https_or_this_computer_is_saved() {
        assert_eq!(normalize("https://api.openai.com/v1/").unwrap(), "https://api.openai.com/v1");
        assert_eq!(normalize("http://127.0.0.1:8890/v1").unwrap(), "http://127.0.0.1:8890/v1");
        assert!(normalize("http://localhost:8890").is_ok());
        for bad in [
            "http://audio.example.com/v1",
            "https://user:secret@audio.example.com/v1",
            "https://audio.example.com/v1?key=secret",
            "https://audio.example.com/v1#fragment",
            "audio.example.com/v1",
        ] {
            assert!(normalize(bad).is_err(), "accepted {bad}");
        }
    }

    #[test]
    fn an_audio_file_is_written_under_a_timestamped_name() {
        let dir = std::env::temp_dir().join(format!("codync-audio-write-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = write(dir.to_str().unwrap(), b"ID3", "mp3").unwrap();
        let name = path.file_name().unwrap().to_string_lossy();
        assert!(name.starts_with("audio-"), "{name}");
        assert!(name.ends_with(".mp3"), "{name}");
        assert_eq!(std::fs::read(&path).unwrap(), b"ID3");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_audio_file_over_twenty_megabytes_is_refused() {
        assert!(ensure_cap(MAX_AUDIO).is_ok(), "the cap itself is allowed");
        let error = ensure_cap(MAX_AUDIO + 1).unwrap_err();
        assert!(error.to_string().contains("20 MB"), "{error}");
    }

    #[tokio::test]
    async fn a_missing_provider_says_where_to_set_it_up() {
        let (hub, dir) = hub("missing");
        let error = require_provider(&hub, None).await.unwrap_err();
        assert!(error.to_string().contains("Settings"), "{error}");
        let status = status(&hub).await.unwrap();
        assert_eq!(
            status,
            json!({
                "configured": false,
                "url": DEFAULT_URL,
                "model": DEFAULT_MODEL,
                "voice": DEFAULT_VOICE
            })
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn audio_reuses_the_image_provider_endpoint_and_model() {
        let (hub, dir) = hub("fallback");
        crate::chat::image::config(
            &hub,
            &phone(),
            "setImageProvider",
            &json!({"url": "https://images.example.com/v1", "model": "gpt-image-1"}),
        )
        .await
        .unwrap();
        let status = status(&hub).await.unwrap();
        assert_eq!(status["url"], "https://images.example.com/v1");
        assert_eq!(status["model"], "gpt-image-1");
        assert_eq!(status["configured"], false, "neither provider has a key");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn a_phone_sets_the_voice_but_never_the_key() {
        let (hub, dir) = hub("phone");
        let saved =
            set(&hub, &phone(), &json!({"url": "https://audio.example.com/v1", "model": "tts-1", "voice": "nova"}))
                .await
                .unwrap();
        assert_eq!(
            saved,
            json!({
                "configured": false,
                "url": "https://audio.example.com/v1",
                "model": "tts-1",
                "voice": "nova"
            })
        );

        let error = set(&hub, &phone(), &json!({"key": "sk-test"})).await.unwrap_err();
        assert!(error.is::<Forbidden>(), "{error}");
        // The fields from before are untouched, and still no key came from the phone.
        assert_eq!(status(&hub).await.unwrap()["configured"], false);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
