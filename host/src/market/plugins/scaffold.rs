//! Scaffolding a plugin folder and validating one: what a bot needs to write a plugin, check it and
//! only then install it.
//!
//! Both work on a folder under a bot's workspace or the plugins folder (`~/.codync/plugins`): a
//! path from a client or a bot is never absolute and never leaves those two.

use super::manifest::{self, Issue};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Writes a minimal skill plugin into `dir`: the manifest, its `SKILL.md` and a README. An existing
/// folder is only reused when it is empty, so nothing a person wrote is ever overwritten.
pub fn scaffold(dir: &Path, id: &str, title: &str) -> Result<Value> {
    ensure!(manifest::is_id(id), "a plugin id is lowercase letters, digits, '.' or '-', like od-logo");
    let title = title.trim();
    ensure!(!title.is_empty(), "`title` can't be empty");
    if dir.exists() {
        let empty = std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))?.next().is_none();
        ensure!(empty, "there's already a folder at {}", dir.display());
    }
    std::fs::create_dir_all(dir.join("skill"))?;
    let descriptor = json!({
        "specVersion": "1.0",
        "name": id,
        "version": "0.1.0",
        "title": title,
        "description": format!("{title}: what this plugin does and when to reach for it."),
        "od": {"kind": "skill", "mode": null, "capabilities": ["prompt:inject"], "inputs": []},
        "compat": {"agentSkills": [{"path": "skill"}]},
    });
    std::fs::write(dir.join(manifest::FILE), format!("{}\n", serde_json::to_string_pretty(&descriptor)?))
        .with_context(|| format!("writing {}", manifest::FILE))?;
    std::fs::write(dir.join("skill").join("SKILL.md"), skill_markdown(title)).context("writing skill/SKILL.md")?;
    std::fs::write(dir.join("README.md"), readme(id, title)).context("writing README.md")?;

    let inspection = manifest::inspect(dir);
    ensure!(inspection.ok(), "the scaffolded plugin didn't check out: {}", inspection.message());
    Ok(json!({
        "path": dir.to_string_lossy(),
        "files": [manifest::FILE, "README.md", "skill/SKILL.md"],
        "ok": true,
        "issues": Vec::<Issue>::new(),
        "manifest": inspection.manifest.as_ref().map(manifest::public),
    }))
}

/// `pluginValidate`: every issue in a plugin folder, using the same parser an install does.
pub fn validate(dir: &Path) -> Result<Value> {
    ensure!(dir.is_dir(), "there's no plugin folder at {}", dir.display());
    let inspection = manifest::inspect(dir);
    let ok = inspection.ok();
    let public = inspection.manifest.as_ref().map(manifest::public);
    Ok(json!({
        "path": dir.to_string_lossy(),
        "ok": ok,
        "issues": inspection.issues,
        "manifest": public,
    }))
}

/// `relative` under one of `bases`, canonicalized, never outside them. The bases are a bot's
/// workspace and the plugins folder, in that order.
pub fn resolve(bases: &[PathBuf], relative: &str) -> Result<PathBuf> {
    let relative = relative.trim();
    ensure!(!relative.is_empty(), "`path` is required");
    ensure!(!relative.chars().any(char::is_control), "`path` can't hold control characters");
    ensure!(
        !Path::new(relative).is_absolute() && !relative.starts_with(['/', '\\']) && !relative.contains(':'),
        "`path` must be relative to the bot's workspace or the plugins folder"
    );
    ensure!(
        !relative.split(['/', '\\']).any(|part| part == ".."),
        "`path` can't leave the bot's workspace or the plugins folder"
    );
    let mut places = Vec::new();
    for base in bases {
        let Ok(base) = base.canonicalize() else { continue };
        places.push(base.display().to_string());
        let Ok(target) = base.join(relative).canonicalize() else { continue };
        ensure!(target.starts_with(&base), "`path` can't leave the bot's workspace or the plugins folder");
        return Ok(target);
    }
    if places.is_empty() {
        bail!("neither the bot's workspace nor the plugins folder is there yet");
    }
    bail!("there's no {relative} in {}", places.join(" or "))
}

fn skill_markdown(title: &str) -> String {
    format!(
        "---\nname: {title}\ndescription: What this skill does, in one line: the agent reads this to know when to use it.\n---\n\n\
         # {title}\n\n\
         Say what the agent should do with this skill, step by step.\n\n\
         1. Read the files the task needs (say which ones).\n\
         2. Do the work (the method, in the order it matters).\n\
         3. Check the result against the rule that matters, then say what was done.\n\n\
         Keep this file about the work: what to read, what to produce, what to refuse.\n"
    )
}

fn readme(id: &str, title: &str) -> String {
    format!(
        "# {title}\n\n\
         A Codync plugin in the `open-design.json` format (`{id}`).\n\n\
         - `open-design.json` says what this plugin is: `specVersion`, `name`, `version`, and the\n  \
           `od` block (`kind`, `mode`, `capabilities`, `inputs`).\n\
         - `skill/SKILL.md` is what the agent reads when the plugin is on.\n\n\
         ## Check it\n\n\
         Validate before installing: `pluginValidate {{path}}` answers `{{ok, issues}}`. An install\n\
         copies the folder into quarantine and waits for the owner to approve it.\n\n\
         ## Change it\n\n\
         Bump `version` when the instructions change: an approved version is a promise about these\n\
         files, and a changed payload asks for approval again.\n"
    )
}

#[cfg(test)]
#[path = "scaffold_tests.rs"]
mod tests;
