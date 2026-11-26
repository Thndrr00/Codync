//! A published artifact read as an `OpenUI` spec: the semantic components a page is made of (a
//! `button`, an `input`, a `table`, a chart placeholder, a heading at its own level) with the props
//! each one carries, nested under the landmarks that contain them.
//!
//! Nothing is rendered or measured: the same dependency-free HTML reader the outline uses walks the
//! page, so a page whose tags a browser guesses at still yields a spec. `publishUiSpec` keeps the
//! JSON beside the artifact's HTML as its companion, and `uiSpec` derives it again on demand.

use super::html::{self, Tag};
use super::library::{published, read_html};
use super::outline::{close_index, heading_level, inner_text};
use crate::chat::artifacts;
use crate::hub::Hub;
use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};
use std::path::PathBuf;
use std::sync::Arc;

/// Methods this module answers (see `api::route`).
pub const METHODS: &[&str] = &["uiSpec", "publishUiSpec"];

/// The containers a spec keeps as a region around the components inside them.
const REGIONS: [&str; 8] = ["section", "nav", "main", "header", "footer", "article", "aside", "form"];

/// One semantic component: what it is, what it carries, and what sits inside it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Component {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub props: Value,
    pub children: Vec<Component>,
}

/// Everything `uiSpec` answers.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiSpec {
    pub components: Vec<Component>,
    /// SHA-256 of the HTML the components were read from, so a client knows when it changed.
    pub source_hash: String,
}

/// `uiSpec {botId, artifactId}` derives the spec; `publishUiSpec` also writes it beside the HTML.
pub fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    let bot = b["botId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`botId` is required")?;
    let id = b["artifactId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`artifactId` is required")?;
    let artifact = published(hub, bot, id)?;
    let document = read_html(&artifact)?;
    match method {
        "uiSpec" => Ok(serde_json::to_value(infer(&document))?),
        "publishUiSpec" => publish(bot, &artifact.id, &document),
        other => bail!("unknown UI spec method {other}"),
    }
}

/// The components of one page and the hash of the HTML they came from.
pub fn infer(document: &str) -> UiSpec {
    let tags = html::tags(document);
    UiSpec {
        components: walk(document, &tags, 0, tags.len()),
        source_hash: crate::chat::files::digest_hex(&Sha256::digest(document.as_bytes())),
    }
}

fn walk(document: &str, tags: &[Tag], from: usize, to: usize) -> Vec<Component> {
    let mut components = Vec::new();
    let mut index = from;
    while index < to {
        let tag = &tags[index];
        if tag.closing {
            index += 1;
            continue;
        }
        if REGIONS.contains(&tag.name.as_str()) {
            let close = close_index(tags, index).filter(|close| *close < to).unwrap_or(to.saturating_sub(1));
            let children = if close > index { walk(document, tags, index + 1, close) } else { Vec::new() };
            components.push(Component { kind: "region", props: region_props(tag), children });
            index = close.saturating_add(1);
            continue;
        }
        let Some(kind) = leaf_kind(tag) else {
            index += 1;
            continue;
        };
        let close = close_index(tags, index).filter(|close| *close < to);
        components.push(leaf(document, tags, index, close, kind));
        index = close.map_or(index + 1, |close| close + 1);
    }
    components
}

fn region_props(tag: &Tag) -> Value {
    properties(vec![
        ("tag", Some(json!(tag.name.as_str()))),
        ("label", tag.attr("aria-label").map(str::trim).filter(|label| !label.is_empty()).map(|label| json!(label))),
    ])
}

/// The component a start tag opens, when it is one the spec names.
fn leaf_kind(tag: &Tag) -> Option<&'static str> {
    if heading_level(&tag.name).is_some() {
        return Some("heading");
    }
    match tag.name.as_str() {
        "button" => Some("button"),
        "input" | "textarea" | "select" => Some("input"),
        "table" => Some("table"),
        "canvas" => Some("chart"),
        "a" if tag.attr("href").is_some() => Some("link"),
        "img" => Some("image"),
        "svg" if charted(tag) => Some("chart"),
        _ if tag.attr("data-chart").is_some() || tag.attr("data-chart-type").is_some() => Some("chart"),
        _ => None,
    }
}

/// A `canvas` or `svg` a page marks as a chart, by data, class or an accessible name that says so.
fn charted(tag: &Tag) -> bool {
    tag.attr("data-chart").is_some()
        || tag.attr("data-chart-type").is_some()
        || ["class", "aria-label"]
            .iter()
            .any(|name| tag.attr(name).is_some_and(|value| value.to_ascii_lowercase().contains("chart")))
}

fn leaf(document: &str, tags: &[Tag], index: usize, close: Option<usize>, kind: &'static str) -> Component {
    let tag = &tags[index];
    let end = close.unwrap_or(tags.len());
    let text = || inner_text(document, tags, index);
    let props = match kind {
        "heading" => properties(vec![
            ("level", heading_level(&tag.name).map(|level| json!(level))),
            ("text", Some(json!(text()))),
        ]),
        "button" => properties(vec![
            (
                "text",
                tag.attr("aria-label")
                    .map(str::trim)
                    .filter(|label| !label.is_empty())
                    .map(|label| json!(label))
                    .or_else(|| {
                        let text = text();
                        (!text.is_empty()).then(|| json!(text))
                    }),
            ),
            ("kind", tag.attr("type").map(|kind| json!(kind))),
            ("disabled", tag.attr("disabled").map(|_| json!(true))),
        ]),
        "input" => input_props(document, tags, index, end, tag),
        "table" => table_props(document, tags, index, end),
        "chart" => properties(vec![
            ("kind", Some(json!(tag.attr("data-chart").or_else(|| tag.attr("data-chart-type")).unwrap_or("chart")))),
            ("label", Some(json!(chart_label(document, tags, index, end, tag)))),
        ]),
        "link" => properties(vec![("text", Some(json!(text()))), ("href", tag.attr("href").map(|href| json!(href)))]),
        _ => properties(vec![
            ("src", tag.attr("src").map(|src| json!(src))),
            ("alt", tag.attr("alt").map(|alt| json!(alt))),
        ]),
    };
    Component { kind, props, children: Vec::new() }
}

fn input_props(document: &str, tags: &[Tag], index: usize, end: usize, tag: &Tag) -> Value {
    let kind = match tag.name.as_str() {
        "textarea" => "textarea".to_owned(),
        "select" => "select".to_owned(),
        _ => tag.attr("type").unwrap_or("text").to_owned(),
    };
    let mut options = Vec::new();
    if tag.name == "select" {
        for offset in 0..end.saturating_sub(index + 1) {
            let at = index + 1 + offset;
            let child = &tags[at];
            if child.closing || child.name != "option" {
                continue;
            }
            let text = inner_text(document, tags, at);
            let label = if text.is_empty() { child.attr("value").unwrap_or_default() } else { text.as_str() };
            options.push(json!(label));
        }
    }
    properties(vec![
        ("kind", Some(json!(kind))),
        ("name", tag.attr("name").map(|name| json!(name))),
        ("placeholder", tag.attr("placeholder").map(|placeholder| json!(placeholder))),
        ("label", tag.attr("aria-label").map(|label| json!(label))),
        ("disabled", tag.attr("disabled").map(|_| json!(true))),
        ("options", (!options.is_empty()).then_some(Value::Array(options))),
    ])
}

/// A table's columns (its `th` labels), its row count and its caption.
fn table_props(document: &str, tags: &[Tag], index: usize, end: usize) -> Value {
    let mut columns = Vec::new();
    let mut rows = 0;
    let mut caption = None;
    for offset in 0..end.saturating_sub(index + 1) {
        let at = index + 1 + offset;
        let child = &tags[at];
        if child.closing {
            continue;
        }
        match child.name.as_str() {
            "th" => columns.push(json!(inner_text(document, tags, at))),
            "tr" => rows += 1,
            "caption" if caption.is_none() => caption = Some(json!(inner_text(document, tags, at))),
            _ => {}
        }
    }
    properties(vec![("columns", Some(Value::Array(columns))), ("rows", Some(json!(rows))), ("caption", caption)])
}

fn chart_label(document: &str, tags: &[Tag], index: usize, end: usize, tag: &Tag) -> String {
    if let Some(label) = tag.attr("aria-label").map(str::trim).filter(|label| !label.is_empty()) {
        return label.to_owned();
    }
    for offset in 0..end.saturating_sub(index + 1) {
        let at = index + 1 + offset;
        let child = &tags[at];
        if child.closing || child.name != "title" {
            continue;
        }
        let text = inner_text(document, tags, at);
        if !text.is_empty() {
            return text;
        }
    }
    tag.attr("title").unwrap_or_default().to_owned()
}

fn properties(pairs: Vec<(&'static str, Option<Value>)>) -> Value {
    let mut map = Map::new();
    for (key, value) in pairs {
        if let Some(value) = value {
            map.insert(key.to_owned(), value);
        }
    }
    Value::Object(map)
}

/// `publishUiSpec`: the spec as JSON beside the artifact's HTML, written whole.
fn publish(bot: &str, id: &str, document: &str) -> Result<Value> {
    let spec = infer(document);
    let path = companion_path(bot, id)?;
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).with_context(|| format!("creating {}", folder.display()))?;
    }
    let text = serde_json::to_string_pretty(&spec)?;
    let partial = path.with_extension("partial");
    std::fs::write(&partial, &text).with_context(|| format!("writing {}", partial.display()))?;
    std::fs::rename(&partial, &path).with_context(|| format!("writing {}", path.display()))?;
    let source_hash = spec.source_hash.clone();
    let components = spec.components.len();
    Ok(json!({
        "artifactId": id,
        "path": path.to_string_lossy(),
        "sourceHash": source_hash,
        "components": components,
        "at": crate::store::now_ms(),
    }))
}

/// Where an artifact's published spec waits: `<id>.ui.json` beside `<id>.html`.
pub(crate) fn companion_path(bot: &str, id: &str) -> Result<PathBuf> {
    Ok(artifacts::html_path(bot, id)?.with_extension("ui.json"))
}

/// Removes an artifact's companion when it had one; the artifact itself is being deleted.
pub(crate) fn forget(bot: &str, id: &str) {
    let Ok(path) = companion_path(bot, id) else { return };
    match std::fs::remove_file(&path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(path = %path.display(), %error, "couldn't remove an artifact's UI spec"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<!doctype html>
<body>
<header><h1>Q1 dashboard</h1></header>
<main aria-label="Report">
    <section aria-label="Numbers">
        <h2>Revenue</h2>
        <p>Up.</p>
        <canvas data-chart="line" aria-label="Revenue by month"></canvas>
        <table><caption>Totals</caption><tr><th>Quarter</th><th>Amount</th></tr><tr><td>Q1</td><td>4</td></tr></table>
    </section>
    <form><input name="owner" placeholder="Owner"><button type="submit">Save</button></form>
</main>
</body></html>"#;

    fn kinds(components: &[Component]) -> Vec<&'static str> {
        components.iter().map(|component| component.kind).collect()
    }

    #[test]
    fn semantic_tags_become_a_nested_spec() {
        let spec = infer(PAGE);
        assert_eq!(spec.source_hash.len(), 64);
        assert_eq!(kinds(&spec.components), ["region", "region"]);
        let main = &spec.components[1];
        assert_eq!(main.kind, "region");
        assert_eq!(main.props["tag"], "main");
        assert_eq!(main.props["label"], "Report");
        assert_eq!(kinds(&main.children), ["region", "region"]);
        let numbers = &main.children[0];
        assert_eq!(numbers.props["label"], "Numbers");
        assert_eq!(kinds(&numbers.children), ["heading", "chart", "table"]);
        assert_eq!(numbers.children[0].props["level"], 2);
        assert_eq!(numbers.children[0].props["text"], "Revenue");
        assert_eq!(numbers.children[1].props["kind"], "line");
        assert_eq!(numbers.children[1].props["label"], "Revenue by month");
        assert_eq!(numbers.children[2].props["columns"], json!(["Quarter", "Amount"]));
        assert_eq!(numbers.children[2].props["rows"], 2);
        assert_eq!(numbers.children[2].props["caption"], "Totals");
        let form = &main.children[1];
        assert_eq!(kinds(&form.children), ["input", "button"]);
        assert_eq!(form.children[0].props["kind"], "text");
        assert_eq!(form.children[0].props["name"], "owner");
        assert_eq!(form.children[1].props["text"], "Save");
        assert_eq!(form.children[1].props["kind"], "submit");
    }

    #[test]
    fn a_published_spec_waits_beside_the_artifact() {
        let id = uuid::Uuid::new_v4().to_string();
        let path = artifacts::html_path("bot", &id).unwrap();
        std::fs::create_dir_all(artifacts::root("bot")).unwrap();
        std::fs::write(&path, PAGE).unwrap();
        let answer = publish("bot", &id, PAGE).unwrap();
        let companion = companion_path("bot", &id).unwrap();
        let expected = infer(PAGE);
        assert_eq!(answer["path"].as_str(), Some(companion.to_string_lossy().as_ref()));
        assert_eq!(answer["sourceHash"].as_str(), Some(expected.source_hash.as_str()));
        let stored: Value = serde_json::from_str(&std::fs::read_to_string(&companion).unwrap()).unwrap();
        assert_eq!(stored, serde_json::to_value(infer(PAGE)).unwrap());
        forget("bot", &id);
        assert!(!companion.exists());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_page_without_semantics_has_no_components() {
        let spec = infer("<body><p>Plain copy.</p></body>");
        assert_eq!(spec.components, Vec::new());
    }
}
