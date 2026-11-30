//! Read-only studio navigation with allowlisted metadata and opaque file handles.
use super::source;
use crate::hub::Hub;
use anyhow::{Context, Result, ensure};
use base64::Engine as _;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::sync::Arc;

pub async fn call(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    browse(hub, b).await.map_err(|error| {
        tracing::info!(error = %error, "reading studio browser");
        anyhow::anyhow!("The studio could not read this item; refresh or open it in OpenDesign on the computer.")
    })
}

fn rows<'a>(body: &'a Value, key: &str) -> Vec<&'a Value> {
    body.get(key).unwrap_or(body).as_array().into_iter().flatten().collect()
}
fn handle(path: &str) -> String {
    crate::chat::files::digest_hex(&Sha256::digest(path.as_bytes()))
}
fn identifier(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned).or_else(|| value.as_u64().map(|id| id.to_string()))
}
fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 200
        && id != "."
        && id != ".."
        && !id.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
}
fn file_name(file: &Value) -> Option<&str> {
    file["name"].as_str().or_else(|| file["path"].as_str()).filter(|p| {
        !p.is_empty()
            && !p.starts_with('/')
            && !p.contains('\\')
            && !p.contains(':')
            && !p.chars().any(char::is_control)
            && p.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
    })
}
fn item(label: &str, detail: &str, request: Value) -> Value {
    json!({"id": handle(&request.to_string()), "label": label, "detail": detail, "request": request})
}
fn page(title: &str, items: Vec<Value>, content: Option<String>) -> Value {
    json!({"title": title, "items": items, "content": content})
}
async fn browse(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let Some(project) = b["projectId"].as_str() else {
        let body = source::call(hub, "designProjects", &json!({})).await?;
        let items = rows(&body, "projects")
            .into_iter()
            .filter_map(|row| {
                let id = row["id"].as_str().filter(|id| safe_id(id))?;
                Some(item(row["name"].as_str().unwrap_or(id), "Project", json!({"projectId": id})))
            })
            .collect();
        return Ok(page("Studio projects", items, None));
    };
    ensure!(safe_id(project), "Invalid project.");
    if let Some(conversation) = b["conversationId"].as_str() {
        ensure!(safe_id(conversation), "Invalid conversation.");
        let body = super::studio::call(hub, "studioComments", b).await?;
        let comments = rows(&body, "comments")
            .into_iter()
            .map(|row| {
                let author = row["author"]
                    .as_str()
                    .or_else(|| row["author"]["name"].as_str())
                    .or_else(|| row["user"]["name"].as_str())
                    .unwrap_or("Reviewer");
                let text = row["text"]
                    .as_str()
                    .or_else(|| row["body"].as_str())
                    .or_else(|| row["content"].as_str())
                    .unwrap_or("");
                format!("{author}: {text}")
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        return Ok(page("Studio comments", vec![], Some(comments)));
    }
    if b["section"] == "comments" {
        let body = super::studio::call(hub, "studioConversations", b).await?;
        let items = rows(&body, "conversations")
            .into_iter()
            .filter_map(|row| {
                let id = row["id"].as_str().or_else(|| row["conversationId"].as_str()).filter(|id| safe_id(id))?;
                Some(item(
                    row["title"].as_str().or_else(|| row["name"].as_str()).unwrap_or("Conversation"),
                    "Comments",
                    json!({"projectId":project,"conversationId":id}),
                ))
            })
            .collect();
        return Ok(page("Studio conversations", items, None));
    }
    let body = source::call(hub, "designProjectFiles", &json!({"projectId":project})).await?;
    if let Some(file) = b["fileId"].as_str() {
        let paths: Vec<&str> = rows(&body, "files").into_iter().filter_map(file_name).collect();
        let path = paths.into_iter().find(|path| handle(path) == file).context("Unknown file.")?;
        let label = path.rsplit('/').next().unwrap_or("File");
        let args = json!({"projectId":project,"path":path});
        if let Some(version) = b["versionId"].as_str() {
            let versions = source::call(hub, "designFileVersions", &args).await?;
            let id = rows(&versions, "versions")
                .into_iter()
                .find_map(|row| {
                    let id = identifier(&row["id"]).or_else(|| identifier(&row["versionId"]))?;
                    (handle(&id) == version && safe_id(&id)).then_some(id)
                })
                .context("Unknown version.")?;
            let mut request = args;
            request["versionId"] = json!(id);
            let body = source::call(hub, "designFileVersion", &request).await?;
            return Ok(page(
                label,
                vec![],
                Some(body["content"].as_str().context("No text in version.")?.chars().take(524288).collect()),
            ));
        }
        if b["section"] == "content" {
            let body = source::call(hub, "readDesignFile", &args).await?;
            let bytes =
                base64::engine::general_purpose::STANDARD.decode(body["data"].as_str().context("No file data.")?)?;
            let text = String::from_utf8(bytes).context("This file is not text.")?;
            return Ok(page(label, vec![], Some(text)));
        }
        let mut items = vec![item(
            "Read current file",
            "Text only",
            json!({"projectId":project,"fileId":file,"section":"content"}),
        )];
        if path.to_ascii_lowercase().ends_with(".html") || path.to_ascii_lowercase().ends_with(".htm") {
            let versions = source::call(hub, "designFileVersions", &args).await?;
            for row in rows(&versions, "versions") {
                if let Some(id) = identifier(&row["id"]).or_else(|| identifier(&row["versionId"])) {
                    if !safe_id(&id) {
                        continue;
                    }
                    let label = row["label"].as_str().map(str::to_owned).unwrap_or_else(|| format!("Version {id}"));
                    items.push(item(
                        &label,
                        "Saved revision",
                        json!({"projectId":project,"fileId":file,"versionId":handle(&id)}),
                    ));
                }
            }
        }
        return Ok(page(label, items, None));
    }
    let mut items = vec![item("Comments", "Conversations", json!({"projectId":project,"section":"comments"}))];
    for row in rows(&body, "files") {
        if let Some(path) = file_name(row) {
            items.push(item(
                path.rsplit('/').next().unwrap_or("File"),
                "File",
                json!({"projectId":project,"fileId":handle(path)}),
            ));
        }
    }
    Ok(page("Studio files", items, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browser_handles_never_expose_paths_and_unsafe_files_are_not_listed() {
        for bad in ["/home/user/key", "C:/secret", "../key", "a/../key", "a\\key"] {
            assert!(file_name(&json!({"path":bad})).is_none());
        }
        assert_eq!(file_name(&json!({"name":"pages/home.html"})), Some("pages/home.html"));
        assert_eq!(handle("pages/home.html").len(), 64);
        let value = item("home.html", "File", json!({"fileId":handle("pages/home.html")}));
        assert!(!value.to_string().contains("pages/"));
        assert!(!safe_id("../project"));
    }
}
