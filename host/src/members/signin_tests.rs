//! Tests for member sign-in with an OpenID Connect provider: the setting, the
//! state/PKCE/issuer/nonce checks, who an email signs in as, the userinfo confirmation
//! and Microsoft's claims. A child module of `signin` (`docs/reference/sign-in-providers.md`).

use super::{config, flow, provider::Provider, status};
use crate::hub::Hub;
use crate::remote::identity::Identity;
use crate::store::{Role, Store};
use serde_json::json;
use std::sync::Arc;

fn hub() -> Arc<Hub> {
    let dir = std::env::temp_dir().join(format!("codync-signin-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let store = Store::open(std::path::Path::new(":memory:")).unwrap();
    Hub::new(store, "x".into(), Identity::load_or_create(&dir).unwrap(), "t".into(), 0)
}

/// Saves one provider for real: its secret in the vault, its setting in `kv`.
fn configure(hub: &Hub, provider: Provider) {
    *hub.store.secret_key.lock().unwrap() = Some(zeroize::Zeroizing::new(vec![7; 32]));
    crate::market::vault::write(&hub.store, &config::secret_slot(provider), "client-secret").unwrap();
    let mut settings = config::Settings::load(&hub.store);
    settings.admin_emails = vec!["boss@example.com".into()];
    settings
        .apply_provider(
            provider,
            &json!({
                "clientId": "client",
                "issuer": "https://id.example.com",
                "scopes": ["openid", "email"],
            }),
            true,
        )
        .unwrap();
    settings.set_endpoints(provider, "https://id.example.com/authorize".into(), "https://id.example.com/token".into());
    settings.save(&hub.store).unwrap();
}

#[test]
fn a_half_configured_provider_is_refused_naming_the_missing_part() {
    let mut settings = config::Settings::default();
    let error =
        settings.apply_provider(Provider::Google, &json!({"clientId": "client"}), false).unwrap_err().to_string();
    assert!(error.contains("client secret"), "the refusal names the secret: {error}");
    let error =
        settings.apply_provider(Provider::Google, &json!({"clientSecret": "secret"}), false).unwrap_err().to_string();
    assert!(error.contains("client id"), "the refusal names the client id: {error}");
    let error = settings
        .apply_provider(Provider::Okta, &json!({"clientId": "id", "clientSecret": "s"}), false)
        .unwrap_err()
        .to_string();
    assert!(error.contains("issuer"), "Okta has no well-known issuer: {error}");
    assert!(settings.providers.is_empty(), "nothing half-saved");

    settings.apply_provider(Provider::Google, &json!({"clientId": "id"}), true).unwrap();
    assert_eq!(settings.provider(Provider::Google).unwrap().issuer, "https://accounts.google.com");
}

#[tokio::test]
async fn a_state_from_another_sign_in_or_a_changed_pkce_verifier_is_refused() {
    let hub = hub();
    configure(&hub, Provider::Google);
    let started = flow::start(&hub, &json!({"provider": "google"})).await.unwrap();
    let url = reqwest::Url::parse(started["url"].as_str().unwrap()).unwrap();
    let query: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
    let state = started["state"].as_str().unwrap();
    assert_eq!(query.get("state").map(String::as_str), Some(state), "the client asks with the URL's state");
    assert_eq!(query.get("code_challenge_method").map(String::as_str), Some("S256"));

    // The verifier never leaves the host; the URL carries only its S256 challenge.
    let verifier = flow::verifier_for(state).expect("kept by the host");
    let challenge = query.get("code_challenge").unwrap();
    assert_eq!(&flow::pkce_challenge(&verifier), challenge);
    assert!(flow::check_pkce(&verifier, challenge).is_ok());
    let error = flow::check_pkce("another-verifier", challenge).unwrap_err().to_string();
    assert!(error.contains("PKCE"), "another verifier is refused: {error}");

    let error = flow::finish(&hub, "another-state", Some("code"), None, None).await.unwrap_err().to_string();
    assert!(error.contains("expired or was never started"), "{error}");
}

#[tokio::test]
async fn a_callback_from_another_issuer_or_with_another_nonce_is_refused() {
    let hub = hub();
    configure(&hub, Provider::Google);
    let started = flow::start(&hub, &json!({"provider": "google"})).await.unwrap();
    let state = started["state"].as_str().unwrap();
    let error =
        flow::finish(&hub, state, Some("code"), Some("https://evil.example.com"), None).await.unwrap_err().to_string();
    assert!(error.contains("came back from"), "the callback names the issuer: {error}");

    let claims = json!({"iss": "https://accounts.google.com", "aud": "client", "nonce": "one", "exp": 200});
    let issuer = "https://accounts.google.com";
    assert!(flow::check_id_token(Provider::Google, &claims, issuer, "client", "one", 100).is_ok());
    let error = flow::check_id_token(Provider::Google, &claims, issuer, "client", "two", 100).unwrap_err().to_string();
    assert!(error.contains("doesn't match"), "another request's nonce: {error}");
    let error = flow::check_id_token(Provider::Google, &claims, "https://other.example.com", "client", "one", 100)
        .unwrap_err()
        .to_string();
    assert!(error.contains("came back from"), "another issuer: {error}");
    let error = flow::check_id_token(Provider::Google, &claims, issuer, "client", "one", 200).unwrap_err().to_string();
    assert!(error.contains("expired"), "{error}");
}

#[test]
fn an_unknown_email_is_refused_unless_the_admin_list_names_it() {
    let hub = hub();
    // The policy: sign-in never creates an ordinary member. An unknown email needs an
    // invitation (or SCIM) first; only the administrator list may create a person.
    let error = flow::resolve_person(&hub.store, "stranger@example.com", &[]).unwrap_err().to_string();
    assert!(error.contains("invited"), "{error}");
    assert!(hub.store.person_by_email("stranger@example.com").is_none(), "nothing was created");

    let person = flow::resolve_person(&hub.store, "Boss@Example.com", &["boss@example.com".into()]).unwrap();
    assert_eq!(person.role, Role::Admin);
    assert_eq!(person.email.as_deref(), Some("boss@example.com"));
}

#[test]
fn the_admin_list_is_re_read_at_each_sign_in() {
    let hub = hub();
    let ana = hub.store.add_person("Ana", Some("ana@example.com")).unwrap();
    assert_eq!(flow::resolve_person(&hub.store, "ana@example.com", &[]).unwrap().role, Role::Member);
    let promoted = flow::resolve_person(&hub.store, "ana@example.com", &["ana@example.com".into()]).unwrap();
    assert_eq!(promoted.role, Role::Admin, "editing the list takes effect at the next sign-in");
    // Taking it off the list doesn't demote: the People screen is where a role changes.
    assert_eq!(flow::resolve_person(&hub.store, "ana@example.com", &[]).unwrap().role, Role::Admin);
    assert_eq!(hub.store.person(&ana.id).unwrap().role, Role::Admin);
}

#[test]
fn microsoft_falls_back_from_email_to_upn_to_preferred_username() {
    let all = json!({"email": "a@x.com", "upn": "b@x.com", "preferred_username": "c@x.com"});
    assert_eq!(flow::email_from_claims(Provider::Microsoft, &all).unwrap(), "a@x.com");
    let no_email = json!({"upn": "b@x.com", "preferred_username": "c@x.com"});
    assert_eq!(flow::email_from_claims(Provider::Microsoft, &no_email).unwrap(), "b@x.com");
    let only_username = json!({"preferred_username": "c@x.com"});
    assert_eq!(flow::email_from_claims(Provider::Microsoft, &only_username).unwrap(), "c@x.com");
    let error = flow::email_from_claims(Provider::Microsoft, &json!({})).unwrap_err().to_string();
    assert!(error.contains("didn't send an email"), "the refusal says why: {error}");
    // Google and Okta have no UPN: an email claim is the only address they may name.
    assert!(flow::email_from_claims(Provider::Google, &no_email).is_err());
    assert!(flow::email_from_claims(Provider::Okta, &only_username).is_err());
}

#[test]
fn userinfo_confirms_the_account_and_names_the_email() {
    let id = json!({"sub": "u-1", "email": "id@x.com"});
    let info = json!({"sub": "u-1", "email": "info@x.com", "email_verified": true});
    assert_eq!(
        flow::confirmed_identity(&id, &info, Provider::Google).unwrap(),
        "info@x.com",
        "userinfo is what the host signs in by"
    );
}

#[test]
fn a_userinfo_for_another_account_is_refused() {
    let id = json!({"sub": "u-1"});
    let info = json!({"sub": "u-2", "email": "other@x.com"});
    let error = flow::confirmed_identity(&id, &info, Provider::Google).unwrap_err().to_string();
    assert!(error.contains("isn't the one"), "{error}");
}

#[test]
fn a_userinfo_without_an_account_or_a_verified_email_is_refused() {
    let id = json!({"sub": "u-1"});
    assert!(flow::confirmed_identity(&id, &json!({"email": "a@x.com"}), Provider::Google).is_err());
    let unverified = json!({"sub": "u-1", "email": "a@x.com", "email_verified": false});
    assert!(flow::confirmed_identity(&id, &unverified, Provider::Google).is_err());
    let microsoft = json!({"sub": "u-1", "upn": "b@x.com"});
    assert_eq!(flow::confirmed_identity(&json!({}), &microsoft, Provider::Microsoft).unwrap(), "b@x.com");
}

#[tokio::test]
async fn an_unreachable_userinfo_is_refused() {
    // A port that was free a moment ago: nothing listens there, so the request fails at once.
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let error = flow::read_userinfo(Provider::Google, &format!("http://127.0.0.1:{port}/userinfo"), "token")
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("Can't reach the sign-in provider"), "the refusal says what failed: {error}");
}

#[test]
fn a_client_secret_is_never_returned() {
    let hub = hub();
    configure(&hub, Provider::Google);
    let view = status(&hub.store, 19222);
    let text = view.to_string();
    assert!(!text.contains("client-secret"), "the status never carries the secret: {text}");
    assert_eq!(view["providers"][0]["clientSecretSet"], true);
    assert_eq!(view["providers"][0]["name"], "Google");
    assert_eq!(view["callbackUrl"], "http://127.0.0.1:19222/signin/callback");
    assert!(!config::Settings::load(&hub.store).to_json().to_string().contains("client-secret"));
}

#[tokio::test]
async fn with_no_provider_configured_nothing_is_offered() {
    let hub = hub();
    let view = status(&hub.store, 19222);
    assert_eq!(view["configured"], false);
    assert!(view["providers"].as_array().unwrap().is_empty());
    let error = flow::start(&hub, &json!({"provider": "google"})).await.unwrap_err().to_string();
    assert!(error.contains("No Google sign-in is set up"), "{error}");
}
