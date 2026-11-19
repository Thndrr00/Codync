//! `edit_image`: a new picture made from one already in the bot's workspace and a prompt.

use super::{checked_prompt, checked_source, image_part, post_form, require_provider, share, workspace};
use crate::hub::Hub;
use anyhow::Result;
use serde_json::Value;
use std::sync::Arc;

/// What the provider is asked to change: the image, the words and the optional mask, each named
/// inside the workspace.
pub(super) struct Request {
    pub(super) source: std::path::PathBuf,
    pub(super) prompt: String,
    pub(super) mask: Option<std::path::PathBuf>,
}

/// `edit_image {path, prompt, maskPath?}`: one new image, saved beside the bot's work and shared in
/// its chat. The provider's answer is a generation like any other, so it uses the same cap, quota
/// and errors as `generate_image`.
pub(super) async fn call(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let (cwd, config) = workspace(hub, bot)?;
    let request = request(&cwd, args)?;
    let provider = require_provider(hub, &config).await?;
    // An edit counts against the bot's day before the provider is asked.
    crate::design_quotas::reserve_image(&hub.store, bot)?;
    let mut form = reqwest::multipart::Form::new()
        .text("model", provider.model.clone())
        .text("prompt", request.prompt);
    form = form.part("image", image_part(&request.source).await?);
    if let Some(mask) = request.mask {
        form = form.part("mask", image_part(&mask).await?);
    }
    let mut found = post_form(&provider, &hub.store, "/images/edits", form).await?;
    share(hub, bot, &cwd, found.remove(0)).await
}

/// The image, the words and the optional mask, each checked inside the workspace.
pub(super) fn request(cwd: &str, args: &Value) -> Result<Request> {
    let source = crate::chat::media::workspace_file(cwd, checked_source(args)?, "the image")?;
    let prompt = checked_prompt(args)?.to_owned();
    let mask = match super::text(args, "maskPath") {
        Some(mask) => Some(crate::chat::media::workspace_file(cwd, mask, "the mask")?),
        None => None,
    };
    Ok(Request { source, prompt, mask })
}
