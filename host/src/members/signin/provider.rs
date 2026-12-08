//! The identity providers a member can sign in with, and the discovery document
//! each one answers: Google, Microsoft and Okta (docs/reference/sign-in-providers.md).
//!
//! Google and Microsoft have a well-known issuer, so the owner only names them;
//! Okta is every company's own address, so its issuer is required. The endpoints
//! themselves are always discovered, never guessed, because one tenant's
//! addresses are not another's.

use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::time::Duration;

/// One of the three providers the sign-in screen can offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Google,
    Microsoft,
    Okta,
}

impl Provider {
    pub const ALL: [Self; 3] = [Self::Google, Self::Microsoft, Self::Okta];

    pub fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "google" => Ok(Self::Google),
            "microsoft" => Ok(Self::Microsoft),
            "okta" => Ok(Self::Okta),
            other => bail!("Unknown sign-in provider \"{other}\": use google, microsoft or okta."),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::Microsoft => "microsoft",
            Self::Okta => "okta",
        }
    }

    /// The name the sign-in screen shows.
    pub fn name(self) -> &'static str {
        match self {
            Self::Google => "Google",
            Self::Microsoft => "Microsoft",
            Self::Okta => "Okta",
        }
    }

    /// The issuer when the owner names none: Okta has none, since it is the company's own.
    pub fn default_issuer(self) -> Option<&'static str> {
        match self {
            Self::Google => Some("https://accounts.google.com"),
            Self::Microsoft => Some("https://login.microsoftonline.com/common/v2.0"),
            Self::Okta => None,
        }
    }

    /// Whether `issuer` names a multi-tenant Microsoft entry (`common`, `organizations`
    /// or `consumers`), whose ID tokens carry the signing-in directory's own issuer.
    fn multi_tenant_microsoft(issuer: &str) -> bool {
        let issuer = issuer.trim_end_matches('/');
        let Some(rest) = issuer.strip_prefix("https://login.microsoftonline.com/") else { return false };
        matches!(rest.split('/').next(), Some("common" | "organizations" | "consumers"))
    }

    /// Whether an issuer that came back is the one this provider was configured with.
    /// A multi-tenant Microsoft app is answered by the person's own directory, so its
    /// tenant segment differs from `common`; the fixed host and `/v2.0` suffix still match.
    pub fn issuer_matches(self, got: &str, wanted: &str) -> bool {
        let (got, wanted) = (got.trim().trim_end_matches('/'), wanted.trim().trim_end_matches('/'));
        if got.eq_ignore_ascii_case(wanted) {
            return true;
        }
        self == Self::Microsoft
            && Self::multi_tenant_microsoft(wanted)
            && got.starts_with("https://login.microsoftonline.com/")
            && got.ends_with("/v2.0")
    }
}

/// The issuer's addresses, read from its discovery document: where consent happens,
/// where a code becomes a token, and where the token's account is confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoints {
    pub authorization: String,
    pub token: String,
    pub userinfo: String,
}

/// Reads `{issuer}/.well-known/openid-configuration` and keeps its endpoints.
/// The document must name the issuer it was asked for: one that names another is refused.
pub async fn discover(provider: Provider, issuer: &str) -> Result<Endpoints> {
    let url = format!("{}/.well-known/openid-configuration", issuer.trim_end_matches('/'));
    let response = crate::http()
        .get(&url)
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .context("The sign-in provider did not answer discovery.")?;
    if !response.status().is_success() {
        bail!("The sign-in provider answered {} for its discovery document.", response.status());
    }
    let answer: Value = response.json().await.context("The discovery document is not JSON.")?;
    named(provider, &answer, issuer)
}

/// The endpoints in a discovery document that names `issuer`. A multi-tenant Microsoft
/// document names the signing-in directory, which `issuer_matches` allows.
pub fn named(provider: Provider, answer: &Value, issuer: &str) -> Result<Endpoints> {
    let named = answer["issuer"]
        .as_str()
        .map(str::trim)
        .filter(|named| !named.is_empty())
        .ok_or_else(|| anyhow::anyhow!("The discovery document names no issuer."))?;
    if !provider.issuer_matches(named, issuer) {
        bail!("The discovery document names {named}, not {issuer}.");
    }
    let endpoint = |key: &str| {
        answer[key]
            .as_str()
            .map(str::trim)
            .filter(|value| value.starts_with("https://"))
            .map(str::to_owned)
            .ok_or_else(|| anyhow::anyhow!("The discovery document has no https {key}."))
    };
    Ok(Endpoints {
        authorization: endpoint("authorization_endpoint")?,
        token: endpoint("token_endpoint")?,
        userinfo: endpoint("userinfo_endpoint")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn each_provider_has_its_name_and_issuer() {
        assert_eq!(Provider::parse(" Google ").unwrap(), Provider::Google);
        assert_eq!(Provider::parse("MICROSOFT").unwrap(), Provider::Microsoft);
        assert_eq!(Provider::parse("okta").unwrap(), Provider::Okta);
        assert!(Provider::parse("github").is_err());
        assert_eq!(Provider::Okta.default_issuer(), None, "Okta is each company's own address");
        assert!(Provider::Google.default_issuer().unwrap().starts_with("https://"));
    }

    #[test]
    fn a_multi_tenant_microsoft_answer_matches_its_own_directory() {
        let common = "https://login.microsoftonline.com/common/v2.0";
        let tenant = "https://login.microsoftonline.com/11111111-2222-3333-4444-555555555555/v2.0";
        assert!(Provider::Microsoft.issuer_matches(tenant, common), "the signing-in directory names itself");
        assert!(!Provider::Microsoft.issuer_matches("https://evil.example.com/v2.0", common));
        assert!(!Provider::Google.issuer_matches(tenant, common), "only Microsoft is multi-tenant");
        assert!(Provider::Google.issuer_matches("https://accounts.google.com/", "https://accounts.google.com"));
        assert!(!Provider::Google.issuer_matches("https://accounts.example.com", "https://accounts.google.com"));
    }

    #[test]
    fn discovery_keeps_only_https_endpoints_of_the_issuer_it_names() {
        let document = json!({
            "issuer": "https://id.example.com",
            "authorization_endpoint": "https://id.example.com/authorize",
            "token_endpoint": "https://id.example.com/token",
            "userinfo_endpoint": "https://id.example.com/userinfo",
        });
        let endpoints = named(Provider::Google, &document, "https://id.example.com/").unwrap();
        assert_eq!(endpoints.authorization, "https://id.example.com/authorize");
        assert_eq!(endpoints.token, "https://id.example.com/token");
        assert_eq!(endpoints.userinfo, "https://id.example.com/userinfo");
        assert!(
            named(Provider::Google, &document, "https://other.example.com").is_err(),
            "the document names another issuer"
        );
        let plain = json!({
            "issuer": "https://id.example.com",
            "authorization_endpoint": "http://id.example.com/authorize",
            "token_endpoint": "https://id.example.com/token",
            "userinfo_endpoint": "https://id.example.com/userinfo",
        });
        assert!(
            named(Provider::Google, &plain, "https://id.example.com").is_err(),
            "consent is never sent over plain http"
        );
        let no_identity = json!({
            "issuer": "https://id.example.com",
            "authorization_endpoint": "https://id.example.com/authorize",
            "token_endpoint": "https://id.example.com/token",
        });
        assert!(
            named(Provider::Google, &no_identity, "https://id.example.com").is_err(),
            "without userinfo the account is never confirmed"
        );
        let unnamed = json!({
            "authorization_endpoint": "https://id.example.com/authorize",
            "token_endpoint": "https://id.example.com/token",
            "userinfo_endpoint": "https://id.example.com/userinfo",
        });
        assert!(
            named(Provider::Google, &unnamed, "https://id.example.com").is_err(),
            "a document that names no issuer is never trusted"
        );
    }
}
