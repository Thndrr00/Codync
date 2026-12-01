//! ComfyUI's small data folder, zipped before an update replaces its checkout.
//!
//! A ComfyUI install is mostly code and models, and models are far too large to copy on every
//! update. What belongs to the person is the `user` folder (workflows, settings, snapshots) and
//! `extra_model_paths.yaml`; those are what a backup keeps. Backups live under Codync's data
//! folder, so moving or replacing the checkout never moves them.

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::fs::File;
use std::io::copy;
use std::path::{Path, PathBuf};

/// Backups kept; the oldest leave after each successful one.
const KEEP: usize = 5;
const MAX_FILES: usize = 50_000;
const MAX_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const DATA: [&str; 2] = ["user", "extra_model_paths.yaml"];

/// Where this computer keeps ComfyUI backups.
pub(super) fn folder() -> PathBuf {
    crate::service::data_dir().join("comfyui-backups")
}

/// Zips the person's ComfyUI data because they asked or before an update. `Ok(None)` when the
/// install has no `user` folder yet.
pub(super) fn now(install: &Path, reason: &str) -> Result<Option<PathBuf>> {
    if !install.join("user").is_dir() {
        return Ok(None);
    }
    let folder = folder();
    std::fs::create_dir_all(&folder).with_context(|| format!("preparing {}", folder.display()))?;
    let path = folder.join(format!("{}-{}.zip", crate::store::now_ms(), safe(reason)));
    let partial = folder.join(format!(".partial-{}", uuid::Uuid::new_v4()));
    if let Err(error) = write_zip(install, &partial) {
        let _ = std::fs::remove_file(&partial);
        return Err(error);
    }
    std::fs::rename(&partial, &path).with_context(|| format!("keeping {}", path.display()))?;
    prune(&folder)?;
    Ok(Some(path))
}

/// `comfyBackups`: the zips kept, newest first, plus where they live.
pub(super) fn list() -> Value {
    let folder = folder();
    let mut backups: Vec<Value> = std::fs::read_dir(&folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter(|entry| {
            entry
                .path()
                .extension()
                .and_then(std::ffi::OsStr::to_str)
                .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
        })
        .filter_map(|entry| {
            let path = entry.path();
            let meta = std::fs::metadata(&path).ok()?;
            Some(json!({
                "name": path.file_name()?.to_string_lossy(),
                "path": path.to_string_lossy(),
                "size": meta.len(),
                "createdAt": meta.modified().ok()
                    .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                    .and_then(|age| u64::try_from(age.as_millis()).ok()),
            }))
        })
        .collect();
    backups.sort_by(|a, b| b["name"].as_str().cmp(&a["name"].as_str()));
    if backups.is_empty() {
        return json!({
            "backups": [],
            "path": folder.to_string_lossy(),
            "message": "No ComfyUI data has been backed up yet; Codync writes one before an update.",
        });
    }
    json!({"backups": backups, "path": folder.to_string_lossy()})
}

/// The newest backup, for the update card.
pub(super) fn newest() -> Option<Value> {
    list()["backups"].as_array()?.first().cloned()
}

fn write_zip(install: &Path, dest: &Path) -> Result<()> {
    let file = File::create(dest).with_context(|| format!("creating {}", dest.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut files = 0usize;
    let mut bytes = 0u64;
    for item in DATA {
        let path = install.join(item);
        if !path.exists() {
            continue;
        }
        add_path(&mut zip, install, &path, options, &mut files, &mut bytes)?;
    }
    let file = zip.finish().context("finishing the ComfyUI backup")?;
    file.sync_all().context("flushing the ComfyUI backup")?;
    Ok(())
}

fn add_path(
    zip: &mut zip::ZipWriter<File>,
    root: &Path,
    path: &Path,
    options: zip::write::SimpleFileOptions,
    files: &mut usize,
    bytes: &mut u64,
) -> Result<()> {
    let meta = std::fs::symlink_metadata(path).with_context(|| format!("reading {}", path.display()))?;
    if meta.file_type().is_symlink() {
        return Ok(());
    }
    if meta.is_file() {
        *files += 1;
        ensure!(*files <= MAX_FILES, "the ComfyUI data has more than {MAX_FILES} files, so it wasn't backed up.");
        *bytes = bytes.checked_add(meta.len()).context("the ComfyUI data is too large to back up")?;
        ensure!(*bytes <= MAX_BYTES, "the ComfyUI data is larger than 2 GB, so it wasn't backed up.");
        let name = path
            .strip_prefix(root)
            .with_context(|| format!("naming {}", path.display()))?
            .to_string_lossy()
            .replace('\\', "/");
        zip.start_file(name, options).with_context(|| format!("writing {}", path.display()))?;
        let mut input = File::open(path).with_context(|| format!("opening {}", path.display()))?;
        copy(&mut input, zip).with_context(|| format!("copying {}", path.display()))?;
        return Ok(());
    }
    if meta.is_dir() {
        let mut children: Vec<PathBuf> = std::fs::read_dir(path)
            .with_context(|| format!("reading {}", path.display()))?
            .filter_map(std::result::Result::ok)
            .map(|entry| entry.path())
            .collect();
        children.sort();
        for child in children {
            add_path(zip, root, &child, options, files, bytes)?;
        }
    }
    Ok(())
}

fn prune(folder: &Path) -> Result<()> {
    let mut backups: Vec<PathBuf> = std::fs::read_dir(folder)
        .with_context(|| format!("reading {}", folder.display()))?
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(std::ffi::OsStr::to_str)
                .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
        })
        .collect();
    backups.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    for old in backups.into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(old);
    }
    Ok(())
}

fn safe(reason: &str) -> String {
    let name: String = reason.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' }).collect();
    if name.is_empty() { "backup".to_owned() } else { name }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read as _;

    #[test]
    fn a_backup_keeps_workflows_and_settings_but_not_models() {
        let install = std::env::temp_dir().join(format!("codync-comfy-backup-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(install.join("user/default/workflows")).expect("user");
        std::fs::write(install.join("user/default/workflows/portrait.json"), b"{}").expect("workflow");
        std::fs::write(install.join("extra_model_paths.yaml"), b"models: /Volumes/models").expect("paths");
        std::fs::create_dir_all(install.join("models/checkpoints")).expect("models");
        std::fs::write(install.join("models/checkpoints/model.safetensors"), b"weights").expect("weights");
        let dest = install.with_extension("zip");
        write_zip(&install, &dest).expect("zip");
        let mut archive = zip::ZipArchive::new(File::open(&dest).expect("file")).expect("archive");
        let names: Vec<String> =
            (0..archive.len()).filter_map(|i| archive.by_index(i).ok().map(|f| f.name().into())).collect();
        assert!(names.iter().any(|name| name.ends_with("portrait.json")));
        assert!(names.iter().any(|name| name.ends_with("extra_model_paths.yaml")));
        assert!(!names.iter().any(|name| name.contains("models/")), "models are never copied");
        let mut workflow = archive.by_name("user/default/workflows/portrait.json").expect("workflow entry");
        let mut text = String::new();
        workflow.read_to_string(&mut text).expect("read");
        assert_eq!(text, "{}");
    }

    #[test]
    fn an_install_without_a_user_folder_has_nothing_to_save() {
        let install = std::env::temp_dir().join(format!("codync-comfy-empty-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&install).expect("install");
        assert!(now(&install, "manual").expect("backup").is_none());
    }
}
