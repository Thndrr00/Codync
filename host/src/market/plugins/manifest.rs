//! The `open-design.json` manifest: what a plugin is, what it may do and the files it declares.
//!
//! `OpenDesign`'s manifest is the portable unit: `specVersion`, `name`, `version`, `od.kind`,
//! `od.mode`, `od.capabilities`, `od.inputs` and, for a skill payload, `compat.agentSkills`.
//! Codync accepts it as its own plugin format, with two rules: an id never names a path (so a
//! plugin can't choose where it lands) and every declared file has to exist inside the plugin
//! folder. Nothing here executes anything: a plugin is read, never run.

use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::path::{Component, Path};

/// The manifest every plugin folder has.
pub const FILE: &str = "open-design.json";
/// Largest manifest read.
pub const MAX_MANIFEST: u64 = 64 * 1024;
/// Largest `SKILL.md` a plugin may bring.
pub const MAX_SKILL_FILE: u64 = 1024 * 1024;
/// The only capabilities this host understands. A plugin asking for more is refused, never
/// silently granted less.
pub const CAPABILITIES: &[&str] = &["prompt:inject"];
/// Inputs a scenario may declare (they are shown, not answered yet).
pub const MAX_INPUTS: usize = 24;
/// Skill folders one plugin may bring.
pub const MAX_SKILLS: usize = 12;

/// What a plugin is: an instruction folder, a bot recipe, a prompt fragment or a recipe of bots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Skill,
    Scenario,
    Atom,
    Bundle,
}

impl Kind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Skill => "skill",
            Self::Scenario => "scenario",
            Self::Atom => "atom",
            Self::Bundle => "bundle",
        }
    }
}

impl<'de> Deserialize<'de> for Kind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        match raw.as_str() {
            "skill" => Ok(Self::Skill),
            "scenario" => Ok(Self::Scenario),
            "atom" => Ok(Self::Atom),
            "bundle" => Ok(Self::Bundle),
            other => {
                Err(serde::de::Error::custom(format!("od.kind must be skill, scenario, atom or bundle, not {other}")))
            }
        }
    }
}

/// An input the plugin asks the user for (kept for the client that renders it; nothing uses it yet).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    /// `id` or `name` in the manifest; either names it.
    #[serde(default, alias = "name", alias = "key")]
    pub id: String,
    #[serde(default, alias = "title")]
    pub label: String,
    #[serde(default)]
    pub description: String,
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub default: Option<Value>,
}

/// The `od` block: everything a plugin says about the payload it is.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenDesign {
    pub kind: Kind,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub inputs: Vec<Input>,
    /// A scenario's instructions, relative to the plugin folder.
    #[serde(default)]
    pub instructions: Option<String>,
    /// A scenario's routines (JSON), relative to the plugin folder.
    #[serde(default)]
    pub routines: Option<String>,
    /// A bundle's bots (JSON), relative to the plugin folder.
    #[serde(default)]
    pub team: Option<String>,
    /// The id of a design system this host ships (`design::catalog`).
    #[serde(default)]
    pub design_system: Option<String>,
}

/// What other tools need from a plugin; only `agentSkills` exists so far.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Compat {
    #[serde(default)]
    pub agent_skills: Vec<AgentSkill>,
}

/// One skill folder a plugin brings, relative to the plugin folder.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSkill {
    pub path: String,
}

/// A plugin's manifest.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub spec_version: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    pub od: OpenDesign,
    #[serde(default)]
    pub compat: Compat,
}

/// Something wrong with a plugin: the manifest field or the file it is about, and what to fix.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    /// A manifest field (`od.routines`) or a plugin-relative path (`skill/SKILL.md`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub message: String,
}

impl Issue {
    pub fn new(message: impl Into<String>) -> Self {
        Self { path: None, message: message.into() }
    }

    pub fn at(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self { path: Some(path.into()), message: message.into() }
    }
}

/// What [`inspect`] found in a folder.
pub struct Inspection {
    pub manifest: Option<Manifest>,
    pub issues: Vec<Issue>,
}

impl Inspection {
    pub fn ok(&self) -> bool {
        self.manifest.is_some() && self.issues.is_empty()
    }

    /// The issues as one sentence for an error.
    pub fn message(&self) -> String {
        let mut lines: Vec<String> = self
            .issues
            .iter()
            .take(6)
            .map(|issue| match &issue.path {
                Some(path) => format!("{path}: {}", issue.message),
                None => issue.message.clone(),
            })
            .collect();
        if self.issues.len() > lines.len() {
            lines.push(format!("and {} more", self.issues.len() - lines.len()));
        }
        if lines.is_empty() { "not a plugin folder".into() } else { lines.join("; ") }
    }
}

/// Reads `open-design.json` text into a manifest, refusing JSON that isn't one.
pub fn parse(text: &str) -> Result<Manifest> {
    let value: Value = serde_json::from_str(text).context("open-design.json isn't valid JSON")?;
    ensure!(
        value.get("od").is_some_and(Value::is_object),
        "od.kind is required: open-design.json needs an `od` object with a `kind`"
    );
    serde_json::from_value(value).context("reading open-design.json")
}

/// Reads and checks a plugin folder: the manifest and every file it declares.
pub fn load(dir: &Path) -> Result<Manifest> {
    let inspection = inspect(dir);
    let message = inspection.message();
    if inspection.ok()
        && let Some(manifest) = inspection.manifest
    {
        return Ok(manifest);
    }
    Err(anyhow!("{message}"))
}

/// Every check a folder can fail, gathered instead of stopping at the first (`pluginValidate`).
pub fn inspect(dir: &Path) -> Inspection {
    let mut issues = Vec::new();
    let text = match read(&dir.join(FILE)) {
        Ok(text) => text,
        Err(e) => {
            issues.push(Issue::new(format!("{e:#}")));
            return Inspection { manifest: None, issues };
        }
    };
    let manifest = match parse(&text) {
        Ok(manifest) => manifest,
        Err(e) => {
            issues.push(Issue::new(format!("{e:#}")));
            return Inspection { manifest: None, issues };
        }
    };
    issues.extend(semantic_issues(&manifest));
    issues.extend(file_issues(dir, &manifest));
    Inspection { manifest: Some(manifest), issues }
}

/// Reads at most [`MAX_MANIFEST`] bytes.
fn read(path: &Path) -> Result<String> {
    let meta = std::fs::metadata(path).with_context(|| format!("{} is missing", path.display()))?;
    ensure!(meta.is_file(), "{} isn't a file", path.display());
    ensure!(meta.len() <= MAX_MANIFEST, "{} is larger than 64 KB", path.display());
    std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

/// The problems that need only the manifest: ids, versions, capabilities, paths and the shape each
/// kind needs.
pub fn semantic_issues(manifest: &Manifest) -> Vec<Issue> {
    let mut issues = Vec::new();
    if !spec_version(&manifest.spec_version) {
        issues.push(Issue::at("specVersion", "must look like 1.0"));
    }
    if !is_id(&manifest.name) {
        issues.push(Issue::at(
            "name",
            format!("{} must be a lowercase id of letters, digits, '.' or '-', like od-logo", manifest.name),
        ));
    }
    if let Err(e) = semver::Version::parse(&manifest.version) {
        issues.push(Issue::at("version", format!("must be a semantic version like 1.2.0 ({e})")));
    }
    for capability in &manifest.od.capabilities {
        if !CAPABILITIES.contains(&capability.as_str()) {
            issues
                .push(Issue::at("od.capabilities", format!("this host only supports prompt:inject, not {capability}")));
        }
    }
    if manifest.od.inputs.len() > MAX_INPUTS {
        issues.push(Issue::at("od.inputs", format!("a plugin asks for at most {MAX_INPUTS} inputs")));
    }
    let mut seen: Vec<&str> = Vec::new();
    for input in &manifest.od.inputs {
        if !is_id(&input.id) {
            issues.push(Issue::at("od.inputs", format!("{} must be a lowercase id", input.id)));
        }
        if seen.contains(&input.id.as_str()) {
            issues.push(Issue::at("od.inputs", format!("{} is declared twice", input.id)));
        }
        seen.push(&input.id);
    }
    for (at, path) in declared_paths(manifest) {
        if let Err(e) = check_path(path) {
            issues.push(Issue::at(at, format!("{e:#}")));
        }
    }
    if manifest.compat.agent_skills.len() > MAX_SKILLS {
        issues.push(Issue::at("compat.agentSkills", format!("a plugin brings at most {MAX_SKILLS} skills")));
    }
    if let Some(id) = manifest.od.design_system.as_deref()
        && !crate::design::is_known(id)
    {
        issues.push(Issue::at("od.designSystem", format!("this host has no design system {id}")));
    }
    issues.extend(kind_issues(manifest));
    issues
}

/// What each kind needs to be installable: a skill brings a folder, a scenario its instructions, a
/// bundle its team. An atom is prompt text only.
fn kind_issues(manifest: &Manifest) -> Vec<Issue> {
    match manifest.od.kind {
        Kind::Skill if manifest.compat.agent_skills.is_empty() => {
            vec![Issue::at("compat.agentSkills", "a skill plugin names at least one folder")]
        }
        Kind::Scenario if manifest.od.instructions.is_none() => {
            vec![Issue::at("od.instructions", "a scenario names the file with its instructions")]
        }
        Kind::Bundle if manifest.od.team.is_none() => {
            vec![Issue::at("od.team", "a bundle names the file with its bots")]
        }
        _ => Vec::new(),
    }
}

/// Every path the manifest declares, with the field naming it.
fn declared_paths(manifest: &Manifest) -> Vec<(String, &str)> {
    let mut paths = Vec::new();
    if let Some(path) = manifest.od.instructions.as_deref() {
        paths.push(("od.instructions".to_owned(), path));
    }
    if let Some(path) = manifest.od.routines.as_deref() {
        paths.push(("od.routines".to_owned(), path));
    }
    if let Some(path) = manifest.od.team.as_deref() {
        paths.push(("od.team".to_owned(), path));
    }
    for (index, skill) in manifest.compat.agent_skills.iter().enumerate() {
        paths.push((format!("compat.agentSkills[{index}].path"), skill.path.as_str()));
    }
    paths
}

/// Whether `path` can name something inside a plugin folder: relative, shallow enough to read, and
/// never `..`, a drive, a leading slash or a hidden entry.
pub fn check_path(path: &str) -> Result<()> {
    ensure!(!path.trim().is_empty(), "a path can't be empty");
    ensure!(path.len() <= 200, "a path can be at most 200 characters");
    ensure!(!path.chars().any(char::is_control), "a path can't hold control characters");
    ensure!(!path.contains(':') && !path.starts_with(['/', '\\']), "{path} must be relative to the plugin folder");
    let parts: Vec<&str> = path.split(['/', '\\']).collect();
    ensure!(parts.len() <= 6, "{path} is deeper than a plugin folder allows");
    for part in parts {
        ensure!(!part.is_empty() && !part.starts_with('.') && part != "~", "{path} can't leave the plugin folder");
    }
    ensure!(
        Path::new(path).components().all(|c| matches!(c, Component::Normal(_))),
        "{path} can't leave the plugin folder"
    );
    Ok(())
}

/// `relative` resolved under `dir`, refusing anything that lands outside it (a link included).
pub fn inside(dir: &Path, relative: &str) -> Result<std::path::PathBuf> {
    check_path(relative)?;
    let base = dir.canonicalize().with_context(|| format!("reading {}", dir.display()))?;
    let target = base.join(relative);
    let target = target.canonicalize().with_context(|| format!("{relative} is missing"))?;
    ensure!(target.starts_with(&base), "{relative} is outside the plugin folder");
    Ok(target)
}

/// Lowercase letters, digits, `.`, `-` and `_`; starts and ends with a letter or digit; never a path.
pub fn is_id(id: &str) -> bool {
    let alnum = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    !id.is_empty()
        && id.len() <= 64
        && id.starts_with(alnum)
        && id.ends_with(alnum)
        && id.chars().all(|c| alnum(c) || matches!(c, '-' | '_' | '.'))
        && !id.contains("..")
}

/// `1.0`, `0.13` or `2`: what `OpenDesign` means by `specVersion`.
fn spec_version(value: &str) -> bool {
    let valid = |part: &str| !part.is_empty() && part.len() <= 3 && part.bytes().all(|b| b.is_ascii_digit());
    let mut parts = value.trim().split('.');
    parts.next().is_some_and(valid) && parts.next().is_none_or(valid) && parts.next().is_none()
}

/// What a folder says about itself: the manifest fields a listing shows, with the defaults filled in.
pub fn public(manifest: &Manifest) -> Value {
    let capabilities: Vec<String> = if manifest.od.capabilities.is_empty() {
        CAPABILITIES.iter().map(|c| (*c).to_owned()).collect()
    } else {
        manifest.od.capabilities.clone()
    };
    serde_json::json!({
        "specVersion": manifest.spec_version,
        "name": manifest.name,
        "version": manifest.version,
        "title": manifest.title.clone().unwrap_or_else(|| manifest.name.clone()),
        "description": manifest.description.clone().unwrap_or_default(),
        "kind": manifest.od.kind.as_str(),
        "mode": manifest.od.mode,
        "capabilities": capabilities,
        "inputs": manifest.od.inputs,
        "designSystem": manifest.od.design_system,
    })
}

/// The manifest's title, or its name when it names none.
pub fn title(manifest: &Manifest) -> String {
    manifest.title.clone().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| manifest.name.clone())
}

/// The files the manifest declares, with the field naming each.
fn declared_files(manifest: &Manifest) -> Vec<(String, &str)> {
    let mut files = Vec::new();
    if let Some(path) = manifest.od.instructions.as_deref() {
        files.push(("od.instructions".to_owned(), path));
    }
    if let Some(path) = manifest.od.routines.as_deref() {
        files.push(("od.routines".to_owned(), path));
    }
    if let Some(path) = manifest.od.team.as_deref() {
        files.push(("od.team".to_owned(), path));
    }
    files
}

/// Every declared file and skill folder, checked to exist inside `dir`.
fn file_issues(dir: &Path, manifest: &Manifest) -> Vec<Issue> {
    let mut issues = Vec::new();
    for (at, path) in declared_files(manifest) {
        match inside(dir, path) {
            Ok(target) if !target.is_file() => {
                issues.push(Issue::at(at, format!("{path} isn't a file")));
            }
            Ok(_) => {}
            Err(e) => issues.push(Issue::at(at, format!("{e:#}"))),
        }
    }
    for (index, skill) in manifest.compat.agent_skills.iter().enumerate() {
        let at = format!("compat.agentSkills[{index}].path");
        match inside(dir, &skill.path) {
            Ok(target) if !target.is_dir() => issues.push(Issue::at(at, format!("{} isn't a folder", skill.path))),
            Ok(target) => {
                let md = target.join("SKILL.md");
                match std::fs::metadata(&md) {
                    Ok(meta) if !meta.is_file() => issues.push(Issue::at(at, "SKILL.md isn't a file")),
                    Ok(meta) if meta.len() > MAX_SKILL_FILE => {
                        issues.push(Issue::at(at, "SKILL.md is larger than 1 MB"));
                    }
                    Ok(_) => {}
                    Err(_) => issues.push(Issue::at(at, format!("{} has no SKILL.md", skill.path))),
                }
            }
            Err(e) => issues.push(Issue::at(at, format!("{e:#}"))),
        }
    }
    issues
}

#[cfg(test)]
#[path = "manifest_tests.rs"]
mod tests;
