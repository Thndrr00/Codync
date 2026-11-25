//! Lottie animations for artifacts: `addLottie` checks a version 5 Lottie JSON in the bot's
//! workspace and copies it under `assets/lottie`, and `listLottie` lists those the bot can embed.
//!
//! The files are the user's, not the host's: nothing is converted, and the animation stays the
//! JSON file the user (or a tool they used) already has.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The `chat` server's Lottie tools.
pub const TOOLS: [&str; 2] = ["addLottie", "listLottie"];

/// Where the copies live, inside the bot's workspace.
const FOLDER: &str = "assets/lottie";
/// A Lottie file is markup, not a video: ten MiB is already a very large animation.
const MAX_BYTES: u64 = 10 * 1024 * 1024;
/// A workspace may hold thousands; this keeps one answer small.
const MAX_LISTED: usize = 500;
const MAX_NAME: usize = 120;

pub fn tools() -> [Value; 2] {
    [
        json!({
            "name": "addLottie",
            "description": "Add a Lottie animation to your workspace so artifacts can use it. The file must be a Lottie version 5 .json (v, fr, ip, op, w, h and layers) inside your working directory. The host copies it to assets/lottie/ and answers with its path, name, frame count and size. Nothing is converted and no package is installed.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "The Lottie .json file, relative to your working directory or absolute inside it."},
                    "name": {"type": "string", "description": "Optional file name for the copy in assets/lottie/ (the host adds .json); by default the source's own name."}
                },
                "required": ["path"]
            },
            "annotations": {"readOnlyHint": false, "idempotentHint": false}
        }),
        json!({
            "name": "listLottie",
            "description": "List the Lottie animations in your workspace's assets/lottie/ folder, newest first, with each one's path, name, frame count and size, so you can reference them in artifacts.",
            "inputSchema": {"type": "object", "properties": {}},
            "annotations": {"readOnlyHint": true}
        }),
    ]
}

/// `addLottie {path, name?}` and `listLottie {}`.
pub fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "addLottie" => add(hub, bot, args),
        "listLottie" => list(hub, bot),
        other => bail!("unknown Lottie tool: {other}"),
    }
}

fn add(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let cwd = crate::chat::media::workspace(hub, bot, "Lottie animations")?;
    let source = path_arg(args, "path")?;
    let (source, size) = crate::chat::media::capped_file(&cwd, source, "the Lottie file", MAX_BYTES)?;
    ensure!(
        source.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("json")),
        "path must name a .json Lottie file"
    );
    let bytes = std::fs::read(&source).with_context(|| format!("reading {}", source.display()))?;
    let value: Value = serde_json::from_slice(&bytes)
        .with_context(|| format!("{} isn't JSON; a Lottie animation is a JSON file", source.display()))?;
    let animation = validate(&value)?;
    let file = lottie_name(args, &source)?;
    let base = Path::new(&cwd);
    let root = base.canonicalize().with_context(|| format!("your working directory ({cwd}) doesn't exist"))?;
    let dir = base.join(FOLDER);
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let real_dir = dir.canonicalize().with_context(|| format!("reading {}", dir.display()))?;
    ensure!(real_dir.starts_with(&root), "the Lottie folder is outside your workspace");
    let dest = unique_path(&dir, &file)?;
    std::fs::copy(&source, &dest).with_context(|| format!("copying to {}", dest.display()))?;
    Ok(json!({
        "path": dest.display().to_string(),
        "name": dest.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
        "frames": animation.frames,
        "size": size,
    }))
}

fn path_arg<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    match args.get(key) {
        Some(Value::String(value)) if !value.trim().is_empty() => Ok(value.trim()),
        Some(Value::String(_) | Value::Null) | None => bail!("{key} is required"),
        Some(_) => bail!("{key} must be a string"),
    }
}

#[derive(Debug)]
struct Animation {
    frames: u64,
}

/// The fields every Lottie version 5 animation has, checked before anything is copied.
fn validate(value: &Value) -> Result<Animation> {
    ensure!(value.is_object(), "the Lottie file must be a JSON object");
    let version = value
        .get("v")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|version| !version.is_empty())
        .context("the Lottie file has no v (version)")?;
    ensure!(version.split('.').next() == Some("5"), "the Lottie file must be version 5, not {version}");
    let fr = number(value, "fr")?;
    ensure!(fr > 0.0, "the Lottie file's fr must be greater than 0");
    let ip = number(value, "ip")?;
    let op = number(value, "op")?;
    ensure!(op > ip, "the Lottie file's op must be after its ip");
    ensure!(number(value, "w")? > 0.0, "the Lottie file's w must be greater than 0");
    ensure!(number(value, "h")? > 0.0, "the Lottie file's h must be greater than 0");
    ensure!(value.get("layers").is_some_and(Value::is_array), "the Lottie file's layers must be a list");
    let frames = (op - ip).round();
    ensure!((0.0..=1_000_000.0).contains(&frames), "the Lottie file's frame range is too long");
    // `frames` was checked to be a non-negative whole number inside the range above.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let frames = frames as u64;
    Ok(Animation { frames })
}

fn number(value: &Value, key: &str) -> Result<f64> {
    value
        .get(key)
        .and_then(Value::as_f64)
        .filter(|number| number.is_finite())
        .with_context(|| format!("the Lottie file's {key} must be a number"))
}

/// The copy's file name: the requested one, or the source's own, always ending in `.json`.
fn lottie_name(args: &Value, source: &Path) -> Result<String> {
    let requested = match args.get("name") {
        None | Some(Value::Null) => None,
        Some(Value::String(name)) if name.trim().is_empty() => None,
        Some(Value::String(name)) => Some(name.trim()),
        Some(_) => bail!("name must be a string"),
    };
    let name = match requested {
        Some(name) => name.to_owned(),
        None => {
            source.file_stem().map(|stem| stem.to_string_lossy().into_owned()).context("the Lottie file has no name")?
        }
    };
    validate_name(&name)
}

fn validate_name(value: &str) -> Result<String> {
    let value = value.trim();
    ensure!(!value.is_empty(), "name is required");
    ensure!(value.len() <= MAX_NAME, "name must be at most {MAX_NAME} bytes");
    ensure!(!value.chars().any(char::is_control), "name can't hold control characters");
    ensure!(!value.contains(['/', '\\']), "name can't be a path");
    ensure!(value != "." && value != "..", "name must name a file");
    Ok(if value.to_ascii_lowercase().ends_with(".json") { value.to_owned() } else { format!("{value}.json") })
}

/// The copy's path, with `-2`, `-3`… while that name is taken; never an existing file.
fn unique_path(dir: &Path, name: &str) -> Result<PathBuf> {
    let path = dir.join(name);
    if !path.exists() {
        return Ok(path);
    }
    let stem =
        Path::new(name).file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_else(|| name.to_owned());
    for attempt in 2..=9u32 {
        let path = dir.join(format!("{stem}-{attempt}.json"));
        if !path.exists() {
            return Ok(path);
        }
    }
    bail!("couldn't find a free name for {name} in {}", dir.display())
}

fn list(hub: &Arc<Hub>, bot: &str) -> Result<Value> {
    let cwd = crate::chat::media::workspace(hub, bot, "Lottie animations")?;
    let base = Path::new(&cwd);
    let root = base.canonicalize().with_context(|| format!("your working directory ({cwd}) doesn't exist"))?;
    let folder = base.join(FOLDER);
    let mut found = Vec::new();
    if let Ok(dir) = folder.canonicalize() {
        ensure!(dir.starts_with(&root), "the Lottie folder is outside your workspace");
        for entry in std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
            let entry = entry?;
            let path = folder.join(entry.file_name());
            if !path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("json")) {
                continue;
            }
            let Ok(file_type) = entry.file_type() else { continue };
            if !file_type.is_file() {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            let modified = meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok());
            let frames = if meta.len() <= MAX_BYTES {
                std::fs::read(&path)
                    .ok()
                    .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
                    .and_then(|value| validate(&value).ok())
                    .map(|animation| animation.frames)
            } else {
                None
            };
            found.push(json!({
                "path": path.display().to_string(),
                "name": entry.file_name().to_string_lossy(),
                "kind": "lottie",
                "frames": frames,
                "size": meta.len(),
                "modified": modified.map_or(0, |since| i64::try_from(since.as_millis()).unwrap_or(i64::MAX)),
            }));
        }
    }
    found.sort_by(|a, b| {
        b["modified"]
            .as_i64()
            .unwrap_or(0)
            .cmp(&a["modified"].as_i64().unwrap_or(0))
            .then_with(|| a["name"].as_str().unwrap_or_default().cmp(b["name"].as_str().unwrap_or_default()))
    });
    found.truncate(MAX_LISTED);
    Ok(json!({"lottie": found}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Value {
        json!({
            "v": "5.7.4", "fr": 30, "ip": 0, "op": 90, "w": 512, "h": 512, "layers": []
        })
    }

    #[test]
    fn a_lottie_needs_the_version_five_fields() {
        let animation = validate(&sample()).unwrap();
        assert_eq!(animation.frames, 90);

        for (bad, why) in [
            (json!([]), "object"),
            (json!({"fr": 30, "ip": 0, "op": 90, "w": 1, "h": 1, "layers": []}), "v (version)"),
            (json!({"v": "4.8.1", "fr": 30, "ip": 0, "op": 90, "w": 1, "h": 1, "layers": []}), "version 5"),
            (json!({"v": "5.7.4", "ip": 0, "op": 90, "w": 1, "h": 1, "layers": []}), "fr"),
            (json!({"v": "5.7.4", "fr": 0, "ip": 0, "op": 90, "w": 1, "h": 1, "layers": []}), "greater than 0"),
            (json!({"v": "5.7.4", "fr": 30, "ip": 10, "op": 10, "w": 1, "h": 1, "layers": []}), "after its ip"),
            (json!({"v": "5.7.4", "fr": 30, "ip": 0, "op": 90, "w": 0, "h": 1, "layers": []}), "w must"),
            (json!({"v": "5.7.4", "fr": 30, "ip": 0, "op": 90, "w": 1, "h": 1}), "layers"),
        ] {
            let error = validate(&bad).unwrap_err().to_string();
            assert!(error.contains(why), "{bad}: {error}");
        }
    }

    #[test]
    fn a_copy_keeps_a_plain_filename_with_a_json_extension() {
        let source = Path::new("/tmp/intro.json");
        assert_eq!(lottie_name(&json!({}), source).unwrap(), "intro.json");
        assert_eq!(lottie_name(&json!({"name": "  spinner  "}), source).unwrap(), "spinner.json");
        assert_eq!(lottie_name(&json!({"name": "SPINNER.JSON"}), source).unwrap(), "SPINNER.JSON");
        for (bad, why) in [
            (json!({"name": "../escape"}), "can't be a path"),
            (json!({"name": "a/b"}), "can't be a path"),
            (json!({"name": "."}), "must name a file"),
            (json!({"name": 3}), "must be a string"),
        ] {
            let error = lottie_name(&bad, source).unwrap_err().to_string();
            assert!(error.contains(why), "{bad}: {error}");
        }
    }

    #[test]
    fn added_lotties_are_listed_for_artifacts() {
        let (hub, dir) = crate::chat::media::test_bot("lottie");
        std::fs::write(dir.join("intro.json"), serde_json::to_vec(&sample()).unwrap()).unwrap();

        let added = call(&hub, "bot", "addLottie", &json!({"path": "intro.json", "name": "intro"})).unwrap();
        assert_eq!(added["name"], "intro.json");
        assert_eq!(added["frames"], 90);
        assert!(added["size"].as_u64().unwrap() > 0);
        let copied = dir.join(FOLDER).join("intro.json");
        assert!(copied.is_file());
        assert_eq!(added["path"], copied.display().to_string());

        let listed = call(&hub, "bot", "listLottie", &json!({})).unwrap();
        let items = listed["lottie"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["name"], "intro.json");
        assert_eq!(items[0]["frames"], 90);

        let second = call(&hub, "bot", "addLottie", &json!({"path": "intro.json", "name": "intro"})).unwrap();
        assert_eq!(second["name"], "intro-2.json");

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn arguments_are_checked_before_a_file_is_copied() {
        let (hub, dir) = crate::chat::media::test_bot("lottie-args");
        let error = call(&hub, "bot", "addLottie", &json!({})).unwrap_err().to_string();
        assert!(error.contains("path is required"), "{error}");
        let error = call(&hub, "bot", "addLottie", &json!({"path": "../x.json"})).unwrap_err().to_string();
        assert!(error.contains("leave your workspace"), "{error}");
        std::fs::write(dir.join("broken.json"), b"not json").unwrap();
        let error = call(&hub, "bot", "addLottie", &json!({"path": "broken.json"})).unwrap_err().to_string();
        assert!(error.contains("isn't JSON"), "{error}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
