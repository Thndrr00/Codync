//! OmniRoute (`diegosouzapw/OmniRoute`, MIT): a local OpenAI/Anthropic-compatible gateway on
//! `127.0.0.1:20128` with its own dashboard, keys and combos. A bot either routes through it from
//! the start (`Now`) or only after its own account reaches a usage limit (`OnQuota`, the last step of
//! `agent::fallback`). The gateway is started from the toolbox catalog (`toolbox`), so this module
//! only points an existing ACP agent at it: no agent is invented and no router is reimplemented.

use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;

/// The catalog entry that knows how to start it (`host/src/toolbox/catalog.toml`).
pub const TOOL: &str = "omniroute";
/// Its port, as the catalog names it.
pub const PORT: u16 = 20128;
/// The surface Claude Code expects (it appends `/v1/messages`).
pub const BASE_URL: &str = "http://127.0.0.1:20128";
/// Vault slot for the gateway key. Never part of the bot's config or a bot event.
const KEY_SLOT: &str = "omniroute.key";

/// The agents whose CLI reads a gateway from the environment or a config file.
pub fn supports(backend: &str) -> bool {
    matches!(backend, "claude" | "codex" | "opencode")
}

/// The model or combo OmniRoute routes to when this bot is routed. `auto` lets OmniRoute choose.
pub fn model(cfg: &BotConfig) -> &str {
    cfg.omniroute.model.as_deref().map(str::trim).filter(|m| !m.is_empty()).unwrap_or("auto")
}

/// What a bot's saved setup must hold when OmniRoute is on, whoever saves it.
pub fn check(cfg: &BotConfig) -> Result<()> {
    if !cfg.omniroute.on() {
        return Ok(());
    }
    if cfg.is_group() {
        bail!("a group has no agent to route through OmniRoute");
    }
    if !supports(&cfg.backend) {
        bail!(
            "OmniRoute doesn't route {} yet. It works with Claude Code, Codex and OpenCode.",
            crate::agent::fallback::name(&cfg.backend)
        );
    }
    if let Some(model) = cfg.omniroute.model.as_deref().map(str::trim).filter(|m| !m.is_empty())
        && (model.len() > 128 || model.chars().any(char::is_whitespace))
    {
        bail!("OmniRoute's model or combo must be one id, without spaces");
    }
    Ok(())
}

/// The saved gateway key, when the vault is unlocked.
pub fn key(store: &crate::store::Store) -> Result<Option<String>> {
    Ok(crate::market::vault::read(store, KEY_SLOT)?.filter(|key| !key.trim().is_empty()))
}

fn no_key() -> anyhow::Error {
    anyhow::anyhow!("This bot uses OmniRoute but no key is saved. Add it in the bot's OmniRoute settings.")
}

fn set(env: &mut Vec<(String, String)>, name: &str, value: &str) {
    env.retain(|(key, _)| key != name);
    env.push((name.to_owned(), value.to_owned()));
}

async fn listening() -> bool {
    TcpStream::connect(("127.0.0.1", PORT)).await.is_ok()
}

/// Bytes of a page read to recognize OmniRoute's own signature.
const SIGNATURE_BYTES: usize = 64 * 1024;
/// How many times a start waits for the dashboard to name itself (the port opens first).
const PROBE_TRIES: u32 = 3;
const PROBE_DELAY: Duration = Duration::from_millis(500);

/// Whether what answers on the port is OmniRoute itself, read from its own dashboard (its `server` header or
/// the name in the page). Only a listener that proves it ever receives the key: another program on 20128 gets
/// nothing.
async fn is_omniroute() -> bool {
    let Ok(mut response) =
        reqwest::Client::new().get(format!("{BASE_URL}/")).timeout(Duration::from_secs(3)).send().await
    else {
        return false;
    };
    let header = response.headers().get("server").and_then(|value| value.to_str().ok());
    if header.is_some_and(|server| server.to_ascii_lowercase().contains("omniroute")) {
        return true;
    }
    let mut head = Vec::new();
    while head.len() < SIGNATURE_BYTES {
        match response.chunk().await {
            Ok(Some(chunk)) => head.extend_from_slice(&chunk),
            _ => break,
        }
    }
    String::from_utf8_lossy(&head).to_ascii_lowercase().contains("omniroute")
}

/// [`is_omniroute`], giving an engine that just opened its port a moment to serve its dashboard.
async fn confirm_omniroute() -> bool {
    for attempt in 0..PROBE_TRIES {
        if is_omniroute().await {
            return true;
        }
        if attempt + 1 < PROBE_TRIES {
            tokio::time::sleep(PROBE_DELAY).await;
        }
    }
    false
}

fn not_omniroute() -> anyhow::Error {
    anyhow::anyhow!(
        "Port {PORT} doesn't answer as OmniRoute. Another program may have it, or OmniRoute's dashboard may be \
         behind a password: open its dashboard from Settings, Services, and check again."
    )
}

/// The gateway's model list, with the key. It is local, so a slow answer counts as a down one.
async fn gateway_models(key: &str) -> reqwest::Result<reqwest::Response> {
    reqwest::Client::new()
        .get(format!("{BASE_URL}/v1/models"))
        .bearer_auth(key)
        .timeout(Duration::from_secs(5))
        .send()
        .await
}

async fn key_works(key: &str) -> Option<bool> {
    gateway_models(key).await.ok().map(|response| response.status().is_success())
}

/// What the OmniRoute card shows, without ever carrying the key: installed, running (the host started
/// it or another OmniRoute holds the port), whether a key is saved, and whether it was accepted.
pub async fn status(hub: &Arc<Hub>) -> Result<Value> {
    let tool = crate::toolbox::find(TOOL).with_context(|| format!("{TOOL} isn't in the catalog"))?;
    let installed = hub.toolbox.probe(tool).await.is_some();
    let started = hub.toolbox.engines.state(tool);
    let own = started["running"].as_bool().unwrap_or(false);
    let starting = !own && started["starting"].as_bool().unwrap_or(false);
    let answers = own || listening().await;
    // A port taken by something else is never reported as OmniRoute, and never gets the key. Our own engine gets a
    // moment to serve its dashboard: the port opens before the page does.
    let confirmed = answers && if own { confirm_omniroute().await } else { is_omniroute().await };
    let running = answers && confirmed;
    let external = running && !own;
    let mut error = if answers && !confirmed && !starting { Some(format!("{:#}", not_omniroute())) } else { None };
    let saved = match crate::market::vault::unlock(hub.clone()).await {
        Ok(()) => match key(&hub.store) {
            Ok(key) => key,
            Err(e) => {
                error.get_or_insert_with(|| format!("{e:#}"));
                None
            }
        },
        Err(e) => {
            error.get_or_insert_with(|| format!("{e:#}"));
            None
        }
    };
    let works = match (&saved, running) {
        (Some(key), true) => key_works(key).await,
        _ => None,
    };
    Ok(json!({
        "installed": installed,
        // Something answers on the port, even if it hasn't identified itself as OmniRoute (a
        // dashboard behind a password): the card may open it, but the key is never sent to it.
        "answering": answers,
        "running": running,
        "starting": starting,
        "external": external,
        "port": PORT,
        "url": BASE_URL,
        "keySaved": saved.is_some(),
        "keyWorks": works,
        "error": error,
    }))
}

/// Most ids the model picker shows; a gateway with hundreds of models is still usable.
const MAX_MODELS: usize = 500;

/// The ids this OmniRoute offers, for a bot's model picker. A missing key or a gateway that can't
/// answer comes back as an `error` beside an empty list, never as a failed call: the card then keeps
/// its text input.
pub async fn models(hub: &Arc<Hub>) -> Result<Value> {
    let saved = match crate::market::vault::unlock(hub.clone()).await.and_then(|()| key(&hub.store)) {
        Ok(key) => key,
        Err(e) => return Ok(json!({"models": [], "error": format!("{e:#}")})),
    };
    let Some(key) = saved else {
        return Ok(json!({"models": [], "error": "Set the OmniRoute key first."}));
    };
    let response = match gateway_models(&key).await {
        Ok(response) => response,
        Err(e) => {
            return Ok(json!({"models": [], "error": format!("OmniRoute didn't answer: {}", e.without_url())}));
        }
    };
    if !response.status().is_success() {
        return Ok(json!({"models": [], "error": format!("OmniRoute answered {}.", response.status())}));
    }
    let body: Value = match response.json().await {
        Ok(body) => body,
        Err(e) => {
            return Ok(
                json!({"models": [], "error": format!("OmniRoute's model list isn't readable: {}", e.without_url())}),
            );
        }
    };
    let mut ids: Vec<String> = body["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["id"].as_str())
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.truncate(MAX_MODELS);
    Ok(json!({"models": ids, "auto": true}))
}

/// Saves a key the person pasted from OmniRoute's dashboard (Endpoints), then reports the new state.
pub async fn save_key(hub: &Arc<Hub>, value: &str) -> Result<Value> {
    let key = value.trim();
    if key.len() < 8 || key.len() > 512 || key.chars().any(char::is_whitespace) {
        bail!("Paste the OmniRoute key from its dashboard (Endpoints).");
    }
    crate::market::vault::unlock(hub.clone()).await?;
    crate::market::vault::write(&hub.store, KEY_SLOT, key)?;
    status(hub).await
}

/// Forgets the gateway key. Bots set to use OmniRoute then say the key is missing instead of failing silently.
pub fn clear_key(store: &crate::store::Store) -> Result<()> {
    store.kv_delete(KEY_SLOT)
}

/// Starts the catalog engine unless something is already answering on its port. A person-run
/// OmniRoute is reused and never stopped by this host (`Engines::stop_all` only stops children).
pub async fn ensure_engine(hub: &Arc<Hub>) -> Result<Value> {
    let tool = crate::toolbox::find(TOOL).with_context(|| format!("{TOOL} isn't in the catalog"))?;
    if listening().await {
        return Ok(json!({"running": true, "external": true, "url": BASE_URL, "port": PORT}));
    }
    hub.toolbox.engines.start(tool).await
}

/// Points a routed agent at OmniRoute, in place, after the bot's saved keys and account environment.
/// Codex and OpenCode need more than one variable: Codex's provider goes into its `CODEX_CONFIG`, and
/// OpenCode reads a small generated config (the key stays an `{env:...}` reference, never in the file).
pub async fn apply(hub: &Arc<Hub>, cfg: &BotConfig, env: &mut Vec<(String, String)>) -> Result<()> {
    if !cfg.routed {
        return Ok(());
    }
    if !supports(&cfg.backend) {
        // A fallback on an agent this host can't point at OmniRoute keeps its own account; the routed
        // step itself is always the bot's own agent, which `validate` requires to be supported.
        tracing::warn!(backend = cfg.backend.as_str(), "OmniRoute doesn't route this agent yet");
        return Ok(());
    }
    crate::market::vault::unlock(hub.clone()).await?;
    let key = key(&hub.store)?.ok_or_else(no_key)?;
    if cfg.omniroute.autostart {
        ensure_engine(hub).await?;
    } else if !listening().await {
        bail!(
            "OmniRoute isn't running on 127.0.0.1:{PORT}. Start it, or turn on \"Start it when needed\" in this bot's OmniRoute settings."
        );
    }
    // The key only goes to OmniRoute: another program holding its port would receive it.
    if !confirm_omniroute().await {
        return Err(not_omniroute());
    }
    inject(cfg, env, &key)?;
    if cfg.backend == "opencode" {
        let path = write_opencode(cfg, model(cfg)).await?;
        set(env, "OPENCODE_CONFIG", &path);
    }
    Ok(())
}

/// The environment a routed agent starts with. Separate from [`apply`] so it can be checked without a
/// vault or an engine: every supported harness, and nothing for one this host cannot point.
fn inject(cfg: &BotConfig, env: &mut Vec<(String, String)>, key: &str) -> Result<()> {
    let model = model(cfg);
    match cfg.backend.as_str() {
        "claude" => {
            // A key saved for the bot would win over the gateway's token and send the turn, and the key, to
            // Anthropic: the route's token is the only credential.
            env.retain(|(name, _)| name != "ANTHROPIC_API_KEY");
            set(env, "ANTHROPIC_BASE_URL", BASE_URL);
            set(env, "ANTHROPIC_AUTH_TOKEN", key);
            set(env, "ANTHROPIC_MODEL", model);
            // Let Claude's picker show OmniRoute's Claude/Anthropic ids, and make sure the CLI uses the key.
            set(env, "CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY", "1");
        }
        "codex" => {
            env.retain(|(name, _)| name != "OPENAI_API_KEY");
            set(env, "OMNIROUTE_API_KEY", key);
            merge_codex(env, model)?;
        }
        "opencode" => {
            env.retain(|(name, _)| name != "OPENAI_API_KEY");
            set(env, "OMNIROUTE_API_KEY", key);
        }
        _ => {}
    }
    Ok(())
}

/// Codex takes a provider from `CODEX_CONFIG` (already used for its compaction prompt), never from a
/// single URL variable. OmniRoute exposes the Responses API at `/v1`, which Codex requires.
fn merge_codex(env: &mut Vec<(String, String)>, model: &str) -> Result<()> {
    let existing = env.iter().find(|(key, _)| key == "CODEX_CONFIG").map(|(_, value)| value.clone());
    let mut config =
        existing.as_deref().and_then(|text| serde_json::from_str::<Value>(text).ok()).unwrap_or_else(|| json!({}));
    let Some(object) = config.as_object_mut() else {
        bail!("Codex's config isn't a JSON object");
    };
    object.insert("model".into(), json!(model));
    object.insert("model_provider".into(), json!("omniroute"));
    let providers = object.entry("model_providers").or_insert_with(|| json!({}));
    let Some(providers) = providers.as_object_mut() else {
        bail!("Codex's model_providers isn't a JSON object");
    };
    let mut provider = Map::new();
    provider.insert("name".into(), json!("OmniRoute"));
    provider.insert("base_url".into(), json!(format!("{BASE_URL}/v1")));
    provider.insert("env_key".into(), json!("OMNIROUTE_API_KEY"));
    provider.insert("requires_openai_auth".into(), json!(false));
    provider.insert("wire_api".into(), json!("responses"));
    providers.insert("omniroute".into(), Value::Object(provider));
    set(env, "CODEX_CONFIG", &config.to_string());
    Ok(())
}

/// A bot id safe for a file name: the record's id is not trusted, and it names the config's file.
fn file_id(id: &str) -> String {
    let cleaned: String =
        id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
    if cleaned.is_empty() { "bot".to_owned() } else { cleaned }
}

/// OpenCode's provider lives in a JSON config. It goes in Codync's data folder, one per bot, so a
/// routed bot never changes the person's own OpenCode config. The key is an env reference.
async fn write_opencode(cfg: &BotConfig, model: &str) -> Result<String> {
    let folder = crate::service::data_dir().join("omniroute");
    tokio::fs::create_dir_all(&folder).await?;
    let path = folder.join(format!("opencode-{}.json", file_id(&cfg.id)));
    let mut models = Map::new();
    models.insert(model.to_owned(), json!({"name": model}));
    let provider = json!({
        "npm": "@ai-sdk/openai-compatible",
        "name": "OmniRoute",
        "options": {
            "baseURL": format!("{BASE_URL}/v1"),
            "apiKey": "{env:OMNIROUTE_API_KEY}",
        },
        "models": Value::Object(models),
    });
    let config = json!({
        "$schema": "https://opencode.ai/config.json",
        "provider": { "omniroute": provider },
        "model": format!("omniroute/{model}"),
    });
    tokio::fs::write(&path, serde_json::to_vec_pretty(&config)?).await?;
    Ok(path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::OmniRouteMode;

    fn bot(backend: &str, mode: OmniRouteMode) -> BotConfig {
        let mut cfg: BotConfig = serde_json::from_value(json!({
            "id": "b", "name": "B", "backend": backend,
        }))
        .expect("a bot");
        cfg.omniroute.mode = mode;
        cfg
    }

    #[test]
    fn only_harnesses_with_a_gateway_setting_are_routed() {
        assert!(supports("claude"));
        assert!(supports("codex"));
        assert!(supports("opencode"));
        assert!(!supports("gemini"));
    }

    #[test]
    fn the_model_defaults_to_auto_and_an_empty_one_is_ignored() {
        let cfg = bot("claude", OmniRouteMode::Now);
        assert_eq!(model(&cfg), "auto");
        let mut cfg = cfg;
        cfg.omniroute.model = Some("  ".into());
        assert_eq!(model(&cfg), "auto");
        cfg.omniroute.model = Some("glm/glm-5.2".into());
        assert_eq!(model(&cfg), "glm/glm-5.2");
    }

    #[test]
    fn codex_config_keeps_the_compaction_prompt_and_adds_the_provider() {
        let mut env = vec![("CODEX_CONFIG".to_owned(), json!({"compact_prompt": "keep"}).to_string())];
        merge_codex(&mut env, "auto").expect("merged");
        let config: Value = serde_json::from_str(&env[0].1).expect("json");
        assert_eq!(config["compact_prompt"], "keep");
        assert_eq!(config["model_provider"], "omniroute");
        assert_eq!(config["model_providers"]["omniroute"]["base_url"], format!("{BASE_URL}/v1"));
        assert_eq!(config["model_providers"]["omniroute"]["wire_api"], "responses");
    }

    fn env_of(backend: &str, mode: OmniRouteMode) -> Vec<(String, String)> {
        let cfg = bot(backend, mode);
        let mut env = Vec::new();
        inject(&cfg, &mut env, "secret").expect("injected");
        env
    }

    fn value<'a>(env: &'a [(String, String)], name: &str) -> Option<&'a str> {
        env.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }

    #[test]
    fn claude_gets_the_gateway_root_the_key_and_the_combo() {
        let env = env_of("claude", OmniRouteMode::Now);
        assert_eq!(value(&env, "ANTHROPIC_BASE_URL"), Some(BASE_URL), "no /v1: Claude appends /v1/messages");
        assert_eq!(value(&env, "ANTHROPIC_AUTH_TOKEN"), Some("secret"));
        assert_eq!(value(&env, "ANTHROPIC_MODEL"), Some("auto"));
        assert_eq!(value(&env, "CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY"), Some("1"));
    }

    #[test]
    fn codex_gets_its_provider_and_opencode_only_its_key() {
        let codex = env_of("codex", OmniRouteMode::OnQuota);
        assert_eq!(value(&codex, "OMNIROUTE_API_KEY"), Some("secret"));
        let config: Value = serde_json::from_str(value(&codex, "CODEX_CONFIG").expect("config")).expect("json");
        assert_eq!(config["model"], "auto");
        assert_eq!(config["model_provider"], "omniroute");

        let opencode = env_of("opencode", OmniRouteMode::Now);
        assert_eq!(value(&opencode, "OMNIROUTE_API_KEY"), Some("secret"));
        assert!(!opencode.iter().any(|(key, _)| key == "ANTHROPIC_BASE_URL"), "it reads its own config file");
    }

    #[test]
    fn a_key_saved_for_the_agent_never_wins_over_the_gateways() {
        let mut claude =
            vec![("ANTHROPIC_API_KEY".to_owned(), "saved-key".to_owned()), ("KEEP".to_owned(), "1".to_owned())];
        inject(&bot("claude", OmniRouteMode::Now), &mut claude, "secret").expect("injected");
        assert_eq!(value(&claude, "ANTHROPIC_API_KEY"), None, "Claude would use it instead of the gateway");
        assert_eq!(value(&claude, "KEEP"), Some("1"), "the rest of the bot's environment stays");

        let mut codex = vec![("OPENAI_API_KEY".to_owned(), "saved-key".to_owned())];
        inject(&bot("codex", OmniRouteMode::Now), &mut codex, "secret").expect("injected");
        assert_eq!(value(&codex, "OPENAI_API_KEY"), None);

        let mut opencode = vec![("OPENAI_API_KEY".to_owned(), "saved-key".to_owned())];
        inject(&bot("opencode", OmniRouteMode::Now), &mut opencode, "secret").expect("injected");
        assert_eq!(value(&opencode, "OPENAI_API_KEY"), None);
        assert_eq!(value(&opencode, "OMNIROUTE_API_KEY"), Some("secret"));
    }

    #[test]
    fn a_bot_id_becomes_a_safe_file_name() {
        assert_eq!(file_id("bot_38f2a1"), "bot_38f2a1");
        assert_eq!(file_id("../../etc/passwd"), "------etc-passwd");
        assert_eq!(file_id("b:ot?*"), "b-ot--");
        assert_eq!(file_id(""), "bot");
        assert_eq!(file_id("  "), "--");
    }

    #[test]
    fn a_foreign_listener_is_named_as_such() {
        let error = not_omniroute();
        assert!(format!("{error:#}").contains("doesn't answer as OmniRoute"), "{error}");
    }

    #[tokio::test]
    async fn a_routed_bot_without_its_key_is_told_so_and_gets_nothing_injected() {
        use crate::LockExt as _;
        let dir = std::env::temp_dir().join(format!("codync-omniroute-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let store = crate::store::Store::open(std::path::Path::new(":memory:")).expect("a store");
        *store.secret_key.locked() = Some(zeroize::Zeroizing::new(vec![0; 32]));
        let identity = crate::remote::identity::Identity::load_or_create(&dir).expect("identity");
        let hub = Arc::new(Hub::new(store, "omniroute-test".into(), identity, "test".into(), 0));
        let mut cfg = bot("claude", OmniRouteMode::Now);
        cfg.routed = true;
        cfg.omniroute.autostart = false;
        let mut env = vec![("KEEP".to_owned(), "1".to_owned())];
        let error = apply(&hub, &cfg, &mut env).await.expect_err("the vault holds no key");
        assert!(format!("{error:#}").contains("no key is saved"), "{error}");
        assert_eq!(env.len(), 1, "nothing reached the agent's environment");
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn an_agent_this_host_cannot_point_keeps_its_own_environment() {
        let mut env = vec![("KEEP".to_owned(), "1".to_owned())];
        let mut cfg = bot("gemini", OmniRouteMode::Now);
        cfg.routed = true;
        inject(&cfg, &mut env, "secret").expect("nothing injected");
        assert_eq!(env, vec![("KEEP".to_owned(), "1".to_owned())]);
    }

    #[test]
    fn a_bot_that_is_not_routed_is_left_alone() {
        let cfg = bot("claude", OmniRouteMode::Now);
        assert!(!cfg.routed, "only `effective` marks a step routed");
        let mut env = vec![("KEEP".to_owned(), "1".to_owned())];
        inject(&cfg, &mut env, "secret").expect("injected");
        assert_eq!(value(&env, "KEEP"), Some("1"));
    }

    #[test]
    fn the_saved_setup_is_checked_for_each_agent_and_the_combo() {
        let mut cfg = bot("claude", OmniRouteMode::Now);
        assert!(check(&cfg).is_ok());
        cfg.backend = "gemini".into();
        let error = check(&cfg).expect_err("Gemini isn't routed");
        assert!(format!("{error}").contains("Claude Code, Codex and OpenCode"), "{error}");
        cfg.backend = "claude".into();
        cfg.omniroute.model = Some("two words".into());
        assert!(check(&cfg).is_err(), "a combo is one id");
        cfg.omniroute.model = Some("glm/glm-5.2".into());
        assert!(check(&cfg).is_ok());
        cfg.omniroute.mode = OmniRouteMode::Off;
        cfg.backend = "gemini".into();
        assert!(check(&cfg).is_ok(), "off changes nothing");
    }
}
