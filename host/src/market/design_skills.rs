//! Codync's own design skills, bundled with the host: critique, handoff, accessibility audit and
//! report, deck outline, deck export, brand extract, export to code, refresh a codebase, Figma to
//! code, a Storybook, the handoff checklist and a retrospective.
//!
//! The `openbot/` catalog is generated from another marketplace and installs from its archive,
//! so these live here instead: plain `SKILL.md` files compiled into the host. Browsing and
//! installing them works with no network, exactly like a bundled `OpenBot` skill, and an install
//! records them under the same skills list (`market::Installed::Skills`).

use super::Skill;
use anyhow::{Result, anyhow};
use serde_json::{Value, json};
use std::sync::LazyLock;

/// `Skill::source` prefix of a design skill shipped with the host.
pub const SOURCE: &str = "design/";

/// One bundled design skill: the folder id it installs as and its `SKILL.md`.
struct Bundled {
    id: &'static str,
    markdown: &'static str,
}

const FILES: &[Bundled] = &[
    Bundled { id: "critique", markdown: include_str!("design_skills/critique/SKILL.md") },
    Bundled { id: "handoff", markdown: include_str!("design_skills/handoff/SKILL.md") },
    Bundled { id: "a11y-audit", markdown: include_str!("design_skills/a11y-audit/SKILL.md") },
    Bundled { id: "a11y-report", markdown: include_str!("design_skills/a11y-report/SKILL.md") },
    Bundled { id: "deck-outline", markdown: include_str!("design_skills/deck-outline/SKILL.md") },
    Bundled { id: "deck-export", markdown: include_str!("design_skills/deck-export/SKILL.md") },
    Bundled { id: "brand-extract", markdown: include_str!("design_skills/brand-extract/SKILL.md") },
    Bundled { id: "export-code", markdown: include_str!("design_skills/export-code/SKILL.md") },
    Bundled { id: "figma-to-code", markdown: include_str!("design_skills/figma-to-code/SKILL.md") },
    Bundled { id: "refresh-codebase", markdown: include_str!("design_skills/refresh-codebase/SKILL.md") },
    Bundled { id: "storybook", markdown: include_str!("design_skills/storybook/SKILL.md") },
    Bundled { id: "handoff-checklist", markdown: include_str!("design_skills/handoff-checklist/SKILL.md") },
    Bundled { id: "retro", markdown: include_str!("design_skills/retro/SKILL.md") },
];

/// What a card shows, read from the front matter once.
struct Details {
    id: &'static str,
    name: String,
    description: String,
}

fn details() -> &'static [Details] {
    static DETAILS: LazyLock<Vec<Details>> = LazyLock::new(|| {
        FILES
            .iter()
            .map(|file| {
                let (name, description) = super::front_matter(file.markdown);
                Details {
                    id: file.id,
                    name: name.unwrap_or_else(|| file.id.to_owned()),
                    description: description.unwrap_or_default(),
                }
            })
            .collect()
    });
    DETAILS.as_slice()
}

/// The skill named by `design/<id>`.
fn find(source: &str) -> Result<&'static Bundled> {
    let id = source.strip_prefix(SOURCE).ok_or_else(|| anyhow!("Unknown skill"))?;
    FILES.iter().find(|s| s.id == id).ok_or_else(|| anyhow!("Unknown skill"))
}

/// The design skills, marked installed by the sources the computer already has.
pub fn browse_skills(installed: &[String]) -> Vec<Value> {
    details()
        .iter()
        .map(|s| {
            let source = format!("{SOURCE}{}", s.id);
            json!({
                "source": source,
                "name": s.name,
                "description": s.description,
                "category": "Design",
                "creator": "Codync",
                "featured": false,
                "pack": null,
                "installed": installed.contains(&source),
            })
        })
        .collect()
}

/// A design skill's instructions by `design/<id>`.
pub fn skill_details(source: &str) -> Result<Value> {
    let skill = find(source)?;
    Ok(json!({"markdown": super::skill_body(skill.markdown)}))
}

/// Installs a bundled design skill's folder, recording it in the skills list. An installed one
/// stays as it is, so a version the user edited by hand is never overwritten.
pub fn install(store: &crate::store::Store, source: &str) -> Result<Skill> {
    let skill = find(source)?;
    if let Some(installed) = super::reserve_bundled(store, skill.id)? {
        return Ok(installed);
    }
    let dir = std::path::PathBuf::from(super::skills_root()).join(skill.id);
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("SKILL.md"), skill.markdown)?;
    let found = details().iter().find(|d| d.id == skill.id).expect("every file has details");
    super::record_bundled(store, source, skill.id, &found.name, &found.description)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_design_skill_has_a_name_a_description_and_a_body() {
        assert_eq!(FILES.len(), 13, "the host ships thirteen design skills");
        let mut ids = std::collections::HashSet::new();
        for (file, details) in FILES.iter().zip(details()) {
            assert!(ids.insert(file.id), "duplicate skill id {}", file.id);
            assert_eq!(file.id, details.id);
            assert!(!details.name.trim().is_empty(), "{} has no name", file.id);
            assert!(!details.description.trim().is_empty(), "{} has no description", file.id);
            assert!(!super::super::skill_body(file.markdown).trim().is_empty(), "{} has no body", file.id);
        }
        for id in [
            "critique",
            "handoff",
            "a11y-audit",
            "a11y-report",
            "deck-outline",
            "deck-export",
            "brand-extract",
            "export-code",
            "figma-to-code",
            "refresh-codebase",
            "storybook",
            "handoff-checklist",
            "retro",
        ] {
            assert!(ids.contains(id), "the {id} skill ships");
        }
    }

    #[test]
    fn the_catalog_names_each_skill_by_its_source() {
        let installed = ["design/critique".to_owned()];
        let items = browse_skills(&installed);
        assert_eq!(items.len(), FILES.len());
        let critique = items.iter().find(|s| s["source"] == "design/critique").expect("critique");
        assert_eq!(critique["name"], "Design Critique");
        assert_eq!(critique["category"], "Design");
        assert_eq!(critique["installed"].as_bool(), Some(true));
        let mut others = items.iter().filter(|s| s["source"] != "design/critique");
        assert!(others.all(|s| s["installed"].as_bool() == Some(false)));

        let page = skill_details("design/critique").expect("details");
        let markdown = page["markdown"].as_str().unwrap_or_default();
        assert!(markdown.contains("## Steps"), "the details leave out the front matter");
        assert!(skill_details("design/missing").is_err());
        assert!(skill_details("critique").is_err(), "a source names this catalog");
    }
}
