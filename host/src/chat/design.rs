//! Built-in `chat` MCP tools for the local OpenDesign daemon: the projects the user
//! connected as this host's design source, and the text files inside them.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use base64::Engine as _;
use serde_json::{Value, json};
use std::sync::Arc;

pub const TOOLS: [&str; 2] = ["list_design_projects", "read_design_file"];

/// The design source refuses anything larger, so a decoded file can't exceed it either.
const MAX_FILE: usize = 512 * 1024;

pub fn tools() -> [Value; 2] {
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
    ]
}

pub async fn call(hub: &Arc<Hub>, name: &str, args: &Value) -> Result<Value> {
    match name {
        "list_design_projects" => crate::design::source::call(hub, "designProjects", args).await,
        "read_design_file" => {
            let project_id = args["projectId"].as_str().filter(|id| !id.is_empty()).context("projectId is required")?;
            let path = args["path"].as_str().filter(|path| !path.is_empty()).context("path is required")?;
            let file = crate::design::source::call(hub, "readDesignFile", args).await?;
            only_text(project_id, path, &file)
        }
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
    }

    #[tokio::test]
    async fn an_unknown_tool_is_refused_before_any_daemon_call() {
        let dir = std::env::temp_dir().join(format!("codync-design-tools-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let hub =
            Hub::new(store, "design-tools-test".into(), Identity::load_or_create(&dir).unwrap(), "test".into(), 0);
        let error = call(&hub, "write_design_file", &json!({})).await.unwrap_err();
        assert!(error.to_string().contains("unknown design tool"), "{error}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
