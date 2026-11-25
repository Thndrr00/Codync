//! A published artifact read as a component spec (Mitosis): its name, typed props, slots, token
//! values and the markup a target compiles, all inferred with the dependency-free HTML reader.
//!
//! Props come from what the page itself says: an element marked `data-prop="title"` becomes a prop
//! (its type from `data-prop-type`, its default from `data-prop-default` or its text), and a form
//! control with a `name` becomes one too (checkbox and radio are booleans, number and range are
//! numbers). A `data-prop` element's content is replaced by `{{name}}` in the markup, so an exporter
//! can bind the prop without knowing the page. Slots are the `data-slot` names and `<slot>` elements
//! the page declares; tokens are the `--custom-properties` its styles define.

use super::html::{self, Tag};
use super::library::{published, read_html};
use super::outline::{close_index, inner_text};
use crate::hub::Hub;
use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Methods this module answers (see `api::route`).
pub const METHODS: &[&str] = &["artifactSpec"];

/// Props beyond this are a sign of a wrong page, not a component.
const MAX_PROPS: usize = 64;
/// A prop's default is a label, not a paragraph.
const MAX_DEFAULT: usize = 400;
/// Slots beyond this stop being a component's openings.
const MAX_SLOTS: usize = 16;

/// One prop the component takes.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Prop {
    pub name: String,
    /// `string`, `number` or `boolean`.
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
}

/// The artifact as a component: what an export writes and a target compiles.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentSpec {
    /// UpperCamelCase, from the artifact's title.
    pub name: String,
    pub props: Vec<Prop>,
    pub slots: Vec<String>,
    /// The custom properties its styles define, by full name (`--color-bg`).
    pub tokens: BTreeMap<String, String>,
    /// The page's body, with each `data-prop` element's content replaced by `{{name}}`.
    pub markup: String,
}

/// `artifactSpec {botId, artifactId}`: the published artifact parsed into a component spec.
pub fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    if method != "artifactSpec" {
        bail!("unknown artifact spec method {method}");
    }
    let bot = b["botId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`botId` is required")?;
    let id = b["artifactId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`artifactId` is required")?;
    let artifact = published(hub, bot, id)?;
    let document = read_html(&artifact)?;
    Ok(serde_json::to_value(parse(&document, &artifact.title))?)
}

/// The spec of one page, named after the artifact's `title`.
pub fn parse(document: &str, title: &str) -> ComponentSpec {
    let tags = html::tags(document);
    let markup = template_with(document, &tags);
    ComponentSpec {
        name: component_name(title),
        props: props(document, &tags),
        slots: slots(document, &tags),
        tokens: tokens(document, &tags),
        markup,
    }
}

/// `Q1 report` → `Q1Report`: one PascalCase component name a target's file can declare.
fn component_name(title: &str) -> String {
    let mut name = String::new();
    for word in title.split(|character: char| !character.is_ascii_alphanumeric()) {
        let mut characters = word.chars();
        if let Some(first) = characters.next() {
            name.push(first.to_ascii_uppercase());
            name.push_str(&characters.as_str().to_ascii_lowercase());
        }
    }
    if name.is_empty() {
        return "Artifact".to_owned();
    }
    if name.chars().next().is_some_and(|character| character.is_ascii_digit()) {
        name.insert_str(0, "Component");
    }
    name
}

/// The page's markup: its body, each annotated element's content turned into a prop placeholder.
pub fn template(document: &str) -> String {
    template_with(document, &html::tags(document))
}

fn template_with(document: &str, tags: &[Tag]) -> String {
    let Some((start, end)) = body_bounds(document, tags) else { return String::new() };
    let mut out = String::with_capacity(end.saturating_sub(start));
    let mut cursor = start;
    let mut index = 0;
    while index < tags.len() && tags[index].start < end {
        let tag = &tags[index];
        if tag.closing || tag.start < start {
            index += 1;
            continue;
        }
        let annotated = prop_name(tag.attr("data-prop").unwrap_or_default());
        let Some(name) = annotated else {
            index += 1;
            continue;
        };
        out.push_str(&document[cursor..tag.start]);
        match tag.attr("data-prop-attr").or_else(|| carried_attribute(&tag.name)) {
            Some(attribute) if tag.attr(attribute).is_some() || is_void(&tag.name) => {
                out.push_str(&start_tag(tag, Some((attribute, &name))));
                // A void element ends at its own start tag; anything else at its closing tag.
                cursor = match close_index(tags, index) {
                    Some(close) => {
                        index = close;
                        tags[close].end
                    }
                    None => tag.end,
                };
            }
            _ => {
                out.push_str(&start_tag(tag, None));
                out.push_str("{{");
                out.push_str(&name);
                out.push_str("}}");
                cursor = match close_index(tags, index) {
                    Some(close) => {
                        out.push_str(&document[tags[close].start..tags[close].end]);
                        index = close;
                        tags[close].end
                    }
                    None => tag.end,
                };
            }
        }
        index += 1;
    }
    out.push_str(&document[cursor.min(end)..end]);
    out.trim().to_owned()
}

/// The attribute an annotated element's prop fills when it has no inner text to replace.
fn carried_attribute(name: &str) -> Option<&'static str> {
    match name {
        "img" => Some("src"),
        "a" => Some("href"),
        "input" | "textarea" => Some("value"),
        _ => None,
    }
}

fn is_void(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "source"
            | "track"
            | "wbr"
    )
}

/// A start tag rewritten for an export: `data-prop*` attributes dropped, one attribute filled with
/// a `{{name}}` placeholder when the prop carries the element's value.
fn start_tag(tag: &Tag, fill: Option<(&str, &str)>) -> String {
    let mut out = String::from("<");
    out.push_str(&tag.name);
    for (key, value) in &tag.attrs {
        if key.starts_with("data-prop") {
            continue;
        }
        out.push(' ');
        out.push_str(key);
        match fill {
            Some((name, prop)) if name == key => {
                out.push_str("=\"{{");
                out.push_str(prop);
                out.push_str("}}\"");
            }
            _ => {
                out.push_str("=\"");
                out.push_str(&escape_attribute(value));
                out.push('"');
            }
        }
    }
    if let Some((name, prop)) = fill
        && !tag.attrs.iter().any(|(key, _)| key == name)
    {
        out.push(' ');
        out.push_str(name);
        out.push_str("=\"{{");
        out.push_str(prop);
        out.push_str("}}\"");
    }
    out.push('>');
    out
}

fn escape_attribute(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            other => out.push(other),
        }
    }
    out
}

/// The inner bounds of the page's body, its first `main` when it has no body, else the whole page.
fn body_bounds(document: &str, tags: &[Tag]) -> Option<(usize, usize)> {
    for name in ["body", "main"] {
        if let Some(index) = tags.iter().position(|tag| !tag.closing && tag.name == name) {
            let end = close_index(tags, index).map_or(document.len(), |close| tags[close].start);
            return Some((tags[index].end, end.max(tags[index].end)));
        }
    }
    (!document.trim().is_empty()).then_some((0, document.len()))
}

/// Every prop the page declares, in document order and named once.
fn props(document: &str, tags: &[Tag]) -> Vec<Prop> {
    let mut props: Vec<Prop> = Vec::new();
    for (index, tag) in tags.iter().enumerate() {
        if props.len() >= MAX_PROPS {
            break;
        }
        if tag.closing {
            continue;
        }
        let name = tag.attr("data-prop").and_then(prop_name).or_else(|| form_name(tag).and_then(prop_name));
        let Some(name) = name else { continue };
        if props.iter().any(|prop| prop.name == name) {
            continue;
        }
        let kind = prop_kind(tag);
        props.push(Prop { name, kind, default: default_value(document, tags, index, tag, kind) });
    }
    props
}

/// `card title` → `cardTitle`: one identifier a target can declare.
fn prop_name(text: &str) -> Option<String> {
    let mut name = String::new();
    let mut upper = false;
    for character in text.trim().chars() {
        if character.is_ascii_alphanumeric() {
            if name.is_empty() {
                name.push(character.to_ascii_lowercase());
            } else if upper {
                name.push(character.to_ascii_uppercase());
                upper = false;
            } else {
                name.push(character);
            }
        } else if !name.is_empty() {
            upper = true;
        }
    }
    (name.len() <= 64 && !name.is_empty()).then_some(name)
}

/// The `name` (else `id`) of a form control a prop can stand for.
fn form_name(tag: &Tag) -> Option<&str> {
    if !matches!(tag.name.as_str(), "input" | "textarea" | "select") {
        return None;
    }
    if let Some(kind) = tag.attr("type")
        && matches!(kind.to_ascii_lowercase().as_str(), "hidden" | "submit" | "button" | "reset" | "image" | "file")
    {
        return None;
    }
    tag.attr("name").or_else(|| tag.attr("id")).map(str::trim).filter(|name| !name.is_empty())
}

fn prop_kind(tag: &Tag) -> &'static str {
    if let Some(kind) = tag.attr("data-prop-type") {
        return match kind.trim().to_ascii_lowercase().as_str() {
            "number" => "number",
            "boolean" | "bool" => "boolean",
            _ => "string",
        };
    }
    match tag.name.as_str() {
        "input" => match tag.attr("type").unwrap_or("text").to_ascii_lowercase().as_str() {
            "checkbox" | "radio" => "boolean",
            "number" | "range" => "number",
            _ => "string",
        },
        _ => "string",
    }
}

/// What the prop starts as: an explicit `data-prop-default`, else the control's or element's own value.
fn default_value(document: &str, tags: &[Tag], index: usize, tag: &Tag, kind: &str) -> Option<Value> {
    if let Some(default) = tag.attr("data-prop-default").map(str::trim).filter(|value| !value.is_empty()) {
        return match kind {
            "boolean" => Some(json!(default.eq_ignore_ascii_case("true"))),
            "number" => default.parse::<f64>().ok().map(|number| json!(number)),
            _ => Some(json!(truncate(default))),
        };
    }
    match tag.name.as_str() {
        "input" => match kind {
            "boolean" => Some(json!(tag.attr("checked").is_some())),
            "number" => {
                tag.attr("value").and_then(|value| value.trim().parse::<f64>().ok()).map(|number| json!(number))
            }
            _ => tag.attr("value").map(str::trim).filter(|value| !value.is_empty()).map(|value| json!(truncate(value))),
        },
        "textarea" => {
            let text = inner_text(document, tags, index);
            (!text.is_empty()).then(|| json!(truncate(&text)))
        }
        "img" => tag.attr("src").map(str::trim).filter(|value| !value.is_empty()).map(|value| json!(truncate(value))),
        "a" => tag.attr("href").map(str::trim).filter(|value| !value.is_empty()).map(|value| json!(truncate(value))),
        _ => {
            let text = inner_text(document, tags, index);
            (!text.is_empty()).then(|| typed_default(&text, kind))
        }
    }
}

/// A text default read as the prop's type: a number stays a number, a checkbox's label stays `true`.
fn typed_default(text: &str, kind: &str) -> Value {
    match kind {
        "boolean" => json!(text.trim().eq_ignore_ascii_case("true")),
        "number" => text.trim().parse::<f64>().map_or_else(|_| json!(truncate(text)), |number| json!(number)),
        _ => json!(truncate(text)),
    }
}

fn truncate(text: &str) -> String {
    let mut out: String = text.trim().chars().take(MAX_DEFAULT).collect();
    if text.trim().chars().count() > MAX_DEFAULT {
        out.push('…');
    }
    out
}

/// The `data-slot` names and `<slot>` elements the page declares, plus `children` when it has content.
fn slots(document: &str, tags: &[Tag]) -> Vec<String> {
    let mut slots: Vec<String> = Vec::new();
    for tag in tags.iter().filter(|tag| !tag.closing) {
        let name = match tag.name.as_str() {
            "slot" => tag.attr("name").map(str::trim).filter(|name| !name.is_empty()).unwrap_or("children"),
            _ => match tag.attr("data-slot").map(str::trim).filter(|name| !name.is_empty()) {
                Some(name) => name,
                None => continue,
            },
        };
        let name = prop_name(name).unwrap_or_else(|| "children".to_owned());
        if !slots.contains(&name) && slots.len() < MAX_SLOTS {
            slots.push(name);
        }
    }
    if slots.is_empty() {
        if let Some((start, end)) = body_bounds(document, tags)
            && !html::text(&document[start..end]).is_empty()
        {
            slots.push("children".to_owned());
        }
    }
    slots
}

/// The custom properties the page's `<style>` elements define.
fn tokens(document: &str, tags: &[Tag]) -> BTreeMap<String, String> {
    let mut tokens = BTreeMap::new();
    for tag in tags.iter().filter(|tag| !tag.closing && tag.name == "style") {
        if let Some(css) = style_text(document, tag) {
            custom_properties(css, &mut tokens);
        }
    }
    tokens
}

/// A `<style>` element's contents: the reader keeps its opening tag only, so its close is found here.
fn style_text<'a>(document: &'a str, tag: &Tag) -> Option<&'a str> {
    let rest = &document[tag.end..];
    let close = rest.to_ascii_lowercase().find("</style")?;
    Some(&rest[..close])
}

fn custom_properties(css: &str, tokens: &mut BTreeMap<String, String>) {
    let css = strip_comments(css);
    let mut rest = css.as_str();
    while let Some(at) = rest.find("--") {
        rest = &rest[at..];
        let Some(colon) = rest.find(':') else { break };
        let name = rest[..colon].trim();
        let after = &rest[colon + 1..];
        let end = after.find([';', '}']).unwrap_or(after.len());
        let value = after[..end].trim();
        if valid_token(name) && !value.is_empty() && !value.contains('{') {
            tokens.insert(name.to_owned(), truncate(value));
        }
        rest = &after[end..];
        if rest.is_empty() {
            break;
        }
        rest = &rest[1..];
    }
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(at) = rest.find("/*") {
        out.push_str(&rest[..at]);
        rest = match rest[at..].find("*/") {
            Some(end) => &rest[at + end + 2..],
            None => "",
        };
    }
    out.push_str(rest);
    out
}

fn valid_token(name: &str) -> bool {
    name.strip_prefix("--").is_some_and(|name| {
        !name.is_empty()
            && name.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r##"<!doctype html>
<html><head><title>Q1</title>
<style>:root { /* --ignored: 0 */ --color-bg: #f7f7f2; --space-2: 8px; }</style>
</head><body>
<main data-slot="content">
    <h1 data-prop="title" data-prop-type="string">Q1 Report</h1>
    <p data-prop="summary">Revenue grew.</p>
    <form>
        <input name="owner" value="Kai">
        <input type="number" name="budget" value="1200">
        <input type="checkbox" name="approved" checked>
    </form>
    <img data-prop="logo" src="/logo.svg">
</main>
</body></html>"##;

    #[test]
    fn a_page_becomes_named_typed_props() {
        let spec = parse(PAGE, "Q1 report");
        assert_eq!(spec.name, "Q1Report");
        let names: Vec<(&str, &str)> = spec.props.iter().map(|prop| (prop.name.as_str(), prop.kind)).collect();
        assert_eq!(
            names,
            vec![
                ("title", "string"),
                ("summary", "string"),
                ("owner", "string"),
                ("budget", "number"),
                ("approved", "boolean"),
                ("logo", "string"),
            ]
        );
        assert_eq!(spec.props[0].default, Some(json!("Q1 Report")));
        assert_eq!(spec.props[3].default, Some(json!(1200.0)));
        assert_eq!(spec.props[4].default, Some(json!(true)));
        assert_eq!(spec.props[5].default, Some(json!("/logo.svg")));
        assert_eq!(spec.slots, vec!["content".to_owned()]);
        assert_eq!(spec.tokens.get("--color-bg").map(String::as_str), Some("#f7f7f2"));
        assert!(!spec.tokens.contains_key("--ignored"), "comments are not tokens");
    }

    #[test]
    fn annotated_markup_carries_prop_placeholders() {
        let spec = parse(PAGE, "Q1 report");
        assert!(spec.markup.contains("<h1>{{title}}</h1>"), "{}", spec.markup);
        assert!(spec.markup.contains("<p>{{summary}}</p>"), "{}", spec.markup);
        assert!(spec.markup.contains(r#"src="{{logo}}""#), "{}", spec.markup);
        assert!(!spec.markup.contains("data-prop"), "annotations are consumed");
        assert!(spec.markup.starts_with("<main"), "the body's content, not the head: {}", spec.markup);
        assert!(!spec.markup.contains("<head>"));
    }

    #[test]
    fn a_page_without_annotations_still_names_a_component_and_a_slot() {
        let spec = parse("<body><h1>Hello</h1></body>", "");
        assert_eq!(spec.name, "Artifact");
        assert!(spec.props.is_empty());
        assert_eq!(spec.slots, vec!["children".to_owned()]);
        assert_eq!(spec.markup.trim(), "<h1>Hello</h1>");
        assert_eq!(component_name("1st try"), "Component1stTry");
    }
}
