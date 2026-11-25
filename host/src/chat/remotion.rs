//! Remotion renders: `renderRemotion` runs the project's own Remotion CLI inside the bot's
//! workspace, then saves the MP4 beside the bot's work and shares it in its chat.
//!
//! Remotion is the user's dependency, never the host's: the project must have its local
//! `node_modules/.bin/remotion`, or `npx` must be able to find an installed Remotion without
//! downloading one. A missing tool fails before any work starts, with the sentence that says
//! what to install.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// The `chat` server's Remotion tool.
pub const TOOLS: [&str; 1] = ["renderRemotion"];

/// A long composition may capture thousands of frames; the host stops it after ten minutes.
const MAX_RENDER: Duration = Duration::from_mins(10);
const MAX_COMPOSITION: usize = 200;
/// One sentence, naming the one command that installs Remotion.
const INSTALL: &str = "run `npm i remotion @remotion/cli` in the project";

pub fn tools() -> [Value; 1] {
    [json!({
        "name": "renderRemotion",
        "description": "Render a Remotion composition to an MP4 in your workspace and share it in your chat. The project must already have Remotion installed (its own node_modules/.bin/remotion, or an npx-visible install); this tool never installs packages. Give the project folder, the composition id, optionally the output name (without or with .mp4), and props for the composition.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": {"type": "string", "description": "The Remotion project folder, relative to your working directory or absolute inside it."},
                "composition": {"type": "string", "description": "The composition id registered in the project."},
                "out": {"type": "string", "description": "Optional MP4 name or path inside your workspace; the host adds .mp4 when it is missing (default video-<time>.mp4)."},
                "props": {"type": "object", "description": "Optional input props for the composition, passed to Remotion as a JSON file."}
            },
            "required": ["projectPath", "composition"]
        },
        "annotations": {"readOnlyHint": false, "idempotentHint": false}
    })]
}

/// `renderRemotion {projectPath, composition, out?, props?}`.
pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "renderRemotion" => render(hub, bot, args).await,
        other => bail!("unknown Remotion tool: {other}"),
    }
}

async fn render(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let cwd = crate::chat::media::workspace(hub, bot, "Remotion renders")?;
    let project = project_dir(&cwd, path_arg(args, "projectPath")?)?;
    let composition = composition_name(args)?;
    let remotion = find_remotion(&project, crate::agent::backends::which("npx"))?;
    let out = output_name(args, "mp4")?;
    let target = crate::chat::media::target_file(&cwd, out.as_deref(), "video", "mp4")?;
    let props = props(args)?;
    let scratch = crate::chat::media::Scratch::new("remotion")?;
    let rendered = scratch.path().join("render.mp4");
    let mut command = remotion_command(&remotion);
    command.current_dir(&project).arg("render").arg(&composition).arg(&rendered);
    if let Some(props) = props {
        let file = scratch.path().join("props.json");
        std::fs::write(&file, serde_json::to_vec(&props)?).with_context(|| format!("writing {}", file.display()))?;
        command.arg(format!("--props={}", file.display()));
    }
    let (success, stderr) = crate::chat::media::run_command(command, MAX_RENDER, "Remotion").await?;
    ensure!(success, "{}", remotion_failure(&stderr));
    ensure!(
        rendered.is_file() && std::fs::metadata(&rendered).is_ok_and(|metadata| metadata.len() > 0),
        "Remotion didn't write the video"
    );
    let destination = target.clone();
    tokio::task::spawn_blocking(move || place(&rendered, &destination))
        .await
        .context("saving the Remotion video")??;
    let size = std::fs::metadata(&target).with_context(|| format!("reading {}", target.display()))?.len();
    let attachment =
        crate::chat::outbox::call(hub, bot, "send_file", &json!({"path": target.display().to_string()})).await;
    let mut answer = json!({
        "path": target.display().to_string(),
        "size": size,
        "composition": composition,
        "project": project.display().to_string(),
        "attached": attachment.is_ok(),
    });
    if let Err(error) = attachment {
        answer["attachmentError"] =
            format!("the video was rendered, but it couldn't be shared in the chat: {error:#}").into();
    }
    Ok(answer)
}

/// A named argument, trimmed and never empty.
fn path_arg<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    match args.get(key) {
        Some(Value::String(value)) if !value.trim().is_empty() => Ok(value.trim()),
        Some(Value::String(_) | Value::Null) | None => bail!("{key} is required"),
        Some(_) => bail!("{key} must be a string"),
    }
}

/// The project folder, checked inside the bot's workspace, as the bot named it (not the
/// canonicalized `\\?\` form Windows returns, which batch shims dislike).
fn project_dir(cwd: &str, requested: &str) -> Result<PathBuf> {
    let checked = crate::chat::media::workspace_file(cwd, requested, "the Remotion project")?;
    ensure!(checked.is_dir(), "the Remotion project {} isn't a folder", checked.display());
    let requested = Path::new(requested);
    Ok(if requested.is_absolute() { requested.to_owned() } else { Path::new(cwd).join(requested) })
}

fn composition_name(args: &Value) -> Result<String> {
    let value = path_arg(args, "composition")?;
    ensure!(value.len() <= MAX_COMPOSITION, "composition must be at most {MAX_COMPOSITION} bytes");
    ensure!(!value.chars().any(char::is_control), "composition can't hold control characters");
    ensure!(!value.contains(['/', '\\']), "composition must be the composition id, not a path");
    Ok(value.to_owned())
}

fn props(args: &Value) -> Result<Option<Value>> {
    match args.get("props") {
        None | Some(Value::Null) => Ok(None),
        Some(value) if value.is_object() => Ok(Some(value.clone())),
        Some(_) => bail!("props must be an object"),
    }
}

/// The requested name with the tool's extension, or `None` for a generated timestamped one.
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

/// Where Remotion runs: the project's own binary, otherwise npx (which must not install one).
#[derive(Debug, PartialEq, Eq)]
enum Remotion {
    Local(PathBuf),
    Npx(PathBuf),
}

fn find_remotion(project: &Path, npx: Option<PathBuf>) -> Result<Remotion> {
    if let Some(path) = local_binary(project) {
        return Ok(Remotion::Local(path));
    }
    match npx {
        Some(npx) => Ok(Remotion::Npx(npx)),
        None => bail!(
            "Remotion isn't installed in this project and npx isn't available: {INSTALL}; this tool never installs packages for you."
        ),
    }
}

fn local_binary(project: &Path) -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) { &["remotion.cmd", "remotion.exe", "remotion"] } else { &["remotion"] };
    names.iter().map(|name| project.join("node_modules").join(".bin").join(name)).find(|path| path.is_file())
}

/// The command that starts Remotion; Windows batch shims need `cmd /C`.
fn remotion_command(remotion: &Remotion) -> tokio::process::Command {
    match remotion {
        Remotion::Local(path) => shell_command(path),
        Remotion::Npx(path) => {
            let mut command = shell_command(path);
            command.arg("--no-install").arg("remotion");
            command
        }
    }
}

fn shell_command(program: &Path) -> tokio::process::Command {
    #[cfg(windows)]
    if program
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("cmd") || extension.eq_ignore_ascii_case("bat"))
    {
        let mut command = tokio::process::Command::new("cmd");
        command.arg("/C").arg(program);
        return command;
    }
    tokio::process::Command::new(program)
}

/// Moves the rendered file into the workspace, copying across filesystems.
fn place(rendered: &Path, target: &Path) -> Result<()> {
    if std::fs::rename(rendered, target).is_ok() {
        return Ok(());
    }
    let copied = std::fs::copy(rendered, target).with_context(|| format!("writing {}", target.display()));
    if copied.is_err() {
        let _ = std::fs::remove_file(target);
    }
    copied.map(|_| ()).with_context(|| format!("saving {}", target.display()))
}

fn remotion_failure(stderr: &str) -> String {
    let brief = brief(stderr);
    if brief.is_empty() {
        return format!(
            "Remotion couldn't render the composition: nothing was written. If it isn't installed, {INSTALL}."
        );
    }
    let lowered = brief.to_ascii_lowercase();
    if ["could not determine executable", "not found", "no such file", "enoent", "missing packages", "cannot find"]
        .iter()
        .any(|reason| lowered.contains(reason))
    {
        return format!("Remotion isn't installed in this project: {INSTALL}.");
    }
    format!("Remotion couldn't render the composition: {brief}")
}

/// A short one-line reason from Remotion's error output.
fn brief(stderr: &str) -> String {
    let text = stderr.trim();
    if text.is_empty() {
        return String::new();
    }
    let mut brief: String = text.lines().take(4).collect::<Vec<_>>().join(" ");
    if brief.chars().count() > 400 {
        brief = brief.chars().take(400).collect();
        brief.push('…');
    }
    brief
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("codync-remotion-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn arguments_are_checked_before_remotion_runs() {
        assert_eq!(composition_name(&json!({"composition": " Intro "})).unwrap(), "Intro");
        for bad in [
            json!({}),
            json!({"composition": "  "}),
            json!({"composition": 3}),
            json!({"composition": "a/b"}),
            json!({"composition": "a\nb"}),
        ] {
            assert!(composition_name(&bad).is_err(), "accepted {bad}");
        }

        assert_eq!(output_name(&json!({}), "mp4").unwrap(), None);
        assert_eq!(output_name(&json!({"out": "  "}), "mp4").unwrap(), None);
        assert_eq!(output_name(&json!({"out": "clips/intro"}), "mp4").unwrap().as_deref(), Some("clips/intro.mp4"));
        assert_eq!(output_name(&json!({"out": "clips/INTRO.MP4"}), "mp4").unwrap().as_deref(), Some("clips/INTRO.MP4"));
        assert!(output_name(&json!({"out": 3}), "mp4").is_err());

        assert!(props(&json!({})).unwrap().is_none());
        assert!(props(&json!({"props": null})).unwrap().is_none());
        assert_eq!(props(&json!({"props": {"title": "Hi"}})).unwrap().unwrap()["title"], "Hi");
        assert!(props(&json!({"props": ["not", "an", "object"]})).is_err());
    }

    #[test]
    fn missing_remotion_names_the_install_command() {
        let dir = scratch_dir("missing");
        let error = find_remotion(&dir, None).unwrap_err().to_string();
        assert!(error.contains("npm i remotion @remotion/cli"), "{error}");
        assert!(!error.contains('\n'), "{error}");
        assert!(error.contains("never installs"), "{error}");
        for said in [
            "npm error npx canceled due to missing packages",
            "Error: could not determine executable to run",
            "spawn remotion ENOENT",
        ] {
            let error = remotion_failure(said);
            assert!(error.contains("npm i remotion @remotion/cli"), "{said}: {error}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_projects_own_binary_wins_over_npx() {
        let dir = scratch_dir("local");
        let bin = dir.join("node_modules").join(".bin");
        std::fs::create_dir_all(&bin).unwrap();
        let name = if cfg!(windows) { "remotion.cmd" } else { "remotion" };
        std::fs::write(bin.join(name), b"shim").unwrap();
        let found = find_remotion(&dir, Some(PathBuf::from("npx"))).unwrap();
        assert_eq!(found, Remotion::Local(bin.join(name)));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
