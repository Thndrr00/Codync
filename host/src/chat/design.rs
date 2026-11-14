//! The `chat` server's OpenDesign tools: the projects on this computer and reading their files.
//!
//! They answer from `design::source`, so a bot always sees the live project, not an export.

use crate::hub::Hub;
use anyhow::{Result, bail};
use base64::Engine;
use serde_json::{Value, json};
use std::sync::Arc;

pub const TOOLS: [&str; 2] = ["list_design_projects", "read_design_file"];

pub fn tools() -> [Value; 2] {
    [
        json!({
            "name": "list_design_projects",
            "description": "The OpenDesign projects on this computer: id, name and when each changed. Pick one with read_design_file to follow its design system and components.",
            "inputSchema": {"type": "object", "properties": {}},
            "annotations": {"readOnlyHint": true}
        }),
        json!({
            "name": "read_design_file",
            "description": "Read one text file from an OpenDesign project: DESIGN.md, tokens.css, a component. The path is relative to the project. Read the project's DESIGN.md before making anything visual.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "projectId": {"type": "string", "description": "The project id from list_design_projects."},
                    "path": {"type": "string", "description": "A file path inside the project, such as DESIGN.md."}
                },
                "required": ["projectId", "path"]
            },
            "annotations": {"readOnlyHint": true}
        }),
    ]
}

pub async fn call(hub: &Arc<Hub>, _bot: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "list_design_projects" => crate::design::source::call(hub, "designProjects", args).await,
        "read_design_file" => {
            let answer = crate::design::source::call(hub, "readDesignFile", args).await?;
            let data = answer["data"].as_str().unwrap_or_default();
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(data)
                .map_err(|_| anyhow::anyhow!("OpenDesign returned a file Codync couldn't read"))?;
            let text = String::from_utf8(bytes)
                .map_err(|_| anyhow::anyhow!("that file isn't text; open it in OpenDesign instead"))?;
            Ok(json!({"projectId": args["projectId"], "path": args["path"], "text": text}))
        }
        other => bail!("unknown design tool {other}"),
    }
}
