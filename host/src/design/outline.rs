//! An artifact's outline for screen-reader inspection (`pageOutline`): the headings, landmarks and images
//! a person would move through with a screen reader, read from the HTML without a browser.
//!
//! It reports what the document says, not what it renders: a heading is an `h1`–`h6` and its text, a
//! landmark is an element with an explicit ARIA landmark `role` or one of the semantic elements a screen
//! reader maps to it (`nav`, `main`, `header`, `footer`, `aside`, `form`, and a named `section`). An image
//! without an `alt` attribute is counted as missing alt text; `alt=""` is a deliberate decorative image.
//! Nothing here judges the result, and an older host without the method simply answers an unknown method.

use super::html::{self, Tag};
use crate::chat::artifacts;
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::Value;

pub const METHODS: &[&str] = &["pageOutline"];

/// The ARIA landmark roles this outline recognizes.
const LANDMARKS: [&str; 8] =
    ["banner", "complementary", "contentinfo", "form", "main", "navigation", "region", "search"];

/// One heading: its depth, the text a screen reader reads, and the id an in-page link targets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Heading {
    pub level: u8,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// One landmark: the role a screen reader lists it under and its accessible label.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Landmark {
    pub role: String,
    pub label: String,
}

/// How many images the page carries and how many have no `alt` attribute.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Images {
    pub total: usize,
    pub missing_alt: usize,
}

/// Everything `pageOutline` answers.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outline {
    pub headings: Vec<Heading>,
    pub landmarks: Vec<Landmark>,
    pub images: Images,
}

/// `pageOutline {botId, artifactId}` → the published artifact's outline.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    if method != "pageOutline" {
        bail!("unknown outline method {method}");
    }
    let bot = b["botId"].as_str().context("`botId` is required")?;
    ensure!(store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let id = b["artifactId"].as_str().context("`artifactId` is required")?;
    let artifact = artifacts::get(store, bot, id).context("unknown artifact")?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    let path = artifacts::html_path(bot, id)?;
    let document = std::fs::read_to_string(path).context("the artifact's HTML is missing")?;
    Ok(serde_json::to_value(parse(&document))?)
}

/// The outline of one page.
pub fn parse(document: &str) -> Outline {
    let tags = html::tags(document);
    let mut outline = Outline::default();
    for (index, tag) in tags.iter().enumerate() {
        if tag.closing {
            continue;
        }
        if tag.name == "img" {
            outline.images.total += 1;
            if tag.attr("alt").is_none() {
                outline.images.missing_alt += 1;
            }
            continue;
        }
        if let Some(level) = heading_level(&tag.name) {
            outline.headings.push(Heading {
                level,
                text: inner_text(document, &tags, index),
                id: tag.attr("id").map(str::to_owned).filter(|id| !id.is_empty()),
            });
            continue;
        }
        if let Some(role) = landmark_role(tag) {
            outline.landmarks.push(Landmark { role: role.to_owned(), label: landmark_label(document, &tags, index) });
        }
    }
    outline
}

/// `h1` → 1, through `h6` → 6.
pub(crate) fn heading_level(name: &str) -> Option<u8> {
    let digit = name.strip_prefix('h')?.parse::<u8>().ok()?;
    (1..=6).contains(&digit).then_some(digit)
}

/// The landmark role an element carries: an explicit ARIA role when it has one, else what its element maps
/// to. A `section` is a region only when it is named; a plain one is a box, not a landmark.
fn landmark_role(tag: &Tag) -> Option<&'static str> {
    if let Some(role) = tag.attr("role").map(str::trim).filter(|role| !role.is_empty()) {
        let asked = role.to_ascii_lowercase();
        return LANDMARKS.iter().copied().find(|known| known.eq_ignore_ascii_case(&asked));
    }
    match tag.name.as_str() {
        "header" => Some("banner"),
        "footer" => Some("contentinfo"),
        "nav" => Some("navigation"),
        "main" => Some("main"),
        "aside" => Some("complementary"),
        "form" => Some("form"),
        "section" if named(tag) => Some("region"),
        _ => None,
    }
}

/// Whether an element has an accessible name of its own (`aria-label` or `aria-labelledby`).
fn named(tag: &Tag) -> bool {
    ["aria-label", "aria-labelledby"].iter().any(|name| tag.attr(name).is_some_and(|value| !value.trim().is_empty()))
}

/// What a screen reader announces for a landmark: its `aria-label`, else the text of what
/// `aria-labelledby` names, else nothing (a heading inside doesn't name the landmark around it).
fn landmark_label(document: &str, tags: &[Tag], index: usize) -> String {
    let tag = &tags[index];
    if let Some(label) = tag.attr("aria-label").map(html::text).filter(|label| !label.is_empty()) {
        return label;
    }
    let Some(ids) = tag.attr("aria-labelledby") else { return String::new() };
    for id in ids.split_whitespace() {
        let named = tags.iter().enumerate().find(|(_, other)| !other.closing && other.attr("id") == Some(id));
        if let Some((at, _)) = named {
            let text = inner_text(document, tags, at);
            if !text.is_empty() {
                return text;
            }
        }
    }
    String::new()
}

/// Elements that never have a closing tag, so an `aria-labelledby` that names one has no text to read.
const VOID: [&str; 13] =
    ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"];

/// The text between an element's start tag and its closing tag; a void element has none.
pub(crate) fn inner_text(document: &str, tags: &[Tag], index: usize) -> String {
    let tag = &tags[index];
    let end = match close_index(tags, index) {
        Some(close) => tags[close].start,
        None if VOID.contains(&tag.name.as_str()) => return String::new(),
        // A document that never closes the element reads to its end, the way a browser closes it there.
        None => document.len(),
    };
    html::text(&document[tag.end..end])
}

/// The index of the tag that closes the element opened at `index`, when the document closes it.
pub(crate) fn close_index(tags: &[Tag], index: usize) -> Option<usize> {
    let name = &tags[index].name;
    tags[index + 1..].iter().position(|tag| tag.closing && tag.name == *name).map(|offset| index + 1 + offset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><title>Q3</title>
<script>const demo = "<h2>Script heading</h2>";</script>
<style>h1::before { content: "<h3>Style heading</h3>" }</style></head>
<body>
<header><h1 id="top">Q3 &amp; beyond</h1></header>
<nav aria-label="Site"><a href="#a">A</a></nav>
<main>
  <section aria-labelledby="numbers">
    <h2 id="numbers">Numbers</h2>
    <p>Body copy.</p>
  </section>
  <h3>Detail <strong>matters</strong></h3>
  <img src="chart.png" alt="Revenue by quarter">
  <img src="logo.svg">
</main>
<footer>Made with care</footer>
</body></html>"##;

    #[test]
    fn the_outline_reads_headings_landmarks_and_images() {
        let outline = parse(PAGE);
        assert_eq!(
            outline.headings,
            vec![
                Heading { level: 1, text: "Q3 & beyond".into(), id: Some("top".into()) },
                Heading { level: 2, text: "Numbers".into(), id: Some("numbers".into()) },
                Heading { level: 3, text: "Detail matters".into(), id: None },
            ],
            "script and style contents never become headings"
        );
        assert_eq!(
            outline.landmarks,
            vec![
                Landmark { role: "banner".into(), label: String::new() },
                Landmark { role: "navigation".into(), label: "Site".into() },
                Landmark { role: "main".into(), label: String::new() },
                Landmark { role: "region".into(), label: "Numbers".into() },
                Landmark { role: "contentinfo".into(), label: String::new() },
            ]
        );
        assert_eq!(outline.images, Images { total: 2, missing_alt: 1 });
    }

    #[test]
    fn an_explicit_role_wins_and_a_plain_section_is_not_a_landmark() {
        let outline = parse(
            r#"<section><h2>Boxes</h2></section><nav role="search" aria-labelledby="find"><h2 id="find">Find</h2></nav>"#,
        );
        assert_eq!(outline.landmarks, vec![Landmark { role: "search".into(), label: "Find".into() }]);
        assert_eq!(outline.headings.len(), 2);
    }

    #[test]
    fn a_decorative_image_has_its_alt_and_an_unknown_artifact_is_refused() {
        assert_eq!(parse(r#"<img src="a.png" alt="">"#).images, Images { total: 1, missing_alt: 0 });
        let store = crate::store::tests::temp_store();
        assert!(call(&store, "pageOutline", &json!({"botId": "ghost", "artifactId": "x"})).is_err());
        assert!(call(&store, "pageOutlines", &json!({})).is_err());
    }
}
