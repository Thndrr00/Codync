//! `image_variations`: one to four alternatives of an image already in the bot's workspace.

use super::{
    MAX_VARIATIONS, checked_source, image_part, post_form, require_provider, share, workspace,
};
use crate::hub::Hub;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

/// `image_variations {path, n?}`: each variation saved beside the bot's work and shared in its
/// chat; the answer lists their paths.
pub(super) async fn call(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let (cwd, config) = workspace(hub, bot)?;
    let source = crate::chat::media::workspace_file(&cwd, checked_source(args)?, "the image")?;
    let n = checked_count(args)?;
    let provider = require_provider(hub, &config).await?;
    // Every variation the provider is asked for counts, as a generation does.
    for _ in 0..n {
        crate::design_quotas::reserve_image(&hub.store, bot)?;
    }
    let form = reqwest::multipart::Form::new()
        .text("model", provider.model.clone())
        .text("n", n.to_string())
        .text("response_format", "b64_json")
        .part("image", image_part(&source).await?);
    let found = post_form(&provider, &hub.store, "/images/variations", form).await?;
    let mut images = Vec::with_capacity(found.len());
    let mut paths = Vec::with_capacity(found.len());
    let mut size = 0u64;
    for bytes in found {
        size += u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let saved = share(hub, bot, &cwd, bytes).await?;
        if let Some(path) = saved["path"].as_str() {
            paths.push(path.to_owned());
        }
        images.push(saved);
    }
    Ok(json!({
        "paths": paths,
        "count": images.len(),
        "size": size,
        "images": images,
        "attached": images.iter().all(|image| image["attached"].as_bool() == Some(true)),
    }))
}

/// How many variations to ask for: 1 to 4, one by default.
pub(super) fn checked_count(args: &Value) -> Result<u32> {
    let n = match args.get("n") {
        None | Some(Value::Null) => 1,
        Some(value) => value
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .with_context(|| format!("n must be a whole number from 1 to {MAX_VARIATIONS}"))?,
    };
    ensure!((1..=MAX_VARIATIONS).contains(&n), "n must be from 1 to {MAX_VARIATIONS}");
    Ok(n)
}
