//! Composer snippets are user data; only authenticated Control callers reach these methods.
use super::str_arg;
use crate::hub::Hub;
use anyhow::{Result, ensure};
use serde_json::{Value, json};

pub(super) const METHODS: &[&str] = &["savedReplies", "saveReply", "deleteReply", "expandSavedReply"];

pub(super) fn call(hub: &Hub, method: &str, body: &Value) -> Result<Value> {
    let bot = str_arg(body, "botId")?;
    ensure!(hub.store.bot(bot)?.is_some_and(|b| !b.deleted && !b.config.hidden), "Bot is no longer available.");
    match method {
        "saveReply" => {
            let scope = match str_arg(body, "scope")? {
                "global" => None,
                "bot" => Some(bot),
                _ => anyhow::bail!("Scope must be global or bot."),
            };
            // An id from a different bot cannot be edited or moved into this bot's scope.
            if let Some(id) = body["id"].as_str() {
                ensure!(hub.store.saved_replies(bot)?.iter().any(|r| r.id == id), "Saved reply no longer exists.");
            }
            hub.store.save_reply(body["id"].as_str(), scope, str_arg(body, "name")?, str_arg(body, "text")?)?;
        }
        "deleteReply" => {
            let id = str_arg(body, "id")?;
            ensure!(hub.store.saved_replies(bot)?.iter().any(|r| r.id == id), "Saved reply no longer exists.");
            hub.store.delete_reply(id)?;
        }
        // Variables (`{{bot}}`, `{{computer}}`, `{{date}}`, `{{time}}`, `{{datetime}}`) filled from this chat and
        // computer, as the text would read if inserted now (`docs/reference/saved-replies-api.md`).
        "expandSavedReply" => return crate::chat::saved_replies::expand(hub, bot, str_arg(body, "text")?),
        _ => {}
    }
    Ok(json!({"replies": hub.store.saved_replies(bot)?}))
}
