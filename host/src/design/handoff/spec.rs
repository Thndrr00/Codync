//! `exportSpec {botId, artifactId, target}`: the artifact's component spec written as a component a
//! target project can take. Each target gets its own folder under `design-exports/<slug>/` with the
//! component file, `tokens.css` for the web targets, and a README that names the props, slots and
//! tokens. An unknown target is refused rather than guessed.
//!
//! The component renders the artifact's markup: placeholders (`{{title}}`) come from the spec, so a
//! prop is bound without this host needing a compiler or the target's own parser. Web targets read
//! the markup through `dangerouslySetInnerHTML`, `v-html` or `{@html}`; the Apple and Android
//! components wrap it in a `WKWebView` or a `WebView`, which is what renders an artifact today.

use super::{artifact_id, bot_id, slug, workspace};
use crate::design::spec::{self, ComponentSpec, Prop};
use crate::design::{library, webhooks};
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The targets this export knows; anything else is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    React,
    Vue,
    Svelte,
    SwiftUi,
    Compose,
}

impl Target {
    fn parse(value: Option<&str>) -> Result<Self> {
        let value = value
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .context("`target` is required: react, vue, svelte, swiftui or compose")?;
        match value.to_ascii_lowercase().as_str() {
            "react" => Ok(Self::React),
            "vue" => Ok(Self::Vue),
            "svelte" => Ok(Self::Svelte),
            "swiftui" => Ok(Self::SwiftUi),
            "compose" => Ok(Self::Compose),
            other => bail!("unknown export target {other}: use react, vue, svelte, swiftui or compose"),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::React => "react",
            Self::Vue => "vue",
            Self::Svelte => "svelte",
            Self::SwiftUi => "swiftui",
            Self::Compose => "compose",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::React => "a React component",
            Self::Vue => "a Vue single-file component",
            Self::Svelte => "a Svelte component",
            Self::SwiftUi => "a SwiftUI view that renders the markup in a WKWebView",
            Self::Compose => "a Compose view that renders the markup in a WebView",
        }
    }

    fn file(self, name: &str) -> String {
        match self {
            Self::React => format!("{name}.tsx"),
            Self::Vue => format!("{name}.vue"),
            Self::Svelte => format!("{name}.svelte"),
            Self::SwiftUi => format!("{name}View.swift"),
            Self::Compose => format!("{name}.kt"),
        }
    }

    fn component(self, spec: &ComponentSpec) -> String {
        match self {
            Self::React => react(spec),
            Self::Vue => vue(spec),
            Self::Svelte => svelte(spec),
            Self::SwiftUi => swiftui(spec),
            Self::Compose => compose(spec),
        }
    }
}

/// `exportSpec`: the folder, the files it wrote and what a client can show.
pub(super) async fn export_spec(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let id = artifact_id(b)?;
    let target = Target::parse(b["target"].as_str())?;
    let artifact = library::published(hub, bot, id)?;
    let document = library::read_html(&artifact)?;
    let component = spec::parse(&document, &artifact.title);
    ensure!(!component.markup.is_empty(), "this artifact has no markup to export");
    let workspace = workspace(hub, bot)?;
    let folder = workspace.path.join("design-exports").join(slug(&artifact.title));
    std::fs::create_dir_all(&folder).with_context(|| format!("creating {}", folder.display()))?;

    let mut files = vec![write(&folder, &target.file(&component.name), &target.component(&component))?];
    if !matches!(target, Target::SwiftUi | Target::Compose) {
        files.push(write(&folder, "tokens.css", &token_css(&component))?);
    }
    let readme = readme(&component, target, &artifact.id, &artifact.title, &files);
    files.push(write(&folder, "README.md", &readme)?);

    webhooks::notify(&hub.store, webhooks::Event::Export, bot, &artifact.id);
    let names: Vec<String> = files
        .iter()
        .map(|path| path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default())
        .collect();
    Ok(serde_json::json!({
        "target": target.name(),
        "artifactId": artifact.id,
        "name": component.name,
        "path": folder.to_string_lossy(),
        "files": names,
    }))
}

fn write(folder: &Path, name: &str, content: &str) -> Result<PathBuf> {
    let path = folder.join(name);
    std::fs::write(&path, content).with_context(|| format!("writing {}", path.display()))?;
    Ok(path)
}

fn token_css(spec: &ComponentSpec) -> String {
    let mut out = String::from("/* The artifact's custom properties. */\n:root {\n");
    for (name, value) in &spec.tokens {
        out.push_str(&format!("    {name}: {value};\n"));
    }
    out.push_str("}\n");
    out
}

fn ts_type(kind: &str) -> &'static str {
    match kind {
        "number" => "number",
        "boolean" => "boolean",
        _ => "string",
    }
}

fn literal(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".to_owned())
}

fn js_template(markup: &str) -> String {
    markup.replace('\\', "\\\\").replace('`', "\\`").replace("${", "\\${")
}

fn fallback(prop: &Prop) -> Value {
    match prop.kind {
        "number" => serde_json::json!(0),
        "boolean" => serde_json::json!(false),
        _ => serde_json::json!(""),
    }
}

/// `default` for a prop, or the empty value its type starts at.
fn default_of(prop: &Prop) -> Value {
    prop.default.clone().unwrap_or_else(|| fallback(prop))
}

const REACT: &str = r#"// Generated by Codync from an artifact's component spec.
import "./tokens.css";

const TEMPLATE = `@TEMPLATE@`;

@TYPES@
@DEFAULTS@

export function @NAME@(props: @NAME@Props) {
    const values = { ...defaults, ...props } as Record<string, unknown>;
    const html = TEMPLATE.replace(/\{\{(\w+)\}\}/g, (_, key: string) => String(values[key] ?? ""));
    return <div className="@CLASS@" dangerouslySetInnerHTML={{ __html: html }} />;
}
"#;

fn react(spec: &ComponentSpec) -> String {
    let name = &spec.name;
    let types = if spec.props.is_empty() {
        format!("export type {name}Props = Record<string, unknown>;")
    } else {
        let mut out = format!("export type {name}Props = {{\n");
        for prop in &spec.props {
            out.push_str(&format!("    {}?: {};\n", prop.name, ts_type(prop.kind)));
        }
        out.push_str("};");
        out
    };
    let defaults = if spec.props.is_empty() {
        format!("export const defaults: {name}Props = {{}};")
    } else {
        let mut out = format!("export const defaults: {name}Props = {{\n");
        for prop in &spec.props {
            out.push_str(&format!("    {}: {},\n", prop.name, literal(&default_of(prop))));
        }
        out.push_str("};");
        out
    };
    REACT
        .replace("@TYPES@", &types)
        .replace("@DEFAULTS@", &defaults)
        .replace("@NAME@", name)
        .replace("@CLASS@", &slug(name))
        .replace("@TEMPLATE@", &js_template(&spec.markup))
}

const VUE: &str = r#"<!-- Generated by Codync from an artifact's component spec. -->
<template>
    <div class="@CLASS@" v-html="html" />
</template>

<script setup lang="ts">
import { computed } from "vue";
import "./tokens.css";

const TEMPLATE = `@TEMPLATE@`;

@TYPES@

@PROPS@

const html = computed(() =>
    TEMPLATE.replace(/\{\{(\w+)\}\}/g, (_, key: string) => String((props as Record<string, unknown>)[key] ?? "")),
);
</script>
"#;

fn vue(spec: &ComponentSpec) -> String {
    let name = &spec.name;
    let types = if spec.props.is_empty() {
        "type @NAME@Props = Record<string, unknown>;".replace("@NAME@", name)
    } else {
        let mut out = format!("interface {name}Props {{\n");
        for prop in &spec.props {
            out.push_str(&format!("    {}?: {};\n", prop.name, ts_type(prop.kind)));
        }
        out.push_str("}");
        out
    };
    let props = if spec.props.is_empty() {
        format!("const props = defineProps<{name}Props>();")
    } else {
        let mut out = format!("const props = withDefaults(defineProps<{name}Props>(), {{\n");
        for prop in &spec.props {
            out.push_str(&format!("    {}: {},\n", prop.name, literal(&default_of(prop))));
        }
        out.push_str("});");
        out
    };
    VUE.replace("@TYPES@", &types)
        .replace("@PROPS@", &props)
        .replace("@NAME@", name)
        .replace("@CLASS@", &slug(name))
        .replace("@TEMPLATE@", &js_template(&spec.markup))
}

const SVELTE: &str = r#"<!-- Generated by Codync from an artifact's component spec. -->
<script lang="ts">
    import "./tokens.css";

@SCRIPT@    const TEMPLATE = `@TEMPLATE@`;

    $: html = TEMPLATE.replace(/\{\{(\w+)\}\}/g, (_, key: string) =>
        String(({ @NAMES@ } as Record<string, unknown>)[key] ?? ""),
    );
</script>

<div class="@CLASS@">{@html html}</div>
"#;

fn svelte(spec: &ComponentSpec) -> String {
    let mut script = String::new();
    for prop in &spec.props {
        script.push_str(&format!(
            "    export let {}: {} = {};\n",
            prop.name,
            ts_type(prop.kind),
            literal(&default_of(prop))
        ));
    }
    if !script.is_empty() {
        script.push('\n');
    }
    let names: Vec<&str> = spec.props.iter().map(|prop| prop.name.as_str()).collect();
    SVELTE
        .replace("@SCRIPT@", &script)
        .replace("@NAMES@", &names.join(", "))
        .replace("@CLASS@", &slug(&spec.name))
        .replace("@TEMPLATE@", &js_template(&spec.markup))
}

const SWIFT: &str = r#"// Generated by Codync from an artifact's component spec.
import SwiftUI
import WebKit

struct @NAME@View: View {
@VARS@
    var body: some View {
        ArtifactWebView(html: render())
    }

    private func render() -> String {
        @RENDER@
    }

    private static let template = @TEMPLATE@
}

private struct ArtifactWebView: UIViewRepresentable {
    let html: String

    func makeUIView(context: Context) -> WKWebView {
        let view = WKWebView()
        view.isOpaque = false
        view.loadHTMLString(html, baseURL: nil)
        return view
    }

    func updateUIView(_ view: WKWebView, context: Context) {
        view.loadHTMLString(html, baseURL: nil)
    }
}
"#;

fn swift_type(kind: &str) -> &'static str {
    match kind {
        "number" => "Double",
        "boolean" => "Bool",
        _ => "String",
    }
}

fn swiftui(spec: &ComponentSpec) -> String {
    let mut vars = String::new();
    for prop in &spec.props {
        vars.push_str(&format!(
            "    var {}: {} = {}\n",
            prop.name,
            swift_type(prop.kind),
            swift_literal(&default_of(prop))
        ));
    }
    if !vars.is_empty() {
        vars.push('\n');
    }
    let render = if spec.props.is_empty() {
        "Self.template".to_owned()
    } else {
        let mut out = String::from("Self.template");
        for prop in &spec.props {
            let name = prop.name.as_str();
            let token = format!("{{{{{name}}}}}");
            out.push_str(&format!("\n            .replacingOccurrences(of: \"{token}\", with: {name})"));
        }
        out
    };
    SWIFT
        .replace("@NAME@", &spec.name)
        .replace("@VARS@", &vars)
        .replace("@RENDER@", &render)
        .replace("@TEMPLATE@", &swift_template(&spec.markup))
}

fn swift_literal(value: &Value) -> String {
    match value {
        Value::Bool(value) => value.to_string(),
        Value::Number(number) => number.to_string(),
        _ => swift_string(value.as_str().unwrap_or_default()),
    }
}

fn swift_string(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// A raw multi-line string, or an escaped one when the markup would close it early.
fn swift_template(markup: &str) -> String {
    if markup.contains("\"\"\"#") { swift_string(markup) } else { format!("#\"\"\"\n{markup}\n\"\"\"#") }
}

const COMPOSE: &str = r#"// Generated by Codync from an artifact's component spec.
package com.codync.export

import android.webkit.WebView
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView

@Composable
fun @NAME@View(modifier: Modifier = Modifier@ARGS@) {
    val html = @HTML@
    AndroidView(
        modifier = modifier,
        factory = { context ->
            WebView(context).apply {
                loadDataWithBaseURL(null, html, "text/html", "utf-8", null)
            }
        },
    )
}

private val TEMPLATE: String = @TEMPLATE@
"#;

fn kotlin_literal(value: &Value) -> String {
    match value {
        Value::Bool(value) => value.to_string(),
        Value::Number(number) => number.to_string(),
        _ => kotlin_string(value.as_str().unwrap_or_default()),
    }
}

fn kotlin_string(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '$' => out.push_str("\\$"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn kotlin_type(kind: &str) -> &'static str {
    match kind {
        "number" => "Double",
        "boolean" => "Boolean",
        _ => "String",
    }
}

fn compose(spec: &ComponentSpec) -> String {
    let mut args = String::new();
    for prop in &spec.props {
        args.push_str(&format!(", {}: {} = {}", prop.name, kotlin_type(prop.kind), kotlin_literal(&default_of(prop))));
    }
    let html = if spec.props.is_empty() {
        "TEMPLATE".to_owned()
    } else {
        let mut out = String::from("TEMPLATE");
        for prop in &spec.props {
            let name = prop.name.as_str();
            let token = format!("{{{{{name}}}}}");
            out.push_str(&format!("\n        .replace(\"{token}\", {name})"));
        }
        out
    };
    COMPOSE
        .replace("@NAME@", &spec.name)
        .replace("@ARGS@", &args)
        .replace("@HTML@", &html)
        .replace("@TEMPLATE@", &kotlin_string(&spec.markup))
}

fn readme(spec: &ComponentSpec, target: Target, artifact: &str, title: &str, files: &[PathBuf]) -> String {
    let mut out = format!(
        "# {}\n\nExported from the Codync artifact `{artifact}` (\"{}\") as {}.\n\n## Files\n\n",
        spec.name,
        title.replace('`', "'"),
        target.description()
    );
    for path in files {
        let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        out.push_str(&format!("- `{name}`\n"));
    }
    out.push_str("\n## Props\n\n");
    if spec.props.is_empty() {
        out.push_str("This component takes no props.\n");
    } else {
        out.push_str("| Name | Type | Default |\n| --- | --- | --- |\n");
        for prop in &spec.props {
            out.push_str(&format!(
                "| `{}` | {} | `{}` |\n",
                prop.name,
                prop.kind,
                literal(&default_of(prop)).replace('`', "'")
            ));
        }
    }
    out.push_str("\n## Slots\n\n");
    if spec.slots.is_empty() {
        out.push_str("This component declares no slots.\n");
    } else {
        for slot in &spec.slots {
            out.push_str(&format!("- `{slot}`\n"));
        }
    }
    out.push_str("\n## Tokens\n\n");
    if spec.tokens.is_empty() {
        out.push_str("The artifact defined no custom properties.\n");
    } else {
        for (name, value) in &spec.tokens {
            out.push_str(&format!("- `{name}`: `{}`\n", value.replace('`', "'")));
        }
    }
    out.push_str(
        "\n## Markup\n\nThe page's markup is kept as written. A `data-prop` element became a `{{name}}` placeholder, and the component replaces each placeholder with that prop before rendering.\n",
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn example() -> ComponentSpec {
        spec::parse(
            r#"<body><h1 data-prop="title">Q1 Report</h1><p data-prop="count" data-prop-type="number">3</p></body>"#,
            "Q1 report",
        )
    }

    #[test]
    fn each_target_declares_its_props_and_renders_the_markup() {
        let component = example();
        let react = react(&component);
        assert!(react.contains("export function Q1Report"));
        assert!(react.contains("title?: string"));
        assert!(react.contains("count?: number"));
        assert!(react.contains("{{title}}"));
        assert!(react.contains("dangerouslySetInnerHTML"));

        let vue = vue(&component);
        assert!(vue.contains("withDefaults(defineProps<Q1ReportProps>()"));
        assert!(vue.contains("v-html=\"html\""));

        let svelte = svelte(&component);
        assert!(svelte.contains("export let title: string = \"Q1 Report\";"));
        assert!(svelte.contains("{@html html}"));

        let swift = swiftui(&component);
        assert!(swift.contains("struct Q1ReportView: View"));
        assert!(swift.contains("var count: Double = 3.0"));
        assert!(swift.contains(".replacingOccurrences(of: \"{{title}}\", with: title)"));
        assert!(swift.contains("WKWebView"));

        let compose = compose(&component);
        assert!(compose.contains("fun Q1ReportView(modifier: Modifier = Modifier, title: String = \"Q1 Report\""));
        assert!(compose.contains(".replace(\"{{count}}\", count)"));
        assert!(compose.contains("loadDataWithBaseURL"));
    }

    #[test]
    fn a_target_is_named_exactly_and_an_unknown_one_is_refused() {
        assert_eq!(Target::parse(Some("Svelte")).unwrap(), Target::Svelte);
        assert_eq!(Target::parse(Some("swiftui")).unwrap(), Target::SwiftUi);
        assert!(Target::parse(Some("angular")).is_err());
        assert!(Target::parse(None).is_err());
    }

    #[test]
    fn a_readme_names_every_file_prop_slot_and_token() {
        let component =
            spec::parse("<body><h1 data-prop=\"title\">Hi</h1></body><style>:root{--gap: 8px}</style>", "Card");
        let files = vec![PathBuf::from("Card.tsx"), PathBuf::from("tokens.css")];
        let text = readme(&component, Target::React, "artifact-id", "Card", &files);
        assert!(text.contains("# Card"));
        assert!(text.contains("`Card.tsx`"));
        assert!(text.contains("| `title` | string | `\"Hi\"` |"));
        assert!(text.contains("`children`"));
        assert!(text.contains("--gap"));
        assert!(text.contains("{{name}}"));
        assert_eq!(react(&component).matches("@").count(), 0, "no template markers survive");
    }

    #[test]
    fn a_component_without_props_is_still_whole() {
        let component = spec::parse("<body><h1>Hi</h1></body>", "Card");
        let react = react(&component);
        assert!(react.contains("export type CardProps = Record<string, unknown>;"));
        assert!(react.contains("export const defaults: CardProps = {};"));
        let compose = compose(&component);
        assert!(compose.contains("val html = TEMPLATE"));
        assert!(compose.contains("fun CardView(modifier: Modifier = Modifier)"));
        assert_eq!(json!(component.name), json!("Card"));
    }
}
