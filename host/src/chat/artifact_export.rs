//! An artifact's PDF or PNG (`exportArtifactFile`): the hidden Chromium renderer's print and screenshot,
//! counted against the same day's exports as an HTML export.
//!
//! The PDF prints the whole page at A4 with backgrounds, no header or footer, and a deck's slides each on
//! their own page. The PNG is the artifact's first 1440×900, the same window and settle its visual baseline
//! uses; a page taller than that is seen in full in the PDF instead.

use crate::chat::artifacts::{self, Artifact, ArtifactKind};
use crate::chat::files::digest_hex;
use crate::chat::video::Scratch;
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::sync::Arc;

/// The hidden renderer's window for a PNG: the first screen of the artifact, the same 1440×900 the
/// visual baseline and the desktop's export start from.
const WIDTH: u32 = 1440;
const HEIGHT: u32 = 900;
/// The largest rendered file this method answers: past it a PDF or PNG would be a bigger answer than
/// the API carries, so it is refused instead of encoded.
const MAX_EXPORT_BYTES: u64 = 64 * 1024 * 1024;

/// `exportArtifactFile {botId, artifactId, format}`: renders the published HTML to a PDF or a PNG and
/// answers `{data, size, sha256, format, artifact}`, with the file base64. One export a call, counted
/// before rendering, like `exportArtifact`.
pub async fn call(hub: &Arc<Hub>, artifact: &Artifact, b: &Value) -> Result<Value> {
    artifact.ensure_approved()?;
    let format = Format::parse(b.get("format"))?;
    let project = crate::design_quotas::project_of(&hub.store, &artifact.bot_id);
    crate::design_quotas::reserve_export(&hub.store, project.as_deref())?;
    let path = artifacts::html_path(&artifact.bot_id, &artifact.id)?;
    let html = tokio::fs::read(&path).await.with_context(|| format!("reading {}", path.display()))?;
    ensure!(u64::try_from(html.len())? == artifact.size, "the artifact is missing or damaged");
    let page = document(artifact, &html);
    let scratch = Scratch::new()?;
    let source = scratch.path().join("artifact.html");
    let rendered = scratch.path().join(format!("artifact.{}", format.extension()));
    tokio::fs::write(&source, page.as_bytes()).await.with_context(|| format!("writing {}", source.display()))?;
    match format {
        Format::Pdf => crate::chat::video::print_pdf(hub, &source, &rendered).await?,
        Format::Png => crate::chat::video::capture_still(hub, &source, &rendered, WIDTH, HEIGHT).await?,
    }
    let size = tokio::fs::metadata(&rendered).await.with_context(|| format!("reading {}", rendered.display()))?.len();
    ensure!(size <= MAX_EXPORT_BYTES, "the {} is too large to export", format.label());
    let bytes = tokio::fs::read(&rendered).await.with_context(|| format!("reading {}", rendered.display()))?;
    answer(format, bytes, artifact)
}

/// The export's answer: the file base64, its size and SHA-256, its format and the artifact as it stands.
fn answer(format: Format, bytes: Vec<u8>, artifact: &Artifact) -> Result<Value> {
    ensure!(!bytes.is_empty(), "the computer rendered an empty {}", format.label());
    let size = u64::try_from(bytes.len())?;
    ensure!(size <= MAX_EXPORT_BYTES, "the {} is too large to export", format.label());
    let sha256 = digest_hex(&Sha256::digest(&bytes));
    Ok(json!({
        "data": base64::engine::general_purpose::STANDARD.encode(&bytes),
        "size": size,
        "sha256": sha256,
        "format": format.as_str(),
        "artifact": artifact,
    }))
}

/// What a client may ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Pdf,
    Png,
}

impl Format {
    /// `format` is required and is `pdf` or `png`, in either case and around spaces.
    fn parse(value: Option<&Value>) -> Result<Self> {
        let value = value.and_then(Value::as_str).map(str::trim).map(str::to_ascii_lowercase);
        match value.as_deref() {
            Some("pdf") => Ok(Self::Pdf),
            Some("png") => Ok(Self::Png),
            _ => bail!("`format` must be \"pdf\" or \"png\""),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Png => "png",
        }
    }

    fn extension(self) -> &'static str {
        self.as_str()
    }

    fn label(self) -> &'static str {
        match self {
            Self::Pdf => "PDF",
            Self::Png => "PNG",
        }
    }
}

/// The HTML the renderer sees: the artifact's own document, with print rules, a deck's page breaks and
/// its watermark in the corner every PDF or PNG export carries.
fn document(artifact: &Artifact, html: &[u8]) -> String {
    let html = String::from_utf8_lossy(html);
    let mut extras = format!("<style id=\"codync-export\">{PRINT_STYLE}");
    if artifact.kind == ArtifactKind::Deck {
        extras.push_str(&slide_pages(artifact.slides.len()));
    }
    extras.push_str("</style>");
    let mut page = insert_in_head(&html, &extras);
    if let Some(watermark) = artifact.watermark.as_deref() {
        page = insert_before_body(&page, &watermark_markup(watermark));
    }
    page
}

/// A4, with backgrounds printed. A page's own `@page` and colors lose to these because this style is
/// the last one in its head.
const PRINT_STYLE: &str =
    "@page{size:A4}@media print{html,body{-webkit-print-color-adjust:exact;print-color-adjust:exact}}";

/// One printed page per slide after the first. A deck's slides are the document's `#slide-<n>` or
/// `[data-slide="<n>"]` blocks (`docs/features/artifacts.md`).
fn slide_pages(count: usize) -> String {
    let mut rules = String::from("@media print{");
    for slide in 1..=count {
        let break_before = if slide == 1 { "avoid" } else { "page" };
        rules.push_str(&format!(
            "#slide-{slide},[data-slide=\"{slide}\"]{{break-before:{break_before};break-inside:avoid}}"
        ));
    }
    rules.push('}');
    rules
}

/// `extras` just before the document's `</head>`, or after its doctype when it has no head, or at its
/// start when it has neither.
fn insert_in_head(html: &str, extras: &str) -> String {
    if let Some(at) = find_ci(html, "</head>") {
        return format!("{}{extras}{}", &html[..at], &html[at..]);
    }
    if let Some(at) = find_ci(html, "<!doctype") {
        if let Some(end) = html[at..].find('>') {
            let at = at + end + 1;
            return format!("{}{extras}{}", &html[..at], &html[at..]);
        }
    }
    format!("{extras}{html}")
}

/// `markup` just before the document's `</body>`, or at its end when it has none.
fn insert_before_body(html: &str, markup: &str) -> String {
    match find_ci(html, "</body>") {
        Some(at) => format!("{}{markup}{}", &html[..at], &html[at..]),
        None => format!("{html}{markup}"),
    }
}

/// The byte offset of `needle` in `html`, ignoring ASCII case.
fn find_ci(html: &str, needle: &str) -> Option<usize> {
    html.to_ascii_lowercase().find(needle)
}

/// The fixed corner label the desktop's viewers and exports draw, so a host export carries the same
/// class and style (`codync-watermark`).
fn watermark_markup(text: &str) -> String {
    format!(
        "<style id=\"codync-watermark-style\">{WATERMARK_STYLE}</style><div class=\"codync-watermark\" role=\"note\">{}</div>",
        escape_html(text)
    )
}

const WATERMARK_STYLE: &str = r#".codync-watermark{position:fixed;right:12px;bottom:12px;z-index:2147483647;pointer-events:none;font:500 11px/1.4 ui-sans-serif,-apple-system,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;letter-spacing:.04em;text-transform:uppercase;color:rgba(0,0,0,.55);background:rgba(255,255,255,.82);border-radius:999px;padding:3px 8px;box-shadow:0 1px 4px rgba(0,0,0,.12)}"#;

fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

#[cfg(test)]
#[path = "artifact_export_tests.rs"]
mod tests;
