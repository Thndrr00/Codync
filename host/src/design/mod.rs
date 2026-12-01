//! Design systems and render templates: the brand contract and the shapes a bot follows when it
//! makes anything visual (HTML artifacts, slides, emails, image briefs).
//!
//! The host owns both catalogs and resolves the system a bot picked into a compact brief
//! added to its profile (`chat::context::render`), so every client shows the same
//! choices and the agent needs no client to know about design. A bot without one is
//! told nothing extra; an unknown id is refused when the bot is saved and ignored when
//! an older host reads a newer bot. Templates are offered by id only: they change what a
//! client starts from, never what a saved bot means.
//!
//! Besides Codync's built-ins, `design::custom` holds systems imported from a public site
//! (`design::brand`) or merged from a base with overrides (`design::manage`); `designSystems` lists
//! them after the built-ins and a bot may name one. `design::workspace` resolves a bot's own choice,
//! then its group's pin, then its folder's pin, for bots that name none. `design::directions` are the
//! five named looks a bot offers
//! when the user hasn't picked one. `design::package` unpacks a local design package into a bot's
//! workspace (`importDesignPackage`). `design::prompts` is the attribution-free image prompt catalog
//! (`designPrompts`). `design::projects` shares a workspace folder with the account's team on this
//! computer (`designProjectsShared`, `shareDesignProject`), and tells a member bot to read it.
//! `design::library` covers what happens after a publish: a handoff pull request, visual baselines
//! (one artifact, or every artifact of a bot at once), token drift and brand lint, retention, and a
//! Library backup. Its `audit` submodule merges axe-core's reported violations with that lint and
//! keeps the page metrics the viewer measured, with their deltas (`artifactAudit`,
//! `artifactMetrics`).
//! `design::handoff` writes the handoff deliverables themselves: a Storybook, a Figma/Penpot
//! export and the checklist a handoff must pass.
//! `design::activity` keeps those projects' recent history (`designActivity`), and `design::review` makes a
//! local, account-free review link for one artifact (`reviewerLink`). `design::contrast` measures
//! the palette and proposes a fix (`contrastFix`); `design::font` checks this computer's fonts, and
//! `design::assets` previews a site's marks and writes a brand kit. `design::kits` is the brand kit
//! workspace itself: logos, fonts, colors and rules in one place, with `tokens.css` and `DESIGN.md`
//! generated from it and the kit applied to bots through the ordinary design system.
//! `design::insights` adds up the
//! artifacts and counters (`designInsights`), and `design::charts` and `design::icons` are the static
//! catalogs a bot starts a chart or an icon from (`chartPresets`, `iconCatalog`). `design::outline` reads
//! a published artifact's headings, landmarks and images for screen-reader inspection (`pageOutline`),
//! and `design::links` probes its links under the egress policy (`checkLinks`). `design::compare` turns
//! one brief into a ready prompt for each of two systems (`compareSystems`), to send both and compare.
//! `design::integrations` reads a GitHub issue, a Linear ticket or a Notion page as a design brief
//! (`designFromIssue`, `designFromLinear`, `notionImport`), appends a finished design to a Notion page
//! (`notionExport`), lists a Figma file's comments (`figmaComments`), and keeps those keys in the vault
//! (`integrationKeys`, `setIntegrationKey`). `design::capabilities` reports what the running studio
//! can answer (`studioCapabilities`), `design::manifests` imports one of its design systems
//! (`importStudioSystem`, from a project or the studio's own library), and `design::folder` imports
//! a folder on this computer (`importDesignFolder`). `design::source` reads its projects, their
//! files and their version history. `design::briefs` turns a brief into a weekly routine and hands a bot this
//! computer's numbers as a weekly digest (`createBriefRoutine`, `weeklyDigest`), and
//! `design::snippets` is the static catalog of reusable HTML fragments a bot starts a section from
//! (`snippets`).
//! `design::spec` reads a published artifact as a component spec and `exportSpec` writes it for a
//! target (`artifactSpec`, `exportSpec`); `design::ui` is the `OpenUI` view of the same page (`uiSpec`,
//! `publishUiSpec`); `design::webhooks` calls one HTTPS endpoint as artifacts are published, approved,
//! commented on and exported (`designWebhooks`, `setDesignWebhook`).

use crate::store::{BotConfig, Store};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use tokens::Theme;

pub mod activity;
pub mod assets;
pub mod brand;
pub mod briefs;
pub mod capabilities;
pub mod catalog;
pub mod charts;
pub mod compare;
pub mod contrast;
pub mod custom;
pub mod directions;
pub mod folder;
pub mod font;
pub mod handoff;
pub mod html;
pub mod icons;
pub mod insights;
pub mod integrations;
pub mod kits;
pub mod kits_document;
pub mod library;
pub mod links;
pub mod lint;
pub mod manage;
pub mod manifests;
pub mod outline;
pub mod package;
pub mod projects;
pub mod prompts;
pub mod references;
pub mod review;
pub mod snippets;
pub mod source;
pub mod spec;
pub mod studio;
pub mod studio_browser;
pub mod templates;
pub mod tokens;
pub mod tokens_formats;
pub mod ui;
pub mod webhooks;
pub mod workspace;
pub use catalog::{SYSTEMS, System, get, is_known};
pub use templates::{TEMPLATES, THEMES};

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &[
    "designSystems",
    "designTemplates",
    "designDirections",
    "designTokens",
    "designPrompts",
    "designInsights",
    "snippets",
    "pageOutline",
    "compareSystems",
    "chartPresets",
    "iconCatalog",
    "contrastFix",
    "designSystemDiff",
    "mergeDesignSystem",
    "systemVersions",
    "restoreSystem",
    "workspaceDesignSystem",
    "fontAvailable",
];

/// A brief longer than this is a sign of a wrong file, not a design system.
pub const MAX_BRIEF: usize = 8 * 1024;

/// What the agent is told about design for this bot: its system's brief plus, when it named one, the
/// `OpenDesign` project its visual work reads, the shared design projects it belongs to, and the files the
/// user marked as references. `None` when it has none of them.
pub fn bot_brief(store: &Store, cfg: &BotConfig) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some((id, source)) = workspace::resolve(store, cfg) {
        if let Some(system) = get(&id) {
            parts.push(system.brief.to_owned());
        } else if let Some(imported) = custom::get(store, &id) {
            parts.push(imported.brief);
        }
        if let Ok((_, resolved)) = resolved(store, &id) {
            parts.extend(font::brief_lines(&resolved, 2));
            if source != workspace::Source::Bot
                && let Some(note) = workspace::note(store, cfg, &id)
            {
                parts.push(note);
            }
        }
    }
    if let Some(project) = project_line(cfg) {
        parts.push(project);
    }
    if let Some(shared) = projects::line(store, &cfg.id) {
        parts.push(shared);
    }
    if let Some(references) = references::line(store, &cfg.id) {
        parts.push(references);
    }
    (!parts.is_empty()).then(|| parts.join("\n"))
}

/// The one line a bot with an `OpenDesign` project is told (`design::source`), empty for one without.
fn project_line(cfg: &BotConfig) -> Option<String> {
    let id = cfg.design_project.as_deref()?.trim();
    (!id.is_empty()).then(|| {
        format!(
            "OpenDesign project: {id}. Before making anything visual, read its DESIGN.md, tokens.css and components with read_design_file."
        )
    })
}

/// Refuses an id this host doesn't have. Called for every bot save (`hub::validate`).
pub fn validate(store: &Store, cfg: &BotConfig) -> Result<()> {
    let Some(id) = cfg.design_system.as_deref() else { return Ok(()) };
    if id.trim().is_empty() {
        bail!("design system must be one of the available ids, or null for none");
    }
    if !is_known(id) && custom::get(store, id).is_none() {
        bail!("unknown design system {id}");
    }
    Ok(())
}

/// Refuses an `OpenDesign` project id a bot couldn't have picked from the local catalog. Empty means none.
pub fn validate_project(cfg: &BotConfig) -> Result<()> {
    let Some(id) = cfg.design_project.as_deref().map(str::trim) else { return Ok(()) };
    if id.is_empty() {
        return Ok(());
    }
    if id.len() >= 128 {
        bail!("the OpenDesign project id must be under 128 characters");
    }
    if id.chars().any(char::is_control) {
        bail!("the OpenDesign project id can't contain control characters");
    }
    Ok(())
}

/// The name of a built-in or imported system, when this host has it.
pub fn name_of(store: &Store, id: &str) -> Option<String> {
    if let Some(system) = get(id) {
        return Some(system.name.to_owned());
    }
    custom::get(store, id).map(|system| system.name)
}

/// The brief a system teaches, whichever kind it is.
pub fn brief_of(store: &Store, id: &str) -> Option<String> {
    if let Some(system) = get(id) {
        return Some(system.brief.to_owned());
    }
    custom::get(store, id).map(|system| system.brief)
}

/// A system's tokens with every group owned, for a diff, a sheet or a theme.
pub fn resolved(store: &Store, id: &str) -> Result<(String, tokens::Resolved)> {
    if let Some(system) = get(id) {
        return Ok((system.name.to_owned(), tokens::Resolved::of(system)));
    }
    if let Some(imported) = custom::get(store, id) {
        let base = SYSTEMS.first().context("this host has no default design system")?;
        return Ok((imported.name.clone(), tokens::Resolved::of_imported(&imported, base)));
    }
    bail!("unknown design system {id}")
}

/// The id a bot follows once resolution is applied: its own system, then its group's pin, then its
/// workspace's pin.
pub fn effective_system(store: &Store, cfg: &BotConfig) -> Option<String> {
    workspace::resolve(store, cfg).map(|(id, _)| id)
}

/// The CSS `id` names as `tokens.css`: a built-in system's own values, or an imported brand's swatch over the
/// default system's type, shape and layout. `Ok((name, css))`, refused for an id this host doesn't have.
pub fn tokens_css(store: &Store, id: &str) -> Result<(String, String)> {
    let (name, resolved_tokens) = resolved(store, id)?;
    let css = tokens::css_resolved(&name, id, &resolved_tokens);
    Ok((name, css))
}

/// `designSystems`: the catalog every client renders, from the host, built-ins first and then the
/// systems imported from a site or merged. Each entry names its `theme` and carries its `contrast`
/// report, with a `fixed` color on a pair that misses AA. `designTemplates`: the render templates a
/// bot can start from and the deck themes their ids name. `designDirections`: the five named looks a
/// bot offers. `designTokens`: a system's CSS (`tokens.css`), Style Dictionary JSON, a
/// `tailwind.config.js`, Swift `DesignTokens.swift`, Kotlin `DesignTokens.kt` or Figma variables JSON,
/// in the system's own theme or the one asked for; the default system when `systemId` is left out.
/// `designPrompts`: the image prompt catalog and the categories a client filters it by. The rest is
/// `design::manage`, `design::insights`, `design::charts`, `design::icons`, `design::outline` and
/// `design::compare` (`design::links` answers asynchronously through its own route).
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    if manage::METHODS.contains(&method) {
        return manage::call(store, method, b);
    }
    if insights::METHODS.contains(&method) {
        return insights::call(store, method, b);
    }
    if outline::METHODS.contains(&method) {
        return outline::call(store, method, b);
    }
    if compare::METHODS.contains(&method) {
        return compare::call(store, method, b);
    }
    if charts::METHODS.contains(&method) {
        return charts::call(method, b);
    }
    if icons::METHODS.contains(&method) {
        return icons::call(method, b);
    }
    if snippets::METHODS.contains(&method) {
        return snippets::call(method, b);
    }
    match method {
        "designSystems" => {
            let mut systems: Vec<Value> = Vec::with_capacity(SYSTEMS.len());
            for system in SYSTEMS {
                let mut value = serde_json::to_value(system)?;
                decorate(&mut value, &tokens::Resolved::of(system))?;
                systems.push(value);
            }
            let base = SYSTEMS.first().context("this host has no default design system")?;
            for system in custom::list(store) {
                let mut value = serde_json::to_value(&system)?;
                decorate(&mut value, &tokens::Resolved::of_imported(&system, base))?;
                systems.push(value);
            }
            Ok(json!({"systems": systems, "themes": [Theme::Light.name(), Theme::Dark.name()]}))
        }
        "designTemplates" => Ok(json!({"templates": TEMPLATES, "themes": THEMES})),
        "designDirections" => Ok(json!({"directions": directions::DIRECTIONS})),
        "designPrompts" => Ok(json!({"prompts": prompts::PROMPTS, "categories": prompts::CATEGORIES})),
        "contrastFix" => {
            let fg = b["fg"].as_str().context("`fg` is required")?;
            let bg = b["bg"].as_str().context("`bg` is required")?;
            contrast::suggest_contrast(fg, bg)
        }
        "designTokens" => {
            let requested = b["systemId"].as_str().map(str::trim).filter(|id| !id.is_empty());
            // The default the picker starts on (`catalog::SYSTEMS` ships `neutral` first).
            let id = requested.unwrap_or("neutral");
            let (name, resolved_tokens) = resolved(store, id)?;
            let theme = match b["theme"].as_str().map(str::trim).filter(|theme| !theme.is_empty()) {
                Some(text) => Theme::parse(text).with_context(|| format!("unknown theme {text}: use light or dark"))?,
                None => Theme::parse(&resolved_tokens.scheme).unwrap_or(Theme::Light),
            };
            let themed = resolved_tokens.themed(theme);
            let format = b["format"].as_str().map(str::trim).filter(|format| !format.is_empty()).unwrap_or("css");
            match format {
                "css" => Ok(json!({
                    "systemId": id,
                    "name": name,
                    "theme": theme.name(),
                    "css": tokens::css_resolved(&name, id, &themed),
                })),
                "style-dictionary" | "json" | "dtcg" => Ok(json!({
                    "systemId": id,
                    "name": name,
                    "theme": theme.name(),
                    "format": "style-dictionary",
                    "tokens": tokens::style_dictionary(&themed),
                })),
                "tailwind" => Ok(json!({
                    "systemId": id,
                    "name": name,
                    "theme": theme.name(),
                    "format": "tailwind",
                    "css": tokens_formats::tailwind(&themed, &name, id),
                    "filename": "tailwind.config.js",
                })),
                "swift" => Ok(json!({
                    "systemId": id,
                    "name": name,
                    "theme": theme.name(),
                    "format": "swift",
                    "code": tokens_formats::swift(&themed, &name, id),
                    "filename": "DesignTokens.swift",
                })),
                "kotlin" => Ok(json!({
                    "systemId": id,
                    "name": name,
                    "theme": theme.name(),
                    "format": "kotlin",
                    "code": tokens_formats::kotlin(&themed, &name, id),
                    "filename": "DesignTokens.kt",
                })),
                "figma-variables" | "figma" => Ok(json!({
                    "systemId": id,
                    "name": name,
                    "theme": theme.name(),
                    "format": "figma-variables",
                    "variables": tokens_formats::figma_variables(&themed, &name, id),
                    "filename": "figma-variables.json",
                })),
                other => bail!(
                    "unknown token format {other}: use css, style-dictionary, tailwind, swift, kotlin or figma-variables"
                ),
            }
        }
        other => bail!("unknown design method {other}"),
    }
}

/// Adds the keys a client reads beside a serialized system: its default theme and measured pairs.
fn decorate(value: &mut Value, resolved: &tokens::Resolved) -> Result<()> {
    let object = value.as_object_mut().context("a design system serializes to an object")?;
    object.insert("theme".into(), json!(resolved.scheme));
    object.insert("themes".into(), json!([Theme::Light.name(), Theme::Dark.name()]));
    object.insert("contrast".into(), contrast::report(resolved));
    Ok(())
}

#[cfg(test)]
#[path = "contract_tests.rs"]
mod contract_tests;
#[cfg(test)]
mod tests;
