//! This computer's member sign-in setting: the OpenID Connect providers it offers
//! and the emails that always sign in as administrators
//! (docs/reference/sign-in-providers.md).
//!
//! It lives in the `kv` table as one JSON document, like `server_settings`, and is
//! decoded field by field so an unknown value from a newer app doesn't reset the
//! rest. A client secret is never in the document: it goes to the vault under
//! [`secret_slot`], and the document only says whether one is saved.

use super::provider::Provider;
use crate::store::Store;
use anyhow::{Result, bail};
use serde_json::{Value, json};

const KEY: &str = "member.signin";
const DEFAULT_SCOPES: [&str; 3] = ["openid", "email", "profile"];

/// One provider, as saved: what the sign-in screen needs and no secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configured {
    pub provider: Provider,
    pub client_id: String,
    pub issuer: String,
    pub scopes: Vec<String>,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub secret_set: bool,
}

impl Configured {
    fn from_json(value: &Value) -> Option<Self> {
        let text = |key: &str| value[key].as_str().map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned);
        Some(Self {
            provider: Provider::parse(value["provider"].as_str()?).ok()?,
            client_id: text("clientId")?,
            issuer: text("issuer")?,
            scopes: value["scopes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            authorization_endpoint: text("authorizationEndpoint")?,
            token_endpoint: text("tokenEndpoint")?,
            secret_set: value["clientSecretSet"].as_bool().unwrap_or(false),
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "provider": self.provider.as_str(),
            "clientId": self.client_id,
            "issuer": self.issuer,
            "scopes": self.scopes,
            "authorizationEndpoint": self.authorization_endpoint,
            "tokenEndpoint": self.token_endpoint,
            "clientSecretSet": self.secret_set,
        })
    }
}

/// The provider settings and the administrator emails, re-read at every sign-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub admin_emails: Vec<String>,
    pub providers: Vec<Configured>,
}

impl Settings {
    pub fn load(store: &Store) -> Self {
        store
            .kv_get(KEY)
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .map_or_else(Self::default, |value| Self::decode(&value))
    }

    fn decode(value: &Value) -> Self {
        let admin_emails = value["adminEmails"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::trim)
            .filter(|email| !email.is_empty())
            .map(str::to_lowercase)
            .collect();
        let providers = value["providers"].as_array().into_iter().flatten().filter_map(Configured::from_json).collect();
        Self { admin_emails, providers }
    }

    pub fn save(&self, store: &Store) -> Result<()> {
        store.kv_set(KEY, &self.to_json().to_string())
    }

    pub fn to_json(&self) -> Value {
        json!({
            "adminEmails": self.admin_emails,
            "providers": self.providers.iter().map(Configured::to_json).collect::<Vec<_>>(),
        })
    }

    pub fn provider(&self, provider: Provider) -> Option<&Configured> {
        self.providers.iter().find(|saved| saved.provider == provider)
    }

    /// Applies one provider's fields, merging them over what is saved. `secret_set` says
    /// whether a secret is already in the vault. A provider missing a part is refused
    /// with a sentence naming that part, so it never fails at somebody's first sign-in.
    pub fn apply_provider(&mut self, provider: Provider, body: &Value, secret_set: bool) -> Result<()> {
        if body["remove"].as_bool() == Some(true) {
            self.providers.retain(|saved| saved.provider != provider);
            return Ok(());
        }
        let existing = self.provider(provider).cloned();
        let given_secret = text(&body["clientSecret"]);
        let client_id = text(&body["clientId"])
            .or_else(|| existing.as_ref().map(|saved| saved.client_id.clone()))
            .unwrap_or_default();
        if client_id.is_empty() {
            bail!("{} sign-in needs its client id.", provider.name());
        }
        if given_secret.is_none() && !secret_set {
            bail!("{} sign-in needs its client secret.", provider.name());
        }
        let issuer = text(&body["issuer"])
            .or_else(|| existing.as_ref().map(|saved| saved.issuer.clone()))
            .or_else(|| provider.default_issuer().map(str::to_owned))
            .unwrap_or_default();
        if issuer.is_empty() {
            bail!("{} sign-in needs its issuer.", provider.name());
        }
        if !issuer.starts_with("https://") || issuer.len() > 300 || issuer.chars().any(char::is_whitespace) {
            bail!("{} sign-in's issuer must be an https address.", provider.name());
        }
        let scopes = match body.get("scopes") {
            None | Some(Value::Null) => existing.as_ref().map_or_else(default_scopes, |saved| saved.scopes.clone()),
            Some(value) => scopes(value).map_err(|error| anyhow::anyhow!("{} sign-in: {error}", provider.name()))?,
        };
        if !scopes.iter().any(|scope| scope == "openid") {
            bail!("{} sign-in needs the openid scope.", provider.name());
        }
        let issuer = issuer.trim_end_matches('/').to_owned();
        // Endpoints belong to the issuer: another issuer is discovered again.
        let same = existing.as_ref().is_some_and(|saved| saved.issuer == issuer);
        let (authorization_endpoint, token_endpoint) = match &existing {
            Some(saved) if same => (saved.authorization_endpoint.clone(), saved.token_endpoint.clone()),
            _ => (String::new(), String::new()),
        };
        let saved = Configured {
            provider,
            client_id,
            issuer,
            scopes,
            authorization_endpoint,
            token_endpoint,
            secret_set: secret_set || given_secret.is_some(),
        };
        match self.providers.iter_mut().find(|entry| entry.provider == provider) {
            Some(entry) => *entry = saved,
            None => self.providers.push(saved),
        }
        Ok(())
    }

    /// Keeps the discovered endpoints after a provider is saved or its issuer changes.
    pub fn set_endpoints(&mut self, provider: Provider, authorization: String, token: String) {
        if let Some(saved) = self.providers.iter_mut().find(|entry| entry.provider == provider) {
            saved.authorization_endpoint = authorization;
            saved.token_endpoint = token;
        }
    }

    /// Replaces the administrator emails: an address here signs in as an admin every time.
    pub fn set_admin_emails(&mut self, body: &Value) -> Result<()> {
        let items = body["adminEmails"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("adminEmails must be a list of email addresses."))?;
        if items.len() > 50 {
            bail!("Use up to 50 administrator emails.");
        }
        let mut emails: Vec<String> = Vec::new();
        for item in items {
            let email = item.as_str().map(str::trim).filter(|email| !email.is_empty()).ok_or_else(|| {
                anyhow::anyhow!("Each administrator email must be an address, such as you@example.com.")
            })?;
            if email.len() > 200 || !email.contains('@') || email.chars().any(char::is_whitespace) {
                bail!("Use an administrator email like you@example.com.");
            }
            let email = email.to_lowercase();
            if !emails.contains(&email) {
                emails.push(email);
            }
        }
        self.admin_emails = emails;
        Ok(())
    }
}

/// Where one provider's client secret lives in the vault.
pub fn secret_slot(provider: Provider) -> String {
    format!("member.signin.{}.clientSecret", provider.as_str())
}

fn default_scopes() -> Vec<String> {
    DEFAULT_SCOPES.iter().map(|scope| (*scope).to_owned()).collect()
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
}

fn scopes(value: &Value) -> Result<Vec<String>> {
    let items = value.as_array().ok_or_else(|| anyhow::anyhow!("scopes must be a list of words."))?;
    if items.len() > 20 {
        bail!("use up to 20 scopes.");
    }
    let mut scopes: Vec<String> = Vec::new();
    for item in items {
        let scope = item
            .as_str()
            .map(str::trim)
            .filter(|scope| !scope.is_empty() && scope.len() <= 100 && !scope.chars().any(char::is_whitespace))
            .ok_or_else(|| anyhow::anyhow!("each scope is one word, such as openid or email."))?;
        if !scopes.iter().any(|saved| saved == scope) {
            scopes.push(scope.to_owned());
        }
    }
    if scopes.is_empty() {
        bail!("name at least one scope, such as openid.");
    }
    Ok(scopes)
}
