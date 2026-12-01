//! ComfyUI's model folders: names, files and sizes, read without touching the files.

use super::ComfyUI;
use crate::LockExt;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::Path;

const MAX_MODELS: usize = 2000;

impl ComfyUI {
    /// `comfyModels`: the model folders and files under the checkout's `models` folder.
    pub async fn models(&self) -> Result<Value> {
        let path = self.settings.locked().path.clone().context("Choose the ComfyUI install folder first.")?;
        tokio::task::spawn_blocking(move || list_models(&path)).await?
    }
}

fn list_models(install: &Path) -> Result<Value> {
    let root = install.join("models");
    ensure!(root.is_dir(), "This ComfyUI folder has no models folder yet.");
    let mut folders = Vec::new();
    let mut total = 0usize;
    let mut entries: Vec<std::path::PathBuf> =
        std::fs::read_dir(&root)?.filter_map(std::result::Result::ok).map(|entry| entry.path()).collect();
    entries.sort();
    for folder in entries {
        if !folder.is_dir() {
            continue;
        }
        let mut models = Vec::new();
        for file in std::fs::read_dir(&folder)?.flatten() {
            let path = file.path();
            if !path.is_file() || !is_model(&path) {
                continue;
            }
            total += 1;
            if total > MAX_MODELS {
                break;
            }
            models.push(json!({
                "name": path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
                "size": std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or_default(),
            }));
        }
        models.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        let name = folder.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        folders.push(json!({"name": name, "models": models}));
    }
    Ok(json!({"count": total, "folders": folders}))
}

fn is_model(path: &Path) -> bool {
    const EXTENSIONS: [&str; 8] = ["safetensors", "ckpt", "pt", "pth", "bin", "gguf", "sft", "onnx"];
    path.extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|extension| EXTENSIONS.iter().any(|known| extension.eq_ignore_ascii_case(known)))
}
