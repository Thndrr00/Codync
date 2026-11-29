use super::*;

fn bot(extra: Value) -> BotConfig {
    let mut value = json!({"id": "b1", "name": "Writer", "backend": "claude", "cwd": "/tmp"});
    for (key, item) in extra.as_object().into_iter().flatten() {
        value[key] = item.clone();
    }
    serde_json::from_value(value).expect("a bot")
}

fn store() -> Store {
    Store::open(std::path::Path::new(":memory:")).expect("store")
}

#[test]
fn the_catalog_has_unique_ids_and_a_brief_fits_a_profile() {
    let mut ids = std::collections::HashSet::new();
    for system in SYSTEMS {
        assert!(ids.insert(system.id), "duplicate id {}", system.id);
        assert!(!system.name.trim().is_empty());
        assert!(!system.description.trim().is_empty());
        assert!(system.brief.starts_with("Design system: "), "{} has no opening line", system.id);
        assert!(system.brief.len() <= MAX_BRIEF, "{} brief is too long", system.id);
        assert_eq!(get(system.id).map(|s| s.id), Some(system.id));
    }
    assert!(ids.contains("neutral"), "the default system ships");
}

#[test]
fn a_bot_without_a_system_is_told_nothing() {
    assert_eq!(bot_brief(&store(), &bot(json!({}))), None);
    assert!(validate(&store(), &bot(json!({}))).is_ok());
}

#[test]
fn a_known_system_reaches_the_profile() {
    let store = store();
    let cfg = bot(json!({"designSystem": "terminal"}));
    let brief = bot_brief(&store, &cfg).expect("a brief");
    assert!(brief.contains("Terminal (terminal)"));
    assert!(brief.contains("ui-monospace"));
    assert!(validate(&store, &cfg).is_ok());
}

#[test]
fn an_unknown_or_empty_system_is_refused() {
    let store = store();
    let unknown = validate(&store, &bot(json!({"designSystem": "figma"}))).unwrap_err().to_string();
    assert!(unknown.contains("unknown design system figma"), "{unknown}");
    let empty = validate(&store, &bot(json!({"designSystem": "  "}))).unwrap_err().to_string();
    assert!(empty.contains("design system must be"), "{empty}");
    assert_eq!(bot_brief(&store, &bot(json!({"designSystem": "figma"}))), None, "an unknown id adds nothing");
}

#[test]
fn an_imported_system_is_known_and_adds_its_brief() {
    let store = store();
    let imported = custom::Custom {
        id: "brand-acme".into(),
        name: "Acme".into(),
        description: "Imported from acme.example.".into(),
        swatch: custom::Swatch {
            background: "#ffffff".into(),
            surface: "#f4f4f4".into(),
            text: "#141414".into(),
            accent: "#8a3b2a".into(),
        },
        brief: "Design system: Acme (brand-acme). Match the site.".into(),
        source_url: Some("https://acme.example".into()),
        overrides: tokens::Patch::default(),
        dark: tokens::Patch::default(),
    };
    custom::save(&store, &imported).expect("save");
    let cfg = bot(json!({"designSystem": "brand-acme"}));
    assert!(validate(&store, &cfg).is_ok());
    let brief = bot_brief(&store, &cfg).expect("a brief");
    assert!(brief.contains("Match the site."), "{brief}");
}

#[test]
fn an_opendesign_project_is_named_in_the_profile() {
    let store = store();
    let cfg = bot(json!({"designProject": "acme"}));
    let brief = bot_brief(&store, &cfg).expect("a brief");
    assert!(brief.contains("OpenDesign project: acme"), "{brief}");
    assert!(validate_project(&cfg).is_ok());
    assert_eq!(bot_brief(&store, &bot(json!({"designProject": "  "}))), None, "empty means none");
}

#[test]
fn a_project_id_the_host_could_not_have_picked_is_refused() {
    let control = validate_project(&bot(json!({"designProject": "a\nb"}))).unwrap_err().to_string();
    assert!(control.contains("control characters"), "{control}");
    assert!(validate_project(&bot(json!({"designProject": "x".repeat(128)}))).is_err());
}

#[test]
fn the_api_lists_every_system_with_its_swatch() {
    let value = call(&store(), "designSystems", &json!({})).unwrap();
    let systems = value["systems"].as_array().expect("systems");
    assert_eq!(systems.len(), SYSTEMS.len());
    let neutral = systems.iter().find(|s| s["id"] == "neutral").expect("neutral");
    assert_eq!(neutral["swatch"]["accent"], "#000000");
    assert!(neutral.get("brief").is_none(), "the brief stays on the host");
}

#[test]
fn imported_systems_are_listed_after_the_built_ins() {
    let store = store();
    let imported = custom::Custom {
        id: "brand-acme".into(),
        name: "Acme".into(),
        description: "Imported from acme.example.".into(),
        swatch: custom::Swatch {
            background: "#ffffff".into(),
            surface: "#f4f4f4".into(),
            text: "#141414".into(),
            accent: "#8a3b2a".into(),
        },
        brief: "Design system: Acme".into(),
        source_url: None,
        overrides: tokens::Patch::default(),
        dark: tokens::Patch::default(),
    };
    custom::save(&store, &imported).expect("save");
    let value = call(&store, "designSystems", &json!({})).unwrap();
    let systems = value["systems"].as_array().expect("systems");
    assert_eq!(systems.len(), SYSTEMS.len() + 1);
    assert_eq!(systems.last().map(|s| s["id"].as_str()), Some(Some("brand-acme")));
    assert!(systems.last().is_some_and(|s| s.get("brief").is_none()), "the brief stays on the host");
}

#[test]
fn the_api_offers_five_directions() {
    let value = call(&store(), "designDirections", &json!({})).unwrap();
    let listed = value["directions"].as_array().expect("directions");
    assert_eq!(listed.len(), 5);
    assert_eq!(listed[0]["name"], "Editorial");
    assert!(listed.iter().all(|d| d["brief"].as_str().is_some_and(|b| !b.is_empty())));
}

#[test]
fn design_tokens_answer_the_css_of_the_system_named_or_the_default() {
    let store = store();
    let default = call(&store, "designTokens", &json!({})).unwrap();
    assert_eq!(default["systemId"], "neutral");
    assert_eq!(default["name"], "Neutral Modern");
    let css = default["css"].as_str().expect("css");
    assert!(css.contains("--color-accent: #000000;"), "{css}");
    assert!(css.contains("--space-section: 28px;"), "{css}");

    let terminal = call(&store, "designTokens", &json!({"systemId": "terminal"})).unwrap();
    assert_eq!(terminal["systemId"], "terminal");
    assert!(terminal["css"].as_str().is_some_and(|css| css.contains("--color-accent: #7ee787;")));
    assert_eq!(call(&store, "designTokens", &json!({"systemId": "  "})).unwrap()["systemId"], "neutral");

    let unknown = call(&store, "designTokens", &json!({"systemId": "figma"})).unwrap_err().to_string();
    assert!(unknown.contains("unknown design system figma"), "{unknown}");
}

#[test]
fn design_tokens_answer_an_imported_brand_from_its_swatch() {
    let store = store();
    custom::save(
        &store,
        &custom::Custom {
            id: "brand-acme".into(),
            name: "Acme".into(),
            description: "Imported from acme.example.".into(),
            swatch: custom::Swatch {
                background: "#faf7f2".into(),
                surface: "#f1ece3".into(),
                text: "#1d1a16".into(),
                accent: "#8a3b2a".into(),
            },
            brief: "Design system: Acme (brand-acme).".into(),
            source_url: None,
            overrides: tokens::Patch::default(),
            dark: tokens::Patch::default(),
        },
    )
    .expect("save");
    let answer = call(&store, "designTokens", &json!({"systemId": "brand-acme"})).unwrap();
    assert_eq!(answer["name"], "Acme");
    let css = answer["css"].as_str().expect("css");
    assert!(css.contains("--color-background: #faf7f2;"), "{css}");
    assert!(css.contains("--color-accent: #8a3b2a;"), "{css}");
    assert!(css.contains("Codync's defaults"), "{css}");
}

#[test]
fn every_system_writes_the_palette_its_brief_teaches() {
    for system in SYSTEMS {
        let css = tokens::css(system);
        for color in [system.swatch.background, system.swatch.surface, system.swatch.text, system.swatch.accent] {
            assert!(system.brief.contains(color), "{} never names {color}", system.id);
            assert!(css.contains(color), "{} writes no {color}", system.id);
        }
    }
}

#[test]
fn the_api_adds_reference_names_to_the_profile() {
    let store = store();
    store
        .kv_set(
            "design.references.b1",
            &json!([{"id": "u1", "name": "palette.png"}, {"id": "u2", "name": "type.pdf"}]).to_string(),
        )
        .expect("save");
    let brief = bot_brief(&store, &bot(json!({}))).expect("a line");
    assert!(brief.contains("palette.png, type.pdf"), "{brief}");
}

#[test]
fn templates_have_unique_ids_and_an_outline() {
    let mut ids = std::collections::HashSet::new();
    for template in TEMPLATES {
        assert!(ids.insert(template.id), "duplicate template id {}", template.id);
        assert!(!template.name.trim().is_empty(), "{} has no name", template.id);
        assert!(!template.description.trim().is_empty(), "{} has no description", template.id);
        assert!(templates::SCENARIOS.contains(&template.scenario), "{} has an unknown scenario", template.id);
        assert!(!template.outline.is_empty(), "{} has no outline", template.id);
        assert!(template.outline.iter().all(|section| !section.trim().is_empty()), "{} outline", template.id);
    }
    assert_eq!(TEMPLATES.len(), 32, "the catalog ships nine templates, fifteen deck variants and eight videos");
}

#[test]
fn deck_variants_name_a_theme_and_keep_one_outline_per_style() {
    let mut themes = std::collections::HashSet::new();
    for theme in THEMES {
        assert!(themes.insert(theme.id), "duplicate theme id {}", theme.id);
        assert!(!theme.name.trim().is_empty(), "{} has no name", theme.id);
        for color in [theme.background, theme.text, theme.accent, theme.muted] {
            assert!(color.starts_with('#') && color.len() == 7, "{} has a bad color {color}", theme.id);
        }
    }
    assert_eq!(themes.len(), 12, "the catalog ships twelve themes");

    let mut decks = 0;
    for template in TEMPLATES.iter().filter(|t| t.id.starts_with("deck-")) {
        decks += 1;
        assert_eq!(template.mode, templates::Mode::Deck, "{}", template.id);
        let rest = template.id.strip_prefix("deck-").expect("a deck prefix");
        let theme = rest.split('-').next().expect("a theme");
        assert!(themes.iter().any(|id| *id == theme), "{} names an unknown theme {theme}", template.id);
        assert!(!rest.strip_prefix(theme).unwrap_or_default().is_empty(), "{} has no style", template.id);
    }
    assert_eq!(decks, 15, "the catalog ships fifteen deck variants");

    let value = call(&store(), "designTemplates", &json!({})).unwrap();
    assert_eq!(value["themes"].as_array().map(Vec::len), Some(THEMES.len()));
    let swiss = value["themes"]
        .as_array()
        .and_then(|themes| themes.iter().find(|theme| theme["id"] == "swiss"))
        .expect("swiss");
    assert_eq!(swiss["name"], "Swiss");
    assert_eq!(swiss["background"], "#ffffff");
}

#[test]
fn the_api_lists_every_template_with_its_mode() {
    let value = call(&store(), "designTemplates", &json!({})).unwrap();
    let listed = value["templates"].as_array().expect("templates");
    assert_eq!(listed.len(), TEMPLATES.len());
    let landing = listed.iter().find(|t| t["id"] == "landing").expect("landing");
    assert_eq!(landing["mode"], "page");
    let landing_outline = TEMPLATES.iter().find(|t| t.id == "landing").expect("landing").outline.len();
    assert_eq!(landing["outline"].as_array().map(Vec::len), Some(landing_outline));
    let modes: Vec<&str> = listed.iter().filter_map(|t| t["mode"].as_str()).collect();
    assert_eq!(modes.len(), listed.len(), "every template has a mode");
    assert!(modes.iter().all(|m| matches!(*m, "page" | "deck" | "email" | "video")), "{modes:?}");
    assert!(listed.iter().any(|t| t["mode"] == "deck") && listed.iter().any(|t| t["mode"] == "email"));
    let scenarios: Vec<&str> = listed.iter().filter_map(|t| t["scenario"].as_str()).collect();
    assert_eq!(scenarios.len(), listed.len(), "every template has a scenario");
    assert!(scenarios.iter().all(|s| templates::SCENARIOS.contains(s)), "{scenarios:?}");
}

#[test]
fn video_templates_name_a_frame_and_how_long_the_clip_runs() {
    let mut videos = 0;
    for template in TEMPLATES.iter().filter(|t| t.mode == templates::Mode::Video) {
        videos += 1;
        let aspect = template.aspect.expect("a video names its frame");
        assert!(aspect.split(':').all(|side| side.parse::<u16>().is_ok_and(|n| n > 0)), "{}: {aspect}", template.id);
        let duration = template.duration.expect("a video names how long it runs");
        assert!(duration.min > 0 && duration.min <= duration.max, "{}: {}–{}", template.id, duration.min, duration.max);
    }
    assert_eq!(videos, 8, "the catalog ships eight video templates");
    let value = call(&store(), "designTemplates", &json!({})).unwrap();
    let listed = value["templates"].as_array().expect("templates");
    let promo = listed.iter().find(|t| t["id"] == "video-promo").expect("promo");
    assert_eq!(promo["mode"], "video");
    assert_eq!(promo["aspect"], "16:9");
    assert_eq!(promo["duration"]["min"], 15);
    assert_eq!(promo["duration"]["max"], 30);
    assert!(promo["outline"].as_array().is_some_and(|outline| !outline.is_empty()));
    // Only videos carry them: a page's shape stays what every client already knows.
    let landing = listed.iter().find(|t| t["id"] == "landing").expect("landing");
    assert!(landing.get("aspect").is_none() && landing.get("duration").is_none());
}

#[test]
fn the_diff_names_each_token_and_rule_that_changes() {
    let store = store();
    let same = call(&store, "designSystemDiff", &json!({"a": "neutral", "b": "neutral"})).unwrap();
    assert_eq!(same["same"], true);
    assert_eq!(same["differences"]["colors"].as_array().map(Vec::len), Some(0));
    assert_eq!(same["rules"]["same"], true);

    let value = call(&store, "designSystemDiff", &json!({"a": "neutral", "b": "terminal"})).unwrap();
    assert_eq!(value["same"], false);
    let colors = value["differences"]["colors"].as_array().expect("colors");
    let accent = colors.iter().find(|change| change["token"] == "color-accent").expect("accent");
    assert_eq!(accent["a"], "#000000");
    assert_eq!(accent["b"], "#7ee787");
    let type_scale = value["differences"]["type"].as_array().expect("type");
    let heading = type_scale.iter().find(|change| change["token"] == "font-heading").expect("heading");
    assert!(heading["a"].as_str().is_some_and(|stack| stack.contains("ui-sans-serif")));
    assert!(heading["b"].as_str().is_some_and(|stack| stack.contains("ui-monospace")));
    assert_eq!(value["rules"]["same"], false);
    assert!(value["rules"]["onlyA"].as_array().is_some_and(|lines| !lines.is_empty()));
    assert!(call(&store, "designSystemDiff", &json!({"a": "neutral", "b": "figma"})).is_err());
}

#[test]
fn a_merged_system_keeps_its_overrides_its_swatch_and_its_dark_palette() {
    let store = store();
    let merged = call(
        &store,
        "mergeDesignSystem",
        &json!({
            "id": "brand-custom",
            "base": "neutral",
            "overrides": {
                "colors": {"color-accent": "#ff0000"},
                "type": {"font-heading": "Inter, sans-serif"},
                "shape": {"radius-md": "2px"},
                "dark": {"colors": {"color-background": "#111111"}},
            },
        }),
    )
    .unwrap();
    assert_eq!(merged["swatch"]["accent"], "#ff0000");
    assert_eq!(merged["system"]["id"], "brand-custom");
    assert_eq!(merged["versions"], 0, "the first save has no previous state");

    let css = call(&store, "designTokens", &json!({"systemId": "brand-custom"})).unwrap();
    assert!(css["css"].as_str().is_some_and(|css| css.contains("--color-accent: #ff0000;")));
    assert!(css["css"].as_str().is_some_and(|css| css.contains("--radius-md: 2px;")));
    assert!(css["css"].as_str().is_some_and(|css| css.contains("--font-heading: Inter, sans-serif;")));

    let dark = call(&store, "designTokens", &json!({"systemId": "brand-custom", "theme": "dark"})).unwrap();
    assert_eq!(dark["theme"], "dark");
    assert!(dark["css"].as_str().is_some_and(|css| css.contains("--color-background: #111111;")));

    let again = call(
        &store,
        "mergeDesignSystem",
        &json!({"id": "brand-custom", "base": "neutral", "overrides": {"colors": {"color-accent": "#ff8800"}}}),
    )
    .unwrap();
    assert_eq!(again["swatch"]["accent"], "#ff8800");
    assert_eq!(again["versions"], 1, "the previous state became a version");
    let history = call(&store, "systemVersions", &json!({"id": "brand-custom"})).unwrap();
    assert_eq!(history["versions"].as_array().map(Vec::len), Some(1));
    let at = history["versions"][0]["at"].as_i64().expect("an at");
    let restored = call(&store, "restoreSystem", &json!({"id": "brand-custom", "at": at})).unwrap();
    assert_eq!(restored["system"]["swatch"]["accent"], "#ff0000");
}

#[test]
fn a_merge_refuses_layout_and_a_built_in_target() {
    let store = store();
    let built_in = call(
        &store,
        "mergeDesignSystem",
        &json!({"id": "neutral", "base": "neutral", "overrides": {"colors": {"color-accent": "#ff0000"}}}),
    )
    .unwrap_err()
    .to_string();
    assert!(built_in.contains("built-in design system"), "{built_in}");
    let layout = call(
        &store,
        "mergeDesignSystem",
        &json!({"id": "brand-x", "base": "neutral", "overrides": {"layout": {"space-base": "10px"}}}),
    )
    .unwrap_err()
    .to_string();
    assert!(layout.contains("colors, type and shape only"), "{layout}");
}

#[test]
fn design_tokens_answer_the_theme_asked_for_and_keep_the_default() {
    let store = store();
    let light = call(&store, "designTokens", &json!({})).unwrap();
    assert_eq!(light["theme"], "light");
    assert!(light["css"].as_str().is_some_and(|css| css.contains("color-scheme: light;")));

    let dark = call(&store, "designTokens", &json!({"theme": "dark"})).unwrap();
    assert_eq!(dark["theme"], "dark");
    let css = dark["css"].as_str().expect("css");
    assert!(css.contains("color-scheme: dark;"), "{css}");
    assert!(!css.contains("--color-background: #ffffff;"), "{css}");

    let terminal = call(&store, "designTokens", &json!({"systemId": "terminal"})).unwrap();
    assert_eq!(terminal["theme"], "dark", "a dark system answers its own theme by default");
    let terminal_light = call(&store, "designTokens", &json!({"systemId": "terminal", "theme": "light"})).unwrap();
    assert_eq!(terminal_light["theme"], "light");
    assert!(terminal_light["css"].as_str().is_some_and(|css| css.contains("color-scheme: light;")));

    let bad = call(&store, "designTokens", &json!({"theme": "blue"})).unwrap_err().to_string();
    assert!(bad.contains("unknown theme blue"), "{bad}");
}

#[test]
fn design_tokens_can_answer_style_dictionary_json() {
    let value = call(&store(), "designTokens", &json!({"format": "style-dictionary", "theme": "dark"})).unwrap();
    assert_eq!(value["format"], "style-dictionary");
    assert_eq!(value["theme"], "dark");
    assert_eq!(value["tokens"]["color"]["accent"]["type"], "color");
    assert_eq!(value["tokens"]["font"]["heading"]["type"], "fontFamily");
    assert!(value["tokens"]["color"]["background"]["value"].as_str().is_some_and(|color| color.starts_with('#')));
    let unknown = call(&store(), "designTokens", &json!({"format": "sass"})).unwrap_err().to_string();
    assert!(unknown.contains("unknown token format sass"), "{unknown}");
}

#[test]
fn design_tokens_can_answer_tailwind_swift_kotlin_and_figma_variables() {
    let store = store();
    let tailwind = call(&store, "designTokens", &json!({"format": "tailwind"})).unwrap();
    assert_eq!(tailwind["format"], "tailwind");
    assert_eq!(tailwind["filename"], "tailwind.config.js");
    assert_eq!(tailwind["systemId"], "neutral");
    assert!(tailwind["css"].as_str().is_some_and(|css| css.contains("module.exports = {")));

    let swift = call(&store, "designTokens", &json!({"format": "swift", "theme": "dark"})).unwrap();
    assert_eq!(swift["format"], "swift");
    assert_eq!(swift["filename"], "DesignTokens.swift");
    assert_eq!(swift["theme"], "dark");
    assert!(swift["code"].as_str().is_some_and(|code| code.contains("enum DesignTokens {")));

    let kotlin = call(&store, "designTokens", &json!({"format": "kotlin"})).unwrap();
    assert_eq!(kotlin["format"], "kotlin");
    assert_eq!(kotlin["filename"], "DesignTokens.kt");
    assert!(kotlin["code"].as_str().is_some_and(|code| code.contains("object DesignTokens {")));

    let figma = call(&store, "designTokens", &json!({"format": "figma-variables"})).unwrap();
    assert_eq!(figma["format"], "figma-variables");
    assert_eq!(figma["filename"], "figma-variables.json");
    assert_eq!(figma["variables"]["collections"][0]["name"], "Neutral Modern");
    assert!(figma["variables"]["variables"].as_array().is_some_and(|variables| !variables.is_empty()));
    assert_eq!(call(&store, "designTokens", &json!({"format": "figma"})).unwrap()["format"], "figma-variables");
}

#[test]
fn every_system_reports_its_theme_and_its_contrast_pairs() {
    let value = call(&store(), "designSystems", &json!({})).unwrap();
    assert_eq!(value["themes"], json!(["light", "dark"]));
    let systems = value["systems"].as_array().expect("systems");
    let neutral = systems.iter().find(|system| system["id"] == "neutral").expect("neutral");
    assert_eq!(neutral["theme"], "light");
    let contrast = neutral["contrast"].as_array().expect("contrast");
    let text = contrast.iter().find(|pair| pair["name"] == "text").expect("text");
    assert_eq!(text["fg"], "color-text");
    assert_eq!(text["bg"], "color-background");
    assert!(text["ratio"].as_f64().is_some_and(|ratio| ratio >= 4.5));
    assert_eq!(text["aa"], true);
    let terminal = systems.iter().find(|system| system["id"] == "terminal").expect("terminal");
    assert_eq!(terminal["theme"], "dark");
    assert!(systems.iter().all(|system| system["contrast"].as_array().is_some_and(|pairs| !pairs.is_empty())));
}

#[test]
fn a_workspace_pin_reaches_a_bot_that_names_no_system() {
    let store = store();
    call(&store, "workspaceDesignSystem", &json!({"path": "/tmp", "systemId": "terminal"})).expect("pin");
    let cfg = bot(json!({}));
    let brief = bot_brief(&store, &cfg).expect("a brief");
    assert!(brief.contains("Terminal (terminal)"), "{brief}");
    assert!(brief.contains("pinned to Terminal (terminal)"), "{brief}");
    let own = bot(json!({"designSystem": "editorial"}));
    let brief = bot_brief(&store, &own).expect("a brief");
    assert!(brief.contains("Warm Editorial (editorial)"), "the bot wins over its workspace: {brief}");
    assert!(!brief.contains("pinned to Terminal"), "{brief}");
}

#[test]
fn a_group_pin_reaches_its_members_before_the_workspace() {
    let store = store();
    let group: BotConfig = serde_json::from_value(json!({
        "id": "g1",
        "kind": "group",
        "name": "Crew",
        "backend": "",
        "members": ["b1"],
        "designSystem": "terminal",
    }))
    .expect("a group");
    store.save_bot(&group).expect("save");
    call(&store, "workspaceDesignSystem", &json!({"path": "/tmp", "systemId": "editorial"})).expect("pin");
    let brief = bot_brief(&store, &bot(json!({}))).expect("a brief");
    assert!(brief.contains("Terminal (terminal)"), "{brief}");
    assert!(brief.contains("the group \"Crew\" (g1)"), "the profile says where it came from: {brief}");
    assert!(!brief.contains("Warm Editorial (editorial)"), "the group wins over the workspace: {brief}");
    let own = bot(json!({"designSystem": "bold"}));
    let brief = bot_brief(&store, &own).expect("a brief");
    assert!(brief.contains("Bold Display (bold)"), "the bot wins over its group: {brief}");
}

#[test]
fn a_group_can_pin_a_system_and_validate_it_like_a_bot() {
    let store = store();
    let group: BotConfig = serde_json::from_value(json!({
        "id": "g1",
        "kind": "group",
        "name": "Crew",
        "backend": "",
        "members": ["b1"],
        "designSystem": "terminal",
    }))
    .expect("a group");
    store.save_bot(&group).expect("save");
    assert!(validate(&store, &group).is_ok());
    assert_eq!(effective_system(&store, &bot(json!({}))), Some("terminal".into()));
    let mut unknown = group;
    unknown.design_system = Some("figma".into());
    assert!(validate(&store, &unknown).unwrap_err().to_string().contains("unknown design system figma"));
}
