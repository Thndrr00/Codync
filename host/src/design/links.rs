//! Broken links in an artifact (`checkLinks`): every absolute http(s) `href` and `src` in its HTML, each
//! deduplicated and probed once through the egress policy with a short timeout. The host never loads the
//! page in a browser; a link is broken when the server answers 400 or worse, or doesn't answer at all.
//!
//! A page can name many links, so the list is capped: an artifact with more than [`MAX_LINKS`] is checked
//! for its first ones in document order and says it was cut. A HEAD that a server refuses (`405`, `501`)
//! is asked again with a GET. The answer is `{ok, broken: [{url, status}], checked, truncated}`, where a
//! status of `0` means the request didn't complete (refused by the egress policy, DNS, TLS or the timeout).

use super::html;
use crate::chat::artifacts;
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use futures::stream::{self, StreamExt};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::time::Duration;

pub const METHODS: &[&str] = &["checkLinks"];

/// The most links one check probes.
pub const MAX_LINKS: usize = 20;
/// How long one link has to answer.
pub const TIMEOUT: Duration = Duration::from_secs(5);
/// How many links are in flight at once, so a slow page doesn't hold the answer for minutes.
const PARALLEL: usize = 6;

/// The absolute http(s) links in `document` whose `href` or `src` carries one, in document order and
/// without repeats, up to one more than [`MAX_LINKS`] (enough to know the artifact names more than are
/// checked). A fragment is not part of what the server serves, so two links that differ only after `#`
/// are one.
pub fn http_links(document: &str) -> Vec<String> {
    let mut links: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    'tags: for tag in html::tags(document) {
        if tag.closing {
            continue;
        }
        for name in ["href", "src"] {
            let Some(value) = tag.attr(name).map(str::trim).filter(|value| !value.is_empty()) else { continue };
            let lower = value.to_ascii_lowercase();
            if !lower.starts_with("http://") && !lower.starts_with("https://") {
                continue;
            }
            let page = match value.split_once('#') {
                Some((before, _)) => before,
                None => value,
            };
            if seen.insert(page.to_owned()) {
                links.push(page.to_owned());
                if links.len() > MAX_LINKS {
                    break 'tags;
                }
            }
        }
    }
    links
}

/// `checkLinks {botId, artifactId}` → how the published artifact's links answer.
pub async fn call(hub: &Hub, method: &str, b: &Value) -> Result<Value> {
    if method != "checkLinks" {
        bail!("unknown link check method {method}");
    }
    let bot = b["botId"].as_str().context("`botId` is required")?;
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let id = b["artifactId"].as_str().context("`artifactId` is required")?;
    let artifact = artifacts::get(&hub.store, bot, id).context("unknown artifact")?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    let path = artifacts::html_path(bot, id)?;
    let document = tokio::task::spawn_blocking(move || std::fs::read_to_string(path))
        .await?
        .context("the artifact's HTML is missing")?;

    let found = http_links(&document);
    let truncated = found.len() > MAX_LINKS;
    let links: Vec<String> = found.into_iter().take(MAX_LINKS).collect();
    let checked = links.len();
    let queue: Vec<(usize, String)> = links.iter().cloned().enumerate().collect();
    let mut answers: Vec<(usize, u16)> = stream::iter(queue)
        .map(|(index, url)| async move { (index, probe(&url).await) })
        .buffer_unordered(PARALLEL)
        .collect()
        .await;
    answers.sort_by_key(|(index, _)| *index);
    let broken: Vec<Value> = answers
        .iter()
        .filter(|(_, status)| *status == 0 || *status >= 400)
        .map(|(index, status)| json!({"url": links[*index], "status": status}))
        .collect();
    Ok(json!({"ok": broken.is_empty(), "broken": broken, "checked": checked, "truncated": truncated}))
}

/// The status one link answers with, or `0` when it doesn't answer.
async fn probe(url: &str) -> u16 {
    let Ok(client) = crate::egress::client(crate::egress::Policy::Public, url).await else { return 0 };
    let head = client.head(url).timeout(TIMEOUT).send().await;
    match head {
        Ok(response) if !matches!(response.status().as_u16(), 405 | 501) => response.status().as_u16(),
        // Some servers don't answer HEAD: ask for the page itself.
        _ => client.get(url).timeout(TIMEOUT).send().await.map_or(0, |response| response.status().as_u16()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_http_only_and_deduplicated() {
        let document = r##"
            <a href="https://acme.example/pricing">Pricing</a>
            <a href='https://acme.example/pricing#plans'>Plans</a>
            <img src=" https://acme.example/logo.svg ">
            <a href="/relative">Relative</a>
            <a href="mailto:hi@acme.example">Mail</a>
            <a href="#top">Top</a>
            <script>const u = "https://acme.example/script";</script>
            <a href="HTTPS://acme.example/Other">Other</a>"##;
        assert_eq!(
            http_links(document),
            vec!["https://acme.example/pricing", "https://acme.example/logo.svg", "HTTPS://acme.example/Other"],
            "one probe per page, no relative, mail or script URLs"
        );
    }

    #[test]
    fn a_page_without_links_checks_nothing() {
        assert!(http_links("<html><body><h1>Report</h1></body></html>").is_empty());
    }

    #[test]
    fn a_page_with_many_links_stops_one_past_the_cap() {
        let document: String =
            (0..MAX_LINKS + 5).map(|at| format!(r#"<a href="https://acme.example/{at}">x</a>"#)).collect();
        assert_eq!(http_links(&document).len(), MAX_LINKS + 1, "enough to know the check is cut");
    }
}
