//! A site's brand assets and a design system's brand kit.
//!
//! `extractBrandAssets {url}` reads a public page and lists the marks it advertises (`link rel=icon`,
//! `apple-touch-icon`, `mask-icon`, `og:image`, `twitter:image`) and the families its CSS names. It
//! resolves relative addresses and says whether each family exists on this computer.
//!
//! `exportBrandKit {id}` writes a zip with the system's `tokens.css`, the Style Dictionary JSON, the
//! brief, the logo addresses and the licence warning. Logo files are never downloaded or bundled:
//! a trademark stays on its owner's server, and the person decides what to ship.

use crate::egress::{self, Policy};
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub const METHODS: &[&str] = &["extractBrandAssets", "exportBrandKit"];

/// A page larger than this is a bundle, not something to read for marks.
const MAX_HTML: usize = 2 * 1024 * 1024;
/// Marks and families a preview lists, enough to choose from and short enough for a phone sheet.
const MAX_LOGOS: usize = 8;
const MAX_FONTS: usize = 12;

pub const WARNING: &str = "Logos and fonts belong to their owners. A logo may be a trademark and a font may be licensed per use; check the site's terms before shipping either. Codync lists their addresses only and downloads or bundles nothing.";

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "extractBrandAssets" => extract(b).await,
        "exportBrandKit" => export(hub, b).await,
        other => bail!("unknown brand asset method {other}"),
    }
}

/// `extractBrandAssets {url}`: the marks and font families a public page advertises.
async fn extract(b: &Value) -> Result<Value> {
    let url = b["url"].as_str().map(str::trim).filter(|url| !url.is_empty()).context("`url` is required")?;
    let assets = fetch(url).await?;
    Ok(serde_json::to_value(assets)?)
}

/// One page's marks and families.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandAssets {
    pub url: String,
    pub host: String,
    pub logos: Vec<Logo>,
    pub fonts: Vec<Font>,
    pub license_warning: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Logo {
    pub url: String,
    /// `icon`, `apple-touch-icon`, `mask-icon`, `og:image` or `twitter:image`.
    pub kind: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Font {
    pub family: String,
    pub available: bool,
    pub fallback: String,
}

/// Fetches `url` under the public policy and reads it.
async fn fetch(url: &str) -> Result<BrandAssets> {
    let url = url.trim();
    ensure!(url.starts_with("https://"), "only a public https address can be read");
    let res = egress::get_following(Policy::Public, url, Duration::from_secs(20)).await?;
    ensure!(res.status().is_success(), "the site answered {}", res.status());
    let html = egress::body(res, MAX_HTML).await?;
    Ok(parse(url, &String::from_utf8_lossy(&html)))
}

/// The assets a page describes, without a network call.
pub fn parse(url: &str, html: &str) -> BrandAssets {
    let host = reqwest::Url::parse(url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_else(|| url.to_owned());
    BrandAssets {
        url: url.to_owned(),
        host,
        logos: logos(url, html),
        fonts: fonts(html),
        license_warning: WARNING.to_owned(),
    }
}

/// The icon and social-image addresses a page advertises, relative ones resolved against it.
fn logos(base: &str, html: &str) -> Vec<Logo> {
    let mut found: Vec<Logo> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for tag in tags(html, "<link") {
        let Some(rel) = attr(tag, "rel") else { continue };
        let rel = rel.to_ascii_lowercase();
        let kind = if rel.split_whitespace().any(|value| value == "apple-touch-icon") {
            "apple-touch-icon"
        } else if rel.split_whitespace().any(|value| value == "mask-icon") {
            "mask-icon"
        } else if rel.split_whitespace().any(|value| value == "icon" || value == "shortcut") {
            "icon"
        } else {
            continue;
        };
        if let Some(url) = attr(tag, "href").as_deref().and_then(|href| resolve(base, href)) {
            push_logo(&mut found, &mut seen, kind, url);
        }
        if found.len() >= MAX_LOGOS {
            return found;
        }
    }
    for tag in tags(html, "<meta") {
        let key = attr(tag, "property").or_else(|| attr(tag, "name")).unwrap_or_default().to_ascii_lowercase();
        let kind = match key.as_str() {
            "og:image" | "og:image:url" | "og:image:secure_url" => "og:image",
            "twitter:image" | "twitter:image:src" => "twitter:image",
            _ => continue,
        };
        if let Some(url) = attr(tag, "content").as_deref().and_then(|href| resolve(base, href)) {
            push_logo(&mut found, &mut seen, kind, url);
        }
        if found.len() >= MAX_LOGOS {
            break;
        }
    }
    found
}

fn push_logo(found: &mut Vec<Logo>, seen: &mut std::collections::HashSet<String>, kind: &str, url: String) {
    if found.len() >= MAX_LOGOS || !seen.insert(url.clone()) {
        return;
    }
    found.push(Logo { url, kind: kind.to_owned() });
}

/// A relative `href` resolved against the page; only http(s) addresses are kept.
fn resolve(base: &str, href: &str) -> Option<String> {
    let href = href.trim();
    if href.is_empty() || href.starts_with("data:") || href.starts_with("javascript:") {
        return None;
    }
    let url = reqwest::Url::parse(base).ok()?.join(href).ok()?;
    matches!(url.scheme(), "http" | "https").then(|| url.to_string())
}

/// The families the page's CSS and font links name, checked on this computer.
fn fonts(html: &str) -> Vec<Font> {
    let mut families = super::brand::font_families(html, MAX_FONTS);
    for tag in tags(html, "<link") {
        let Some(href) = attr(tag, "href") else { continue };
        if !href.contains("fonts.googleapis.com") {
            continue;
        }
        for family in google_families(&href) {
            if !families.iter().any(|known| known.eq_ignore_ascii_case(&family)) {
                families.push(family);
            }
        }
    }
    families.truncate(MAX_FONTS);
    families
        .into_iter()
        .map(|family| {
            let status = super::font::status(&family);
            Font { family: status.family, available: status.available, fallback: status.fallback }
        })
        .collect()
}

/// `family=Inter:wght@400..700&family=Roboto` â†’ `Inter`, `Roboto`.
fn google_families(href: &str) -> Vec<String> {
    href.split('&')
        .filter_map(|part| part.strip_prefix("family=").or_else(|| part.split_once("family=").map(|(_, value)| value)))
        .flat_map(|value| value.split('|'))
        .filter_map(|value| value.split(':').next())
        .map(|value| value.replace('+', " ").trim().to_owned())
        .filter(|value| !value.is_empty())
        .collect()
}

/// Every `<link`/`<meta` tag, without a full parser (the same approach `design::brand` takes).
fn tags<'a>(html: &'a str, name: &str) -> Vec<&'a str> {
    let lower = html.to_ascii_lowercase();
    let mut tags = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find(name) {
        let start = from + at;
        let Some(close) = html[start..].find('>').map(|at| start + at) else { break };
        let mut end = close.min(start + 2048);
        while end > start && !html.is_char_boundary(end) {
            end -= 1;
        }
        tags.push(&html[start..end]);
        from = close + 1;
    }
    tags
}

/// The value of one attribute in a tag, quoted or not.
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(name) {
        let start = from + at;
        let before = lower[..start].chars().next_back();
        if before.is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') {
            from = start + name.len();
            continue;
        }
        let mut i = start + name.len();
        while lower.as_bytes().get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        if lower.as_bytes().get(i) != Some(&b'=') {
            from = start + name.len();
            continue;
        }
        i += 1;
        while lower.as_bytes().get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        let quote = match lower.as_bytes().get(i) {
            Some(b'"') => Some(b'"'),
            Some(b'\'') => Some(b'\''),
            _ => None,
        };
        let begin = if quote.is_some() { i + 1 } else { i };
        let end = match quote {
            Some(quote) => tag[begin..].find(quote as char).map(|at| begin + at)?,
            None => tag[begin..].find(|ch: char| ch.is_whitespace() || ch == '>' || ch == '/').map(|at| begin + at)?,
        };
        return Some(tag[begin..end].trim().to_owned());
    }
    None
}

/// `exportBrandKit {id}`: everything a brand needs in one zip, written under the user's Downloads.
async fn export(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let id = b["id"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`id` is required")?;
    let (name, tokens) = super::resolved(&hub.store, id)?;
    let brief = super::brief_of(&hub.store, id).unwrap_or_default();
    let brand_kit = super::kits::get(&hub.store, id);
    let source = super::custom::get(&hub.store, id).and_then(|system| system.source_url);
    let mut warnings: Vec<String> = Vec::new();
    let (logos, fonts) = match &brand_kit {
        Some(kit) => (
            kit.logos.iter().map(|logo| Logo { kind: logo.kind.clone(), url: logo.url.clone() }).collect(),
            kit.fonts
                .iter()
                .map(|font| {
                    let status = super::font::status(&font.family);
                    Font { family: status.family, available: status.available, fallback: status.fallback }
                })
                .collect(),
        ),
        None => match source.as_deref() {
            Some(url) => match fetch(url).await {
                Ok(assets) => (assets.logos, assets.fonts),
                Err(error) => {
                    warnings.push(format!("The site couldn't be read for logos: {error:#}"));
                    (Vec::new(), Vec::new())
                }
            },
            None => (Vec::new(), Vec::new()),
        },
    };
    let (css, design_md) = match &brand_kit {
        Some(kit) => super::kits::documents(&hub.store, kit)?,
        None => {
            let css = super::tokens::css_resolved(&name, id, &tokens);
            let rules: Vec<String> = brief
                .lines()
                .find(|line| line.starts_with("Rules:"))
                .map(|line| line.trim_start_matches("Rules:").trim().to_owned())
                .filter(|line| !line.is_empty())
                .into_iter()
                .collect();
            let logo_pairs: Vec<(String, String)> =
                logos.iter().map(|logo| (logo.kind.clone(), logo.url.clone())).collect();
            let font_lines: Vec<String> = fonts
                .iter()
                .map(|font| {
                    if font.available {
                        format!("**{}** — installed", font.family)
                    } else {
                        format!("**{}** — not installed; use {}", font.family, font.fallback)
                    }
                })
                .collect();
            let description = format!("Codync design system {name} ({id}).");
            let md = super::kits_document::system_md(&name, &description, &tokens, &logo_pairs, &font_lines, &rules);
            (css, md)
        }
    };
    let style = json!({
        "name": name.clone(),
        "id": id,
        "tokens": super::tokens::style_dictionary(&tokens),
    });
    let style = serde_json::to_string_pretty(&style)?;
    let count = logos.len();
    let folder =
        dirs::download_dir().or_else(dirs::home_dir).context("this computer has no Downloads or home folder")?;
    let kit = Kit { name, id: id.to_owned(), css, style, brief, design_md, logos, fonts, warnings };
    let path = tokio::task::spawn_blocking(move || write_kit(&folder, kit)).await??;
    let bytes = std::fs::metadata(&path).with_context(|| format!("reading {}", path.display()))?.len();
    Ok(json!({
        "id": id,
        "path": path.display().to_string(),
        "bytes": bytes,
        "logos": count,
        "licenseWarning": WARNING,
    }))
}

struct Kit {
    name: String,
    id: String,
    css: String,
    style: String,
    brief: String,
    design_md: String,
    logos: Vec<Logo>,
    fonts: Vec<Font>,
    warnings: Vec<String>,
}

/// Blocking: writes the archive whole, so a failed export leaves no half file.
fn write_kit(folder: &Path, kit: Kit) -> Result<PathBuf> {
    std::fs::create_dir_all(folder).with_context(|| format!("creating {}", folder.display()))?;
    let stamp = crate::store::now_ms();
    let mut stem: String =
        kit.id.chars().filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_').take(40).collect();
    if stem.is_empty() {
        stem = "brand".into();
    }
    let path = (0..8u32)
        .find_map(|attempt| {
            let suffix = if attempt == 0 { String::new() } else { format!("-{attempt}") };
            let path = folder.join(format!("codync-brand-kit-{stem}-{stamp}{suffix}.zip"));
            File::create_new(&path).ok().map(|file| (path, file))
        })
        .context("couldn't create the brand kit in Downloads")?;
    let (path, file) = path;
    let write = (|| -> Result<()> {
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        write_member(&mut zip, options, "tokens.css", kit.css.as_bytes())?;
        write_member(&mut zip, options, "tokens.json", kit.style.as_bytes())?;
        write_member(&mut zip, options, "DESIGN.md", kit.design_md.as_bytes())?;
        write_member(&mut zip, options, "brief.md", format!("# {}\n\n{}\n", kit.name, kit.brief).as_bytes())?;
        let mut logos = String::new();
        for logo in &kit.logos {
            logos.push_str(&format!("{} {}\n", logo.kind, logo.url));
        }
        if logos.is_empty() {
            logos.push_str("No logo is listed; add the mark by hand.\n");
        }
        for warning in &kit.warnings {
            logos.push_str(&format!("\n{warning}\n"));
        }
        write_member(&mut zip, options, "logos.txt", logos.as_bytes())?;
        let mut fonts = String::new();
        for font in &kit.fonts {
            fonts.push_str(&format!(
                "{} â€” {}\n",
                font.family,
                if font.available { "installed".to_owned() } else { format!("not installed; use {}", font.fallback) }
            ));
        }
        write_member(&mut zip, options, "fonts.txt", fonts.as_bytes())?;
        write_member(&mut zip, options, "LICENSE.txt", WARNING.as_bytes())?;
        zip.finish()?;
        Ok(())
    })();
    if let Err(error) = write {
        let _ = std::fs::remove_file(&path);
        return Err(error);
    }
    Ok(path)
}

fn write_member(
    zip: &mut zip::ZipWriter<File>,
    options: zip::write::SimpleFileOptions,
    name: &str,
    bytes: &[u8],
) -> Result<()> {
    zip.start_file(name, options)?;
    zip.write_all(bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<html><head>
        <link rel="icon" href="/favicon.ico">
        <link rel="apple-touch-icon" sizes="180x180" href="https://cdn.example.com/touch.png">
        <meta property="og:image" content="https://cdn.example.com/social.jpg">
        <meta name="twitter:image" content="/twitter.png">
        <link rel="preload" href="https://fonts.googleapis.com/css2?family=Inter:wght@400..700&family=Roboto">
        <style>body { font-family: "Iowan Old Style", Georgia, serif; }</style>
    </head></html>"#;

    #[test]
    fn a_page_yields_icon_and_social_candidates_with_absolute_addresses() {
        let assets = parse("https://acme.example/pricing", PAGE);
        assert_eq!(assets.host, "acme.example");
        let kinds: Vec<&str> = assets.logos.iter().map(|logo| logo.kind.as_str()).collect();
        assert_eq!(kinds, ["icon", "apple-touch-icon", "og:image", "twitter:image"]);
        assert_eq!(assets.logos[0].url, "https://acme.example/favicon.ico");
        assert_eq!(assets.logos[3].url, "https://acme.example/twitter.png");
        let families: Vec<&str> = assets.fonts.iter().map(|font| font.family.as_str()).collect();
        assert!(families.contains(&"Inter"), "{families:?}");
        assert!(families.contains(&"Roboto"), "{families:?}");
        assert!(assets.license_warning.contains("trademark"));
    }

    #[test]
    fn a_data_icon_and_a_javascript_link_are_not_candidates() {
        let assets = parse(
            "https://acme.example",
            r#"<link rel="icon" href="data:image/png;base64,AAAA"><meta property="og:image" content="javascript:alert(1)">"#,
        );
        assert!(assets.logos.is_empty(), "{:?}", assets.logos);
    }

    #[test]
    fn google_font_links_are_split_into_family_names() {
        let families =
            google_families("https://fonts.googleapis.com/css2?family=Inter+Tight:wght@400&family=Inter+Tight");
        assert_eq!(families, ["Inter Tight", "Inter Tight"]);
    }
}
