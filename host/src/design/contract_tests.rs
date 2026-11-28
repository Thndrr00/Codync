//! The OpenDesign contract: recorded answers the parsers must accept, and what a build that
//! changes one does instead of crashing.
//!
//! These samples are the contract between this host and the studio build we pin (see
//! `docs/plans/opendesign-updates.md`). A field the studio adds is ignored; a field an adapter
//! requires is refused with one sentence. When a new pinned build changes an answer, update the
//! sample and the parser in the same change, then run the smoke check.

use super::capabilities::{first_project, has_list, version_of};
use super::manifests::{Origin, parse};
use crate::mcp::policy::{WRITE_TOOLS, is_write};
use serde_json::Value;

/// `GET /api/health`.
const HEALTH: &str = r#"{"status":"ok","version":"0.13.0","database":"ok","uptime":1842}"#;

/// `GET /api/skills`.
const SKILLS: &str = r#"{"skills":[{"id":"critique","name":"Critique","description":"Review a screen."},{"id":"deck-outline","name":"Deck outline","description":"Plan a deck."}]}"#;

/// `GET /api/design-systems`.
const DESIGN_SYSTEMS: &str =
    r#"{"systems":[{"id":"atlas","name":"Atlas","manifest":"design-systems/atlas/manifest.json","version":"2.0.0"}]}"#;

/// `GET /api/plugins`.
const PLUGINS: &str = r#"{"plugins":[{"id":"deck-kit","name":"Deck Kit","version":"1.0.0","kind":"template"}]}"#;

/// `GET /api/projects`.
const PROJECTS: &str =
    r#"{"projects":[{"id":"acme-site","name":"Acme Site","updatedAt":1763913600000},{"id":"brand","name":"Brand"}]}"#;

/// The studio's MCP `tools/list`, recorded from the pinned build: the writers it names, one reader,
/// and a tool that only previews.
const TOOLS: &str = r#"{"tools":[
    {"name":"write_file","description":"Write a file in a project","annotations":{"readOnlyHint":false}},
    {"name":"delete_file","description":"Delete a file"},
    {"name":"delete_project","description":"Delete a project"},
    {"name":"read_file","description":"Read a file","annotations":{"readOnlyHint":true}},
    {"name":"preview_render","description":"Render a preview"}
]}"#;

/// `design-systems/atlas/manifest.json`, with a field this host doesn't know yet.
const MANIFEST: &str = r##"{
    "id": "atlas",
    "name": "Atlas",
    "version": "2.0.0",
    "description": "Atlas product system",
    "colors": {
        "background": "#fbfbfa",
        "surface": "#f1f2f4",
        "text": "#101418",
        "accent": "#2563eb",
        "border": "#e5e7eb"
    },
    "typography": {"heading": "Söhne, sans-serif", "body": "Inter, sans-serif"},
    "shape": {"sm": "4px", "md": "8px", "shadow-sm": "0 1px 2px rgb(0 0 0 / 0.08)"},
    "rules": ["Use the accent for actions only", "Keep cards square"],
    "plane": {"adoptedBy": "a future studio release"}
}"##;

/// `design-systems/atlas/tokens.css`.
const TOKENS: &str = r#":root {
    --color-background: #fbfbfa;
    --color-surface: #f1f2f4;
    --color-text: #101418;
    --color-accent: #2563eb;
    --radius-md: 8px;
}"#;

fn sample(text: &str) -> Value {
    serde_json::from_str(text).expect("a recorded sample")
}

#[test]
fn every_recorded_answer_is_accepted_by_its_capability_parser() {
    let health = sample(HEALTH);
    assert_eq!(version_of(&health).as_deref(), Some("0.13.0"));
    assert_eq!(version_of(&sample(r#"{"status":"ok"}"#)), None, "a build that hides its version is not refused");

    assert!(has_list(&sample(SKILLS), "skills"));
    assert!(has_list(&sample(DESIGN_SYSTEMS), "systems"));
    assert!(has_list(&sample(PLUGINS), "plugins"));
    assert!(has_list(&sample(PROJECTS), "projects"));

    // A route that answers 200 with something else means "the studio doesn't offer this", not
    // "the host crashed": the shape check is what makes that a false capability.
    assert!(!has_list(&sample(r#"{"error":"no skills here"}"#), "skills"));

    assert_eq!(first_project(&sample(PROJECTS)).as_deref(), Some("acme-site"));
    assert_eq!(first_project(&sample(r#"{"projects":[]}"#)), None);
    assert_eq!(first_project(&sample(r#"{"projects":[{"name":"no id"}]}"#)), None);
}

#[test]
fn the_recorded_tool_list_names_the_writers_the_host_gates() {
    let tools = sample(TOOLS);
    let names: Vec<&str> = tools["tools"].as_array().unwrap().iter().filter_map(|tool| tool["name"].as_str()).collect();
    assert!(names.contains(&"write_file") && names.contains(&"delete_file") && names.contains(&"delete_project"));
    for name in &names {
        if WRITE_TOOLS.contains(name) {
            assert!(is_write("open-design", name), "{name}");
        }
    }
    assert!(!is_write("open-design", "read_file"), "a reader keeps its own policy");
    // A build that renames a writer isn't guessed at: the new name takes the default Ask under
    // its own name (the catalog lists it), it doesn't borrow this classification.
    assert!(!is_write("open-design", "save_file"));
    assert!(!is_write("remote", "write_file"), "another connector's write_file is its own tool");
}

#[test]
fn a_manifest_and_its_sheet_become_an_imported_system() {
    let system = parse(&sample(MANIFEST), Some(TOKENS), Origin::Studio("atlas"), None, "http://127.0.0.1:7456")
        .expect("an imported system");
    assert_eq!(system.id, "studio-atlas", "the studio id names it, so importing again updates it");
    assert_eq!(system.name, "Atlas");
    assert_eq!(system.description, "Atlas product system");
    assert_eq!(system.swatch.background, "#fbfbfa");
    assert_eq!(system.swatch.accent, "#2563eb");
    assert_eq!(system.overrides.colors.get("color-border").map(String::as_str), Some("#e5e7eb"));
    assert_eq!(system.overrides.type_scale.get("font-heading").map(String::as_str), Some("Söhne, sans-serif"));
    assert_eq!(system.overrides.shape.get("radius-md").map(String::as_str), Some("8px"));
    assert_eq!(system.overrides.shape.get("shadow-sm").map(String::as_str), Some("0 1px 2px rgb(0 0 0 / 0.08)"));
    assert!(!system.overrides.shape.contains_key("plane"), "an unknown field is ignored");
    assert!(system.brief.starts_with("Design system: Atlas (studio-atlas)."));
    assert!(system.brief.contains("Palette: background #fbfbfa; surface #f1f2f4; text #101418; accent #2563eb."));
    assert!(system.brief.contains("Rules: Use the accent for actions only; Keep cards square."));
    assert_eq!(system.source_url.as_deref(), Some("http://127.0.0.1:7456"));
}

#[test]
fn a_sheet_fills_the_colors_the_manifest_leaves_out() {
    let manifest = sample(r#"{"name":"Sheet only"}"#);
    let system = parse(&manifest, Some(TOKENS), Origin::Studio("sheet"), None, "http://127.0.0.1:7456")
        .expect("an imported system");
    assert_eq!(system.swatch.background, "#fbfbfa");
    assert_eq!(system.swatch.text, "#101418");
    assert_eq!(system.id, "studio-sheet");
}

#[test]
fn a_missing_required_field_is_refused_in_one_sentence() {
    let mut nameless = sample(MANIFEST);
    nameless.as_object_mut().unwrap().remove("name");
    let message =
        parse(&nameless, Some(TOKENS), Origin::Studio("atlas"), None, "http://127.0.0.1:7456").unwrap_err().to_string();
    assert!(message.contains("has no name"), "{message}");
    assert_eq!(message.split(". ").count(), 1, "one sentence");

    let mut colorless = sample(MANIFEST);
    colorless["colors"].as_object_mut().unwrap().remove("accent");
    let message =
        parse(&colorless, None, Origin::Studio("atlas"), None, "http://127.0.0.1:7456").unwrap_err().to_string();
    assert!(message.contains("has no accent color"), "{message}");
    assert_eq!(message.split(". ").count(), 1, "one sentence");

    let mut untrue = sample(MANIFEST);
    untrue["colors"]["accent"] = "brand blue".into();
    let message = parse(&untrue, None, Origin::Studio("atlas"), None, "http://127.0.0.1:7456").unwrap_err().to_string();
    assert!(message.contains("isn't a color"), "{message}");
    assert_eq!(message.split(". ").count(), 1, "one sentence");

    // A manifest that isn't an object at all is the same graceful refusal, not a panic.
    let message =
        parse(&sample(r#""not a manifest""#), None, Origin::Studio("atlas"), None, "").unwrap_err().to_string();
    assert!(message.contains("has no name"), "{message}");
}
