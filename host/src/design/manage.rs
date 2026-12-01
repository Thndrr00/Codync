//! Editing the design catalog: comparing two systems, merging overrides, and the version history
//! of an imported one. Also the small host checks a client asks for before saving: a workspace pin
//! and whether a font exists here.
//!
//! Everything here is host-owned. A client shows the diff or the swatches; it never computes a
//! token itself, and an older host without these methods simply answers an unknown method.

use super::custom::{self, Custom};
use super::tokens::{self, Patch, Resolved};
use super::workspace;
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &[
    "designSystemDiff",
    "mergeDesignSystem",
    "systemVersions",
    "restoreSystem",
    "workspaceDesignSystem",
    "fontAvailable",
];

pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    match method {
        "designSystemDiff" => diff(store, b),
        "mergeDesignSystem" => merge(store, b),
        "systemVersions" => versions(store, b),
        "restoreSystem" => restore(store, b),
        "workspaceDesignSystem" => workspace::call(store, b),
        "fontAvailable" => super::font::call(b),
        other => bail!("unknown design management method {other}"),
    }
}

/// `designSystemDiff {a, b}`: what `b` changes from `a`, token by token and rule by rule.
fn diff(store: &Store, b: &Value) -> Result<Value> {
    let a = arg(b, "a")?;
    let b_id = arg(b, "b")?;
    let (a_name, a_tokens) = super::resolved(store, a)?;
    let (b_name, b_tokens) = super::resolved(store, b_id)?;
    let colors = changes(&a_tokens.colors, &b_tokens.colors);
    let type_scale = changes(&a_tokens.type_scale, &b_tokens.type_scale);
    let shape = changes(&a_tokens.shape, &b_tokens.shape);
    let layout = changes(&a_tokens.layout, &b_tokens.layout);
    let mut differences = Map::new();
    differences.insert("colors".into(), Value::Array(colors.clone()));
    differences.insert("type".into(), Value::Array(type_scale.clone()));
    differences.insert("shape".into(), Value::Array(shape.clone()));
    differences.insert("layout".into(), Value::Array(layout.clone()));
    let rules = rule_diff(super::brief_of(store, a).as_deref(), super::brief_of(store, b_id).as_deref());
    let same = colors.is_empty()
        && type_scale.is_empty()
        && shape.is_empty()
        && layout.is_empty()
        && rules["same"].as_bool().unwrap_or(true)
        && a_tokens.scheme == b_tokens.scheme;
    Ok(json!({
        "a": {"id": a, "name": a_name, "theme": a_tokens.scheme},
        "b": {"id": b_id, "name": b_name, "theme": b_tokens.scheme},
        "differences": differences,
        "rules": rules,
        "same": same,
    }))
}

/// One group's changed tokens, `a`-first order then tokens only `b` carries.
fn changes(a: &[(String, String)], b: &[(String, String)]) -> Vec<Value> {
    let mut tokens: Vec<String> = a.iter().map(|(token, _)| token.clone()).collect();
    for (token, _) in b {
        if !tokens.contains(token) {
            tokens.push(token.clone());
        }
    }
    let mut changed = Vec::new();
    for token in tokens {
        let left = a.iter().find(|(name, _)| *name == token).map(|(_, value)| value.as_str());
        let right = b.iter().find(|(name, _)| *name == token).map(|(_, value)| value.as_str());
        if left != right {
            changed.push(json!({"token": token, "a": left, "b": right}));
        }
    }
    changed
}

/// The brief's lines that only one system teaches.
fn rule_diff(a: Option<&str>, b: Option<&str>) -> Value {
    let lines = |text: Option<&str>| -> Vec<String> {
        text.unwrap_or_default().lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned).collect()
    };
    let a = lines(a);
    let b = lines(b);
    let only_a: Vec<&String> = a.iter().filter(|line| !b.contains(*line)).collect();
    let only_b: Vec<&String> = b.iter().filter(|line| !a.contains(*line)).collect();
    json!({
        "same": only_a.is_empty() && only_b.is_empty(),
        "onlyA": only_a,
        "onlyB": only_b,
    })
}

/// `mergeDesignSystem {id, base, overrides}`: colors, type and shape merged over `base`, saved as
/// the imported system `id` (created when it doesn't exist yet). A `dark` group sets the palette
/// `designTokens {theme: "dark"}` answers.
fn merge(store: &Store, b: &Value) -> Result<Value> {
    let id = arg(b, "id")?;
    ensure!(
        id.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'),
        "a design system id uses letters, digits, hyphens and underscores"
    );
    ensure!(id.len() <= 64, "a design system id must be at most 64 characters");
    if super::is_known(id) {
        bail!("{id} is a built-in design system; merge into an imported id instead");
    }
    if super::kits::is_kit(store, id) {
        bail!("{id} is a brand kit; edit it in the brand kit workspace");
    }
    let base_id = arg(b, "base")?;
    let (base_name, base_tokens) = super::resolved(store, base_id)?;
    let overrides = b["overrides"].as_object().context("`overrides` must be an object")?;
    let mut body = overrides.clone();
    let dark_value = body.remove("dark");
    let patch = parse_patch(&Value::Object(body), false)?;
    let dark = match dark_value {
        None | Some(Value::Null) => Patch::default(),
        Some(value) => parse_patch(&value, true)?,
    };
    ensure!(!patch.is_empty() || !dark.is_empty(), "`overrides` changes nothing");
    let mut resolved = base_tokens.clone();
    resolved.apply(&patch);
    let existing = custom::get(store, id);
    let name = existing.as_ref().map_or_else(
        || {
            let mut name = format!("{base_name} Custom");
            if name.chars().count() > 60 {
                name = name.chars().take(60).collect();
            }
            name
        },
        |system| system.name.clone(),
    );
    let description = if patch.len() + dark.len() == 0 {
        format!("Merged from {base_name} ({base_id}).")
    } else {
        format!("Merged from {base_name} ({base_id}) with {} override(s).", patch.len() + dark.len())
    };
    let base_brief = super::brief_of(store, base_id);
    let brief = build_brief(Brief {
        name: name.as_str(),
        id,
        base_name: base_name.as_str(),
        base_id,
        resolved: &resolved,
        overrides: patch.len(),
        dark: dark.len(),
        base: base_brief.as_deref(),
    });
    let system = Custom {
        id: id.to_owned(),
        name,
        description,
        swatch: resolved.swatch(),
        brief,
        source_url: existing.as_ref().and_then(|system| system.source_url.clone()),
        overrides: patch,
        dark,
    };
    custom::save(store, &system)?;
    let saved = custom::get(store, id).context("the merged system didn't save")?;
    let swatch = saved.swatch.clone();
    let overrides = saved.overrides.clone();
    let dark = saved.dark.clone();
    Ok(json!({
        "system": saved,
        "swatch": swatch,
        "overrides": overrides,
        "dark": dark,
        "versions": custom::versions(store, id).len(),
    }))
}

/// A parsed `overrides` object, refusing anything outside colors, type and shape. A `dark` group
/// is parsed by the same function; then only colors get through.
pub(super) fn parse_patch(value: &Value, dark: bool) -> Result<Patch> {
    let groups = value.as_object().context("overrides must be an object")?;
    let mut patch = Patch::default();
    for (group, entries) in groups {
        let entries = entries.as_object().with_context(|| format!("`{group}` must be an object"))?;
        for (token, value) in entries {
            let value = value.as_str().map(str::trim).with_context(|| format!("`{token}` must be a string"))?;
            ensure!(!value.is_empty(), "`{token}` can't be empty");
            ensure!(value.len() <= 160, "`{token}` must be at most 160 characters");
            ensure!(!value.chars().any(char::is_control), "`{token}` can't contain control characters");
            match group.as_str() {
                "colors" => {
                    ensure!(token.starts_with("color-"), "a color override starts with `color-`: {token}");
                    let color = tokens::normalize_color(value)
                        .with_context(|| format!("`{token}` must be a hex or rgb() color"))?;
                    patch.colors.insert(token.clone(), color);
                }
                "type" | "typeScale" => {
                    ensure!(!dark, "dark overrides change colors only");
                    ensure!(
                        ["font-", "text-", "weight-", "tracking-"].iter().any(|prefix| token.starts_with(prefix)),
                        "a type override starts with font-, text-, weight- or tracking-: {token}"
                    );
                    patch.type_scale.insert(token.clone(), value.to_owned());
                }
                "shape" => {
                    ensure!(!dark, "dark overrides change colors only");
                    ensure!(
                        ["radius-", "shadow-", "border-"].iter().any(|prefix| token.starts_with(prefix)),
                        "a shape override starts with radius-, shadow- or border-: {token}"
                    );
                    patch.shape.insert(token.clone(), value.to_owned());
                }
                other => bail!("overrides may change colors, type and shape only, not {other}"),
            }
        }
    }
    Ok(patch)
}

/// The brief a merged system teaches: the values it resolved, and the base's rules.
struct Brief<'a> {
    name: &'a str,
    id: &'a str,
    base_name: &'a str,
    base_id: &'a str,
    resolved: &'a Resolved,
    overrides: usize,
    dark: usize,
    base: Option<&'a str>,
}

fn build_brief(input: Brief<'_>) -> String {
    let resolved = input.resolved;
    let color = |token: &str, fallback: &str| resolved.color(token).unwrap_or(fallback).to_owned();
    let font = |token: &str, fallback: &str| {
        resolved
            .type_scale
            .iter()
            .find(|(name, _)| name.as_str() == token)
            .map_or(fallback, |(_, value)| value.as_str())
            .to_owned()
    };
    let name = input.name;
    let id = input.id;
    let base_name = input.base_name;
    let base_id = input.base_id;
    let mut brief = format!(
        "Design system: {name} ({id}). Follow it for anything visual you make (HTML artifacts, slides, emails, image briefs) unless the user's own brand says otherwise.\n\
Based on {base_name} ({base_id}) with {} override(s){}.\n",
        input.overrides,
        if input.dark == 0 { String::new() } else { format!(" and {} dark override(s)", input.dark) }
    );
    brief.push_str(&format!(
        "Palette: background {}; surface {}; text {}; secondary {}; border {}; accent {}; on accent {}.\n",
        color("color-background", "#ffffff"),
        color("color-surface", "#f4f4f4"),
        color("color-text", "#141414"),
        color("color-text-secondary", "#6b6b6b"),
        color("color-border", "#e6e6e6"),
        color("color-accent", "#000000"),
        color("color-on-accent", "#ffffff"),
    ));
    brief.push_str(&format!(
        "Type: heading {}; body {}; body {}/{}; headings {} with tracking {}.\n",
        font("font-heading", "ui-sans-serif, sans-serif"),
        font("font-body", "ui-sans-serif, sans-serif"),
        font("text-body-size", "15px"),
        font("text-body-leading", "1.55"),
        font("weight-heading", "600"),
        font("tracking-heading", "-0.02em"),
    ));
    brief.push_str(&format!("Shape: {}.\n", pair_line(&resolved.shape, "radius-sm", "6px")));
    brief.push_str(&format!("Layout: {}.\n", pair_line(&resolved.layout, "space-base", "8px")));
    let rules = input
        .base
        .and_then(|brief| brief.lines().find(|line| line.starts_with("Rules:")))
        .unwrap_or(
            "Rules: use this palette and type only; the accent marks actions and emphasis, never decoration; keep body text at 4.5:1 contrast or better.",
        );
    brief.push_str(rules);
    if brief.len() > super::MAX_BRIEF {
        let mut end = super::MAX_BRIEF;
        while !brief.is_char_boundary(end) {
            end -= 1;
        }
        brief.truncate(end);
    }
    brief
}

/// A group as `token value; token value`, at most eight values.
fn pair_line(group: &[(String, String)], fallback: &str, value: &str) -> String {
    if group.is_empty() {
        return format!("{fallback} {value}");
    }
    group.iter().take(8).map(|(token, value)| format!("{token} {value}")).collect::<Vec<_>>().join("; ")
}

/// `systemVersions {id}`: the saved states of an imported system, newest first.
fn versions(store: &Store, b: &Value) -> Result<Value> {
    let id = arg(b, "id")?;
    let system = custom::get(store, id).with_context(|| format!("unknown imported design system {id}"))?;
    let history = custom::versions(store, id);
    Ok(json!({
        "id": id,
        "name": system.name.clone(),
        "versions": history,
        "current": {
            "name": system.name,
            "description": system.description,
            "swatch": system.swatch,
            "overrides": system.overrides,
            "dark": system.dark,
        },
        "cap": custom::MAX_VERSIONS,
    }))
}

/// `restoreSystem {id, at}`: puts a saved state back. The state it replaces stays in the history,
/// so a restore is itself undoable.
fn restore(store: &Store, b: &Value) -> Result<Value> {
    let id = arg(b, "id")?;
    if super::is_known(id) {
        bail!("{id} is a built-in design system; it keeps no versions");
    }
    if super::kits::is_kit(store, id) {
        bail!("{id} is a brand kit; edit it in the brand kit workspace");
    }
    let at = match b.get("at") {
        Some(Value::Number(number)) => number.as_i64().context("`at` must be an epoch millisecond")?,
        Some(Value::String(text)) => text.trim().parse::<i64>().context("`at` must be an epoch millisecond")?,
        _ => bail!("`at` is required: a version from systemVersions"),
    };
    let restored = custom::restore(store, id, at)?;
    Ok(json!({
        "system": restored,
        "restoredFrom": at,
        "versions": custom::versions(store, id).len(),
    }))
}

fn arg<'a>(b: &'a Value, key: &str) -> Result<&'a str> {
    b[key].as_str().map(str::trim).filter(|id| !id.is_empty()).with_context(|| format!("`{key}` is required"))
}
