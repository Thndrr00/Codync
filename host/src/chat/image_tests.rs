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

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("codync-image-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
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

#[test]
fn a_prompt_and_the_source_image_are_required_and_capped() {
    assert_eq!(checked_prompt(&json!({"prompt": " a red kite "})).unwrap(), "a red kite");
    assert!(checked_prompt(&json!({})).unwrap_err().to_string().contains("prompt is required"));
    assert!(checked_prompt(&json!({"prompt": "   "})).is_err());
    let long = checked_prompt(&json!({"prompt": "a".repeat(MAX_PROMPT_CHARS + 1)})).unwrap_err().to_string();
    assert!(long.contains(&MAX_PROMPT_CHARS.to_string()), "{long}");

    assert_eq!(checked_source(&json!({"path": "shot.png"})).unwrap(), "shot.png");
    assert!(checked_source(&json!({})).unwrap_err().to_string().contains("path is required"));
}

#[test]
fn a_variation_count_is_one_to_four() {
    assert_eq!(variations::checked_count(&json!({})).unwrap(), 1);
    for good in 1u32..=MAX_VARIATIONS {
        assert_eq!(variations::checked_count(&json!({"n": good})).unwrap(), good);
    }
    for bad in [json!({"n": 0}), json!({"n": MAX_VARIATIONS + 1}), json!({"n": "2"}), json!({"n": 1.5})] {
        assert!(variations::checked_count(&bad).is_err(), "accepted {bad}");
    }
}

#[test]
fn an_edit_reads_its_image_and_mask_inside_the_workspace_only() {
    let dir = scratch_dir("edit");
    std::fs::write(dir.join("shot.png"), b"png").unwrap();
    std::fs::write(dir.join("mask.png"), b"png").unwrap();
    let cwd = dir.to_string_lossy().into_owned();

    let edit = edit::request(&cwd, &json!({"path": "shot.png", "prompt": "make it blue"})).unwrap();
    assert_eq!(edit.prompt, "make it blue");
    assert!(edit.mask.is_none());

    let masked = edit::request(&cwd, &json!({"path": "shot.png", "prompt": "blue", "maskPath": "mask.png"})).unwrap();
    assert_eq!(masked.mask.unwrap(), dir.join("mask.png").canonicalize().unwrap());

    let error = edit::request(&cwd, &json!({"path": "../shot.png", "prompt": "blue"})).unwrap_err().to_string();
    assert!(error.contains("leave your workspace"), "{error}");
    let error = edit::request(&cwd, &json!({"path": "shot.png", "prompt": "blue", "maskPath": "gone.png"}))
        .unwrap_err()
        .to_string();
    assert!(error.contains("doesn't exist"), "{error}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn a_missing_provider_says_where_to_set_it_up() {
    let (hub, dir) = hub("missing");
    let cfg: BotConfig = serde_json::from_value(json!({"id": "bot", "name": "Bot"})).unwrap();
    let error = require_provider(&hub, &cfg).await.unwrap_err();
    assert!(error.to_string().contains("Settings"), "{error}");
    // Nothing was saved, so the masked state still offers the defaults.
    let status = status(&hub).await.unwrap();
    assert_eq!(status, json!({"configured": false, "url": DEFAULT_URL, "model": DEFAULT_MODEL}));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn a_bot_uses_its_own_endpoint_and_model_over_the_computers() {
    let (hub, dir) = hub("own-provider");
    let cfg: BotConfig = serde_json::from_value(json!({
        "id": "bot",
        "name": "Bot",
        "imageProvider": {"url": "https://images.example.com/v1", "model": "flux-1.1-pro"},
    }))
    .unwrap();
    // No key on this computer: the bot's own endpoint isn't enough on its own.
    assert!(require_provider(&hub, &cfg).await.unwrap_err().to_string().contains("Settings"));
    assert_eq!(
        bot_endpoint(&hub, &cfg).unwrap(),
        Some(("https://images.example.com/v1".to_owned(), "flux-1.1-pro".to_owned()))
    );
    // A bad address in the bot's settings is refused when it would be used, with a sentence.
    let bad: BotConfig = serde_json::from_value(
        json!({"id": "bot", "name": "Bot", "imageProvider": {"url": "http://evil.example.com"}}),
    )
    .unwrap();
    assert!(bot_endpoint(&hub, &bad).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn a_phone_sets_the_endpoint_but_never_the_key() {
    let (hub, dir) = hub("phone");
    let phone = Caller::Device { key: "k".into(), scopes: vec![crate::store::Scope::Control] };
    let saved =
        set(&hub, &phone, &json!({"url": "https://images.example.com/v1", "model": "flux-1.1-pro"})).await.unwrap();
    assert_eq!(saved, json!({"configured": false, "url": "https://images.example.com/v1", "model": "flux-1.1-pro"}));

    let error = set(&hub, &phone, &json!({"key": "sk-test"})).await.unwrap_err();
    assert!(error.is::<Forbidden>(), "{error}");
    // The endpoint from before is untouched, and still no key came from the phone.
    assert_eq!(status(&hub).await.unwrap()["configured"], false);
    std::fs::remove_dir_all(&dir).unwrap();
}
