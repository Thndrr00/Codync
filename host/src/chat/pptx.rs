//! `PowerPoint` exports: `exportPptx` turns a deck artifact's manifest into a `.pptx` with
//! pptxgenjs when it is already resolvable, and otherwise hands the bot the python-pptx skill.
//!
//! Nothing is installed: a missing package is a fallback, not a download. The artifact is the
//! source of truth, so the slide order, titles and notes are copied as they are.

use crate::chat::artifacts::{Artifact, ArtifactKind, get};
use crate::hub::Hub;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Methods this module answers (see `api::dispatch`), for the desktop's own export button.
pub const METHODS: &[&str] = &["exportPptx"];
/// The `chat` server's `PowerPoint` tool.
pub const TOOLS: [&str; 1] = ["exportPptx"];

const MAX_EXPORT: Duration = Duration::from_mins(3);

pub fn tools() -> [Value; 1] {
    [json!({
        "name": "exportPptx",
        "description": "Export one of your deck artifacts to a PowerPoint file (.pptx) and share it in your chat. The slides, titles, order and speaker notes come from the deck's manifest. Uses pptxgenjs when it is already available to Node; otherwise it returns fallback: true with the python-pptx instructions to follow. Nothing is installed automatically.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "artifactId": {"type": "string", "description": "The deck's id, from list_artifacts or its card."},
                "out": {"type": "string", "description": "Optional .pptx name or path inside your workspace; the host adds .pptx when it is missing (default slides-<time>.pptx)."}
            },
            "required": ["artifactId"]
        },
        "annotations": {"readOnlyHint": false, "idempotentHint": false}
    })]
}

/// `exportPptx {botId, artifactId, out?}` through the API.
pub async fn api_call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "exportPptx" => {
            let bot = b["botId"].as_str().filter(|bot| !bot.is_empty()).context("botId is required")?;
            export(hub, bot, b).await
        }
        other => bail!("unknown PowerPoint method {other}"),
    }
}

/// `exportPptx {artifactId, out?}` for the bot in its own chat.
pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "exportPptx" => export(hub, bot, args).await,
        other => bail!("unknown PowerPoint tool: {other}"),
    }
}

async fn export(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let id = artifact_id(args)?;
    let artifact = get(&hub.store, bot, id).ok_or_else(|| anyhow!("no artifact {id}: list_artifacts shows yours"))?;
    ensure!(
        artifact.kind == ArtifactKind::Deck,
        "only a deck can be exported to PowerPoint; publish this page as a deck first"
    );
    ensure!(!artifact.slides.is_empty(), "this deck has no slides to export");
    let out = output_name(args, "pptx")?;
    let (cwd, _) = crate::chat::media::bot(hub, bot, "PowerPoint files")?;
    let Some(package) = find_pptxgenjs() else {
        return Ok(fallback_answer(
            "pptxgenjs isn't available to Node on this computer, so the host can't build the file.",
        ));
    };
    let Some(node) = crate::agent::backends::which("node") else {
        return Ok(fallback_answer("Node.js isn't on this computer's PATH, so pptxgenjs can't run."));
    };
    let target = crate::chat::media::target_file(&cwd, out.as_deref(), "slides", "pptx")?;
    let scratch = crate::chat::media::Scratch::new("pptx")?;
    let deck = scratch.path().join("deck.json");
    std::fs::write(&deck, serde_json::to_vec(&deck_json(&artifact))?)
        .with_context(|| format!("writing {}", deck.display()))?;
    let script = scratch.path().join("export.js");
    std::fs::write(&script, SCRIPT).with_context(|| format!("writing {}", script.display()))?;
    let mut command = tokio::process::Command::new(&node);
    command.arg(&script).arg(&deck).arg(&target).env("NODE_PATH", node_path(&package));
    let (success, stderr) = crate::chat::media::run_command(command, MAX_EXPORT, "the PowerPoint export").await?;
    if !success {
        let _ = std::fs::remove_file(&target);
        if module_load_failure(&stderr) {
            return Ok(fallback_answer("pptxgenjs is installed but Node couldn't load it."));
        }
        bail!("pptxgenjs couldn't write the PowerPoint: {}", brief(&stderr));
    }
    let size = std::fs::metadata(&target).with_context(|| format!("reading {}", target.display()))?.len();
    ensure!(size > 0, "pptxgenjs didn't write the PowerPoint");
    let attachment =
        crate::chat::outbox::call(hub, bot, "send_file", &json!({"path": target.display().to_string()})).await;
    let mut answer = json!({
        "path": target.display().to_string(),
        "size": size,
        "title": artifact.title,
        "slides": artifact.slides.len(),
        "attached": attachment.is_ok(),
        "fallback": false,
    });
    if let Err(error) = attachment {
        answer["attachmentError"] =
            format!("the PowerPoint was written, but it couldn't be shared in the chat: {error:#}").into();
    }
    Ok(answer)
}

fn artifact_id(args: &Value) -> Result<&str> {
    match args.get("artifactId") {
        Some(Value::String(value)) if !value.trim().is_empty() => Ok(value.trim()),
        Some(Value::String(_) | Value::Null) | None => bail!("artifactId is required"),
        Some(_) => bail!("artifactId must be a string"),
    }
}

fn output_name(args: &Value, extension: &str) -> Result<Option<String>> {
    let value = match args.get("out") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(value)) if value.trim().is_empty() => return Ok(None),
        Some(Value::String(value)) => value.trim(),
        Some(_) => bail!("out must be a string"),
    };
    let suffix = format!(".{extension}");
    Ok(Some(if value.to_ascii_lowercase().ends_with(&suffix) { value.to_owned() } else { format!("{value}{suffix}") }))
}

/// The deck manifest the script reads: the artifact's title and its slides' titles and notes.
fn deck_json(artifact: &Artifact) -> Value {
    json!({
        "title": artifact.title,
        "slides": artifact.slides.iter().map(|slide| json!({
            "title": slide.title,
            "notes": slide.notes,
        })).collect::<Vec<_>>(),
    })
}

/// The fallback the bot follows itself: the bundled deck-export skill (python-pptx).
fn fallback_answer(reason: &str) -> Value {
    let prompt = crate::market::design_skills::skill_details("design/deck-export")
        .ok()
        .and_then(|details| details["markdown"].as_str().map(str::to_owned))
        .unwrap_or_else(|| {
            "Export the deck with python-pptx: one slide per manifest slide, keeping its title and \
             speaker notes unchanged, then share the .pptx with send_file."
                .to_owned()
        });
    json!({"fallback": true, "reason": reason, "prompt": prompt})
}

/// The Node package directory, when one is installed for the desktop app or globally.
fn find_pptxgenjs() -> Option<PathBuf> {
    find_in(&candidates())
}

fn find_in(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|dir| dir.join("package.json").is_file()).cloned()
}

fn candidates() -> Vec<PathBuf> {
    let mut all = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().take(6) {
            all.push(ancestor.join("node_modules").join("pptxgenjs"));
            all.push(ancestor.join("app.asar.unpacked").join("node_modules").join("pptxgenjs"));
            all.push(ancestor.join("resources").join("app.asar.unpacked").join("node_modules").join("pptxgenjs"));
            all.push(
                ancestor
                    .join("Contents")
                    .join("Resources")
                    .join("app.asar.unpacked")
                    .join("node_modules")
                    .join("pptxgenjs"),
            );
            all.push(ancestor.join("apps").join("desktop").join("node_modules").join("pptxgenjs"));
        }
    }
    // The desktop app's dependencies in a development checkout.
    if let Some(root) = Path::new(env!("CARGO_MANIFEST_DIR")).parent() {
        all.push(root.join("apps").join("desktop").join("node_modules").join("pptxgenjs"));
    }
    // Codync's own global prefix, then the computer's global installs.
    all.push(crate::service::data_dir().join("node").join("global").join("node_modules").join("pptxgenjs"));
    if let Some(prefix) = std::env::var_os("npm_config_prefix") {
        all.push(PathBuf::from(prefix).join("node_modules").join("pptxgenjs"));
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        all.push(PathBuf::from(appdata).join("npm").join("node_modules").join("pptxgenjs"));
    }
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        all.push(PathBuf::from(home).join(".npm-global").join("lib").join("node_modules").join("pptxgenjs"));
    }
    // nvm keeps each Node's globals beside its bin folder.
    if let Some(bin) = std::env::var_os("NVM_BIN") {
        let bin = PathBuf::from(bin);
        if let Some(version) = bin.parent() {
            all.push(version.join("lib").join("node_modules").join("pptxgenjs"));
        }
    }
    for root in ["/usr/local/lib/node_modules", "/usr/lib/node_modules", "/opt/homebrew/lib/node_modules"] {
        all.push(Path::new(root).join("pptxgenjs"));
    }
    all
}

/// `NODE_PATH` with the package's `node_modules` first, so the script's `require` finds it.
fn node_path(package: &Path) -> std::ffi::OsString {
    let modules = package.parent().unwrap_or(package);
    let mut dirs = vec![modules.to_path_buf()];
    if let Some(existing) = std::env::var_os("NODE_PATH") {
        dirs.extend(std::env::split_paths(&existing));
    }
    std::env::join_paths(dirs).unwrap_or_else(|_| modules.as_os_str().to_owned())
}

/// Whether Node failed to load the package itself, which is a fallback rather than a bad deck.
fn module_load_failure(stderr: &str) -> bool {
    let lowered = stderr.to_ascii_lowercase();
    ["cannot find module 'pptxgenjs'", "err_require_esm", "cannot find package 'pptxgenjs'"]
        .iter()
        .any(|reason| lowered.contains(reason))
}

/// A short one-line reason from Node's error output.
fn brief(stderr: &str) -> String {
    let text = stderr.trim();
    if text.is_empty() {
        return "no details".to_owned();
    }
    let mut brief: String = text.lines().take(4).collect::<Vec<_>>().join(" ");
    if brief.chars().count() > 400 {
        brief = brief.chars().take(400).collect();
        brief.push('…');
    }
    brief
}

/// The small `CommonJS` script: one slide and one section per manifest slide.
const SCRIPT: &str = r#"
const fs = require("fs");
const pptxgen = require("pptxgenjs");

async function main() {
    const [deckPath, out] = process.argv.slice(2);
    const deck = JSON.parse(fs.readFileSync(deckPath, "utf8"));
    const pptx = new pptxgen();
    pptx.layout = "LAYOUT_WIDE";
    pptx.author = "Codync";
    pptx.title = deck.title || "Deck";
    pptx.subject = "Exported from a Codync deck";

    for (const item of deck.slides || []) {
        if (typeof pptx.addSection === "function") {
            pptx.addSection({ title: String(item.title || "Slide").slice(0, 255) });
        }
        const slide = pptx.addSlide();
        slide.background = { color: "FFFFFF" };
        slide.addText(item.title || "Slide", {
            x: 0.8, y: 0.7, w: 11.7, h: 1.1,
            fontSize: 30, bold: true, color: "111827", align: "left", valign: "middle",
        });
        slide.addShape(pptx.ShapeType.rect, {
            x: 0.8, y: 1.8, w: 1.2, h: 0.06,
            fill: { color: "2563EB" }, line: { color: "2563EB" },
        });
        if (item.notes) {
            slide.addNotes(String(item.notes));
        }
    }

    await pptx.writeFile({ fileName: out });
}

main().catch((error) => {
    console.error(error && error.message ? error.message : String(error));
    process.exit(1);
});
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::artifacts::Artifact;

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("codync-pptx-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn arguments_are_checked_before_a_file_is_written() {
        assert_eq!(artifact_id(&json!({"artifactId": " deck "})).unwrap(), "deck");
        for bad in [json!({}), json!({"artifactId": "  "}), json!({"artifactId": 7}), json!({"artifactId": null})] {
            assert!(artifact_id(&bad).is_err(), "accepted {bad}");
        }
        assert_eq!(output_name(&json!({}), "pptx").unwrap(), None);
        assert_eq!(output_name(&json!({"out": "review"}), "pptx").unwrap().as_deref(), Some("review.pptx"));
        assert_eq!(output_name(&json!({"out": "REVIEW.PPTX"}), "pptx").unwrap().as_deref(), Some("REVIEW.PPTX"));
        assert!(output_name(&json!({"out": false}), "pptx").is_err());
    }

    #[test]
    fn pptxgenjs_is_found_by_its_package_json() {
        let dir = scratch_dir("package");
        let package = dir.join("node_modules").join("pptxgenjs");
        std::fs::create_dir_all(&package).unwrap();
        std::fs::write(package.join("package.json"), b"{}").unwrap();
        assert_eq!(find_in(std::slice::from_ref(&package)), Some(package.clone()));
        assert_eq!(find_in(std::slice::from_ref(&dir)), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn without_pptxgenjs_the_python_fallback_is_returned() {
        let answer = fallback_answer("pptxgenjs isn't available to Node on this computer.");
        assert_eq!(answer["fallback"], true);
        assert_eq!(answer["reason"], "pptxgenjs isn't available to Node on this computer.");
        let prompt = answer["prompt"].as_str().unwrap();
        assert!(prompt.contains("python-pptx"), "the fallback names python-pptx: {prompt}");
        assert!(prompt.contains("send_file"), "the fallback says how to share the file: {prompt}");
        assert!(module_load_failure("Error: Cannot find module 'pptxgenjs'"), "a missing package falls back");
        assert!(!module_load_failure("Error: no slide layout named LAYOUT_WIDE"), "a bad export is an error");
    }

    #[test]
    fn the_manifest_is_the_artifacts_titles_and_notes() {
        let artifact: Artifact = serde_json::from_value(json!({
            "id": "deck",
            "botId": "bot",
            "title": "Quarterly review",
            "size": 1,
            "sha256": "",
            "createdAt": 0,
            "updatedAt": 0,
            "kind": "deck",
            "slides": [
                {"title": "Where we are", "notes": "Say hello"},
                {"title": "What's next"}
            ],
        }))
        .unwrap();
        let deck = deck_json(&artifact);
        assert_eq!(deck["title"], "Quarterly review");
        assert_eq!(deck["slides"][0]["title"], "Where we are");
        assert_eq!(deck["slides"][0]["notes"], "Say hello");
        assert!(deck["slides"][1]["notes"].is_null());
    }
}
