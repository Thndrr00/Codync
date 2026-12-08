//! The X API v2: every call the host makes to it, through the egress policy.
//!
//! Two hosts answer v2 (`api.twitter.com` and `api.x.com`), so the allowlist names both. The access
//! token travels in the `Authorization` header, never in the URL, and a refused call is reported
//! without the URL it went to.

use crate::egress::{self, Policy};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::time::Duration;

/// X's allowance for one post's text, for an account without the longer-post option.
pub(super) const MAX_TEXT: usize = 280;

/// Where the API is, where the browser authorizes, and how patiently to talk to it.
#[derive(Clone)]
pub(super) struct Endpoint {
    pub api: String,
    /// The page the person approves the app on; the host never fetches it.
    pub authorize: String,
    pub policy: Policy,
    /// The least time between two polls (X's own rule for this endpoint is one a minute).
    pub poll_every: Duration,
    /// Wait after a failed poll that named no reset.
    pub retry: Duration,
    /// How long one call may take.
    pub timeout: Duration,
    /// The longest the poller waits out a rate limit.
    pub max_wait: Duration,
    /// How long one mention may wait for its bot's final answer.
    pub answer_timeout: Duration,
}

impl Endpoint {
    pub(super) fn x() -> Self {
        Self {
            api: "https://api.twitter.com".into(),
            authorize: "https://x.com/i/oauth2/authorize".into(),
            policy: Policy::Only(&["api.twitter.com", "api.x.com"]),
            poll_every: Duration::from_secs(60),
            retry: Duration::from_secs(15),
            timeout: Duration::from_secs(30),
            max_wait: Duration::from_mins(15),
            answer_timeout: Duration::from_mins(10),
        }
    }
}

/// A 429 from X, with the reset its answer named (epoch seconds) so the poller waits it out.
#[derive(Debug)]
pub(super) struct Limited {
    pub reset: Option<i64>,
}

impl std::fmt::Display for Limited {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.reset {
            Some(at) => write!(f, "X is rate limited until {at}"),
            None => f.write_str("X is rate limited"),
        }
    }
}

impl std::error::Error for Limited {}

/// What the token endpoint answers: a fresh access token and, usually, a rotated refresh token.
pub(super) struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    /// Seconds the access token stays good.
    pub expires_in: i64,
}

async fn send(
    ep: &Endpoint,
    what: &str,
    method: reqwest::Method,
    url: &str,
    build: impl FnOnce(reqwest::RequestBuilder) -> reqwest::RequestBuilder,
) -> Result<Value> {
    let client = egress::client(ep.policy, url)
        .await
        .map_err(|error| anyhow::anyhow!("X {what}: the service is unavailable: {error:#}"))?;
    let response = build(client.request(method, url))
        .timeout(ep.timeout)
        .send()
        .await
        .map_err(|error| anyhow::anyhow!("X {what} failed: {}", error.without_url()))?;
    let status = response.status();
    // The window's end is a header; the body of a 429 says little more.
    let reset = response
        .headers()
        .get("x-rate-limit-reset")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<i64>().ok());
    // A rate limit is a wait even when the body is not JSON, so it is read off the status first.
    if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err(anyhow::Error::new(Limited { reset }));
    }
    let body = egress::json(response, 2 * 1024 * 1024)
        .await
        .with_context(|| format!("X {what} answered {status}"))?;
    if !status.is_success() {
        bail!("X {what}: {}", detail(&body));
    }
    Ok(body)
}

/// What X said went wrong, as one bounded line.
pub(super) fn detail(body: &Value) -> String {
    let text = body["detail"]
        .as_str()
        .or_else(|| body["title"].as_str())
        .or_else(|| body["error"].as_str())
        .unwrap_or("refused");
    text.chars().take(200).collect()
}

/// The account the token belongs to: its numeric id and its handle.
pub(super) async fn me(ep: &Endpoint, token: &str) -> Result<Value> {
    let url = format!("{}/2/users/me", ep.api);
    send(ep, "account", reqwest::Method::GET, &url, |request| request.bearer_auth(token)).await
}

/// Mentions newer than `since` (all of them when it is none), with authors and media expanded.
pub(super) async fn mentions(ep: &Endpoint, token: &str, user_id: &str, since: Option<&str>) -> Result<Value> {
    let mut query: Vec<(&str, String)> = vec![
        ("max_results", "100".into()),
        ("tweet.fields", "created_at,author_id,conversation_id,referenced_tweets,note_tweet,attachments".into()),
        ("expansions", "author_id,attachments.media_keys".into()),
        ("user.fields", "name,username".into()),
        ("media.fields", "url,type".into()),
    ];
    if let Some(since) = since.filter(|since| !since.is_empty()) {
        query.push(("since_id", since.to_owned()));
    }
    let url = format!("{}/2/users/{user_id}/mentions", ep.api);
    send(ep, "mentions", reqwest::Method::GET, &url, |request| request.bearer_auth(token).query(&query)).await
}

/// Posts `text` answering `reply_to`, and answers the id of the post it made.
pub(super) async fn post_reply(ep: &Endpoint, token: &str, text: &str, reply_to: &str) -> Result<String> {
    let body = json!({"text": text, "reply": {"in_reply_to_tweet_id": reply_to}});
    let url = format!("{}/2/tweets", ep.api);
    let sent =
        send(ep, "reply", reqwest::Method::POST, &url, |request| request.bearer_auth(token).json(&body)).await?;
    let id = sent["data"]["id"].as_str().unwrap_or_default().to_owned();
    anyhow::ensure!(!id.is_empty(), "X accepted the reply without naming it.");
    Ok(id)
}

/// The token endpoint: the code just taken, or the refresh token already held. X wants a form body,
/// not JSON, and the fields are ours, so the encoder is the one `url` already gives us.
pub(super) async fn tokens(ep: &Endpoint, fields: &[(&str, &str)]) -> Result<Tokens> {
    let mut form = url::form_urlencoded::Serializer::new(String::new());
    form.extend_pairs(fields.iter().copied());
    let body = form.finish();
    let url = format!("{}/2/oauth2/token", ep.api);
    let answer = send(ep, "token", reqwest::Method::POST, &url, |request| {
        request.header("content-type", "application/x-www-form-urlencoded").body(body)
    })
    .await?;
    Ok(Tokens {
        access_token: answer["access_token"].as_str().context("X sent no access token.")?.to_owned(),
        // A refresh answer may leave it out, which means the one held stays good.
        refresh_token: answer["refresh_token"].as_str().unwrap_or_default().to_owned(),
        expires_in: answer["expires_in"].as_i64().unwrap_or(7_200),
    })
}

/// Renews an access token near its expiry. The refresh token may come back rotated.
pub(super) async fn refresh(ep: &Endpoint, client_id: &str, refresh_token: &str) -> Result<Tokens> {
    tokens(
        ep,
        &[("grant_type", "refresh_token"), ("refresh_token", refresh_token), ("client_id", client_id)],
    )
    .await
}
