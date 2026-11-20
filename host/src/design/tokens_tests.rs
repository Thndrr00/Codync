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

#[test]
fn tailwind_config_carries_the_systems_palette_type_and_shape() {
    let system = get("neutral").expect("the default system");
    let tokens = Resolved::of(system);
    let config = super::super::tokens_formats::tailwind(&tokens, system.name, system.id);
    assert!(config.starts_with("/* Codync design tokens: Neutral Modern (neutral)."), "{config}");
    assert!(config.contains("module.exports = {"), "{config}");
    for group in ["colors", "fontFamily", "borderRadius", "boxShadow", "spacing"] {
        assert!(config.contains(&format!("      {group}: {{")), "{group} is missing: {config}");
    }
    assert!(config.contains("background: '#ffffff',"), "{config}");
    assert!(config.contains("'text-secondary': '#6b6b6b',"), "{config}");
    assert!(config.contains("heading: ['ui-sans-serif', '-apple-system', 'Segoe UI'"), "{config}");
    assert!(config.contains("sm: '6px',"), "{config}");
    assert!(config.contains("lg: '0 8px 40px rgba(0,0,0,.25)',"), "{config}");
    assert!(config.contains("base: '8px',"), "{config}");
}

#[test]
fn every_system_writes_a_readable_tailwind_file() {
    for system in SYSTEMS {
        let config = super::super::tokens_formats::tailwind(&Resolved::of(system), system.name, system.id);
        assert!(config.ends_with("};\n"), "{} isn't closed", system.id);
        assert_eq!(config.matches("colors: {").count(), 1, "{}", system.id);
        assert!(config.contains("fontFamily: {"), "{}", system.id);
    }
}

#[test]
fn swift_tokens_hold_colors_fonts_and_radii() {
    let system = get("neutral").expect("the default system");
    let tokens = Resolved::of(system);
    let code = super::super::tokens_formats::swift(&tokens, system.name, system.id);
    assert!(code.contains("enum DesignTokens {"), "{code}");
    assert!(code.contains("static let colorBackground = Color(red: 1.000, green: 1.000, blue: 1.000)"), "{code}");
    assert!(code.contains("static let colorTextSecondary = Color(red: 0.420, green: 0.420, blue: 0.420)"), "{code}");
    assert!(code.contains("static let fontHeading = \"ui-sans-serif\""), "{code}");
    assert!(code.contains("static let radiusSm: CGFloat = 6"), "{code}");
    assert_eq!(code.matches("static let color").count(), tokens.colors.len(), "{code}");
    assert_eq!(
        code.matches("static let radius").count(),
        tokens.shape.iter().filter(|(name, _)| name.starts_with("radius-")).count()
    );
}

#[test]
fn kotlin_tokens_hold_compose_colors_and_dp_radii() {
    let system = get("neutral").expect("the default system");
    let tokens = Resolved::of(system);
    let code = super::super::tokens_formats::kotlin(&tokens, system.name, system.id);
    assert!(code.contains("object DesignTokens {"), "{code}");
    assert!(code.contains("val colorBackground = Color(0xFFFFFFFF)"), "{code}");
    assert!(code.contains("val colorTextSecondary = Color(0xFF6B6B6B)"), "{code}");
    assert!(code.contains("const val fontHeading = \"ui-sans-serif\""), "{code}");
    assert!(code.contains("val radiusSm = 6.dp"), "{code}");
    assert!(code.contains("import androidx.compose.ui.graphics.Color"), "{code}");
    assert!(code.contains("import androidx.compose.ui.unit.dp"), "{code}");
}

#[test]
fn figma_variables_name_colors_by_their_components_and_sizes_as_numbers() {
    let system = get("neutral").expect("the default system");
    let tokens = Resolved::of(system);
    let answer = super::super::tokens_formats::figma_variables(&tokens, system.name, system.id);
    assert_eq!(answer["collections"][0]["name"], "Neutral Modern");
    assert_eq!(answer["collections"][0]["modes"][0]["name"], "Light");
    let variables = answer["variables"].as_array().expect("variables");
    let find = |name: &str| {
        variables
            .iter()
            .find(|variable| variable["name"] == name)
            .unwrap_or_else(|| panic!("{name}"))
    };
    let background = find("color/background");
    assert_eq!(background["type"], "COLOR");
    assert_eq!(background["resolvedType"], "COLOR");
    assert_eq!(background["value"]["r"], 1.0);
    assert_eq!(background["value"]["a"], 1.0);
    let radius = find("radius/sm");
    assert_eq!(radius["type"], "FLOAT");
    assert_eq!(radius["value"], 6.0);
    let size = find("text/body-size");
    assert_eq!(size["type"], "FLOAT");
    assert_eq!(size["value"], 15.0);
    let font = find("font/heading");
    assert_eq!(font["type"], "STRING");
    assert!(font["value"].as_str().unwrap().contains("ui-sans-serif"));
    let mode = answer["collections"][0]["defaultModeId"].as_str().expect("a mode id");
    assert!(background["valuesByMode"][mode].is_object(), "{background}");
}
