//! Font subsetting: the `chat` server's `subsetFont`.
//!
//! A font already in the bot's working directory is cut down to the glyphs one piece of text
//! needs, with fonttools' `pyftsubset` from this computer, and written beside it as
//! `<name>-subset.<ext>`; the original is left untouched. The host never bundles fonttools, so a
//! missing one fails before any work starts, with the sentence that says what to install.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub const TOOLS: [&str; 1] = ["subsetFont"];

/// A font over this is refused before it is read.
const MAX_FONT: u64 = 10 * 1024 * 1024;
/// The most characters one subset may keep.
const MAX_TEXT: usize = 2000;
/// A subset of a small text is quick; a font large enough to be slow is a hang, not a render.
const TIMEOUT: Duration = Duration::from_secs(60);
const EXTENSIONS: [&str; 4] = ["ttf", "otf", "woff", "woff2"];

/// The one sentence a bot gets when fonttools isn't installed: what to install, and how.
const MISSING: &str = "pyftsubset isn't installed: install it with `pip install fonttools brotli` (or `brew install fonttools`), then try again.";

/// The formats `subsetFont` writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Woff2,
    Woff,
}

impl Format {
    fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "woff2" => Ok(Self::Woff2),
            "woff" => Ok(Self::Woff),
            other => bail!("format must be woff2 or woff, not `{other}`"),
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Self::Woff2 => "woff2",
            Self::Woff => "woff",
        }
    }
}

pub fn tools() -> [Value; 1] {
    [json!({
        "name": TOOLS[0],
        "description": format!("Cut a font in your working directory down to the glyphs one piece of text needs, and answer with the size before, the size after and the percent saved. The subset is written beside the font as <name>-subset.<ext>, by default as woff2, and the original is left untouched. Pass the text the page will show, at most {MAX_TEXT} characters. Needs fonttools' pyftsubset on this computer; without it the tool fails and says what to install."),
        "inputSchema": {
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "The font to subset, a .ttf, .otf, .woff or .woff2 file relative to your working directory or absolute inside it, at most 10 MiB."},
                "text": {"type": "string", "description": format!("The characters the subset must keep, at most {MAX_TEXT}.")},
                "format": {"type": "string", "description": "woff2 (default) or woff."}
            },
            "required": ["path", "text"]
        },
        "annotations": {"readOnlyHint": false, "idempotentHint": false}
    })]
}

/// `subsetFont {path, text, format?}`.
pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    ensure!(name == TOOLS[0], "unknown font tool: {name}");
    let cwd = crate::chat::media::workspace(hub, bot, "subset fonts")?;
    let path = args["path"].as_str().map(str::trim).filter(|path| !path.is_empty()).context("path is required")?;
    let text = checked_text(&args["text"])?;
    let format = match args["format"].as_str() {
        Some(format) => Format::parse(format)?,
        None => Format::Woff2,
    };
    let (source, before) = crate::chat::media::capped_file(&cwd, path, "the font", MAX_FONT)?;
    ensure!(is_font(&source), "path must name a .ttf, .otf, .woff or .woff2 file");
    let tool = required(crate::agent::backends::which("pyftsubset"))?;
    let target = crate::chat::media::beside_path(&source, "subset", format.extension())?;
    if let Err(error) = run(&tool, &source, &target, text, format).await {
        // A half-written subset is never left beside the font.
        let _ = std::fs::remove_file(&target);
        return Err(error);
    }
    let after = std::fs::metadata(&target).with_context(|| format!("reading {}", target.display()))?.len();
    ensure!(after > 0, "pyftsubset wrote an empty file");
    Ok(json!({
        "path": target.display().to_string(),
        "before": before,
        "after": after,
        "savedPercent": crate::chat::media::saved_percent(before, after),
    }))
}

/// Whether the file's extension is one of the four font formats.
fn is_font(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| EXTENSIONS.iter().any(|known| extension.eq_ignore_ascii_case(known)))
}

/// The text to keep: at least one character, at most [`MAX_TEXT`], with no byte an argument can't
/// carry.
fn checked_text(value: &Value) -> Result<&str> {
    let text = value.as_str().context("text is required")?;
    ensure!(!text.is_empty(), "text is required");
    ensure!(!text.contains('\0'), "text can't contain a null character");
    let characters = text.chars().count();
    ensure!(characters <= MAX_TEXT, "text must be at most {MAX_TEXT} characters, not {characters}");
    Ok(text)
}

/// The binary, or the one sentence that says what to install.
fn required(tool: Option<PathBuf>) -> Result<PathBuf> {
    tool.context(MISSING)
}

/// Runs `pyftsubset` for one font and one text; its own words explain a failure.
async fn run(tool: &Path, source: &Path, target: &Path, text: &str, format: Format) -> Result<()> {
    let mut command = tokio::process::Command::new(tool);
    command
        .arg(source)
        .arg(format!("--text={text}"))
        .arg(format!("--flavor={}", format.extension()))
        .arg(format!("--output-file={}", target.display()));
    let (success, stderr) = crate::chat::media::run_command(command, TIMEOUT, "pyftsubset").await?;
    ensure!(success, "pyftsubset couldn't subset the font: {}", first_words(&stderr));
    Ok(())
}

/// The first lines of a binary's error, short enough for one sentence.
fn first_words(stderr: &str) -> String {
    let text = stderr.trim();
    if text.is_empty() {
        return "no details".to_owned();
    }
    let mut words: String = text.lines().take(4).collect::<Vec<_>>().join(" ");
    if words.chars().count() > 400 {
        words = words.chars().take(400).collect();
        words.push('…');
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::media::test_bot;

    #[test]
    fn only_the_two_web_font_formats_are_accepted() {
        assert_eq!(Format::parse("woff2").unwrap(), Format::Woff2);
        assert_eq!(Format::parse(" WOFF ").unwrap(), Format::Woff);
        for bad in ["ttf", "otf", "woff3", "", "subset"] {
            assert!(Format::parse(bad).is_err(), "accepted {bad}");
        }
    }

    #[test]
    fn the_input_is_a_font_inside_the_workspace_and_the_text_fits() {
        for good in ["Inter.ttf", "Inter.OTF", "Inter.woff", "Inter.woff2"] {
            assert!(is_font(Path::new(good)), "refused {good}");
        }
        for bad in ["Inter.txt", "Inter", "Inter.ttf.bak", ".ttf"] {
            assert!(!is_font(Path::new(bad)), "accepted {bad}");
        }

        let text = json!("ñandú".repeat(400));
        assert_eq!(checked_text(&text).unwrap().chars().count(), MAX_TEXT);
        for bad in [Value::Null, json!(""), json!("a".repeat(MAX_TEXT + 1)), json!("a\0b"), json!(7)] {
            assert!(checked_text(&bad).is_err(), "accepted {bad:?}");
        }
    }

    #[test]
    fn a_missing_pyftsubset_gets_one_sentence_with_the_install_command() {
        let error = required(None).unwrap_err().to_string();
        assert_eq!(error, MISSING);
        assert!(error.contains("pip install fonttools brotli"), "{error}");
        assert_eq!(required(Some(PathBuf::from("/bin/pyftsubset"))).unwrap(), PathBuf::from("/bin/pyftsubset"));
    }

    #[tokio::test]
    async fn a_font_outside_the_workspace_or_over_the_cap_is_refused() {
        let (hub, dir) = test_bot("font-paths");
        std::fs::write(dir.join("notes.txt"), b"text").unwrap();
        std::fs::File::create(dir.join("big.ttf")).unwrap().set_len(MAX_FONT + 1).unwrap();

        let error = call(&hub, "bot", "subsetFont", &json!({"path": "../Inter.ttf", "text": "Hi"}))
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("leave your workspace"), "{error}");

        let error = call(&hub, "bot", "subsetFont", &json!({"path": "missing.ttf", "text": "Hi"}))
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("doesn't exist"), "{error}");

        let error =
            call(&hub, "bot", "subsetFont", &json!({"path": "notes.txt", "text": "Hi"})).await.unwrap_err().to_string();
        assert!(error.contains(".ttf"), "{error}");

        let error =
            call(&hub, "bot", "subsetFont", &json!({"path": "big.ttf", "text": "Hi"})).await.unwrap_err().to_string();
        assert!(error.contains("10 MiB"), "{error}");

        let error = call(&hub, "bot", "subsetFont", &json!({"path": "big.ttf"})).await.unwrap_err().to_string();
        assert!(error.contains("text is required"), "{error}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
