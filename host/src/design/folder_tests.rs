use super::*;
use crate::store::Store;
use serde_json::json;

const FRONT_MATTER: &str = r##"---
name: Acme
description: Acme product system
colors:
  background: "#fbfbfa"
  surface: "#f1f2f4"
  text: "#101418"
  accent: "#2563eb"
---
# Acme

The product look.
"##;

const PLAIN: &str = r##"# Acme

The product look.

## Colors

- background: #fbfbfa
- surface: #f1f2f4
- text: #101418
- accent: #2563eb
"##;

fn folder(path: &str) -> Origin<'_> {
    Origin::Folder(Path::new(path))
}

#[test]
fn front_matter_names_the_system_and_its_colors() {
    let design = parse_design(FRONT_MATTER);
    assert_eq!(design.name.as_deref(), Some("Acme"));
    assert_eq!(design.description.as_deref(), Some("Acme product system"));
    assert_eq!(design.colors["background"], "#fbfbfa");
    assert_eq!(design.colors["accent"], "#2563eb");
}

#[test]
fn a_document_without_front_matter_reads_its_heading_paragraph_and_colors() {
    let design = parse_design(PLAIN);
    assert_eq!(design.name.as_deref(), Some("Acme"));
    assert_eq!(design.description.as_deref(), Some("The product look."));
    assert_eq!(design.colors["text"], "#101418");
    assert_eq!(design.colors["surface"], "#f1f2f4");
}

#[test]
fn a_design_document_becomes_an_imported_system_with_its_brief() {
    let design = parse_design(PLAIN);
    let system = manifests::parse(&design.manifest(), None, folder("/design/acme"), None, "").expect("a system");
    assert_eq!(system.name, "Acme");
    assert_eq!(system.description, "The product look.");
    assert_eq!(system.swatch.background, "#fbfbfa");
    assert_eq!(system.swatch.accent, "#2563eb");
    assert!(system.id.starts_with("folder-acme-"), "{}", system.id);
    assert!(system.brief.starts_with("Design system: Acme (folder-acme-"), "{}", system.brief);
    assert!(system.brief.contains("Imported from a design folder on this computer."), "{}", system.brief);
    assert!(system.brief.contains("Palette: background #fbfbfa; surface #f1f2f4; text #101418; accent #2563eb."));
}

#[test]
fn a_sheet_and_defaults_fill_the_colors_the_document_leaves_out() {
    let design = parse_design("---\nname: Leaf\n---\n");
    let sheet = ":root { --color-background: #fafafa; --color-text: #101010; --color-accent: #0a7f3f; }";
    let system = manifests::parse(&design.manifest(), Some(sheet), folder("/design/leaf"), None, "").expect("a system");
    assert_eq!(system.swatch.background, "#fafafa");
    assert_eq!(system.swatch.surface, "#fafafa", "the surface follows the background");
    assert_eq!(system.swatch.text, "#101010");
    assert_eq!(system.swatch.accent, "#0a7f3f");

    let bare = manifests::parse(&design.manifest(), None, folder("/design/leaf"), None, "").expect("a system");
    assert_eq!(bare.swatch.background, "#ffffff");
    assert_eq!(bare.swatch.surface, "#ffffff");
    assert_eq!(bare.swatch.text, "#141414");
    assert_eq!(bare.swatch.accent, "#000000");
}

#[test]
fn a_given_name_fills_one_the_document_leaves_out() {
    let manifest = parse_design("---\ncolors:\n  background: #ffffff\n---\n").manifest();
    let message = manifests::parse(&manifest, None, folder("/design/brand"), None, "").unwrap_err().to_string();
    assert!(message.contains("has no name"), "{message}");
    let system = manifests::parse(&manifest, None, folder("/design/brand"), Some("Given"), "").expect("a system");
    assert_eq!(system.name, "Given");
}

#[test]
fn a_manifest_naming_a_sheet_outside_the_folder_is_ignored() {
    assert_eq!(manifests::tokens_name(&json!({"tokens": "theme.css"})), "theme.css");
    assert_eq!(manifests::tokens_name(&json!({"tokens": "../secret.css"})), TOKENS);
    assert_eq!(manifests::tokens_name(&json!({"tokens": ".."})), TOKENS);
    assert_eq!(manifests::tokens_name(&json!({"tokens": "C:secret.css"})), TOKENS);
}

#[test]
fn a_folder_without_a_design_system_is_refused_in_one_sentence() {
    let dir = std::env::temp_dir().join(format!("codync-design-empty-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    let message = read_folder(dir.to_str().expect("unicode path")).unwrap_err().to_string();
    assert!(message.starts_with("This folder isn't a design system"), "{message}");
    assert!(message.ends_with('.'), "{message}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_folder_reads_only_its_manifest_design_and_sheet() {
    let dir = std::env::temp_dir().join(format!("codync-design-read-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    std::fs::write(dir.join("DESIGN.md"), PLAIN).expect("design");
    std::fs::write(dir.join("tokens.css"), ":root { --color-accent: #0a7f3f; }").expect("sheet");
    std::fs::write(dir.join("package.json"), r#"{"name": "not a design system"}"#).expect("other file");
    let read = read_folder(dir.to_str().expect("unicode path")).expect("a folder");
    assert_eq!(read.manifest_file, "DESIGN.md");
    assert_eq!(read.tokens_file.as_deref(), Some("tokens.css"));
    assert!(read.tokens.as_deref().is_some_and(|css| css.contains("--color-accent")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_manifest_that_isnt_a_design_system_falls_through_to_the_document() {
    let dir = std::env::temp_dir().join(format!("codync-design-other-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    std::fs::write(dir.join("DESIGN.md"), PLAIN).expect("design");
    std::fs::write(dir.join("tokens.css"), ":root { --color-accent: #0a7f3f; }").expect("sheet");
    std::fs::write(dir.join("manifest.json"), r#"{"name": "An app", "short_name": "App", "start_url": "/"}"#)
        .expect("other manifest");
    let read = read_folder(dir.to_str().expect("unicode path")).expect("a folder");
    assert_eq!(read.manifest_file, "DESIGN.md", "a web manifest doesn't hide the design document");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_design_manifest_wins_over_the_document() {
    let dir = std::env::temp_dir().join(format!("codync-design-manifest-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    std::fs::write(dir.join("DESIGN.md"), PLAIN).expect("design");
    let manifest = json!({
        "name": "Manifest",
        "colors": {
            "background": "#101010",
            "surface": "#202020",
            "text": "#f0f0f0",
            "accent": "#ff4d00"
        }
    });
    std::fs::write(dir.join("manifest.json"), manifest.to_string()).expect("manifest");
    let read = read_folder(dir.to_str().expect("unicode path")).expect("a folder");
    assert_eq!(read.manifest_file, "manifest.json");
    assert_eq!(read.manifest["name"], "Manifest");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_name_only_manifest_reads_the_sheet_beside_it() {
    let dir = std::env::temp_dir().join(format!("codync-design-sheet-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    std::fs::write(dir.join("manifest.json"), r#"{"name": "Sheet only"}"#).expect("manifest");
    std::fs::write(dir.join("tokens.css"), ":root { --color-background: #fafafa; --color-text: #101010; }")
        .expect("sheet");
    let read = read_folder(dir.to_str().expect("unicode path")).expect("a folder");
    assert_eq!(read.manifest_file, "manifest.json");
    let system = manifests::parse(&read.manifest, read.tokens.as_deref(), Origin::Folder(&read.path), None, "")
        .expect("a system");
    assert_eq!(system.swatch.background, "#fafafa");
    assert_eq!(system.swatch.text, "#101010");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn two_folders_with_one_name_get_different_ids_and_do_not_overwrite() {
    let store = Store::open(Path::new(":memory:")).expect("store");
    let manifest = json!({
        "name": "Brand",
        "colors": {
            "background": "#ffffff",
            "surface": "#f4f4f4",
            "text": "#141414",
            "accent": "#ff4d00"
        }
    });
    let one = manifests::parse(&manifest, None, folder("/work/brand"), None, "").expect("one");
    let two = manifests::parse(&manifest, None, folder("/other/brand"), None, "").expect("two");
    assert_ne!(one.id, two.id);
    custom::save(&store, &one).expect("save one");
    custom::save(&store, &two).expect("save two");
    let ids: Vec<String> = custom::list(&store).into_iter().map(|system| system.id).collect();
    assert!(ids.contains(&one.id) && ids.contains(&two.id), "{ids:?}");
    assert_eq!(ids.len(), 2, "one folder didn't replace the other");

    // The same folder imports again as the same system, not a third one.
    let again = manifests::parse(&manifest, None, folder("/work/brand"), None, "").expect("again");
    assert_eq!(again.id, one.id);
    custom::save(&store, &again).expect("save again");
    assert_eq!(custom::list(&store).len(), 2);
}

#[test]
fn an_oversized_design_file_is_refused_before_it_is_read() {
    let dir = std::env::temp_dir().join(format!("codync-design-large-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    std::fs::write(dir.join("DESIGN.md"), "x".repeat(MAX_FILE as usize + 1)).expect("large design");
    let message = read_folder(dir.to_str().expect("unicode path")).unwrap_err().to_string();
    assert!(message.contains("larger than 512 KiB"), "{message}");
    let _ = std::fs::remove_dir_all(&dir);
}
