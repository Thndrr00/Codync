use super::super::catalog::{SYSTEMS, get};
use super::*;

#[test]
fn every_system_writes_a_root_block_with_its_palette() {
    for system in SYSTEMS {
        let css = css(system);
        assert!(css.starts_with(&format!("/* Codync design tokens: {} ({})", system.name, system.id)), "{css}");
        assert!(css.contains(":root {"), "{} has no root block", system.id);
        assert!(css.contains(&format!("color-scheme: {};", system.tokens.scheme)), "{}", system.id);
        assert!(css.contains(&format!("--color-accent: {};", system.swatch.accent)), "{}", system.id);
        assert!(css.contains(&format!("--color-background: {};", system.swatch.background)), "{}", system.id);
        assert!(css.contains(&format!("--color-text: {};", system.swatch.text)), "{}", system.id);
        assert!(css.ends_with("}\n"), "{} isn't closed", system.id);
    }
}

#[test]
fn token_names_are_lowercase_hyphenated_and_appear_once() {
    for system in SYSTEMS {
        let css = css(system);
        let mut names = std::collections::HashSet::new();
        for line in css.lines().filter(|line| line.trim_start().starts_with("--")) {
            let name = line.trim().split(':').next().unwrap_or_default();
            assert!(name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{name}");
            assert!(names.insert(name.to_owned()), "{name} is written twice in {}", system.id);
        }
    }
}

#[test]
fn an_imported_brand_writes_its_swatch_and_says_where_the_rest_came_from() {
    let base = get("neutral").expect("the default system");
    let brand = Custom {
        id: "brand-acme".into(),
        name: "Acme".into(),
        description: "Imported from acme.example.".into(),
        swatch: crate::design::custom::Swatch {
            background: "#faf7f2".into(),
            surface: "#f1ece3".into(),
            text: "#1d1a16".into(),
            accent: "#ff4d00".into(),
        },
        brief: String::new(),
        source_url: None,
        overrides: Patch::default(),
        dark: Patch::default(),
    };
    let css = css_resolved("Acme", "brand-acme", &Resolved::of_imported(&brand, base));
    assert!(css.contains("Acme (brand-acme)"), "{css}");
    assert!(css.contains("--color-background: #faf7f2;"), "{css}");
    assert!(css.contains("--color-accent: #ff4d00;"), "{css}");
    assert!(css.contains("--color-on-accent: #000000;"), "a light accent takes dark text: {css}");
    assert!(css.contains("Codync's defaults"), "{css}");
    assert!(css.contains("--radius-sm: 6px;"), "the default system's shape: {css}");
}

#[test]
fn a_dark_sheet_inverts_ground_and_text_and_keeps_the_accent() {
    let base = get("neutral").expect("the default system");
    let dark = Resolved::of(base).themed(Theme::Dark);
    assert_eq!(dark.scheme, "dark");
    assert_eq!(dark.color("color-accent"), Some("#000000"), "the accent keeps its value");
    assert_ne!(dark.color("color-background"), Some("#ffffff"));
    let ratio =
        super::super::contrast::ratio(dark.color("color-text").unwrap(), dark.color("color-background").unwrap())
            .expect("a ratio");
    assert!(ratio >= 7.0, "dark text still reads: {ratio}");
    let css = css_resolved("Neutral Modern", "neutral", &dark);
    assert!(css.contains("color-scheme: dark;"), "{css}");
}

#[test]
fn style_dictionary_nests_tokens_by_their_prefix() {
    let system = get("neutral").expect("the default system");
    let tokens = style_dictionary(&Resolved::of(system));
    assert_eq!(tokens["color"]["accent"]["value"], "#000000");
    assert_eq!(tokens["color"]["accent"]["type"], "color");
    assert_eq!(tokens["font"]["heading"]["type"], "fontFamily");
    assert_eq!(tokens["text"]["bodySize"]["value"], "15px");
    assert_eq!(tokens["text"]["bodyLeading"]["value"], 1.55);
    assert_eq!(tokens["radius"]["md"]["value"], "10px");
}
