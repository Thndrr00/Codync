//! The OpenID Connect authorization-code + PKCE flow a member signs in with
//! (docs/reference/sign-in-providers.md).
//!
//! The host keeps the `state`, the PKCE verifier and the `nonce` of a started
//! sign-in for a short while, and gives the client only the page to open and the
//! `state` to ask about it later. The provider returns the browser to the host's
//! own loopback callback, which checks the issuer and nonce, trades the code for an
//! ID token, finds the person by verified email and starts the ordinary member
//! session. The client polls for that session; no token ever travels in a URL.

use super::config::{self, Configured, Settings};
use super::provider::Provider;
use crate::LockExt;
use crate::hub::Hub;
use crate::store::{Role, now_ms};
use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How long a started sign-in waits for its callback.
const PENDING_FOR: Duration = Duration::from_mins(10);
const TIMEOUT: Duration = Duration::from_secs(20);

struct Pending {
    provider: Provider,
    verifier: String,
    /// The S256 challenge sent to the provider, checked against the verifier on return.
    challenge: String,
    nonce: String,
    redirect_uri: String,
    issuer: String,
    name: String,
    platform: String,
    started: Instant,
    claimed: bool,
    outcome: Option<Outcome>,
}

#[derive(Clone)]
enum Outcome {
    Done(Value),
    Failed(String),
}

/// What one callback needs from its pending sign-in.
struct Attempt {
    provider: Provider,
    verifier: String,
    challenge: String,
    nonce: String,
    redirect_uri: String,
    issuer: String,
    name: String,
    platform: String,
}

static PENDING: Mutex<Option<HashMap<String, Pending>>> = Mutex::new(None);

/// Where a provider sends the browser back: this host's own loopback page.
pub fn redirect_uri(port: u16) -> String {
    format!("http://127.0.0.1:{port}/signin/callback")
}

/// The S256 challenge of a PKCE verifier (RFC 7636).
pub fn pkce_challenge(verifier: &str) -> String {
    crate::remote::crypto::b64(&crate::remote::crypto::sha256(&[verifier.as_bytes()]))
}

/// Checks the host-held verifier against the challenge it sent: a pair that doesn't
/// match means the sign-in request changed under us, and the code is not exchanged.
pub fn check_pkce(verifier: &str, challenge: &str) -> Result<()> {
    if crate::remote::crypto::ct_eq(pkce_challenge(verifier).as_bytes(), challenge.trim().as_bytes()) {
        Ok(())
    } else {
        bail!("This sign-in's PKCE check didn't match. Start it again from Codync.");
    }
}

fn expired() -> anyhow::Error {
    anyhow!("This sign-in expired or was never started. Start it again from Codync.")
}

/// Starts a sign-in: the page to open in the browser and the `state` to ask about it with.
pub async fn start(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let provider = Provider::parse(b["provider"].as_str().unwrap_or_default())?;
    let settings = Settings::load(&hub.store);
    let saved = settings
        .provider(provider)
        .cloned()
        .ok_or_else(|| anyhow!("No {} sign-in is set up on this computer.", provider.name()))?;
    if saved.authorization_endpoint.is_empty() || saved.token_endpoint.is_empty() {
        bail!("{} sign-in is not ready on this computer. Save it again in Settings.", provider.name());
    }
    crate::market::vault::unlock(hub.clone()).await?;
    if crate::market::vault::read(&hub.store, &config::secret_slot(provider))?.is_none_or(|secret| secret.is_empty()) {
        bail!("{} sign-in has no client secret on this computer. Save it again in Settings.", provider.name());
    }

    let verifier = crate::remote::crypto::b64(&crate::remote::crypto::random::<32>());
    let challenge = pkce_challenge(&verifier);
    let state = crate::remote::crypto::b64(&crate::remote::crypto::random::<32>());
    let nonce = crate::remote::crypto::b64(&crate::remote::crypto::random::<16>());
    let redirect_uri = redirect_uri(hub.port);
    let mut link = reqwest::Url::parse(&saved.authorization_endpoint)?;
    {
        let mut query = link.query_pairs_mut();
        query
            .append_pair("response_type", "code")
            .append_pair("client_id", &saved.client_id)
            .append_pair("redirect_uri", &redirect_uri)
            .append_pair("scope", &saved.scopes.join(" "))
            .append_pair("state", &state)
            .append_pair("nonce", &nonce)
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256");
    }

    let name = b["name"].as_str().map(str::trim).filter(|name| !name.is_empty()).unwrap_or("Member sign-in");
    let platform = b["platform"].as_str().map(str::trim).filter(|platform| !platform.is_empty()).unwrap_or("desktop");
    let mut pending = PENDING.locked();
    let map = pending.get_or_insert_with(HashMap::new);
    map.retain(|_, entry| entry.started.elapsed() < PENDING_FOR);
    map.insert(
        state.clone(),
        Pending {
            provider,
            verifier,
            challenge,
            nonce,
            redirect_uri,
            issuer: saved.issuer,
            name: name.to_owned(),
            platform: platform.to_owned(),
            started: Instant::now(),
            claimed: false,
            outcome: None,
        },
    );
    Ok(json!({"url": link.as_str(), "state": state}))
}

/// The answer to a started sign-in: still pending, its session, or the reason it failed.
/// A finished sign-in is answered once.
pub fn result(b: &Value) -> Result<Value> {
    let state = b["state"]
        .as_str()
        .map(str::trim)
        .filter(|state| !state.is_empty())
        .ok_or_else(|| anyhow!("`state` is required"))?;
    let mut pending = PENDING.locked();
    let map = pending.as_mut().ok_or_else(expired)?;
    map.retain(|_, entry| entry.started.elapsed() < PENDING_FOR);
    let outcome = map.get(state).map(|entry| entry.outcome.clone()).ok_or_else(expired)?;
    match outcome {
        None => Ok(json!({"status": "pending"})),
        Some(Outcome::Failed(reason)) => {
            map.remove(state);
            Err(anyhow!(reason))
        }
        Some(Outcome::Done(session)) => {
            map.remove(state);
            Ok(json!({"status": "done", "session": session}))
        }
    }
}

/// Finishes a sign-in from the provider's callback. Every failure is kept for the
/// polling client too, so the page and the app tell the same sentence.
pub async fn finish(
    hub: &Arc<Hub>,
    state: &str,
    code: Option<&str>,
    iss: Option<&str>,
    error: Option<&str>,
) -> Result<()> {
    let attempt = claim(state)?;
    let result = complete(hub, &attempt, code, iss, error).await;
    let outcome = match &result {
        Ok(session) => Outcome::Done(session.clone()),
        Err(reason) => Outcome::Failed(format!("{reason:#}")),
    };
    settle(state, outcome);
    result.map(|_| ())
}

fn claim(state: &str) -> Result<Attempt> {
    let mut pending = PENDING.locked();
    let map = pending.as_mut().ok_or_else(expired)?;
    map.retain(|_, entry| entry.started.elapsed() < PENDING_FOR);
    let entry = map.get_mut(state).ok_or_else(expired)?;
    if entry.claimed {
        bail!("This sign-in is already being finished.");
    }
    entry.claimed = true;
    Ok(Attempt {
        provider: entry.provider,
        verifier: entry.verifier.clone(),
        challenge: entry.challenge.clone(),
        nonce: entry.nonce.clone(),
        redirect_uri: entry.redirect_uri.clone(),
        issuer: entry.issuer.clone(),
        name: entry.name.clone(),
        platform: entry.platform.clone(),
    })
}

fn settle(state: &str, outcome: Outcome) {
    let mut pending = PENDING.locked();
    if let Some(map) = pending.as_mut()
        && let Some(entry) = map.get_mut(state)
    {
        entry.outcome = Some(outcome);
    }
}

async fn complete(
    hub: &Arc<Hub>,
    attempt: &Attempt,
    code: Option<&str>,
    iss: Option<&str>,
    error: Option<&str>,
) -> Result<Value> {
    if let Some(error) = error.filter(|error| !error.is_empty()) {
        bail!("Sign-in didn't finish: {error}");
    }
    // A consent that names where it came from must name the issuer it was sent to (RFC 9207).
    if let Some(iss) = iss.filter(|iss| !iss.is_empty())
        && !attempt.provider.issuer_matches(iss, &attempt.issuer)
    {
        bail!("The sign-in came back from {iss}, not {}. Start it again from Codync.", attempt.issuer);
    }
    let code = code.filter(|code| !code.is_empty()).ok_or_else(|| anyhow!("Sign-in didn't return a code."))?;
    // Read the provider again: it may have been removed or changed while the browser was open.
    let settings = Settings::load(&hub.store);
    let saved = settings
        .provider(attempt.provider)
        .cloned()
        .ok_or_else(|| anyhow!("{} sign-in was removed on this computer.", attempt.provider.name()))?;
    let secret = crate::market::vault::read(&hub.store, &config::secret_slot(attempt.provider))?
        .filter(|secret| !secret.is_empty())
        .ok_or_else(|| {
            anyhow!("This computer's sign-in secret is unavailable. Start the sign-in again from the Codync app.")
        })?;
    check_pkce(&attempt.verifier, &attempt.challenge)?;
    let answer = exchange(&saved, &secret, code, &attempt.redirect_uri, &attempt.verifier).await?;
    let id_token = answer["id_token"].as_str().ok_or_else(|| anyhow!("The sign-in provider sent no ID token."))?;
    let claims = claims(id_token)?;
    check_id_token(attempt.provider, &claims, &saved.issuer, &saved.client_id, &attempt.nonce, now_seconds())?;
    // The ID token is bound to this sign-in but its signature is not checked here. The provider's own
    // userinfo endpoint, read with the access token over TLS, is what confirms the account.
    let access = answer["access_token"]
        .as_str()
        .filter(|token| !token.is_empty())
        .ok_or_else(|| anyhow!("The sign-in provider sent no access token."))?;
    let identity = userinfo(attempt.provider, &saved.issuer, access).await?;
    let email = confirmed_identity(&claims, &identity, attempt.provider)?;
    let person = resolve_person(&hub.store, &email, &settings.admin_emails)?;
    let device = json!({"name": attempt.name, "platform": attempt.platform});
    super::super::start_session(hub, &person, &device, "Sign-in")
}

/// The account the provider's own userinfo endpoint confirms for `access_token`.
async fn userinfo(provider: Provider, issuer: &str, access_token: &str) -> Result<Value> {
    let endpoints = super::provider::discover(provider, issuer).await?;
    read_userinfo(provider, &endpoints.userinfo, access_token).await
}

/// Reads one userinfo endpoint with the access token: a JSON object is the account's claims,
/// and no answer, an error status or another body refuses the sign-in.
pub(super) async fn read_userinfo(provider: Provider, endpoint: &str, access_token: &str) -> Result<Value> {
    let response = crate::http()
        .get(endpoint)
        .bearer_auth(access_token)
        .header("accept", "application/json")
        .timeout(TIMEOUT)
        .send()
        .await
        .context("Can't reach the sign-in provider to confirm the account.")?;
    let status = response.status();
    let answer: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() || !answer.is_object() {
        bail!("{} couldn't confirm which account signed in ({status}). Try again.", provider.name());
    }
    Ok(answer)
}

/// The verified email the provider's userinfo confirms for a sign-in whose ID token this host checked.
///
/// The two must name the same account: an access token issued to another person must not sign this one in.
pub fn confirmed_identity(id_claims: &Value, userinfo: &Value, provider: Provider) -> Result<String> {
    let named = |claims: &Value| claims["sub"].as_str().filter(|sub| !sub.is_empty()).map(str::to_owned);
    let (signed, confirmed) = (named(id_claims), named(userinfo));
    let Some(confirmed) = confirmed else {
        bail!("{} didn't confirm which account signed in. Try again.", provider.name());
    };
    if signed.as_deref().is_some_and(|signed| signed != confirmed) {
        bail!("The account the sign-in confirmed isn't the one that started it. Start it again from Codync.");
    }
    email_from_claims(provider, userinfo)
}

fn now_seconds() -> u64 {
    u64::try_from(now_ms()).unwrap_or_default() / 1000
}

/// The claims of an ID token. Its signature is not checked here: the token comes
/// straight from the issuer's TLS token endpoint, the issuer, audience, nonce and
/// expiry bind it to this sign-in, and the provider's userinfo endpoint confirms
/// the account before anyone is signed in.
pub fn claims(id_token: &str) -> Result<Value> {
    let payload = id_token.split('.').nth(1).ok_or_else(|| anyhow!("The ID token has no claims."))?;
    let bytes = crate::remote::crypto::unb64(payload).map_err(|_| anyhow!("The ID token is not readable."))?;
    serde_json::from_slice(&bytes).map_err(|_| anyhow!("The ID token is not JSON."))
}

/// Checks the ID token answers this sign-in: its issuer, this app, its nonce, and that it hasn't expired.
pub fn check_id_token(
    provider: Provider,
    claims: &Value,
    issuer: &str,
    client_id: &str,
    nonce: &str,
    now: u64,
) -> Result<()> {
    let got = claims["iss"].as_str().unwrap_or_default();
    if got.is_empty() {
        bail!("The sign-in answer has no issuer.");
    }
    if !provider.issuer_matches(got, issuer) {
        bail!("The sign-in came back from {got}, not {issuer}. Start it again from Codync.");
    }
    let audience = match &claims["aud"] {
        Value::String(aud) => aud == client_id,
        Value::Array(items) => items.iter().any(|item| item.as_str() == Some(client_id)),
        _ => false,
    };
    if !audience {
        bail!("The sign-in answer is for another application.");
    }
    if claims["nonce"].as_str() != Some(nonce) {
        bail!("The sign-in answer doesn't match this request. Start it again from Codync.");
    }
    let expires = claims["exp"].as_u64().unwrap_or_default();
    if expires <= now {
        bail!("The sign-in answer expired. Start it again from Codync.");
    }
    Ok(())
}

/// The verified email an account's claims name. Microsoft sends `email`, but a multi-tenant
/// registration may leave it out, so `upn` and then `preferred_username` stand in.
pub fn email_from_claims(provider: Provider, claims: &Value) -> Result<String> {
    let microsoft = || usable(claims, "upn").or_else(|| usable(claims, "preferred_username"));
    let email = usable(claims, "email").or_else(|| if provider == Provider::Microsoft { microsoft() } else { None });
    let Some(email) = email else {
        tracing::warn!(provider = provider.as_str(), "the account's claims carried no usable email");
        bail!(
            "{} didn't send an email address for this account. Add the email claim to the app registration, or sign in with another account.",
            provider.name()
        );
    };
    if claims["email_verified"].as_bool() == Some(false) {
        bail!("{} hasn't verified {email} yet.", provider.name());
    }
    Ok(email.to_lowercase())
}

fn usable<'a>(claims: &'a Value, key: &str) -> Option<&'a str> {
    claims[key].as_str().map(str::trim).filter(|email| email.contains('@') && !email.chars().any(char::is_whitespace))
}

/// The person an email signs in as. An address on the administrator list is found or made
/// an admin on every sign-in, since the list is re-read each time; anyone else must
/// already be a person (invited, SCIM-provisioned or added in People). Sign-in never
/// creates an ordinary member.
pub fn resolve_person(
    store: &crate::store::Store,
    email: &str,
    admin_emails: &[String],
) -> Result<crate::store::Person> {
    let email = email.trim().to_lowercase();
    let admin = admin_emails.iter().any(|listed| listed.eq_ignore_ascii_case(&email));
    match store.person_by_email(&email) {
        Some(person) if admin && person.role != Role::Admin => {
            Ok(store.set_person_role(&person.id, Role::Admin)?.unwrap_or(person))
        }
        Some(person) => Ok(person),
        None if admin => {
            let local = email.split('@').next().unwrap_or("Member");
            let name: String = local.chars().take(crate::people::MAX_NAME_CHARS).collect();
            let name = if name.is_empty() { "Member" } else { name.as_str() };
            store.add_person_with_role(name, Some(&email), Role::Admin)
        }
        None => bail!("No member with that email has been invited on this computer. Ask the owner for an invitation."),
    }
}

async fn exchange(saved: &Configured, secret: &str, code: &str, redirect_uri: &str, verifier: &str) -> Result<Value> {
    let form = [
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", redirect_uri),
        ("code_verifier", verifier),
        ("client_id", saved.client_id.as_str()),
        ("client_secret", secret),
    ];
    let body =
        form.iter().map(|(key, value)| format!("{}={}", encode(key), encode(value))).collect::<Vec<_>>().join("&");
    let response = crate::http()
        .post(&saved.token_endpoint)
        .header("content-type", "application/x-www-form-urlencoded")
        .header("accept", "application/json")
        .body(body)
        .timeout(TIMEOUT)
        .send()
        .await
        .context("Can't reach the sign-in provider.")?;
    let status = response.status();
    let answer: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() || answer["id_token"].as_str().is_none() {
        let reason = answer["error_description"].as_str().or_else(|| answer["error"].as_str()).unwrap_or_default();
        let reason = if reason.is_empty() { String::new() } else { format!(": {reason}") };
        bail!("{} refused the sign-in ({status}){reason}. Try again.", saved.provider.name());
    }
    Ok(answer)
}

fn encode(value: &str) -> String {
    reqwest::Url::parse_with_params("x:", [("", value)])
        .ok()
        .and_then(|url| url.query().map(|query| query.trim_start_matches('=').to_owned()))
        .unwrap_or_default()
}

/// The PKCE verifier the host keeps for `state`, so a test can prove the URL carried
/// only its challenge.
#[cfg(test)]
pub(super) fn verifier_for(state: &str) -> Option<String> {
    PENDING.locked().as_ref()?.get(state).map(|entry| entry.verifier.clone())
}
