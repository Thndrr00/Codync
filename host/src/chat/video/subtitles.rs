//! The captions a render burns in: the cues a bot gives, the SRT file ffmpeg reads, and the
//! sentence a build without libass gets.

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// One render burns at most this many cues, each this long: a talk is not a paragraph.
pub(super) const MAX_CUES: usize = 200;
const MAX_CUE_CHARS: usize = 300;
/// A caption past this point is a typo, not a long video.
const MAX_SECONDS: f64 = 3600.0;

/// What ffmpeg says when it can't burn captions, and what the bot should do about it.
pub(super) const MISSING_LIBASS: &str = "This ffmpeg was built without libass, so it can't burn subtitles: install a full ffmpeg build (for example `brew install ffmpeg`, `apt install ffmpeg` or `winget install Gyan.FFmpeg`) and set its path in Settings, or render without subtitles.";

/// One caption: when it shows, when it goes, and its words.
#[derive(Debug)]
pub(super) struct Cue {
    pub(super) from: f64,
    pub(super) to: f64,
    pub(super) text: String,
}

/// The `subtitles` argument, in order; absent, `null` or an empty list means no captions.
pub(super) fn cues(value: Option<&Value>) -> Result<Vec<Cue>> {
    let Some(value) = value.filter(|value| !value.is_null()) else { return Ok(Vec::new()) };
    let listed = value.as_array().context("subtitles must be a list of {from, to, text}")?;
    ensure!(listed.len() <= MAX_CUES, "subtitles holds at most {MAX_CUES} captions");
    let mut cues = Vec::with_capacity(listed.len());
    for (index, item) in listed.iter().enumerate() {
        let number = index + 1;
        ensure!(item.is_object(), "subtitle {number} must be an object with from, to and text");
        let from = item
            .get("from")
            .and_then(Value::as_f64)
            .with_context(|| format!("subtitle {number} needs from, in seconds"))?;
        let to = item
            .get("to")
            .and_then(Value::as_f64)
            .with_context(|| format!("subtitle {number} needs to, in seconds"))?;
        let text = item
            .get("text")
            .and_then(Value::as_str)
            .map(one_line)
            .filter(|text| !text.is_empty())
            .with_context(|| format!("subtitle {number} needs text"))?;
        ensure!((0.0..=MAX_SECONDS).contains(&from), "subtitle {number}: from must be 0 to {MAX_SECONDS} seconds");
        ensure!(
            (0.0..=MAX_SECONDS).contains(&to) && to > from,
            "subtitle {number}: to must be after from, within {MAX_SECONDS} seconds"
        );
        ensure!(text.chars().count() <= MAX_CUE_CHARS, "subtitle {number} says at most {MAX_CUE_CHARS} characters");
        cues.push(Cue { from, to, text });
    }
    Ok(cues)
}

/// The SRT file, inside the render's own scratch folder so ffmpeg can name it rather than address
/// it.
pub(super) fn write(scratch: &Path, cues: &[Cue]) -> Result<PathBuf> {
    let path = scratch.join("subtitles.srt");
    std::fs::write(&path, srt(cues)).with_context(|| format!("writing {}", path.display()))?;
    Ok(path)
}

/// The SRT a player, or ffmpeg's subtitles filter, expects.
pub(super) fn srt(cues: &[Cue]) -> String {
    let mut text = String::new();
    for (index, cue) in cues.iter().enumerate() {
        text.push_str(&format!("{}\n{} --> {}\n{}\n\n", index + 1, timestamp(cue.from), timestamp(cue.to), cue.text));
    }
    text
}

/// `HH:MM:SS,mmm`, the only time format SRT knows.
fn timestamp(seconds: f64) -> String {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let total = (seconds.max(0.0) * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02},{:03}", total / 3_600_000, (total / 60_000) % 60, (total / 1000) % 60, total % 1000)
}

/// One line per cue: SRT allows several, a burned caption reads better as one.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether ffmpeg's own error says this build has no `subtitles` filter (it was built without
/// libass).
pub(super) fn missing_filter(stderr: &str) -> bool {
    let said = stderr.to_ascii_lowercase();
    said.contains("libass")
        || (said.contains("subtitles")
            && (said.contains("no such filter")
                || said.contains("unknown filter")
                || said.contains("filter not found")
                || said.contains("filter subtitles not found")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn text_of(value: Value) -> String {
        let cues = cues(Some(&value)).unwrap();
        srt(&cues)
    }

    #[test]
    fn no_subtitles_is_no_captions() {
        assert!(cues(None).unwrap().is_empty());
        assert!(cues(Some(&Value::Null)).unwrap().is_empty());
        assert!(cues(Some(&json!([]))).unwrap().is_empty());
    }

    #[test]
    fn each_cue_needs_a_range_and_words() {
        let good = text_of(json!([
            {"from": 0, "to": 1.5, "text": "Hello"},
            {"from": 2, "to": 3.25, "text": "  two\nlines "}
        ]));
        assert_eq!(good, "1\n00:00:00,000 --> 00:00:01,500\nHello\n\n2\n00:00:02,000 --> 00:00:03,250\ntwo lines\n\n");

        for (bad, why) in [
            (json!([{"to": 1, "text": "x"}]), "needs from"),
            (json!([{"from": 0, "text": "x"}]), "needs to"),
            (json!([{"from": 0, "to": 1}]), "needs text"),
            (json!([{"from": 2, "to": 1, "text": "x"}]), "after from"),
            (json!([{"from": -1, "to": 1, "text": "x"}]), "from must be"),
            (json!([{"from": 0, "to": 1, "text": "   "}]), "needs text"),
            (json!(["a caption"]), "must be an object"),
            (json!({"from": 0}), "must be a list"),
        ] {
            let error = cues(Some(&bad)).unwrap_err().to_string();
            assert!(error.contains(why), "{bad}: {error}");
        }
    }

    #[test]
    fn a_caption_over_the_caps_is_refused() {
        let long = json!([{"from": 0, "to": 1, "text": "x".repeat(MAX_CUE_CHARS + 1)}]);
        assert!(cues(Some(&long)).unwrap_err().to_string().contains(&MAX_CUE_CHARS.to_string()));

        let many: Vec<Value> =
            (0..=MAX_CUES).map(|index| json!({"from": index, "to": index + 1, "text": "x"})).collect();
        let error = cues(Some(&json!(many))).unwrap_err().to_string();
        assert!(error.contains(&MAX_CUES.to_string()), "{error}");
    }

    #[test]
    fn only_a_build_without_the_filter_reads_as_missing_libass() {
        for said in [
            "No such filter: 'subtitles'",
            "Unknown filter 'subtitles'",
            "Filter subtitles not found",
            "libass: not compiled in",
        ] {
            assert!(missing_filter(said), "missed {said}");
        }
        for said in ["No such filter: 'drawtext'", "Invalid argument", ""] {
            assert!(!missing_filter(said), "blamed libass for {said}");
        }
    }
}
