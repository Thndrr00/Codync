//! Design briefs that start outside Codync: a GitHub issue, a Linear ticket, a Notion page, and the
//! comments on a Figma file.
//!
//! Every method reads with a key this computer already holds — the GitHub token from `github`, or a
//! Linear, Notion or Figma key kept in the credential vault (`integrationKeys`, `setIntegrationKey`)
//! — and answers with the same brief shape: `source`, `title`, `body`, `acceptance`, `url`,
//! `truncated` and the `prompt` a bot starts from. Nothing is posted back to GitHub, Linear or
//! Figma; the one write is `notionExport`, which appends a link and a summary to a page the person
//! names (or the page `notionImport` last read for that bot) and never changes what is there.
//!
//! Requests go through [`crate::security::client`] and [`crate::egress`], so a key only ever reaches
//! the host it belongs to, under this computer's own allowlist rules.

use crate::hub::Hub;
use crate::store::Store;
use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

mod figma;
mod github_issue;
mod keys;
mod linear;
mod links;
mod notion;

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &[
    "designFromIssue",
    "designFromLinear",
    "notionImport",
    "notionExport",
    "figmaComments",
    "integrationKeys",
    "setIntegrationKey",
];

/// One tracker or page answer; longer is a wrong endpoint, not a brief.
const MAX_ANSWER: usize = 512 * 1024;
/// A brief's body, cut here so a huge issue can't flood a bot's context.
const MAX_BODY: usize = 8 * 1024;
/// Enough criteria for a design brief, not a whole backlog.
const MAX_CRITERIA: usize = 20;
/// One request to a tracker is quick; a host that needs longer is unreachable.
const TIMEOUT: Duration = Duration::from_secs(20);

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    // Every method reads a credential; the vault answers once per call, never per slot.
    crate::market::vault::unlock(hub.clone()).await?;
    match method {
        "integrationKeys" => keys::status(&hub.store),
        "setIntegrationKey" => keys::set(&hub.store, b),
        "designFromIssue" => github_issue::call(hub, b).await,
        "designFromLinear" => linear::call(hub, b).await,
        "notionImport" => notion::import(hub, b).await,
        "notionExport" => notion::export(hub, b).await,
        "figmaComments" => figma::call(hub, b).await,
        other => bail!("unknown design integration method {other}"),
    }
}

/// The bot a brief is for: it must exist, so a client can't ask for a deleted one.
fn bot_id<'a>(hub: &Hub, b: &'a Value) -> Result<&'a str> {
    let id = b["botId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`botId` is required")?;
    anyhow::ensure!(hub.store.bot(id)?.is_some_and(|row| !row.deleted), "unknown bot");
    Ok(id)
}

/// A brief read from a tracker or a page, in the shape every source answers with.
struct Brief {
    title: String,
    body: String,
    acceptance: Vec<String>,
    url: String,
}

impl Brief {
    /// The `body` capped at [`MAX_BODY`], with the acceptance list read from it.
    fn new(title: String, body: String, url: String) -> Self {
        let acceptance = acceptance(&body);
        Self { title, body, acceptance, url }
    }

    /// The answer: the fields a client shows and the prompt a bot starts a design from.
    fn answer(self, source: &str) -> Value {
        let shown = truncate(&self.body, MAX_BODY);
        let mut prompt = format!("Design brief for {source}: {}\n{}\n", self.title.trim(), self.url);
        if !shown.trim().is_empty() {
            prompt.push('\n');
            prompt.push_str(shown.trim());
            prompt.push('\n');
        }
        if !self.acceptance.is_empty() {
            prompt.push_str("\nAcceptance criteria:\n");
            for item in &self.acceptance {
                prompt.push_str(&format!("- {item}\n"));
            }
        }
        json!({
            "source": source,
            "title": self.title,
            "body": shown,
            "acceptance": self.acceptance,
            "url": self.url,
            "truncated": shown.len() < self.body.len(),
            "prompt": prompt,
        })
    }
}

/// The criteria listed under an acceptance heading, as lines a brief can carry.
fn acceptance(body: &str) -> Vec<String> {
    const HEADINGS: [&str; 5] =
        ["acceptance criteria", "acceptance", "definition of done", "requirements", "success criteria"];
    let mut items: Vec<String> = Vec::new();
    let mut inside = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if !inside {
            let heading = trimmed.trim_start_matches('#').trim().trim_end_matches(':').trim().to_ascii_lowercase();
            inside = HEADINGS.contains(&heading.as_str());
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        // The list ends at the next heading, or at the first line that isn't an item.
        let Some(item) = criterion(trimmed) else { break };
        items.push(item);
        if items.len() >= MAX_CRITERIA {
            break;
        }
    }
    items
}

/// One list line's text, without its bullet or number.
fn criterion(line: &str) -> Option<String> {
    let rest = match line.strip_prefix(['-', '*', '+']) {
        Some(rest) => rest.trim_start(),
        None => {
            let digits = line.bytes().take_while(u8::is_ascii_digit).count();
            (digits > 0 && line[digits..].starts_with(['.', ')'])).then(|| line[digits + 1..].trim_start())?
        }
    };
    (!rest.trim().is_empty()).then(|| rest.trim().trim_end_matches('.').trim().to_owned())
}

/// At most `max` bytes, cut on a character boundary.
fn truncate(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// `2026-11-19`, the day a summary names.
fn date(ms: i64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp_millis(ms)
        .map(|at| at.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

/// One authenticated request through the egress-checked client, read as JSON.
async fn request(
    store: &Store,
    service: &str,
    url: &str,
    build: impl FnOnce(reqwest::Client) -> reqwest::RequestBuilder,
) -> Result<Value> {
    let client = crate::security::client(store, url).await?;
    let response = build(client)
        .timeout(TIMEOUT)
        .send()
        .await
        .map_err(|error| anyhow!("Can't reach {service}: {}", error.without_url()))?;
    let status = response.status();
    if !status.is_success() {
        let said = crate::egress::body(response, MAX_ANSWER).await.unwrap_or_default();
        bail!("{service} answered {status}.{}", said_message(&said));
    }
    crate::egress::json(response, MAX_ANSWER)
        .await
        .with_context(|| format!("{service} sent an answer this host can't read"))
}

/// A GET with `headers` (name, value), as JSON.
async fn get(store: &Store, service: &str, url: &str, headers: &[(&str, &str)]) -> Result<Value> {
    request(store, service, url, |client| {
        let mut request = client.get(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        request
    })
    .await
}

/// A POST with `headers` and a JSON body, as JSON.
async fn post(store: &Store, service: &str, url: &str, headers: &[(&str, &str)], body: &Value) -> Result<Value> {
    request(store, service, url, |client| {
        let mut request = client.post(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        request.json(body)
    })
    .await
}

/// A PATCH with `headers` and a JSON body, as JSON: Notion appends blocks this way.
async fn patch(store: &Store, service: &str, url: &str, headers: &[(&str, &str)], body: &Value) -> Result<Value> {
    request(store, service, url, |client| {
        let mut request = client.patch(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        request.json(body)
    })
    .await
}

/// The one message a refusal's body names, for the sentence after `GitHub answered 403.`
fn said_message(said: &[u8]) -> String {
    let Ok(value) = serde_json::from_slice::<Value>(said) else { return String::new() };
    let message = value["message"]
        .as_str()
        .or_else(|| value["error"]["message"].as_str())
        .or_else(|| value["error"].as_str())
        .or_else(|| value["errors"][0]["message"].as_str())
        .map(str::trim)
        .filter(|message| !message.is_empty() && message.len() <= 300);
    message.map(|message| format!(" {}", message.trim_end_matches('.'))).unwrap_or_default()
}

#[cfg(test)]
#[path = "integrations_tests.rs"]
mod tests;
