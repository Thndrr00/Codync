//! OAuth 2.0 with PKCE against one X app: the person approves in a browser, a listener on this
//! computer's loopback takes the code back, and the code becomes a token pair.
//!
//! Nothing here is reachable from the internet: the redirect names `127.0.0.1` on a port this
//! process bound a moment before, and the listener answers one request and stops. The person's
//! password never reaches the host; only the code does, and only the verifier that made it can
//! spend it.

use super::client::{self, Endpoint, Tokens};
use anyhow::{Context, Result, bail};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use sha2::{Digest as _, Sha256};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// What the account may do: read posts, post, read users, and come back later without a fresh
/// sign-in.
const SCOPE: &str = "tweet.read tweet.write users.read offline.access";

/// How long the person has to finish in the browser before the listener gives up.
const WAIT: Duration = Duration::from_mins(5);

/// One request is a line of headers; anything longer is not a browser.
const MAX_REQUEST: usize = 8 * 1024;

/// Everything but the unreserved characters, so a client id or a redirect can't break the query.
const VALUE: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');

/// A sign-in that has a listener open and a page the person has not answered yet.
pub(super) struct Pending {
    /// The authorize page, for the client to show or open.
    pub url: String,
    pub state: String,
    pub redirect: String,
    pub verifier: String,
    listener: TcpListener,
}

/// A PKCE pair: the verifier stays here, the challenge travels to X.
pub(super) struct Pkce {
    pub(super) verifier: String,
    pub(super) challenge: String,
}

pub(super) fn pkce() -> Result<Pkce> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| anyhow::anyhow!("Could not generate a sign-in verifier."))?;
    let verifier = URL_SAFE_NO_PAD.encode(bytes);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    Ok(Pkce { verifier, challenge })
}

fn encode(value: &str) -> String {
    utf8_percent_encode(value, VALUE).to_string()
}

/// The page the person approves the app on.
pub(super) fn authorize_url(ep: &Endpoint, client_id: &str, redirect: &str, state: &str, challenge: &str) -> String {
    format!(
        "{}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&code_challenge={}&code_challenge_method=S256",
        ep.authorize,
        encode(client_id),
        encode(redirect),
        encode(SCOPE),
        encode(state),
        encode(challenge),
    )
}

/// Opens a loopback listener and the authorize page for it, without waiting for the browser.
pub(super) async fn prepare(ep: &Endpoint, client_id: &str) -> Result<Pending> {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .context("The host could not open a sign-in listener on this computer.")?;
    let port = listener.local_addr().context("The sign-in listener has no address.")?.port();
    let redirect = format!("http://127.0.0.1:{port}/callback");
    let state = uuid::Uuid::new_v4().simple().to_string();
    let pkce = pkce()?;
    let url = authorize_url(ep, client_id, &redirect, &state, &pkce.challenge);
    Ok(Pending { url, state, redirect, verifier: pkce.verifier, listener })
}

/// Waits for the browser's one callback and answers the token pair it earned.
pub(super) async fn finish(ep: &Endpoint, client_id: &str, pending: Pending) -> Result<Tokens> {
    let query = match tokio::time::timeout(WAIT, take_callback(&pending.listener)).await {
        Ok(callback) => callback?,
        Err(_) => bail!("The X sign-in timed out. Start it again from Codync."),
    };
    let pairs = params(&query);
    if let Some(refused) = value(&pairs, "error") {
        let detail = value(&pairs, "error_description").unwrap_or_default();
        bail!("X did not authorize the app: {}", format!("{refused} {detail}").trim());
    }
    ensure_state(&pairs, &pending.state)?;
    let code = value(&pairs, "code").context("X came back without a code.")?;
    let redirect = pending.redirect.as_str();
    let verifier = pending.verifier.as_str();
    client::tokens(
        ep,
        &[
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", redirect),
            ("client_id", client_id),
            ("code_verifier", verifier),
        ],
    )
    .await
}

/// `after`'s values, decoded: `%20`, `+` and the rest were the browser's doing.
pub(super) fn params(after: &str) -> Vec<(String, String)> {
    after
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            let decode = |text: &str| {
                percent_encoding::percent_decode_str(&text.replace('+', " ")).decode_utf8_lossy().into_owned()
            };
            (decode(key), decode(value))
        })
        .collect()
}

fn value(pairs: &[(String, String)], name: &str) -> Option<String> {
    pairs.iter().find(|(key, _)| key == name).map(|(_, value)| value.trim().to_owned())
}

/// What the browser landed on, as the query of a callback (or an empty string for anything else).
pub(super) fn callback_query(line: &str) -> String {
    let Some(target) = line.split(' ').nth(1) else { return String::new() };
    let Some((path, query)) = target.split_once('?') else { return String::new() };
    if path == "/callback" { query.to_owned() } else { String::new() }
}

/// The one line the listener answers with, always 200: a browser shows it, nobody parses it.
const PAGE: &str = "<!doctype html><meta charset=utf-8><title>Codync</title>\
<body style=\"font-family:system-ui;max-width:32rem;margin:4rem auto;padding:0 1rem\">\
<h1>Codync</h1><p>You can close this tab and go back to Codync.</p></body>";

async fn reply(stream: &mut TcpStream) {
    let body = PAGE;
    let answer = format!(
        "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(answer.as_bytes()).await;
    let _ = stream.flush().await;
}

/// Waits for the browser's one callback and answers the query it carried.
async fn take_callback(listener: &TcpListener) -> Result<String> {
    let (mut stream, _) =
        listener.accept().await.context("The sign-in listener closed before the browser came back.")?;
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let read = stream.read(&mut chunk).await.unwrap_or(0);
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
        if buffer.windows(4).any(|window| window == b"\r\n\r\n") || buffer.len() >= MAX_REQUEST {
            break;
        }
    }
    let text = String::from_utf8_lossy(&buffer);
    let line = text.lines().next().unwrap_or_default().to_owned();
    reply(&mut stream).await;
    Ok(callback_query(&line))
}

/// The code is only good for the request this host started: another page's code is refused.
pub(super) fn ensure_state(pairs: &[(String, String)], expected: &str) -> Result<()> {
    match value(pairs, "state") {
        Some(state) if state == expected => Ok(()),
        _ => bail!("The X sign-in came back for another request. Start it again from Codync."),
    }
}
