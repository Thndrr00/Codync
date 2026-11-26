//! The optional OpenDesign account bridge: use the plan behind an OpenDesign account while the
//! local, account-free studio keeps working exactly as before.
//!
//! OpenDesign owns the account. Its daemon signs in through the `vela` CLI's device flow and keeps
//! the credentials in `~/.amr/config.json`; Codync never sees or stores them. This module forwards
//! four routes to whichever OpenDesign daemon is active (the one Codync runs, or the person's own
//! connection): the account status, starting a sign-in, canceling it, and signing out. The
//! activation URL and code are handed to the client so the person finishes the sign-in in a
//! browser, and the plan and balance come back in the status.
//!
//! Nothing here is required: with no account, or an OpenDesign build without account support, the
//! studio, the design tools and every artifact feature keep working.

use crate::design::source::{Source, active};
use crate::hub::Hub;
use anyhow::{Context, Result, bail};
use reqwest::Method;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

/// Methods this module answers (see `api::host`).
pub const METHODS: &[&str] = &["openDesignAccount", "openDesignSignIn", "openDesignSignInCancel", "openDesignSignOut"];

/// Reading the account is a local file read on the daemon, with a short billing lookup.
const STATUS_TIMEOUT: Duration = Duration::from_secs(8);
/// `vela login` waits for the device authorization to print its activation URL before answering.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(25);
/// Cancel and sign-out are local daemon calls; a logout may also revoke upstream.
const ACTION_TIMEOUT: Duration = Duration::from_secs(20);

pub async fn call(hub: &Arc<Hub>, method: &str, _b: &Value) -> Result<Value> {
    match method {
        "openDesignAccount" => status(hub).await,
        "openDesignSignIn" => sign_in(hub).await,
        "openDesignSignInCancel" => cancel(hub).await,
        "openDesignSignOut" => sign_out(hub).await,
        other => bail!("unknown OpenDesign account method {other}"),
    }
}

/// `openDesignAccount {}`: whether an OpenDesign is connected, whether its account runtime answers,
/// who is signed in and the plan/balance the daemon reports.
pub async fn status(hub: &Arc<Hub>) -> Result<Value> {
    let Some(source) = active(hub)? else {
        return Ok(json!({
            "configured": false,
            "supported": false,
            "signedIn": false,
            "loginInFlight": false,
            "reason": "OpenDesign isn't running on this computer.",
        }));
    };
    status_at(&source).await
}

/// `openDesignSignIn {}`: starts OpenDesign's device authorization and answers its status, including
/// the activation URL and code to show. Already running is not an error: the client keeps polling.
pub async fn sign_in(hub: &Arc<Hub>) -> Result<Value> {
    let source = connected(hub)?;
    let (code, answer) =
        request(&source, Method::POST, "/api/integrations/vela/login", Some(json!({})), LOGIN_TIMEOUT).await?;
    if code == 409 {
        let mut view = status_at(&source).await?;
        view["started"] = json!(false);
        return Ok(view);
    }
    if !(200..300).contains(&code) {
        return unsupported_or_error(code, &answer, "starting the OpenDesign sign-in");
    }
    let mut view = status_at(&source).await?;
    view["started"] = json!(true);
    for key in ["authAttemptId", "profile"] {
        if answer.get(key).is_some() {
            view[key] = answer[key].clone();
        }
    }
    Ok(view)
}

/// `openDesignSignInCancel {}`: stops the device authorization OpenDesign is waiting on.
pub async fn cancel(hub: &Arc<Hub>) -> Result<Value> {
    let source = connected(hub)?;
    let (code, answer) =
        request(&source, Method::POST, "/api/integrations/vela/login/cancel", Some(json!({})), ACTION_TIMEOUT).await?;
    if !(200..300).contains(&code) {
        return unsupported_or_error(code, &answer, "canceling the OpenDesign sign-in");
    }
    status_at(&source).await
}

/// `openDesignSignOut {}`: signs the daemon out. OpenDesign's logout requires the account and
/// credential revision it is about to remove, so read the status first and pass both back.
pub async fn sign_out(hub: &Arc<Hub>) -> Result<Value> {
    let source = connected(hub)?;
    sign_out_at(&source).await
}

async fn sign_out_at(source: &Source) -> Result<Value> {
    let (code, raw) = request(source, Method::GET, "/api/integrations/vela/status", None, STATUS_TIMEOUT).await?;
    if !(200..300).contains(&code) {
        return unsupported_or_error(code, &raw, "reading the OpenDesign account");
    }
    if raw["loggedIn"].as_bool() != Some(true) {
        return status_at(source).await;
    }
    let user = raw["user"]["id"].as_str().unwrap_or_default();
    let revision =
        raw["credentialRevision"].as_str().context("OpenDesign didn't name the account revision to sign out")?;
    let body = json!({"expectedAppUserId": user, "expectedCredentialRevision": revision});
    let (code, answer) =
        request(source, Method::POST, "/api/integrations/vela/logout", Some(body), ACTION_TIMEOUT).await?;
    if code == 409 {
        bail!("The OpenDesign account changed while signing out. Try again.");
    }
    if !(200..300).contains(&code) {
        return unsupported_or_error(code, &answer, "signing out of OpenDesign");
    }
    status_at(source).await
}

fn connected(hub: &Hub) -> Result<Source> {
    active(hub)?.context("OpenDesign isn't running on this computer.")
}

/// One daemon status, normalized for the clients. An older OpenDesign (404) or one without the
/// account runtime (503) answers `supported: false` with one sentence instead of an error.
async fn status_at(source: &Source) -> Result<Value> {
    let (code, raw) = request(source, Method::GET, "/api/integrations/vela/status", None, STATUS_TIMEOUT).await?;
    if !(200..300).contains(&code) {
        return unsupported_or_error(code, &raw, "reading the OpenDesign account");
    }
    let user = raw.get("user").filter(|user| user.is_object()).cloned().unwrap_or(Value::Null);
    let account = raw.get("account").filter(|account| account.is_object());
    let plan =
        account.and_then(|account| account["plan"].as_str()).or_else(|| user["plan"].as_str()).map(str::to_owned);
    let balance = account.and_then(|account| account["balanceUsd"].as_str()).map(str::to_owned);
    Ok(json!({
        "configured": true,
        "supported": true,
        "signedIn": raw["loggedIn"].as_bool() == Some(true) && raw["sessionState"] != "signed_out",
        "session": raw["sessionState"].as_str().unwrap_or("signed_out"),
        "user": user,
        "plan": plan,
        "balanceUsd": balance,
        "loginInFlight": raw["loginInFlight"].as_bool() == Some(true),
        "activationUrl": raw.get("activationUrl").cloned().unwrap_or(Value::Null),
        "userCode": raw.get("userCode").cloned().unwrap_or(Value::Null),
        "browserOpenFailed": raw["browserOpenFailed"].as_bool() == Some(true),
        "consoleOrigin": raw.get("consoleOrigin").cloned().unwrap_or(Value::Null),
    }))
}

/// An account call that OpenDesign couldn't answer. 404 and 503 are expected on builds without the
/// account runtime; anything else is a real error with a sentence naming the action.
fn unsupported_or_error(code: u16, answer: &Value, action: &str) -> Result<Value> {
    if code == 404 {
        return Ok(json!({
            "configured": true,
            "supported": false,
            "signedIn": false,
            "loginInFlight": false,
            "reason": "This OpenDesign build has no account support. The local studio keeps working.",
        }));
    }
    let said = answer["error"].as_str().or_else(|| answer["message"].as_str()).unwrap_or_default();
    let no_runtime = code == 503
        || said.to_ascii_lowercase().contains("amr-runtime-unavailable")
        || said.to_ascii_lowercase().contains("amr runtime")
        || said.to_ascii_lowercase().contains("vela binary");
    if no_runtime {
        return Ok(json!({
            "configured": true,
            "supported": false,
            "signedIn": false,
            "loginInFlight": false,
            "reason": "OpenDesign's account runtime (vela) isn't installed. The local studio keeps working.",
        }));
    }
    let detail = if said.is_empty() { "no answer" } else { said };
    bail!("OpenDesign couldn't finish {action}: {detail}")
}

async fn request(
    source: &Source,
    method: Method,
    path: &str,
    body: Option<Value>,
    timeout: Duration,
) -> Result<(u16, Value)> {
    let url = format!("{}{path}", source.url.trim_end_matches('/'));
    let mut request = crate::http().request(method, &url).bearer_auth(&source.token).timeout(timeout);
    if let Some(body) = body {
        request = request.json(&body);
    }
    let response = request.send().await.with_context(|| format!("OpenDesign didn't answer at {url}"))?;
    let code = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    let answer = serde_json::from_str(&text).unwrap_or(Value::Null);
    Ok((code, answer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Json, Router,
        extract::State,
        routing::{get, post},
    };
    use std::sync::{Arc as StdArc, Mutex as StdMutex};
    use tokio::task::JoinHandle;

    /// A daemon stand-in on a free loopback port.
    async fn daemon(app: Router) -> (Source, JoinHandle<()>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = listener.local_addr().expect("an address");
        let task = tokio::spawn(async move {
            axum::serve(listener, app).await.expect("the stand-in daemon");
        });
        (Source { url: format!("http://{address}"), token: "secret".into() }, task)
    }

    #[tokio::test]
    async fn a_status_is_normalized_for_the_clients() {
        let (source, task) = daemon(Router::new().route(
            "/api/integrations/vela/status",
            get(|| async {
                Json(json!({
                    "loggedIn": true,
                    "sessionState": "authenticated",
                    "user": {"id": "u1", "email": "ada@example.com", "name": "Ada"},
                    "account": {"plan": "design", "balanceUsd": "12.50"},
                    "loginInFlight": false,
                }))
            }),
        ))
        .await;
        let view = status_at(&source).await.expect("a status");
        assert_eq!(view["supported"], true);
        assert_eq!(view["signedIn"], true);
        assert_eq!(view["user"]["email"], "ada@example.com");
        assert_eq!(view["plan"], "design");
        assert_eq!(view["balanceUsd"], "12.50");
        assert_eq!(view["loginInFlight"], false);
        task.abort();
    }

    #[tokio::test]
    async fn a_build_without_accounts_says_local_mode_still_works() {
        let (source, task) = daemon(
            Router::new().route("/api/integrations/vela/status", get(|| async { axum::http::StatusCode::NOT_FOUND })),
        )
        .await;
        let view = status_at(&source).await.expect("a view");
        assert_eq!(view["supported"], false);
        assert_eq!(view["configured"], true);
        assert!(view["reason"].as_str().unwrap_or_default().contains("keeps working"));
        task.abort();
    }

    #[tokio::test]
    async fn signing_out_uses_the_revision_open_design_gave() {
        let seen: StdArc<StdMutex<Option<Value>>> = StdArc::default();
        let state = seen.clone();
        let (source, task) = daemon(
            Router::new()
                .route(
                    "/api/integrations/vela/status",
                    get(|| async {
                        Json(json!({
                            "loggedIn": true,
                            "sessionState": "authenticated",
                            "credentialRevision": "rev-9",
                            "user": {"id": "u1", "email": "ada@example.com"},
                        }))
                    }),
                )
                .route(
                    "/api/integrations/vela/logout",
                    post(|State(state): State<StdArc<StdMutex<Option<Value>>>>, Json(body): Json<Value>| async move {
                        *state.lock().expect("the body") = Some(body);
                        Json(json!({"ok": true}))
                    }),
                )
                .with_state(state),
        )
        .await;
        let _ = sign_out_at(&source).await.expect("a signed-out status");
        let body = seen.lock().expect("the body").clone().expect("a logout body");
        assert_eq!(body["expectedAppUserId"], "u1");
        assert_eq!(body["expectedCredentialRevision"], "rev-9");
        task.abort();
    }

    #[tokio::test]
    async fn a_login_answers_with_the_activation_details() {
        let (source, task) = daemon(
            Router::new()
                .route(
                    "/api/integrations/vela/login",
                    post(|| async { (axum::http::StatusCode::ACCEPTED, Json(json!({"authAttemptId": "a1"}))) }),
                )
                .route(
                    "/api/integrations/vela/status",
                    get(|| async {
                        Json(json!({
                            "loggedIn": false,
                            "sessionState": "signed_out",
                            "loginInFlight": true,
                            "activationUrl": "https://amr.example/activate?code=ABCD",
                            "userCode": "ABCD",
                        }))
                    }),
                ),
        )
        .await;
        let (code, answer) =
            request(&source, Method::POST, "/api/integrations/vela/login", Some(json!({})), LOGIN_TIMEOUT)
                .await
                .expect("a login");
        assert_eq!(code, 202);
        assert_eq!(answer["authAttemptId"], "a1");
        let view = status_at(&source).await.expect("a status");
        assert_eq!(view["loginInFlight"], true);
        assert_eq!(view["activationUrl"], "https://amr.example/activate?code=ABCD");
        assert_eq!(view["userCode"], "ABCD");
        task.abort();
    }
}
