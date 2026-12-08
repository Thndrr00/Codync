//! Member sign-in with Google, Microsoft or Okta over OpenID Connect
//! (docs/reference/sign-in-providers.md, docs/features/people.md).
//!
//! The providers are this computer's setting: each one's client id, client secret,
//! issuer and scopes, plus the emails that always sign in as administrators. A
//! provider with a missing part is refused when it is saved. With none configured,
//! the invitation and company-email paths are the only ones, exactly as before.
//!
//! A sign-in is the ordinary authorization-code + PKCE flow: the host starts it,
//! the browser consents, the provider returns to the host's loopback callback, and
//! the host issues the same member session an invitation does (`members`).

mod config;
mod flow;
mod provider;

pub use flow::finish;

use crate::api::devices::Caller;
use crate::hub::Hub;
use crate::store::Store;
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::sync::Arc;

/// The methods this module answers.
pub const METHODS: [&str; 5] =
    ["signInSettings", "setSignInProvider", "setSignInAdmins", "memberSignInStart", "memberSignInResult"];

pub async fn call(hub: &Arc<Hub>, _caller: &Caller, method: &str, b: &Value) -> Result<Value> {
    match method {
        "signInSettings" => Ok(status(&hub.store, hub.port)),
        "setSignInProvider" => set_provider(hub, b).await,
        "setSignInAdmins" => set_admins(hub, b),
        "memberSignInStart" => flow::start(hub, b).await,
        "memberSignInResult" => flow::result(b),
        _ => bail!("unknown sign-in method: {method}"),
    }
}

/// What a client shows: the configured providers by name, the administrator emails,
/// and the callback address to register with each provider. A secret is never here.
pub fn status(store: &Store, port: u16) -> Value {
    let settings = config::Settings::load(store);
    let providers: Vec<Value> = provider::Provider::ALL
        .iter()
        .filter_map(|provider| settings.provider(*provider))
        .map(|saved| {
            json!({
                "provider": saved.provider.as_str(),
                "name": saved.provider.name(),
                "clientId": saved.client_id,
                "issuer": saved.issuer,
                "scopes": saved.scopes,
                "clientSecretSet": saved.secret_set,
            })
        })
        .collect();
    json!({
        "configured": !providers.is_empty(),
        "providers": providers,
        "adminEmails": settings.admin_emails,
        "callbackUrl": flow::redirect_uri(port),
    })
}

/// Saves one provider's setting, discovering its endpoints, or removes it with `remove: true`.
async fn set_provider(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let provider = provider::Provider::parse(b["provider"].as_str().unwrap_or_default())?;
    crate::market::vault::unlock(hub.clone()).await?;
    let mut settings = config::Settings::load(&hub.store);
    let existed = settings.provider(provider).is_some();
    let secret_set = settings.provider(provider).is_some_and(|saved| saved.secret_set);
    let remove = b["remove"].as_bool() == Some(true);
    settings.apply_provider(provider, b, secret_set)?;
    if remove && existed {
        crate::market::vault::write(&hub.store, &config::secret_slot(provider), "")?;
    }
    if !remove {
        let saved =
            settings.provider(provider).cloned().ok_or_else(|| anyhow::anyhow!("The provider wasn't saved."))?;
        if saved.authorization_endpoint.is_empty() || saved.token_endpoint.is_empty() {
            let endpoints = provider::discover(provider, &saved.issuer).await?;
            settings.set_endpoints(provider, endpoints.authorization, endpoints.token);
        }
        if let Some(secret) = b["clientSecret"].as_str().map(str::trim).filter(|secret| !secret.is_empty()) {
            crate::market::vault::write(&hub.store, &config::secret_slot(provider), secret)?;
        }
    }
    settings.save(&hub.store)?;
    Ok(status(&hub.store, hub.port))
}

fn set_admins(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let mut settings = config::Settings::load(&hub.store);
    settings.set_admin_emails(b)?;
    settings.save(&hub.store)?;
    Ok(status(&hub.store, hub.port))
}

#[cfg(test)]
#[path = "signin_tests.rs"]
mod tests;
