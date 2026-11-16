//! Built-in `chat` MCP tools for design: the projects of the local OpenDesign daemon, a site's
//! brand as an imported design system, and the five directions a bot can offer.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use serde_json::{Value, json};
use std::sync::Arc;

pub const TOOLS: [&str; 4] = ["list_design_projects", "read_design_file", "extract_brand", "set_design_direction"];

/// The design source refuses anything larger, so a decoded file can't exceed it either.
const MAX_FILE: usize = 512 * 1024;

pub fn tools() -> [Value; 4] {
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
        other => bail!("unknown design tool: {other}"),
    }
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
