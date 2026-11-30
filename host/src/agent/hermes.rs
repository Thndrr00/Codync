//! Hermes execution is an owned, pinned sidecar; native profiles retain their credentials.

mod health;
mod installation;
mod settings;

pub(crate) use installation::Installation;
pub(crate) use settings::{Settings, api, load};

use crate::{agent::acp::RpcError, agent::registry, hub::Hub, store::BotConfig};
use anyhow::Result;
use std::sync::Arc;

/// The details code Hermes sends when it cannot resolve the model an agent asked for.
const MODEL_RESOLUTION_FAILED: &str = "model_resolution_failed";

/// Whether `error` is Hermes saying it does not offer the bot's model (OpenBot `triage-18647`).
/// Pure: only the ACP details code or the error text is read.
pub(crate) fn model_resolution_failed(error: &anyhow::Error) -> bool {
    error.chain().filter_map(|cause| cause.downcast_ref::<RpcError>()).any(|rpc| {
        rpc.kind.as_deref() == Some(MODEL_RESOLUTION_FAILED) || rpc.message.contains(MODEL_RESOLUTION_FAILED)
    })
}

/// What the chat says instead of Hermes's "Internal error: model_resolution_failed": which model
/// is not offered, and what the person can do about it. `None` for another agent or error, whose
/// own text stays.
pub(crate) fn model_resolution_message(backend: &str, model: Option<&str>, error: &anyhow::Error) -> Option<String> {
    if backend != "hermes" || !model_resolution_failed(error) {
        return None;
    }
    let named = model.map(str::trim).filter(|model| !model.is_empty());
    Some(match named {
        Some(model) => format!(
            "Hermes does not offer {model}. Choose another model for this bot in Settings, or add a model that Hermes provides."
        ),
        None => "Hermes does not offer this bot's model. Choose another model for this bot in Settings, or add a model that Hermes provides.".to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::acp::{Failure, FailureKind};

    fn unresolved() -> anyhow::Error {
        RpcError {
            code: -32603,
            message: "Internal error (model_resolution_failed)".into(),
            kind: Some("model_resolution_failed".into()),
        }
        .into()
    }

    #[test]
    fn a_hermes_model_that_cannot_be_used_says_which_one_and_what_to_do() {
        let message = model_resolution_message("hermes", Some("local-llama"), &unresolved()).expect("a plain message");
        assert!(message.contains("Hermes does not offer local-llama"));
        assert!(message.contains("Choose another model"));
        assert!(!message.contains("Internal error"));
        let unnamed = model_resolution_message("hermes", None, &unresolved()).expect("a plain message");
        assert!(unnamed.contains("this bot's model"));
        assert!(model_resolution_message("hermes", Some("m"), &anyhow::anyhow!("other")).is_none());
        assert!(model_resolution_message("claude", Some("m"), &unresolved()).is_none());
        let internal = Failure::error(FailureKind::NoModel, "no model");
        assert!(model_resolution_message("hermes", Some("m"), &internal).is_none());
    }

    #[test]
    fn the_details_code_marks_a_model_hermes_cannot_resolve() {
        assert!(model_resolution_failed(&unresolved()));
        let text_only: anyhow::Error =
            RpcError { code: -32603, message: "model_resolution_failed".into(), kind: None }.into();
        assert!(model_resolution_failed(&text_only), "an adapter that only says it in text");
        assert!(!model_resolution_failed(&anyhow::anyhow!("another error")));
    }
}

pub(crate) struct Launch {
    pub command: registry::Cmd,
    pub settings: String,
}

pub(crate) async fn launch(hub: &Arc<Hub>, cfg: &BotConfig) -> Result<Option<Launch>> {
    if cfg.backend != "hermes" {
        return Ok(None);
    }
    let Some(saved) = load(&hub.store, &cfg.id)?.filter(|saved| saved.config.enabled) else {
        return Ok(None);
    };
    let installation = Installation::resolve(&saved.config).await?;
    let script = installation.prepare_owner().await?;
    Ok(Some(Launch {
        settings: serde_json::to_string(&saved.config)?,
        command: registry::Cmd {
            program: crate::shell::quote(&installation.python.to_string_lossy()),
            args: format!(
                "{} --hermes-root {}",
                crate::shell::quote(&script.to_string_lossy()),
                crate::shell::quote(&installation.root.to_string_lossy())
            ),
        },
    }))
}
