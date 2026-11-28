//! The OpenDesign contract: recorded answers the parsers must accept, and what a build that
//! changes one does instead of crashing.
//!
//! These samples are the contract between this host and the studio build we pin (see
//! `docs/plans/opendesign-updates.md`). A field the studio adds is ignored; a field an adapter
//! requires is refused with one sentence. When a new pinned build changes an answer, update the
//! sample and the parser in the same change, then run the smoke check.

use super::capabilities::{first_html_file, first_project, has_list, version_of};
use super::manifests::{
    Origin, design_system_entry, file_paths, fill_swatches, manifest_from_entry, parse, tokens_name,
};
use crate::mcp::policy::{READ_ONLY_TOOLS, WRITE_TOOLS, is_read_only, is_write};
use crate::mcp::studio::install;
use serde_json::Value;

/// `GET /api/health` (0.27).
const HEALTH: &str = r#"{"ok":true,"version":"0.27.2","amrTerminalReporter":{"status":"active","pending":0,"delivered":3,"unsupported":0,"terminalFailed":0,"oldestPendingAgeMs":0}}"#;

/// `GET /api/skills` (0.27).
const SKILLS: &str = r#"{"skills":[{"id":"critique","name":"Critique","description":"Review a screen.","hasBody":true},{"id":"deck-outline","name":"Deck outline","description":"Plan a deck.","hasBody":false}]}"#;

/// `GET /api/design-systems` (0.27): the pieced catalog, by `designSystems`.
const DESIGN_SYSTEMS: &str = r##"{"designSystems":[
    {"id":"user:atlas","title":"Atlas","category":"SaaS","summary":"Atlas product system","swatches":["#fbfbfa","#e5e7eb","#101418","#2563eb"],"surface":"web","source":"user","status":"draft","isEditable":true},
    {"id":"builtin:terminal","title":"Terminal","category":"Developer","summary":"A dark terminal look","swatches":["#0b0b0b","#2a2a2a","#e8e8e8","#7dd3fc"],"surface":"web","source":"built-in","status":"published","isEditable":false}
]}"##;

/// The older `GET /api/design-systems` answer, by `systems`, kept as the fallback shape.
const DESIGN_SYSTEMS_LEGACY: &str =
    r#"{"systems":[{"id":"atlas","name":"Atlas","manifest":"design-systems/atlas/manifest.json","version":"2.0.0"}]}"#;

/// `GET /api/design-templates` (0.27): the rendering catalog, by `designTemplates`.
const DESIGN_TEMPLATES: &str =
    r#"{"designTemplates":[{"id":"pitch-deck","name":"Pitch deck","description":"A 12-slide deck.","hasBody":true}]}"#;

/// The older `GET /api/templates` answer, by `templates`.
const DESIGN_TEMPLATES_LEGACY: &str =
    r#"{"templates":[{"id":"snapshot","name":"Acme snapshot","projectId":"acme-site"}]}"#;

/// `GET /api/plugins`.
const PLUGINS: &str = r#"{"plugins":[{"id":"deck-kit","name":"Deck Kit","version":"1.0.0","kind":"template"}]}"#;

/// `GET /api/projects` (0.27).
const PROJECTS: &str = r#"{"projects":[
    {"id":"acme-site","name":"Acme Site","kind":"web","updatedAt":1763913600000,"status":{"value":"not_started"}},
    {"id":"brand","name":"Brand","kind":"web"}
]}"#;

/// `GET /api/projects/acme-site/files` (0.27): each entry's `name` is its project path.
const PROJECT_FILES: &str = r#"{"files":[
    {"name":"tokens.css","size":620,"mtime":1763913600000,"kind":"code","mime":"text/css"},
    {"name":"pages/index.html","size":2140,"mtime":1763913600000,"kind":"html","mime":"text/html"},
    {"name":"README.md","size":120,"mtime":1763913600000,"kind":"text","mime":"text/markdown"}
]}"#;

/// `GET /api/projects/acme-site/export/manifest` (0.27).
const EXPORT_MANIFEST: &str = r#"{"schema":"od-project-export-manifest/v1","projectId":"acme-site","projectName":"Acme Site","generatedAt":"2026-11-19T10:59:48.000Z","entryFile":"pages/index.html","files":[{"name":"pages/index.html","kind":"html","mime":"text/html","size":2140,"mtime":1763913600000,"included":true,"role":"entry","reasons":["project-entry-file"]}],"artifacts":[]}"#;

/// `GET /api/projects/acme-site/files/pages/index.html/versions` (0.27).
const VERSIONS: &str = r#"{"file":{"name":"pages/index.html","size":2140,"mtime":1763913600000,"kind":"html","mime":"text/html"},"versions":[
    {"id":"7b2c","fileName":"pages/index.html","version":2,"label":"Tighten the hero","createdAt":1763913600000,"source":"ai","prompt":"Tighten the hero","size":2140,"mime":"text/html","kind":"html","current":true},
    {"id":"5a1e","fileName":"pages/index.html","version":1,"label":"Initial","createdAt":1763910000000,"source":"manual","prompt":null,"size":1980,"mime":"text/html","kind":"html","current":false}
]}"#;

/// `GET /api/mcp/install-info` (0.27): the stdio command its Settings → MCP panel shows.
const INSTALL_INFO: &str = r#"{"command":"node","args":["/opt/open-design/apps/daemon/bin/od.mjs","mcp","--daemon-url","http://127.0.0.1:7456"],"env":{"OD_DATA_DIR":"/home/me/.codync/opendesign"},"daemonUrl":"http://127.0.0.1:7456","webBaseUrl":null,"platform":"linux","cliExists":true,"nodeExists":true,"buildHint":null}"#;

/// The studio's MCP `tools/list`, recorded from 0.27: the readers, the writers, and one tool that
/// only names a cloud sign-in state.
const TOOLS: &str = r#"{"tools":[
    {"name":"list_projects","annotations":{"readOnlyHint":true}},
    {"name":"get_active_context","annotations":{"readOnlyHint":true}},
    {"name":"get_artifact","annotations":{"readOnlyHint":true}},
    {"name":"get_project","annotations":{"readOnlyHint":true}},
    {"name":"get_file","annotations":{"readOnlyHint":true}},
    {"name":"search_files","annotations":{"readOnlyHint":true}},
    {"name":"list_files","annotations":{"readOnlyHint":true}},
    {"name":"list_skills","annotations":{"readOnlyHint":true}},
    {"name":"list_plugins","annotations":{"readOnlyHint":true}},
    {"name":"get_vela_login_status","annotations":{"readOnlyHint":true}},
    {"name":"get_run","annotations":{"readOnlyHint":true}},
    {"name":"list_agents","annotations":{"readOnlyHint":true}},
    {"name":"write_file","annotations":{"readOnlyHint":false}},
    {"name":"delete_file","annotations":{"readOnlyHint":false}},
    {"name":"delete_project","annotations":{"readOnlyHint":false}},
    {"name":"create_artifact","annotations":{"readOnlyHint":false}},
    {"name":"create_project","annotations":{"readOnlyHint":false}},
    {"name":"collect_brief","annotations":{"readOnlyHint":false}},
    {"name":"confirm_brief","annotations":{"readOnlyHint":false}},
    {"name":"start_vela_login","annotations":{"readOnlyHint":false}},
    {"name":"start_run","annotations":{"readOnlyHint":false}},
    {"name":"cancel_run","annotations":{"readOnlyHint":false}}
]}"#;

/// A project's `design-systems/atlas/manifest.json`, with a field this host doesn't know yet.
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

/// A 0.27 library system's `manifest.json`: a package manifest, with no color roles of its own.
const MANIFEST_027: &str = r#"{
    "schemaVersion": "od-design-system-project/v1",
    "id": "atlas",
    "name": "Atlas",
    "category": "SaaS",
    "description": "Atlas product system",
    "files": {"design": "DESIGN.md", "tokens": "tokens.css"},
    "preview": {"dir": "preview", "pages": []},
    "importMode": "normalized"
}"#;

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
    assert_eq!(version_of(&health).as_deref(), Some("0.27.2"));
    assert_eq!(version_of(&sample(r#"{"status":"ok"}"#)), None, "a build that hides its version is not refused");

    assert!(has_list(&sample(SKILLS), "skills"));
    assert!(has_list(&sample(DESIGN_SYSTEMS), "designSystems"), "0.27");
    assert!(has_list(&sample(DESIGN_SYSTEMS_LEGACY), "systems"), "the older key stays accepted");
    assert!(has_list(&sample(DESIGN_TEMPLATES), "designTemplates"), "0.27");
    assert!(has_list(&sample(DESIGN_TEMPLATES_LEGACY), "templates"), "the older route and key");
    assert!(has_list(&sample(PLUGINS), "plugins"));
    assert!(has_list(&sample(PROJECTS), "projects"));
    assert!(has_list(&sample(PROJECT_FILES), "files"));
    assert!(has_list(&sample(EXPORT_MANIFEST), "files"));
    assert!(has_list(&sample(VERSIONS), "versions"));

    // A route that answers 200 with something else means "the studio doesn't offer this", not
    // "the host crashed": the shape check is what makes that a false capability.
    assert!(!has_list(&sample(r#"{"error":"no skills here"}"#), "skills"));

    assert_eq!(first_project(&sample(PROJECTS)).as_deref(), Some("acme-site"));
    assert_eq!(first_project(&sample(r#"{"projects":[]}"#)), None);
    assert_eq!(first_project(&sample(r#"{"projects":[{"name":"no id"}]}"#)), None);
    assert_eq!(first_html_file(&sample(PROJECT_FILES)).as_deref(), Some("pages/index.html"));
    assert_eq!(first_html_file(&sample(r#"{"files":[{"name":"a.css","kind":"code"}]}"#)), None);
}

#[test]
fn the_recorded_install_info_names_the_stdio_command() {
    let install = install(&sample(INSTALL_INFO)).expect("a 0.27 install info");
    assert_eq!(install.command, "node");
    assert_eq!(install.args[1], "mcp");
    assert_eq!(install.args[3], "http://127.0.0.1:7456");
    assert_eq!(install.env["OD_DATA_DIR"], "/home/me/.codync/opendesign");
}

#[test]
fn the_recorded_tool_list_names_the_readers_and_writers_the_host_gates() {
    let tools = sample(TOOLS);
    let names: Vec<&str> = tools["tools"].as_array().unwrap().iter().filter_map(|tool| tool["name"].as_str()).collect();
    for name in &names {
        if READ_ONLY_TOOLS.contains(name) {
            assert!(is_read_only("open-design", name), "{name}");
            assert!(!is_write("open-design", name), "{name}");
        }
        if WRITE_TOOLS.contains(name) {
            assert!(is_write("open-design", name), "{name}");
            assert!(!is_read_only("open-design", name), "{name}");
        }
    }
    // Every reader the pinned build lists is known, so none falls back to the blanket default.
    for reader in ["list_projects", "get_artifact", "get_file", "list_files", "search_files", "get_run", "list_agents"]
    {
        assert!(names.contains(&reader) && READ_ONLY_TOOLS.contains(&reader), "{reader}");
    }
    // Every writer waits for approval by name, even under a write-capable default.
    for writer in ["write_file", "delete_file", "delete_project", "create_artifact", "create_project", "start_run"] {
        assert!(names.contains(&writer) && WRITE_TOOLS.contains(&writer), "{writer}");
    }
    // A build that renames a writer isn't guessed at: the new name takes the default Ask under
    // its own name (the catalog lists it), it doesn't borrow this classification.
    assert!(!is_write("open-design", "save_file"));
    assert!(!is_write("remote", "write_file"), "another connector's write_file is its own tool");
    assert!(!is_read_only("remote", "get_file"), "another connector's get_file is its own tool");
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
fn a_027_library_summary_becomes_a_manifest_when_its_package_has_none() {
    let body = sample(DESIGN_SYSTEMS);
    let entry = design_system_entry(&body, "atlas").expect("the system by its studio id");
    assert_eq!(entry["id"], "user:atlas");
    assert_eq!(design_system_entry(&body, "user:atlas"), Some(entry));

    let manifest = manifest_from_entry(entry);
    assert_eq!(manifest["name"], "Atlas");
    assert_eq!(manifest["description"], "Atlas product system");
    let system = parse(&manifest, None, Origin::Studio("atlas"), Some("Atlas"), "http://127.0.0.1:7456")
        .expect("a library system");
    assert_eq!(system.id, "studio-atlas");
    assert_eq!(system.swatch.background, "#fbfbfa");
    assert_eq!(system.swatch.surface, "#fbfbfa", "the background stands in for surface");
    assert_eq!(system.swatch.text, "#101418");
    assert_eq!(system.swatch.accent, "#2563eb");
    assert_eq!(system.overrides.colors.get("color-border").map(String::as_str), Some("#e5e7eb"));

    // A package manifest 0.27 writes has no color roles; the summary's swatches fill them in.
    let packaged = sample(MANIFEST_027);
    assert_eq!(tokens_name(&packaged), "tokens.css", "0.27 names the sheet under files.tokens");
    let mut packaged = packaged;
    fill_swatches(&mut packaged, entry);
    let system = parse(&packaged, Some(TOKENS), Origin::Studio("atlas"), Some("Atlas"), "").expect("a packaged system");
    assert_eq!(system.swatch.accent, "#2563eb");
}

#[test]
fn a_027_package_ships_its_files_and_design_md() {
    let files = r#"{"files":[
        {"path":"DESIGN.md","name":"DESIGN.md","kind":"document"},
        {"path":"tokens.css","name":"tokens.css","kind":"stylesheet"},
        {"path":"manifest.json","name":"manifest.json","kind":"data"}
    ]}"#;
    assert_eq!(
        file_paths(&sample(files)),
        vec!["DESIGN.md".to_owned(), "tokens.css".to_owned(), "manifest.json".to_owned()]
    );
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
