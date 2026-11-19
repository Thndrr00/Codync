//! The handoff half of N40, N45 and N46: a Storybook's pages, an export's file, and the checklist's
//! five lines. Each test writes only inside a temporary workspace.

use super::checklist::checklist_items;
use super::export::{export_path, penpot_skeleton, svg_document};
use super::storybook::{HANDOFF, STORYBOOK, component_pages, spaced, write_storybook};
use super::*;
use std::path::{Path, PathBuf};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("codync-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_storybook_writes_one_page_per_component() {
    let dir = temp_dir("storybook-handoff");
    let handoff = dir.join(HANDOFF);
    std::fs::create_dir_all(&handoff).unwrap();
    std::fs::write(handoff.join("Hero.html"), "<!doctype html><title>Hero</title>").unwrap();
    std::fs::write(handoff.join("PricingCard.tsx"), "export function PricingCard() {}").unwrap();
    std::fs::write(handoff.join("notes.md"), "not a component").unwrap();

    let pages = component_pages(&handoff).unwrap();
    assert_eq!(pages.len(), 2, "only the component files become pages");
    assert!(pages.iter().any(|page| page.name == "Hero" && page.slug == "hero"));
    assert!(pages.iter().any(|page| page.name == "Pricing Card" && page.slug == "pricing-card"));

    let out = dir.join(STORYBOOK);
    let index = write_storybook(&out, &pages).unwrap();
    assert_eq!(index, out.join("index.html"));
    assert!(out.join("hero.html").is_file());
    assert!(out.join("pricing-card.html").is_file());
    let listing = std::fs::read_to_string(index).unwrap();
    assert!(listing.contains("href=\"hero.html\""));
    assert!(listing.contains("href=\"pricing-card.html\""));
    assert!(listing.contains("2 components"));
    let hero = std::fs::read_to_string(out.join("hero.html")).unwrap();
    assert!(hero.contains("src=\"../design-handoff/Hero.html\""), "the HTML page is framed live");
    let pricing = std::fs::read_to_string(out.join("pricing-card.html")).unwrap();
    assert!(pricing.contains("PricingCard"), "a component source is shown as code");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_export_names_its_file_for_the_format_and_slug() {
    let dir = temp_dir("export-design");
    let svg = export_path(&dir, "Q1 Report", "svg");
    assert!(svg.ends_with(Path::new("design-exports/q1-report/q1-report.svg")));
    let penpot = export_path(&dir, "Q1 Report", "penpot");
    assert!(penpot.ends_with(Path::new("design-exports/q1-report/q1-report.penpot.json")));

    // The vector export keeps the title, escaped, even without a screenshot.
    let document = svg_document("Q1 <Report>", None);
    assert!(document.starts_with("<svg "));
    assert!(document.contains("Q1 &lt;Report&gt;"));
    assert!(document.contains("1440"));
    assert!(!document.contains("data:image/png"));

    // A captured page rides inside the same SVG, as data.
    let document = svg_document("Q1", Some(&[0x89, 0x50, 0x4e, 0x47]));
    assert!(document.contains("data:image/png;base64,"));

    let skeleton = penpot_skeleton("Q1 Report", "artifact-1");
    assert_eq!(skeleton["name"], "Q1 Report");
    assert_eq!(skeleton["artifactId"], "artifact-1");
    assert_eq!(skeleton["pages"].as_array().unwrap().len(), 1);
    assert!(skeleton["pages"][0]["objects"].as_object().is_some_and(|objects| objects.len() == 1));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_checklist_names_every_step_and_marks_what_is_missing() {
    let empty = checklist_items("<html><body><button>Go</button></body></html>", false, false, None);
    assert_eq!(empty.iter().map(|item| item.id).collect::<Vec<_>>(), vec!["tokens", "states", "a11y", "tests", "pr"]);
    assert!(!empty[0].ready && empty[0].detail.contains("tokens.css"));
    assert!(!empty[1].ready && empty[1].detail.contains("hover"));
    assert!(!empty[3].ready && empty[3].detail.contains("test"));
    assert!(!empty[4].ready && empty[4].detail.contains("remote"));
    assert!(!empty.iter().all(|item| item.ready));

    let ready = checklist_items(
        "<!doctype html><html lang=\"en\"><head><title>Report</title>\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"></head><body>\
         <style>.go:hover{}.go:focus{}@media (prefers-reduced-motion: reduce){.go{transition:none}}</style>\
         <button class=\"go\" disabled>Go</button></body></html>",
        true,
        true,
        Some("git@github.com:acme/site.git"),
    );
    assert!(ready.iter().all(|item| item.ready), "{ready:?}");
    assert!(ready[2].detail.contains("No accessibility lint issues"));
    assert!(ready[4].detail.contains("git@github.com:acme/site.git"));
}

#[test]
fn a_storybook_name_reads_like_the_component() {
    assert_eq!(spaced("PricingCard"), "Pricing Card");
    assert_eq!(spaced("weekly_report-v2"), "weekly report v2");
    assert_eq!(slug("Q1 Report!"), "q1-report");
    assert_eq!(escape("a < b & \"c\""), "a &lt; b &amp; &quot;c&quot;");
}
