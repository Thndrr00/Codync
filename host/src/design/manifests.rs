//! A design system the studio built, read as one of ours (`importStudioSystem {projectId?, id}`).
//!
//! Two places hold one: a project's files (`design-systems/<id>/manifest.json` and its sheet,
//! newest layout `design-systems/<id>/`, older `design_systems/<id>/`, and a project that keeps the
//! pair at `<id>/manifest.json`), or the studio's own library (`GET /api/design-systems`, then
//! `/:id/files` and `/:id/file`). The manifest's colors are the source of the swatch; `tokens.css`
//! fills any color the manifest leaves out. A 0.27 library system often has no `manifest.json`, so
//! its summary (`title`, `summary`, and the ordered swatches) is read as one. `design::folder`
//! reads the same manifest shape from a folder on this computer.
//!
//! Unknown manifest fields are ignored on purpose: the studio adds planes faster than this host
//! ships. Missing required fields (a name, or one of the four swatch colors) are refused with one
//! sentence that says what to fix, never an empty system.

use super::capabilities;
use super::custom::{self, Custom};
use super::source;
use super::tokens::{Patch, normalize_color};
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &["importStudioSystem"];

/// A description the picker can show; longer is a manifest field, not a label.
const MAX_DESCRIPTION: usize = 200;
/// A name the picker can show, as the catalog's other names.
const MAX_NAME: usize = 60;
/// One rule or type value, as an override accepts.
const MAX_VALUE: usize = 160;
/// Rules read from a manifest; a brief doesn't need a whole style guide.
const MAX_RULES: usize = 8;

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "importStudioSystem" => import(hub, b).await,
        other => bail!("unknown studio design-system method {other}"),
    }
}

/// `importStudioSystem {projectId?, id}`: reads the pair from the studio, maps it to the catalog's
/// imported shape and saves it. With `projectId` the system lives in that project's files; without
/// one it is read from the studio's own design-system library (0.27). Importing the same studio
/// system again updates that system and keeps the previous state as a version (`systemVersions`,
/// `restoreSystem`).
async fn import(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let id = text(b, "id")?;
    let snapshot = capabilities::snapshot(hub, false).await;
    capabilities::require(snapshot.capability("designSystems"), "design-system manifests")?;
    let source_url = snapshot.url.clone().unwrap_or_default();
    let project = optional_text(b, "projectId");
    let (manifest_path, manifest, tokens, name) = match project {
        Some(project) => {
            ensure!(single_component(id), "the design system id can't be a path");
            capabilities::require(snapshot.capability("files"), "its project files")?;
            let (manifest_path, manifest) = read_manifest(hub, project, id).await?;
            let tokens = read_tokens(hub, project, &manifest_path, &manifest).await?;
            (manifest_path, manifest, tokens, None)
        }
        None => {
            ensure!(library_id(id), "the design system id can't be a path");
            read_library(hub, id).await?
        }
    };
    let origin = id.strip_prefix("user:").unwrap_or(id);
    let system = parse(&manifest, tokens.as_deref(), Origin::Studio(origin), name.as_deref(), &source_url)?;
    custom::save(&hub.store, &system)?;
    let saved = custom::get(&hub.store, &system.id).context("the imported system didn't save")?;
    Ok(json!({
        "system": saved,
        "projectId": project,
        "id": id,
        "manifest": manifest_path,
    }))
}

/// A required request argument.
fn text<'a>(b: &'a Value, name: &str) -> Result<&'a str> {
    b[name].as_str().map(str::trim).filter(|value| !value.is_empty()).with_context(|| format!("`{name}` is required"))
}

/// A request argument that may be left out or blank.
fn optional_text<'a>(b: &'a Value, name: &str) -> Option<&'a str> {
    b[name].as_str().map(str::trim).filter(|value| !value.is_empty())
}

/// Whether `id` names one folder, never a path.
fn single_component(id: &str) -> bool {
    !id.is_empty()
        && id != "."
        && id != ".."
        && !id.contains('/')
        && !id.contains('\\')
        && !id.contains(':')
        && !id.chars().any(char::is_control)
}

/// A library id is one folder, with the studio's optional `user:` prefix removed.
fn library_id(id: &str) -> bool {
    single_component(id.strip_prefix("user:").unwrap_or(id))
}

/// A design system from the studio's own library: its summary, its file list, and the manifest and
/// sheet it keeps there when it has them.
async fn read_library(hub: &Hub, id: &str) -> Result<(String, Value, Option<String>, Option<String>)> {
    let list = source::get_json(hub, "/api/design-systems").await?;
    let entry = design_system_entry(&list, id)
        .with_context(|| {
            format!("The studio's library has no design system `{id}`; import it again from Settings → OpenDesign.")
        })?
        .clone();
    let full_id = entry["id"].as_str().filter(|id| !id.is_empty()).with_context(|| {
        format!("The studio's design system `{id}` has no id; import it again from Settings → OpenDesign.")
    })?;
    let files = source::get_json(hub, &format!("/api/design-systems/{}/files", source::urlencode(full_id)))
        .await
        .with_context(|| {
            format!("The studio's design system `{id}` has no files Codync can read; it may be built in and read-only.")
        })?;
    let paths = file_paths(&files);
    let (manifest_path, mut manifest) = if paths.iter().any(|path| path == "manifest.json") {
        let bytes = read_library_file(hub, full_id, "manifest.json").await?;
        ("manifest.json".to_owned(), parse_json(&bytes, "manifest.json")?)
    } else {
        ("studio summary".to_owned(), manifest_from_entry(&entry))
    };
    let sheet = tokens_name(&manifest).to_owned();
    let tokens = if sheet.ends_with(".css") && paths.iter().any(|path| path == &sheet) {
        let bytes = read_library_file(hub, full_id, &sheet).await?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    } else {
        None
    };
    fill_swatches(&mut manifest, &entry);
    if manifest["description"].as_str().is_none_or(|description| description.trim().is_empty())
        && let Some(summary) = entry["summary"].as_str().map(str::trim).filter(|summary| !summary.is_empty())
    {
        manifest["description"] = json!(summary);
    }
    let name = entry["title"]
        .as_str()
        .or_else(|| entry["name"].as_str())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned);
    Ok((manifest_path, manifest, tokens, name))
}

/// The design system a `/api/design-systems` answer lists under `id`, exact or without its
/// `user:` prefix (the studio's own id).
pub(crate) fn design_system_entry<'a>(body: &'a Value, id: &str) -> Option<&'a Value> {
    let list = body["designSystems"].as_array().or_else(|| body["systems"].as_array()).or_else(|| body.as_array())?;
    list.iter().find(|entry| {
        entry["id"]
            .as_str()
            .is_some_and(|candidate| candidate == id || candidate.rsplit_once(':').is_some_and(|(_, rest)| rest == id))
    })
}

/// The file paths a `/api/design-systems/<id>/files` answer lists.
pub(crate) fn file_paths(body: &Value) -> Vec<String> {
    body["files"]
        .as_array()
        .or_else(|| body.as_array())
        .into_iter()
        .flatten()
        .filter_map(|file| file["path"].as_str().or_else(|| file["name"].as_str()))
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The manifest a 0.27 library summary implies when the package ships none: its title, summary and
/// its ordered swatches (background, border, text, accent — the order its own generator uses).
pub(crate) fn manifest_from_entry(entry: &Value) -> Value {
    let mut manifest = json!({});
    let name =
        entry["title"].as_str().or_else(|| entry["name"].as_str()).map(str::trim).filter(|name| !name.is_empty());
    if let Some(name) = name {
        manifest["name"] = json!(name);
    }
    let description = entry["summary"]
        .as_str()
        .or_else(|| entry["description"].as_str())
        .map(str::trim)
        .filter(|description| !description.is_empty());
    if let Some(description) = description {
        manifest["description"] = json!(description);
    }
    fill_swatches(&mut manifest, entry);
    manifest
}

/// Adds the library summary's swatches as colors the manifest doesn't name. The studio derives
/// them in this order from `DESIGN.md`; `surface` has no separate swatch, so the background is its
/// closest role and the four required colors stay complete.
pub(crate) fn fill_swatches(manifest: &mut Value, entry: &Value) {
    let Some(swatches) = entry["swatches"].as_array() else { return };
    let swatch = |index: usize| swatches.get(index).and_then(Value::as_str).and_then(normalize_color);
    let Some(manifest) = manifest.as_object_mut() else { return };
    let Some(colors) = manifest.entry("colors").or_insert_with(|| json!({})).as_object_mut() else { return };
    let roles = [
        ("background", swatch(0)),
        ("surface", swatch(0)),
        ("border", swatch(1)),
        ("text", swatch(2)),
        ("accent", swatch(3)),
    ];
    for (role, color) in roles {
        if !colors.contains_key(role)
            && let Some(color) = color
        {
            colors.insert(role.to_owned(), json!(color));
        }
    }
}

/// One text file from the studio's design-system library, as the bytes its `content` names.
async fn read_library_file(hub: &Hub, id: &str, path: &str) -> Result<Vec<u8>> {
    let answer = source::get_json(
        hub,
        &format!("/api/design-systems/{}/file?path={}", source::urlencode(id), source::urlencode(path)),
    )
    .await?;
    let content = answer["file"]["content"]
        .as_str()
        .with_context(|| format!("The studio's `{path}` isn't text Codync can read."))?;
    Ok(content.as_bytes().to_vec())
}

/// The manifest at the first layout the project has, with the path it was read from.
async fn read_manifest(hub: &Hub, project: &str, id: &str) -> Result<(String, Value)> {
    let layouts = ["design-systems", "design_systems"];
    for folder in layouts {
        let path = format!("{folder}/{id}/manifest.json");
        if let Some(bytes) = source::read_file_opt(hub, project, &path).await? {
            let manifest = parse_json(&bytes, &path)?;
            return Ok((path, manifest));
        }
    }
    let path = format!("{id}/manifest.json");
    let Some(bytes) = source::read_file_opt(hub, project, &path).await? else {
        bail!("The studio project has no design system `{id}`; export it in the studio, then import it again.");
    };
    let manifest = parse_json(&bytes, &path)?;
    Ok((path, manifest))
}

/// A manifest's JSON, with the path in the refusal.
fn parse_json(bytes: &[u8], path: &str) -> Result<Value> {
    serde_json::from_slice(bytes).with_context(|| format!("the studio's {path} isn't JSON"))
}

/// The system's `tokens.css`, beside the manifest (or the file its `tokens` field names). Absent is
/// fine: the manifest alone carries the four colors.
async fn read_tokens(hub: &Hub, project: &str, manifest_path: &str, manifest: &Value) -> Result<Option<String>> {
    let folder = manifest_path.rsplit_once('/').map(|(folder, _)| folder).unwrap_or_default();
    let file = tokens_name(manifest);
    let path = if folder.is_empty() { file.to_owned() } else { format!("{folder}/{file}") };
    Ok(source::read_file_opt(hub, project, &path).await?.map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
}

/// The sheet a manifest names, or `tokens.css`. Both the older `tokens` field and 0.27's
/// `files.tokens` are read. A name that isn't one file in the same folder (a path, `.` or `..`) is
/// ignored, so a manifest can never point outside its own folder.
pub(crate) fn tokens_name(manifest: &Value) -> &str {
    manifest["tokens"]
        .as_str()
        .or_else(|| manifest["files"]["tokens"].as_str())
        .map(str::trim)
        .filter(|name| single_component(name))
        .unwrap_or("tokens.css")
}

/// Where a manifest came from, so its id, description and refusals name the right place.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Origin<'a> {
    /// A design system in the OpenDesign studio, by its studio id.
    Studio(&'a str),
    /// A design folder on this computer, by its canonical path.
    Folder(&'a Path),
}

impl Origin<'_> {
    /// The id the imported system gets. A studio id names its system, so importing again updates it;
    /// a folder's id hashes its path, so one folder name can exist in two places.
    fn id(&self, name: &str) -> String {
        match self {
            Self::Studio(id) => import_id(id, name),
            Self::Folder(path) => custom::folder_id(path),
        }
    }

    /// The subject of a one-sentence refusal.
    fn subject(&self) -> String {
        match self {
            Self::Studio(id) => format!("The studio's design system `{id}`"),
            Self::Folder(path) => format!("The design folder `{}`", path.display()),
        }
    }

    /// The description used when the manifest has none.
    fn description(&self) -> String {
        match self {
            Self::Studio(id) => format!("Imported from an OpenDesign studio system (`{id}`)."),
            Self::Folder(_) => "Imported from a design folder on this computer.".to_owned(),
        }
    }

    /// The brief line that says where it was imported from.
    fn brief_line(&self) -> &'static str {
        match self {
            Self::Studio(_) => "Imported from the OpenDesign studio.",
            Self::Folder(_) => "Imported from a design folder on this computer.",
        }
    }

    /// A folder may name only some swatch colors; the rest are the default system's. A studio system
    /// must name all four, so a build that forgot one is reported instead of silently restyled.
    fn fills_swatch(&self) -> bool {
        matches!(self, Self::Folder(_))
    }
}

/// Maps a design-system manifest and its sheet to the catalog's imported shape (`design::custom`).
pub(crate) fn parse(
    manifest: &Value,
    tokens: Option<&str>,
    origin: Origin<'_>,
    given_name: Option<&str>,
    source: &str,
) -> Result<Custom> {
    let name = given_name
        .and_then(clean_name)
        .or_else(|| manifest["name"].as_str().and_then(clean_name))
        .or_else(|| manifest["title"].as_str().and_then(clean_name))
        .with_context(|| format!("{} has no name; give it one and import it again.", origin.subject()))?;
    let background = swatch_color(
        manifest,
        tokens,
        &["background", "bg"],
        &["--color-background", "--background"],
        "background",
        &origin,
        origin.fills_swatch().then_some("#ffffff"),
    )?;
    let surface = swatch_color(
        manifest,
        tokens,
        &["surface", "card"],
        &["--color-surface", "--surface"],
        "surface",
        &origin,
        origin.fills_swatch().then_some(background.as_str()),
    )?;
    let text = swatch_color(
        manifest,
        tokens,
        &["text", "foreground", "fg"],
        &["--color-text", "--text"],
        "text",
        &origin,
        origin.fills_swatch().then_some("#141414"),
    )?;
    let accent = swatch_color(
        manifest,
        tokens,
        &["accent", "primary"],
        &["--color-accent", "--accent"],
        "accent",
        &origin,
        origin.fills_swatch().then_some("#000000"),
    )?;
    let id = origin.id(&name);
    let description =
        manifest["description"].as_str().and_then(clean_description).unwrap_or_else(|| origin.description());
    let brief = brief(manifest, &name, &id, &origin, &background, &surface, &text, &accent);
    Ok(Custom {
        id,
        name,
        description,
        swatch: custom::Swatch { background, surface, text, accent },
        brief,
        source_url: (!source.trim().is_empty()).then(|| source.to_owned()),
        overrides: overrides(manifest),
        dark: Patch::default(),
    })
}

/// A display name the picker can show: one line, no control characters, at most [`MAX_NAME`].
fn clean_name(raw: &str) -> Option<String> {
    let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let text: String = text.chars().filter(|ch| !ch.is_control()).collect();
    (!text.is_empty()).then(|| text.chars().take(MAX_NAME).collect())
}

/// A description the picker can show, in one line and at most [`MAX_DESCRIPTION`].
fn clean_description(raw: &str) -> Option<String> {
    let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let text: String = text.chars().filter(|ch| !ch.is_control()).collect();
    (!text.is_empty()).then(|| text.chars().take(MAX_DESCRIPTION).collect())
}

/// One of the four swatch colors: the manifest first, then the sheet, then the folder's default or
/// one sentence.
fn swatch_color(
    manifest: &Value,
    tokens: Option<&str>,
    names: &[&str],
    variables: &[&str],
    what: &str,
    origin: &Origin<'_>,
    fallback: Option<&str>,
) -> Result<String> {
    let Some(raw) = raw_color(manifest, tokens, names, variables) else {
        if let Some(fallback) = fallback {
            return Ok(fallback.to_owned());
        }
        bail!("{} has no {what} color; add one to its design files and import it again.", origin.subject());
    };
    normalize_color(&raw)
        .with_context(|| format!("{} has a {what} that isn't a color; fix it and import it again.", origin.subject()))
}

/// A color as the manifest spells it, else the sheet's variable.
fn raw_color(manifest: &Value, tokens: Option<&str>, names: &[&str], variables: &[&str]) -> Option<String> {
    let colors = manifest["colors"].as_object();
    for name in names {
        if let Some(value) = colors.and_then(|colors| colors.get(*name)).and_then(Value::as_str) {
            let value = value.trim();
            if !value.is_empty() {
                return Some(value.to_owned());
            }
        }
    }
    for variable in variables {
        if let Some(value) = tokens.and_then(|css| css_variable(css, variable)) {
            return Some(value);
        }
    }
    None
}

/// One `--name: value;` declaration, without its semicolon.
fn css_variable(css: &str, name: &str) -> Option<String> {
    for line in css.lines() {
        let Some(rest) = line.trim().strip_prefix(name) else { continue };
        let Some(rest) = rest.strip_prefix(':') else { continue };
        let value = rest.trim().trim_end_matches(';').trim();
        if !value.is_empty() {
            return Some(value.to_owned());
        }
    }
    None
}

/// Colors, type and shape the manifest carries beyond the swatch, as a merge over the default
/// system. Values that aren't what an override accepts are ignored (the swatch already shipped).
fn overrides(manifest: &Value) -> Patch {
    let mut patch = Patch::default();
    if let Some(colors) = manifest["colors"].as_object() {
        for (key, value) in colors {
            let Some(value) = usable(value) else { continue };
            let Some(color) = normalize_color(&value) else { continue };
            let token = if key.starts_with("color-") { key.clone() } else { format!("color-{}", kebab(key)) };
            if token.len() > 6 {
                patch.colors.insert(token, color);
            }
        }
    }
    let fonts = manifest["typography"].as_object().or_else(|| manifest["fonts"].as_object());
    if let Some(fonts) = fonts {
        for (key, value) in fonts {
            let Some(value) = usable(value) else { continue };
            let token = match key.as_str() {
                "heading" => "font-heading".to_owned(),
                "body" => "font-body".to_owned(),
                other if other.starts_with("font-") => other.to_owned(),
                other => format!("font-{}", kebab(other)),
            };
            if token.len() > 5 {
                patch.type_scale.insert(token, value);
            }
        }
    }
    if let Some(shape) = manifest["shape"].as_object() {
        for (key, value) in shape {
            let Some(value) = usable(value) else { continue };
            let token = if ["radius-", "shadow-", "border-"].iter().any(|prefix| key.starts_with(prefix)) {
                key.clone()
            } else if ["sm", "md", "lg", "xl", "full"].contains(&key.as_str()) {
                format!("radius-{key}")
            } else {
                continue;
            };
            patch.shape.insert(token, value);
        }
    }
    patch
}

/// A manifest string an override accepts: short, single-line, no control characters.
fn usable(value: &Value) -> Option<String> {
    let value = value.as_str()?.trim();
    (!value.is_empty() && value.len() <= MAX_VALUE && !value.chars().any(char::is_control)).then(|| value.to_owned())
}

/// The brief a bot follows: the swatch, the manifest's type and rules, and the usual constraints.
fn brief(
    manifest: &Value,
    name: &str,
    id: &str,
    origin: &Origin<'_>,
    background: &str,
    surface: &str,
    text: &str,
    accent: &str,
) -> String {
    let mut brief = format!(
        "Design system: {name} ({id}). Follow it for anything visual you make (HTML artifacts, slides, emails, image briefs) unless the user's own brand says otherwise.\n{}\nPalette: background {background}; surface {surface}; text {text}; accent {accent}.\n",
        origin.brief_line()
    );
    let font = |key: &str| manifest["typography"][key].as_str().or_else(|| manifest["fonts"][key].as_str());
    match (font("heading"), font("body")) {
        (Some(heading), Some(body)) => brief.push_str(&format!("Type: {heading} for headings; {body} for body.\n")),
        (Some(heading), None) => brief.push_str(&format!("Type: {heading} for headings.\n")),
        (None, Some(body)) => brief.push_str(&format!("Type: {body} for body.\n")),
        (None, None) => {}
    }
    let rules: Vec<String> =
        manifest["rules"].as_array().into_iter().flatten().filter_map(usable).take(MAX_RULES).collect();
    if rules.is_empty() {
        brief.push_str(
            "Rules: use this palette and type only; the accent marks actions and emphasis, never decoration; keep body text at 4.5:1 contrast or better; no invented colors, gradients or fonts.",
        );
    } else {
        brief.push_str(&format!("Rules: {}.", rules.join("; ")));
    }
    brief
}

/// The id the imported system gets: the studio's own id, namespaced, so importing again updates the
/// same system instead of piling up copies. A studio id that isn't a slug falls back to a fresh one.
fn import_id(studio_id: &str, name: &str) -> String {
    let slug = kebab(studio_id);
    let slug: String = slug.chars().take(32).collect();
    let slug = slug.trim_matches('-');
    if slug.is_empty() { custom::new_id(name) } else { format!("studio-{slug}") }
}

/// A token or id slug: lowercase letters and digits, single hyphens between words.
fn kebab(value: &str) -> String {
    let mut slug = String::new();
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_matches('-').to_owned()
}
