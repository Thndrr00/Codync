//! A design system in a folder on this computer (`importDesignFolder {path, name?}`).
//!
//! A folder is a design system when it has a `manifest.json` in the studio's shape, or a
//! `DESIGN.md` (`design.md`) with the small documented subset below, and it may also carry a
//! `tokens.css`. Nothing else in the folder is read, so a repository can point at its design folder
//! without this host walking its tree.
//!
//! The `DESIGN.md` subset is deliberately small: YAML-style front matter with `name`, `description`
//! and a `colors` mapping, or, without front matter, the first `# Heading` as the name, its first
//! paragraph as the description and a `## Colors` (or `## Palette`) list of `- background: #ffffff`
//! lines. Hex, `rgb()` and the manifest's other color names are the same ones the studio accepts.
//!
//! The id comes from the folder's path, so choosing the same folder again updates that system and
//! keeps the previous state under `systemVersions`; two folders with one name stay separate.

use super::custom;
use super::manifests::{self, Origin};
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const METHODS: &[&str] = &["importDesignFolder"];

/// A path on this computer, as a client can name one.
const MAX_PATH: usize = 1024;
/// Each file this import reads is at most this large; the rest of the folder is never opened.
const MAX_FILE: u64 = 512 * 1024;
/// The design document, in the order it wins over `design.md`.
const DESIGN_FILES: [&str; 2] = ["DESIGN.md", "design.md"];
const MANIFEST: &str = "manifest.json";
const TOKENS: &str = "tokens.css";

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "importDesignFolder" => import(hub, b).await,
        other => bail!("unknown design folder method {other}"),
    }
}

/// `importDesignFolder {path, name?}`: reads the design files in one folder on this computer, maps
/// them to the catalog's imported shape and saves it. `name` is only needed when the manifest or
/// design document has none.
async fn import(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let path = b["path"].as_str().map(str::trim).filter(|path| !path.is_empty()).context("path is required")?;
    ensure!(path.len() <= MAX_PATH, "the design folder path must be at most 1024 bytes");
    ensure!(Path::new(path).is_absolute(), "the design folder must be an absolute path");
    let name = b["name"].as_str().map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned);
    let requested = path.to_owned();
    let read = tokio::task::spawn_blocking(move || read_folder(&requested)).await??;
    let system =
        manifests::parse(&read.manifest, read.tokens.as_deref(), Origin::Folder(&read.path), name.as_deref(), "")?;
    let updated = custom::get(&hub.store, &system.id).is_some();
    custom::save(&hub.store, &system)?;
    let saved = custom::get(&hub.store, &system.id).context("the imported system didn't save")?;
    Ok(json!({
        "system": saved,
        "path": read.path.to_string_lossy(),
        "manifest": read.manifest_file,
        "tokens": read.tokens_file,
        "updated": updated,
    }))
}

/// What one folder held: the manifest shape the studio parser takes, its sheet and where they came
/// from.
#[derive(Debug)]
struct Read {
    path: PathBuf,
    manifest: Value,
    manifest_file: String,
    tokens: Option<String>,
    tokens_file: Option<String>,
}

/// Reads `requested` (canonicalized, so the answer names one folder) and only its design files.
fn read_folder(requested: &str) -> Result<Read> {
    let path = std::fs::canonicalize(requested).with_context(|| format!("opening {requested}"))?;
    ensure!(path.is_dir(), "the design system path is not a folder");
    let manifest = read_optional(&path, MANIFEST)?
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .filter(|manifest| design_manifest(manifest, &path));
    if let Some(manifest) = manifest {
        let (tokens, tokens_file) = read_tokens(&path, &manifest)?;
        return Ok(Read { path, manifest, manifest_file: MANIFEST.to_owned(), tokens, tokens_file });
    }
    for file in DESIGN_FILES {
        if let Some(text) = read_optional(&path, file)? {
            let manifest = parse_design(&text).manifest();
            let (tokens, tokens_file) = read_tokens(&path, &manifest)?;
            return Ok(Read { path, manifest, manifest_file: file.to_owned(), tokens, tokens_file });
        }
    }
    bail!(
        "This folder isn't a design system: it needs a {MANIFEST} or DESIGN.md with a name and swatch colors, plus an optional {TOKENS}."
    )
}

/// Whether `manifest.json` is a design-system manifest, not some other tool's. A project can keep a
/// web or package manifest beside its `DESIGN.md`; that one falls through to the document. A design
/// manifest carries its own palette, type, shape or rules, or a name plus the sheet beside it.
fn design_manifest(manifest: &Value, folder: &Path) -> bool {
    if !manifest.is_object() {
        return false;
    }
    if ["colors", "typography", "fonts", "shape", "rules"].iter().any(|key| !manifest[*key].is_null()) {
        return true;
    }
    let web = ["short_name", "start_url", "icons", "display", "theme_color", "background_color", "scope"];
    if web.iter().any(|key| !manifest[*key].is_null()) {
        return false;
    }
    manifest["name"].as_str().is_some_and(|name| !name.trim().is_empty())
        && folder.join(manifests::tokens_name(manifest)).is_file()
}

/// The sheet the manifest names, else `tokens.css`; a named file that isn't there falls back to the
/// usual one. Both are optional.
fn read_tokens(folder: &Path, manifest: &Value) -> Result<(Option<String>, Option<String>)> {
    let named = manifests::tokens_name(manifest);
    if let Some(text) = read_optional(folder, named)? {
        return Ok((Some(text), Some(named.to_owned())));
    }
    if named != TOKENS
        && let Some(text) = read_optional(folder, TOKENS)?
    {
        return Ok((Some(text), Some(TOKENS.to_owned())));
    }
    Ok((None, None))
}

/// One of the design files in `folder`, or `None` when it isn't there. A file larger than the cap is
/// refused before it is read, so a stray bundle beside a DESIGN.md can't fill memory.
fn read_optional(folder: &Path, name: &str) -> Result<Option<String>> {
    let path = folder.join(name);
    let metadata = match std::fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("reading {}", path.display())),
    };
    ensure!(!metadata.file_type().is_symlink(), "{} is a link, not a plain file.", path.display());
    ensure!(metadata.is_file(), "{} isn't a file.", path.display());
    ensure!(metadata.len() <= MAX_FILE, "{} is larger than 512 KiB.", path.display());
    let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    ensure!(bytes.len() as u64 <= MAX_FILE, "{} is larger than 512 KiB.", path.display());
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

/// The small `DESIGN.md` subset this host reads.
#[derive(Debug, Default, PartialEq, Eq)]
struct Design {
    name: Option<String>,
    description: Option<String>,
    colors: BTreeMap<String, String>,
}

impl Design {
    /// The studio manifest shape, so one parser reads a manifest and a design document.
    fn manifest(&self) -> Value {
        let mut manifest = Map::new();
        if let Some(name) = &self.name {
            manifest.insert("name".into(), Value::String(name.clone()));
        }
        if let Some(description) = &self.description {
            manifest.insert("description".into(), Value::String(description.clone()));
        }
        if !self.colors.is_empty() {
            let mut colors = Map::new();
            for (key, value) in &self.colors {
                colors.insert(key.clone(), Value::String(value.clone()));
            }
            manifest.insert("colors".into(), Value::Object(colors));
        }
        Value::Object(manifest)
    }
}

/// Reads the front matter when there is one, then the heading, paragraph and `Colors` section a
/// plain `DESIGN.md` has. Front matter wins field by field; the document fills what it leaves out.
fn parse_design(text: &str) -> Design {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (front, body) = front_matter(text);
    let mut design = front.map(parse_front_matter).unwrap_or_default();
    let body = parse_body(body);
    if design.name.is_none() {
        design.name = body.name;
    }
    if design.description.is_none() {
        design.description = body.description;
    }
    for (key, value) in body.colors {
        design.colors.entry(key).or_insert(value);
    }
    design
}

/// The text between the opening and closing `---` lines, and the rest of the document. A file that
/// starts with no front matter, or never closes it, is all body.
fn front_matter(text: &str) -> (Option<&str>, &str) {
    let Some(first_end) = text.find('\n') else { return (None, text) };
    if text[..first_end].trim_end_matches('\r').trim() != "---" {
        return (None, text);
    }
    let mut at = first_end + 1;
    while at < text.len() {
        let end = text[at..].find('\n').map(|offset| at + offset).unwrap_or(text.len());
        if text[at..end].trim_end_matches('\r').trim() == "---" {
            let close = if end < text.len() { end + 1 } else { end };
            return (Some(&text[first_end + 1..at]), &text[close..]);
        }
        at = if end < text.len() { end + 1 } else { end };
    }
    (None, text)
}

/// `name`, `description` and the nested `colors` mapping of the front matter; other keys and
/// comments are ignored.
fn parse_front_matter(front: &str) -> Design {
    let mut design = Design::default();
    let mut colors = false;
    for line in front.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once(':') else { continue };
        let key = unquote(key.trim()).to_ascii_lowercase();
        let value = unquote(value.trim());
        if key == "colors" {
            colors = value.is_empty();
            continue;
        }
        let indented = line.len() != line.trim_start().len();
        if colors && indented {
            if !value.is_empty() {
                design.colors.insert(key, value);
            }
            continue;
        }
        colors = false;
        match key.as_str() {
            "name" if !value.is_empty() => design.name = Some(value),
            "description" if !value.is_empty() => design.description = Some(value),
            _ => {}
        }
    }
    design
}

/// A plain `DESIGN.md`: the first level-one heading names it, its first paragraph describes it and
/// a `Colors`/`Palette` section lists the swatch colors.
fn parse_body(body: &str) -> Design {
    let lines: Vec<&str> = body.lines().collect();
    let mut design = Design::default();
    if let Some(at) = lines.iter().position(|line| matches!(heading(line), Some((_, 1)))) {
        if let Some((text, _)) = heading(lines[at]) {
            design.name = non_empty(clean_text(text));
        }
        let mut paragraph: Vec<&str> = Vec::new();
        for line in &lines[at + 1..] {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                if !paragraph.is_empty() {
                    break;
                }
                continue;
            }
            if heading(line).is_some() || trimmed.starts_with(['-', '*', '+', '|', '>', '<', '`']) {
                break;
            }
            paragraph.push(trimmed);
        }
        if !paragraph.is_empty() {
            design.description = non_empty(clean_text(&paragraph.join(" ")));
        }
    }
    let mut colors = false;
    for line in &lines {
        let Some((text, _)) = heading(line) else {
            if colors && let Some((key, value)) = color_line(line) {
                design.colors.insert(key, value);
            }
            continue;
        };
        colors = matches!(text.to_ascii_lowercase().as_str(), "colors" | "colour" | "palette");
    }
    design
}

/// A Markdown heading's text and level, or `None` for another line.
fn heading(line: &str) -> Option<(&str, usize)> {
    let trimmed = line.trim_start();
    let level = trimmed.chars().take_while(|ch| *ch == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &trimmed[level..];
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    let text = rest.trim().trim_end_matches('#').trim();
    (!text.is_empty()).then_some((text, level))
}

/// `- background: #ffffff` or `background: #ffffff` under a Colors heading.
fn color_line(line: &str) -> Option<(String, String)> {
    let line = line.trim().trim_start_matches(['-', '*', '+']).trim();
    let (key, value) = line.split_once(':')?;
    let key = key.trim().trim_matches(['*', '_', '`']).trim().to_ascii_lowercase();
    if !matches!(
        key.as_str(),
        "background" | "bg" | "surface" | "card" | "text" | "foreground" | "fg" | "accent" | "primary"
    ) {
        return None;
    }
    let value = unquote(value);
    (!value.is_empty()).then_some((key, value))
}

fn clean_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn non_empty(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

/// A front matter value with matching single or double quotes removed.
fn unquote(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2 {
        let bytes = value.as_bytes();
        let quote = bytes[0];
        if (quote == b'"' || quote == b'\'') && bytes[value.len() - 1] == quote {
            return value[1..value.len() - 1].trim().to_owned();
        }
    }
    value.to_owned()
}

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;
