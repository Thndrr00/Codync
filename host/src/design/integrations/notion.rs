//! N82: a Notion page read as a design brief, and a finished design appended to a page.
//!
//! `notionImport` only reads: the page's title and its first hundred blocks, turned into markdown.
//! `notionExport` only appends: one heading and one paragraph (the artifact's title as a seven-day
//! local review link, then a one-line summary) go at the end of the page — no block of the person's
//! is changed or removed. Both use the key at `notion.key`.

use super::{Brief, bot_id, date, get, keys, links, patch, truncate};
use crate::chat::artifacts::Approval;
use crate::hub::Hub;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::sync::Arc;

/// Notion's own limit for one rich-text run; a title longer than this is cut, not refused.
const MAX_TEXT: usize = 2000;
/// Where the page a bot last imported from is remembered, so an export may leave `pageId` out.
const PAGE_PREFIX: &str = "design.integrations.notion.";

fn page_key(bot: &str) -> String {
    format!("{PAGE_PREFIX}{bot}")
}

fn headers(authorization: &str) -> [(&'static str, &str); 2] {
    [("authorization", authorization), ("notion-version", "2022-06-28")]
}

/// `notionImport {botId, pageUrl}`: the page as a brief, remembering it for a later export.
pub(super) async fn import(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(hub, b)?;
    let page = links::notion_page(b["pageUrl"].as_str().unwrap_or_default())
        .context("Use a Notion page link, like https://www.notion.so/Team/Page-0123456789abcdef0123456789abcdef.")?;
    let key = keys::required(&hub.store, "notion")?;
    let authorization = format!("Bearer {key}");
    let headers = headers(&authorization);
    let page_value =
        get(&hub.store, "Notion", &format!("https://api.notion.com/v1/pages/{}", page.id), &headers).await?;
    let title = page_title(&page_value).unwrap_or_else(|| "Notion page".to_owned());
    let children = get(
        &hub.store,
        "Notion",
        &format!("https://api.notion.com/v1/blocks/{}/children?page_size=100", page.id),
        &headers,
    )
    .await?;
    let blocks = children["results"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut answer = Brief::new(title, markdown(blocks), page.url).answer("notion");
    answer["pageId"] = page.id.clone().into();
    hub.store.kv_set(&page_key(bot), &page.id)?;
    Ok(answer)
}

/// `notionExport {botId, artifactId, pageId?}`: appends the artifact's link and a summary to the
/// page (or the page its bot last imported from) and answers with the link it wrote.
pub(super) async fn export(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(hub, b)?;
    let id = b["artifactId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`artifactId` is required")?;
    let artifact = crate::design::library::published(hub, bot, id)?;
    let page_id = match b["pageId"].as_str().map(str::trim).filter(|page| !page.is_empty()) {
        Some(named) => links::notion_page(named)
            .map(|page| page.id)
            .or_else(|| links::notion_id(named))
            .with_context(|| "`pageId` must be a Notion page link or id.")?,
        None => hub
            .store
            .kv_get(&page_key(bot))
            .with_context(|| "Name the Notion page to append to (`pageId`), or import from that page first.")?,
    };
    let key = keys::required(&hub.store, "notion")?;
    let url = crate::design::review::share_url(hub, bot, &artifact.id)?;
    let title = truncate(&artifact.title, MAX_TEXT);
    let summary = format!("Codync design, {}, updated {}.", approval(&artifact.approval), date(artifact.updated_at));
    let children = json!([
        {"object": "block", "type": "heading_3", "heading_3": {"rich_text": [text(title)]}},
        {"object": "block", "type": "paragraph", "paragraph": {"rich_text": [
            {"type": "text", "text": {"content": title, "link": {"url": url.as_str()}}},
            {"type": "text", "text": {"content": format!(" — {summary}")}},
        ]}},
    ]);
    let authorization = format!("Bearer {key}");
    let headers = headers(&authorization);
    patch(
        &hub.store,
        "Notion",
        &format!("https://api.notion.com/v1/blocks/{page_id}/children"),
        &headers,
        &json!({"children": children}),
    )
    .await?;
    Ok(json!({"appended": true, "pageId": page_id, "url": url, "blocks": 2}))
}

fn text(content: &str) -> Value {
    json!({"type": "text", "text": {"content": content}})
}

/// How a summary names the artifact's review.
fn approval(value: &Approval) -> &'static str {
    match value {
        Approval::Draft => "draft",
        Approval::InReview => "in review",
        Approval::ChangesRequested => "changes requested",
        Approval::Approved => "approved",
    }
}

/// The page's title property, whichever property holds it.
fn page_title(page: &Value) -> Option<String> {
    let properties = page["properties"].as_object()?;
    for property in properties.values() {
        if property["type"].as_str() != Some("title") {
            continue;
        }
        let title = rich_text(&property["title"]);
        if !title.trim().is_empty() {
            return Some(title.trim().to_owned());
        }
    }
    None
}

/// The blocks' text as markdown: headings, lists, quotes, code and dividers.
fn markdown(blocks: &[Value]) -> String {
    let mut out = String::new();
    for block in blocks {
        let kind = block["type"].as_str().unwrap_or_default();
        let content = &block[kind];
        let said = rich_text(&content["rich_text"]);
        let line = match kind {
            "paragraph" | "callout" => said,
            "heading_1" => format!("# {said}"),
            "heading_2" => format!("## {said}"),
            "heading_3" => format!("### {said}"),
            "bulleted_list_item" => format!("- {said}"),
            "numbered_list_item" => format!("1. {said}"),
            "to_do" => {
                let checked = if content["checked"].as_bool().unwrap_or(false) { "x" } else { " " };
                format!("- [{checked}] {said}")
            }
            "quote" => format!("> {said}"),
            "code" => {
                let language = content["language"].as_str().unwrap_or_default();
                format!("```{language}\n{said}\n```")
            }
            "divider" => "---".to_owned(),
            "child_page" => format!("[{}]", content["title"].as_str().unwrap_or("child page")),
            _ => continue,
        };
        if line.trim().is_empty() {
            continue;
        }
        out.push_str(line.trim_end());
        out.push_str("\n\n");
    }
    out.trim_end().to_owned()
}

/// A rich-text run as plain markdown, keeping a link the page already had.
fn rich_text(value: &Value) -> String {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let text = item["plain_text"].as_str().or_else(|| item["text"]["content"].as_str())?;
            match item["href"].as_str() {
                Some(href) if !href.is_empty() => Some(format!("[{text}]({href})")),
                _ => Some(text.to_owned()),
            }
        })
        .collect::<String>()
}
