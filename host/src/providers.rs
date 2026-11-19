//! Provider presets and a connection test for the image provider form.
//!
//! `providerPresets` is the short list Settings offers (public and local OpenAI-compatible
//! endpoints). `testProvider` asks an endpoint's own `/models` for its list, with the key the
//! person typed, under the provider [egress policy](crate::egress::Policy::Provider): a public
//! host is fine, a host on this computer or its LAN must be on the security allowlist first, and
//! redirects stay within the endpoint's own origin. Only this computer tests a connection with a
//! key; a paired phone may list the presets.

use crate::store::Store;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::time::Duration;

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &["providerPresets", "testProvider"];

/// A connection test is one cheap request; a provider that needs longer is unreachable.
const TEST_TIMEOUT: Duration = Duration::from_secs(8);
/// A provider's model list is small; this keeps a bad host from streaming one at us.
const MAX_ANSWER: usize = 512 * 1024;
/// Models shown from one answer.
const MAX_MODELS: usize = 500;
/// Longest id a model may have.
const MAX_MODEL_CHARS: usize = 200;
/// Longest key accepted.
const MAX_KEY: usize = 8192;

/// One endpoint the form offers: an id and label, the base URL, the model ids known to work
/// there, and what the person still has to change.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    pub models: &'static [&'static str],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<&'static str>,
}

/// The presets, in the order Settings shows them.
pub const PRESETS: &[Preset] = &[
    Preset {
        id: "openai",
        name: "OpenAI",
        url: "https://api.openai.com/v1",
        models: &["gpt-image-1", "dall-e-3"],
        notes: None,
    },
    Preset {
        id: "atlas-cloud",
        name: "Atlas Cloud",
        url: "https://api.atlascloud.ai/v1",
        models: &["black-forest-labs/flux-1.1-pro"],
        notes: Some(
            "Model ids depend on your Atlas Cloud account; test the connection to list the ones your key can use.",
        ),
    },
    Preset {
        id: "azure-openai",
        name: "Azure OpenAI",
        url: "https://your-resource.openai.azure.com/openai/v1",
        models: &["gpt-image-1"],
        notes: Some("Replace your-resource with the resource name, and use the deployment's name as the model."),
    },
    Preset {
        id: "gemini",
        name: "Google Gemini",
        url: "https://generativelanguage.googleapis.com/v1beta/openai",
        models: &["gemini-3-pro-image-preview", "gemini-2.5-flash-image"],
        notes: Some("Gemini's OpenAI-compatible endpoint; create the key in Google AI Studio."),
    },
    Preset {
        id: "ollama",
        name: "Ollama",
        url: "http://127.0.0.1:11434/v1",
        models: &["llama3.2-vision"],
        notes: Some("Runs on this computer: add 127.0.0.1 to the security allowlist first."),
    },
    Preset {
        id: "lm-studio",
        name: "LM Studio",
        url: "http://127.0.0.1:1234/v1",
        models: &[],
        notes: Some(
            "Runs on this computer: add 127.0.0.1 to the security allowlist first, and use the model's id from LM Studio.",
        ),
    },
    Preset {
        id: "vllm",
        name: "vLLM",
        url: "http://127.0.0.1:8000/v1",
        models: &[],
        notes: Some("Runs on this computer: add 127.0.0.1 to the security allowlist first."),
    },
];

/// `providerPresets {}` → `{presets}`; `testProvider {url, key?}` → `{ok, status, models?}`.
pub async fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    match method {
        "providerPresets" => Ok(json!({"presets": PRESETS})),
        "testProvider" => test(store, b).await,
        other => bail!("unknown provider method {other}"),
    }
}

async fn test(store: &Store, b: &Value) -> Result<Value> {
    let base = endpoint(b["url"].as_str().context("`url` is required")?)?;
    let key = b["key"].as_str().map(str::trim).filter(|key| !key.is_empty());
    if let Some(key) = key {
        ensure!(key.len() <= MAX_KEY && !key.chars().any(char::is_control), "That provider key isn't valid.");
    }
    // Azure OpenAI wants its key in `api-key`, not as a bearer token.
    let azure = reqwest::Url::parse(&base)
        .is_ok_and(|url| url.host_str().is_some_and(|host| host.to_ascii_lowercase().ends_with(".openai.azure.com")));
    let url = format!("{base}/models");
    let client = crate::security::client(store, &url).await?;
    let mut request = client.get(&url).timeout(TEST_TIMEOUT);
    if let Some(key) = key {
        request = if azure { request.header("api-key", key) } else { request.bearer_auth(key) };
    }
    let response =
        request.send().await.map_err(|error| anyhow!("Can't reach the provider: {}", error.without_url()))?;
    let status = response.status();
    let said = crate::egress::body(response, MAX_ANSWER).await?;
    let parsed: Value = serde_json::from_slice(&said).unwrap_or(Value::Null);
    let mut answer = json!({"ok": status.is_success(), "status": status.as_u16()});
    if !status.is_success()
        && let Some(message) = parsed["error"]["message"].as_str().filter(|message| !message.is_empty())
    {
        answer["error"] = message.trim_end_matches('.').into();
    }
    if parsed.is_object() {
        answer["models"] = models(&parsed).into();
    }
    Ok(answer)
}

/// A provider base URL: http(s), no credentials, query or fragment, no trailing slash.
fn endpoint(value: &str) -> Result<String> {
    let value = value.trim().trim_end_matches('/');
    let url = reqwest::Url::parse(value).context("The provider address must be an absolute HTTP(S) URL.")?;
    ensure!(
        url.username().is_empty() && url.password().is_none() && url.query().is_none() && url.fragment().is_none(),
        "The provider address can't contain credentials, a query or a fragment."
    );
    ensure!(url.host_str().is_some(), "The provider address needs a host.");
    ensure!(matches!(url.scheme(), "https" | "http"), "The provider address must use HTTP or HTTPS.");
    Ok(value.to_owned())
}

/// The model ids an OpenAI-compatible answer names: `data[].id`, or `models[].id`/`models[].name`.
fn models(answer: &Value) -> Vec<String> {
    let mut models: Vec<String> = Vec::new();
    let entries =
        answer["data"].as_array().into_iter().flatten().chain(answer["models"].as_array().into_iter().flatten());
    for entry in entries {
        let Some(id) = entry["id"].as_str().or_else(|| entry["name"].as_str()) else { continue };
        let id = id.trim();
        if id.is_empty() || id.chars().count() > MAX_MODEL_CHARS {
            continue;
        }
        if !models.iter().any(|known| known == id) {
            models.push(id.to_owned());
            if models.len() >= MAX_MODELS {
                break;
            }
        }
    }
    models
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_is_a_complete_distinct_endpoint() {
        assert_eq!(PRESETS.len(), 7);
        let ids: Vec<&str> = PRESETS.iter().map(|preset| preset.id).collect();
        for (index, id) in ids.iter().enumerate() {
            assert!(!ids[..index].contains(id), "{id} is listed twice");
            assert!(PRESETS[index].name.len() > 1, "{id} needs a name");
            assert_eq!(endpoint(PRESETS[index].url).unwrap(), PRESETS[index].url, "{id}");
        }
        let openai = PRESETS.iter().find(|preset| preset.id == "openai").expect("OpenAI");
        assert_eq!(openai.url, "https://api.openai.com/v1");
        assert!(openai.models.contains(&"gpt-image-1"));
        let ollama = PRESETS.iter().find(|preset| preset.id == "ollama").expect("Ollama");
        assert_eq!(ollama.url, "http://127.0.0.1:11434/v1");
    }

    #[test]
    fn the_test_address_refuses_ambiguous_and_non_http_destinations() {
        assert_eq!(endpoint("  https://api.openai.com/v1/  ").unwrap(), "https://api.openai.com/v1");
        assert_eq!(endpoint("http://127.0.0.1:11434/v1").unwrap(), "http://127.0.0.1:11434/v1");
        for bad in [
            "",
            "api.openai.com/v1",
            "ftp://api.openai.com/v1",
            "https://user:secret@api.openai.com/v1",
            "https://api.openai.com/v1?key=secret",
            "https://api.openai.com/v1#fragment",
        ] {
            assert!(endpoint(bad).is_err(), "accepted {bad}");
        }
    }

    #[test]
    fn model_lists_are_read_from_both_shapes_without_duplicates() {
        let openai = json!({"data": [{"id": "gpt-image-1"}, {"id": "gpt-image-1"}, {"id": "dall-e-3"}]});
        assert_eq!(models(&openai), ["gpt-image-1", "dall-e-3"]);
        let ollama = json!({"models": [{"name": "llama3.2-vision"}, {"id": "qwen2.5"}]});
        assert_eq!(models(&ollama), ["llama3.2-vision", "qwen2.5"]);
        assert!(models(&json!({"data": [{"id": ""}, {"id": 3}]})).is_empty());
    }
}
