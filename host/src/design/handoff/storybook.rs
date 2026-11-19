//! `storybook {botId}`: static pages for the components a handoff left in `design-handoff/`.

use super::{escape, workspace};
use crate::hub::Hub;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Where a handoff leaves the components the Storybook documents.
pub(super) const HANDOFF: &str = "design-handoff";
/// The Storybook's folder, beside the handoff it reads.
pub(super) const STORYBOOK: &str = "storybook";

/// `storybook {botId}`: one static page per component in `design-handoff/`, plus an index, under
/// `storybook/` in the bot's workspace. Answers with the folder the person opens.
pub(super) fn storybook(hub: &Hub, b: &Value) -> Result<Value> {
    let bot = super::bot_id(b)?;
    let workspace = workspace(hub, bot)?;
    let source = workspace.path.join(HANDOFF);
    anyhow::ensure!(
        source.is_dir(),
        "There is no design-handoff folder in this bot's workspace yet; hand off or export the design first."
    );
    let pages = component_pages(&source)?;
    anyhow::ensure!(
        !pages.is_empty(),
        "design-handoff has no HTML or component files to build a Storybook from; write them first."
    );
    let out = workspace.path.join(STORYBOOK);
    let index = write_storybook(&out, &pages)?;
    Ok(json!({
        "path": out.to_string_lossy(),
        "index": index.to_string_lossy(),
        "components": pages.iter().map(|page| page.name.clone()).collect::<Vec<_>>(),
        "count": pages.len(),
    }))
}

/// One component page, named and ordered the way the Storybook lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ComponentPage {
    /// The human name: the file stem, spaced.
    pub(super) name: String,
    /// The file inside `design-handoff/`, never a path.
    pub(super) file: String,
    /// The page's own file name, one per component.
    pub(super) slug: String,
    pub(super) kind: PageKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PageKind {
    /// A rendered HTML page: the Storybook frames it live.
    Html,
    /// A component source (React, Vue, Svelte): the Storybook shows the code.
    Code,
}

/// The component files in `design-handoff/`, sorted by their visible name. Only top-level files are
/// read, so a handoff can never pull a page from outside the folder.
pub(super) fn component_pages(dir: &Path) -> Result<Vec<ComponentPage>> {
    let mut pages = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))?.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        if !kind.is_file() {
            continue;
        }
        let Some(file) = entry.file_name().to_str().map(str::to_owned) else { continue };
        let Some((stem, extension)) = file.rsplit_once('.') else { continue };
        let page_kind = match extension.to_ascii_lowercase().as_str() {
            "html" | "htm" => PageKind::Html,
            "tsx" | "jsx" | "vue" | "svelte" => PageKind::Code,
            _ => continue,
        };
        if stem.starts_with('.') || stem.trim().is_empty() {
            continue;
        }
        let name = spaced(stem);
        let mut slug = super::slug(&name);
        while pages.iter().any(|page: &ComponentPage| page.slug == slug) {
            slug.push('-');
        }
        pages.push(ComponentPage { name, file, slug, kind: page_kind });
    }
    pages.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    Ok(pages)
}

/// Writes `index.html` and one page per component, answering with the index's path.
pub(super) fn write_storybook(out: &Path, pages: &[ComponentPage]) -> Result<PathBuf> {
    std::fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    for page in pages {
        let body = page_body(out, page)?;
        let html = wrapper(&page.name, &body);
        std::fs::write(out.join(format!("{}.html", page.slug)), html)
            .with_context(|| format!("writing the {} page", page.name))?;
    }
    let links: String = pages
        .iter()
        .map(|page| {
            format!(
                "<li><a href=\"{slug}.html\"><strong>{name}</strong><span>{kind}</span></a></li>",
                slug = escape(&page.slug),
                name = escape(&page.name),
                kind = if page.kind == PageKind::Html { "HTML" } else { "Source" },
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let index = format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>Storybook</title><style>{STYLE}</style></head><body>\
         <header><h1>Storybook</h1><p>{count} component{plural}</p></header>\
         <main><ul class=\"index\">{links}</ul></main></body></html>",
        count = pages.len(),
        plural = if pages.len() == 1 { "" } else { "s" },
    );
    let path = out.join("index.html");
    std::fs::write(&path, index).with_context(|| format!("writing {}", path.display()))?;
    Ok(path)
}

/// A component's page: its live HTML when it is a page, else its source.
fn page_body(out: &Path, page: &ComponentPage) -> Result<String> {
    let source = out.parent().context("the Storybook has no workspace")?.join(HANDOFF).join(&page.file);
    let text = std::fs::read_to_string(&source).with_context(|| format!("reading {}", source.display()))?;
    Ok(match page.kind {
        PageKind::Html => format!(
            "<iframe title=\"{name}\" src=\"../{handoff}/{file}\" loading=\"lazy\"></iframe>",
            name = escape(&page.name),
            handoff = HANDOFF,
            file = escape(&page.file),
        ),
        PageKind::Code => format!("<pre><code>{}</code></pre>", escape(&text)),
    })
}

/// `PricingCard` → `Pricing Card`, the Storybook's visible name.
pub(super) fn spaced(stem: &str) -> String {
    let mut name = String::new();
    let mut previous: Option<char> = None;
    for character in stem.chars() {
        if character == '-' || character == '_' {
            if !name.ends_with(' ') {
                name.push(' ');
            }
        } else {
            if let Some(previous) = previous
                && previous.is_ascii_lowercase()
                && character.is_ascii_uppercase()
            {
                name.push(' ');
            }
            name.push(character);
        }
        previous = Some(character);
    }
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() { stem.to_owned() } else { name }
}

const STYLE: &str = "body{margin:0;font:15px/1.5 system-ui,sans-serif;color:#16181d;background:#fff}\
header{padding:28px 32px 12px}h1{margin:0;font-size:24px}header p{margin:4px 0 0;color:#666}\
main{padding:8px 32px 32px}ul.index{list-style:none;padding:0;display:grid;gap:8px;max-width:640px}\
ul.index a{display:flex;justify-content:space-between;padding:12px 16px;border-radius:10px;\
background:#f4f5f7;color:inherit;text-decoration:none}ul.index span{color:#666}\
iframe{display:block;width:100%;height:100vh;border:0}pre{margin:0;padding:24px;\
overflow:auto;font:13px/1.5 ui-monospace,monospace;background:#f4f5f7}";

fn wrapper(title: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{title}</title><style>{STYLE}</style></head><body>{body}</body></html>",
        title = escape(title),
    )
}
