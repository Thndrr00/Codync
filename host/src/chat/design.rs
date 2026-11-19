//! Built-in `chat` MCP tools for design: the projects of the local OpenDesign daemon, a site's
//! brand as an imported design system, and the five directions a bot can offer.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use serde_json::{Value, json};
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

pub const TOOLS: [&str; 6] = [
    "list_design_projects",
    "read_design_file",
    "extract_brand",
    "set_design_direction",
    "write_design_tokens",
    "open_studio",
];

/// The design source refuses anything larger, so a decoded file can't exceed it either.
const MAX_FILE: usize = 512 * 1024;

/// Where `write_design_tokens` writes when the bot names no path: a repository's usual place for its tokens.
const DEFAULT_TOKENS_PATH: &str = "design/tokens.css";

pub fn tools() -> [Value; 6] {
    [
        json!({
            "name": "list_design_projects",
            "description": "List the projects of the OpenDesign instance connected on this computer, with the id and files of each. Use one with read_design_file. Fails when the user hasn't connected OpenDesign yet.",
            "inputSchema": {"type": "object", "properties": {}},
            "annotations": {"readOnlyHint": true}
        }),
        json!({
            "name": "read_design_file",
            "description": "Read one text file of an OpenDesign project (source, styles, tokens). Files that aren't UTF-8 text are reported as binary instead of being returned.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "projectId": {"type": "string", "description": "A project id from list_design_projects."},
                    "path": {"type": "string", "description": "The file's path inside the project, for example src/App.tsx."}
                },
                "required": ["projectId", "path"]
            },
            "annotations": {"readOnlyHint": true}
        }),
        json!({
            "name": "extract_brand",
            "description": "Read a public website's brand into a design system for you: its colors, its type stack and its CSS tokens. Use it when the user says to follow a site's brand, then keep the returned brief in mind. By default it also makes that system the one your visual work follows; pass apply:false to only save it for the user to pick later.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "url": {"type": "string", "description": "The site's public https address, for example https://acme.com."},
                    "apply": {"type": "boolean", "description": "Make it the design system you follow now (default true)."}
                },
                "required": ["url"]
            },
            "annotations": {"readOnlyHint": false, "idempotentHint": false}
        }),
        json!({
            "name": "set_design_direction",
            "description": "Set the look your visual work follows to one of five named directions (editorial, swiss, warm, terminal, bold). Use it when the user asks for a direction or can't name one; the answer says which direction you picked and you must tell the user in your reply.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": {"type": "string", "description": "A direction id from designDirections: editorial, swiss, warm, terminal or bold."}
                },
                "required": ["id"]
            },
            "annotations": {"readOnlyHint": false, "idempotentHint": true}
        }),
        json!({
            "name": "write_design_tokens",
            "description": "Write the design system this bot follows as a `tokens.css` of CSS custom properties (palette, type, shape and layout) inside your workspace. Use it when the user asks to sync the design tokens into the repository; the code you write and the tokens then agree. It never replaces an existing file unless overwrite is true, and answers with the path.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "Where to write it, relative to your workspace, ending in .css (default design/tokens.css)."},
                    "overwrite": {"type": "boolean", "description": "Replace the file if it already exists (default false)."}
                }
            },
            "annotations": {"readOnlyHint": false, "idempotentHint": false}
        }),
        json!({
            "name": "open_studio",
            "description": "Where the OpenDesign studio on this computer is: its local URL, with no token, so you can tell the user where to continue by hand. Use it when the user wants to open the studio or edit there. The studio's own agent is separate from you; your design tools read its projects instead.",
            "inputSchema": {"type": "object", "properties": {}},
            "annotations": {"readOnlyHint": true}
        }),
    ]
}

pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "list_design_projects" => crate::design::source::call(hub, "designProjects", args).await,
        "read_design_file" => {
            let project_id = args["projectId"].as_str().filter(|id| !id.is_empty()).context("projectId is required")?;
            let path = args["path"].as_str().filter(|path| !path.is_empty()).context("path is required")?;
            let file = crate::design::source::call(hub, "readDesignFile", args).await?;
            only_text(project_id, path, &file)
        }
        "extract_brand" => extract_brand(hub, bot, args).await,
        "set_design_direction" => set_direction(hub, bot, args).await,
        "write_design_tokens" => write_tokens(hub, bot, args).await,
        "open_studio" => open_studio(hub),
        other => bail!("unknown design tool: {other}"),
    }
}

/// `open_studio {}`: the managed studio's local address, so a bot can tell the person where to keep
/// working. The token never leaves the host; the studio's own agent is a separate process.
fn open_studio(hub: &Arc<Hub>) -> Result<Value> {
    if let Some((url, _)) = hub.opendesign.studio() {
        return Ok(json!({
            "running": true,
            "url": url,
            "hint": "Tell the user the OpenDesign studio is open at this address; they can continue there. Its agent is separate from you.",
        }));
    }
    let state = hub.opendesign.state();
    Ok(json!({
        "running": false,
        "url": Value::Null,
        "state": state["state"],
        "hint": "The OpenDesign studio isn't running. Tell the user to turn it on in Settings → OpenDesign (desktop app), then ask again for its address.",
    }))
}

/// The design source answers `{data: base64, size}`; the agent gets the decoded text, so it never
/// has to decode base64 in its head.
fn only_text(project_id: &str, path: &str, file: &Value) -> Result<Value> {
    let encoded = file["data"].as_str().context("OpenDesign returned no file data")?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(encoded).context("decoding the design file")?;
    ensure!(bytes.len() <= MAX_FILE, "a design file can be at most 512 KiB");
    let size = bytes.len();
    Ok(match String::from_utf8(bytes) {
        Ok(text) => json!({"projectId": project_id, "path": path, "text": text, "size": size}),
        Err(_) => json!({
            "projectId": project_id,
            "path": path,
            "binary": true,
            "size": size,
            "text": format!("{path} is binary (not UTF-8 text), so its bytes aren't shown."),
        }),
    })
}

/// Reads a public site into a new design system and, unless `apply` is false, makes it the bot's.
async fn extract_brand(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let url = args["url"].as_str().filter(|url| !url.is_empty()).context("url is required")?;
    let imported = crate::design::brand::fetch(url).await?;
    crate::design::custom::save(&hub.store, &imported)?;
    let apply = args["apply"].as_bool().unwrap_or(true);
    if apply {
        set_system(hub, bot, &imported.id).await?;
    }
    Ok(json!({
        "id": imported.id,
        "name": imported.name,
        "description": imported.description,
        "swatch": imported.swatch,
        "brief": imported.brief,
        "applied": apply,
        "hint": if apply {
            "It is the design system you follow now. Tell the user it's saved as their brand, in one line."
        } else {
            "It is in the user's design systems for them to pick."
        },
    }))
}

/// `set_design_direction {id}`: saves the built-in system that comes closest to the direction.
async fn set_direction(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let id = args["id"].as_str().filter(|id| !id.is_empty()).context("id is required")?;
    let direction = crate::design::directions::get(id)
        .with_context(|| format!("unknown design direction {id}: use one of editorial, swiss, warm, terminal, bold"))?;
    let system = crate::design::get(direction.system).expect("a direction names a built-in system");
    set_system(hub, bot, system.id).await?;
    Ok(json!({
        "direction": direction.name,
        "designSystem": {"id": system.id, "name": system.name},
        "say": format!("Tell the user which direction you picked: {}, which follows {}.", direction.name, system.name),
    }))
}

/// Saves `system` as the bot's design system (a built-in id or an imported one).
async fn set_system(hub: &Arc<Hub>, bot: &str, system: &str) -> Result<()> {
    let patch = json!({"id": bot, "designSystem": system});
    let hub = hub.clone();
    tokio::task::spawn_blocking(move || hub.update_bot(&patch)).await??;
    Ok(())
}

/// `write_design_tokens {path?, overwrite?}`: the bot's design system as `tokens.css` in its workspace, so the code
/// it writes and the tokens agree. Answers with the path; refuses to replace a file unless `overwrite` is true.
async fn write_tokens(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("unknown bot")?;
    ensure!(!row.config.is_group(), "a group has no workspace to write tokens in");
    let system = row
        .config
        .design_system
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .context("this bot follows no design system yet; the user picks one first")?;
    let (name, css) = crate::design::tokens_css(&hub.store, system)?;
    let path = tokens_path(&row.config.cwd, args["path"].as_str())?;
    let overwrite = args["overwrite"].as_bool().unwrap_or(false);
    let shown = path.display().to_string();
    let bytes = css.len();
    tokio::task::spawn_blocking(move || write_tokens_file(&path, &css, overwrite)).await??;
    Ok(json!({
        "path": shown,
        "systemId": system,
        "name": name,
        "bytes": bytes,
        "hint": "The tokens are in the file named by path: read it for every token name, and commit it with the change that uses it.",
    }))
}

/// Where `path` (default `design/tokens.css`) lands: inside the bot's folder, never above it.
pub(crate) fn tokens_path(cwd: &str, requested: Option<&str>) -> Result<PathBuf> {
    ensure!(!cwd.trim().is_empty(), "this bot has no folder yet");
    let relative = requested.map(str::trim).filter(|path| !path.is_empty()).unwrap_or(DEFAULT_TOKENS_PATH);
    ensure!(relative.len() <= 512, "path must be at most 512 bytes");
    let relative = Path::new(relative);
    ensure!(!relative.is_absolute(), "path must be relative to your workspace");
    ensure!(
        relative.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir)),
        "path can't leave your workspace"
    );
    ensure!(
        relative.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("css")),
        "path must name a .css file"
    );
    Ok(Path::new(cwd).join(relative))
}

/// Blocking: writes `css` whole, making its folders; an existing file stays unless `overwrite`.
fn write_tokens_file(path: &Path, css: &str, overwrite: bool) -> Result<()> {
    let parent = path.parent().context("tokens path has no folder")?;
    std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true);
    if overwrite {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    let mut file = options.open(path).with_context(|| {
        format!("writing {} (an existing file stays unless overwrite is true)", path.display())
    })?;
    file.write_all(css.as_bytes())?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::identity::Identity;
    use crate::store::Store;

    #[test]
    fn tools_name_what_each_one_needs() {
        let tools = tools();
        let names: Vec<&str> = tools.iter().filter_map(|tool| tool["name"].as_str()).collect();
        assert_eq!(names, TOOLS);
        assert!(tools[0]["inputSchema"]["properties"].as_object().is_some_and(|properties| properties.is_empty()));
        assert!(tools[0]["inputSchema"].get("required").is_none());
        assert_eq!(tools[1]["inputSchema"]["required"], json!(["projectId", "path"]));
        assert_eq!(tools[1]["inputSchema"]["properties"]["projectId"]["type"], "string");
        assert_eq!(tools[1]["inputSchema"]["properties"]["path"]["type"], "string");
        assert_eq!(tools[2]["inputSchema"]["required"], json!(["url"]));
        assert_eq!(tools[3]["inputSchema"]["required"], json!(["id"]));
        // Writing the tokens needs nothing but the file's place: both fields are optional.
        assert_eq!(tools[4]["name"], "write_design_tokens");
        assert_eq!(tools[4]["inputSchema"]["properties"]["path"]["type"], "string");
        assert_eq!(tools[4]["inputSchema"]["properties"]["overwrite"]["type"], "boolean");
        assert!(tools[4]["inputSchema"].get("required").is_none());
        // The studio's address needs nothing and never carries its token.
        assert_eq!(tools[5]["name"], "open_studio");
        assert!(tools[5]["inputSchema"]["properties"].as_object().is_some_and(|properties| properties.is_empty()));
        assert!(tools[5]["inputSchema"].get("required").is_none());
    }

    #[tokio::test]
    async fn tokens_are_written_to_the_workspace_and_never_replaced_by_accident() {
        let dir = std::env::temp_dir().join(format!("codync-design-tokens-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let cfg: crate::store::BotConfig = serde_json::from_value(json!({
            "id": "b1", "name": "Designer", "cwd": dir.display().to_string(), "designSystem": "terminal"
        }))
        .unwrap();
        store.save_bot(&cfg).unwrap();
        let hub =
            Hub::new(store, "design-tokens-test".into(), Identity::load_or_create(&dir).unwrap(), "test".into(), 0);
        let answer = call(&hub, "b1", "write_design_tokens", &json!({})).await.unwrap();
        let path = std::path::PathBuf::from(answer["path"].as_str().unwrap());
        assert_eq!(path, dir.join("design").join("tokens.css"));
        assert_eq!(answer["systemId"], "terminal");
        let css = std::fs::read_to_string(&path).unwrap();
        assert!(css.contains("--color-accent: #7ee787;"), "{css}");

        let again = call(&hub, "b1", "write_design_tokens", &json!({})).await.unwrap_err().to_string();
        assert!(again.contains("overwrite is true"), "{again}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), css, "the known file stays");
        call(&hub, "b1", "write_design_tokens", &json!({"overwrite": true})).await.unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), css, "overwriting writes the same sheet");

        let nested = call(&hub, "b1", "write_design_tokens", &json!({"path": "src/styles/tokens.css"})).await.unwrap();
        assert!(std::path::PathBuf::from(nested["path"].as_str().unwrap()).is_file(), "folders are made");

        for (path, why) in [("../outside.css", "leave your workspace"), ("tokens.txt", "a .css file")] {
            let refused = call(&hub, "b1", "write_design_tokens", &json!({"path": path})).await.unwrap_err().to_string();
            assert!(refused.contains(why), "{path}: {refused}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn tokens_need_a_design_system_and_a_workspace() {
        let dir = std::env::temp_dir().join(format!("codync-design-tokens-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": "b1", "name": "Plain", "cwd": dir.display().to_string()})).unwrap();
        store.save_bot(&cfg).unwrap();
        let hub =
            Hub::new(store, "design-tokens-test".into(), Identity::load_or_create(&dir).unwrap(), "test".into(), 0);
        let refused = call(&hub, "b1", "write_design_tokens", &json!({})).await.unwrap_err().to_string();
        assert!(refused.contains("follows no design system"), "{refused}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn an_unknown_tool_is_refused_before_any_daemon_call() {
        let dir = std::env::temp_dir().join(format!("codync-design-tools-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let hub =
            Hub::new(store, "design-tools-test".into(), Identity::load_or_create(&dir).unwrap(), "test".into(), 0);
        let error = call(&hub, "bot", "write_design_file", &json!({})).await.unwrap_err();
        assert!(error.to_string().contains("unknown design tool"), "{error}");
        let missing = call(&hub, "bot", "set_design_direction", &json!({"id": "nope"})).await.unwrap_err();
        assert!(missing.to_string().contains("unknown design direction"), "{missing}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
