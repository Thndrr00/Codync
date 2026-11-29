//! Images and videos made with the user's own agent subscription, ported from `OpenBot` 0.70.0
//! (`src/backend/agent/image-generation.ts`, `src/backend/grok-media.ts`,
//! `src/backend/workflows/workflow-walk.ts` `mediaStepPrompt`, and
//! `packages/contracts/src/ipc-workflows.ts` `WORKFLOW_MEDIA_MODELS`).
//!
//! No API key is added and no second runner starts: the Codex CLI's `image_gen` and the Grok CLI's
//! `image_gen`, `image_edit`, `image_to_video` and `reference_to_video` tools make the file inside
//! the bot's own turn, and its subscription pays for it. The host writes the request (`command`),
//! reads what the tool left (`output`) and keeps the picture as a file message (`share`).
//!
//! The command is a chat message that starts with `/image` or `/video`; its flags say what to
//! make. Clients offer the flags as a picker, so a person never types one. Ported behaviour that
//! matters: an unknown or unsupported setting falls back to the model's first choice rather than
//! failing the turn, a transparent background is asked for in words the provider's tool obeys
//! (Codex's tool makes clear pixels, Grok's cannot, so it gets one flat colour), and a video names
//! its frames, its pictures and its voice by the tool's own inputs.

pub mod batch;
pub mod catalog;
pub mod command;
pub mod flow;
pub mod output;
pub mod size;
pub mod sunra;

pub use batch::{
    BATCH_SIZES, BatchResult, BatchStatus, DEFAULT_BATCH, MAX_BATCH, MAX_STEP_FILES, MODEL_UNAVAILABLE,
    REFERENCE_RETENTION, REFERENCE_RETENTION_DAYS, batch_credits, batch_credits_view, batch_results, default_batch,
    kept_files, media_batch, model_available, reference_expired,
};
pub use output::{Output, decode_base64, display_name, display_name_from_prompt, kind, output};

use anyhow::{Result, bail, ensure};
use command::{Frames, Request};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// The aspect ratios a model makes when it names none; the first is the default. Ported from
/// `OpenBot` 0.73.0, which added 4:5 for a social post and 5:4 for a print.
pub const ASPECTS: [&str; 6] = ["1:1", "4:3", "16:9", "9:16", "4:5", "5:4"];
/// The lengths of a video in seconds, for a model that names none.
pub const DURATIONS: [u32; 2] = [6, 10];
/// The resolutions of a video, for a model that names none; the first is the default.
pub const RESOLUTIONS: [&str; 2] = ["480p", "720p"];
/// The preset voices the Grok Imagine video tools speak in (Grok CLI 1.0.77).
pub const VOICES: [(&str, &str); 4] = [("ara", "Ara"), ("eve", "Eve"), ("leo", "Leo"), ("rex", "Rex")];
/// The most reference pictures a Grok video tool takes.
pub const MAX_REFERENCES: usize = 14;
/// The longest description a request may carry.
pub const MAX_PROMPT_BYTES: usize = 8_000;

/// The smallest and largest side of a custom picture, from OpenBot 0.70.0
/// (`workflowMediaSize` / `isWorkflowMediaSide`).
pub const MEDIA_SIZE_MIN: u32 = 64;
pub const MEDIA_SIZE_MAX: u32 = 4096;
/// The most provider options, mode inputs and option names/values a step may carry.
pub const MEDIA_OPTIONS_MAX: usize = 16;
pub const MEDIA_INPUT_LIST_MAX: usize = 16;
pub const MEDIA_OPTION_TEXT_MAX: usize = 64;
pub const MEDIA_STEP_LINK_MAX: usize = 200;

/// The advanced inputs of an image step: an exact size, frame step links, a background, provider
/// options and a mode that names frames, references, videos and audios. All are optional: an older
/// step carries none and makes exactly what it made before (OpenBot 0.70.0 `WorkflowMediaSpecs`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageInputs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_frame: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_frame: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frames: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub videos: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audios: Vec<String>,
}

impl ImageInputs {
    pub fn is_empty(&self) -> bool {
        self.width.is_none()
            && self.height.is_none()
            && self.first_frame.is_none()
            && self.last_frame.is_none()
            && self.background.is_none()
            && self.options.is_empty()
            && self.mode.is_none()
            && self.frames.is_empty()
            && self.references.is_empty()
            && self.videos.is_empty()
            && self.audios.is_empty()
    }

    fn note(&self) -> String {
        let mut words = Vec::new();
        if let Some(mode) = &self.mode {
            words.push(format!("Mode: {mode}."));
        }
        for (name, values) in [
            ("frames", &self.frames),
            ("references", &self.references),
            ("videos", &self.videos),
            ("audios", &self.audios),
        ] {
            if !values.is_empty() {
                words.push(format!("{name}: {}.", values.join(", ")));
            }
        }
        for (name, value) in &self.options {
            words.push(format!("{name}: {value}."));
        }
        words.join(" ")
    }

    /// Applies the bounded inputs to an agent-tool request: exact pixels, a clear background the
    /// model supports, the frames it takes and the mode's extra inputs in the description.
    pub fn apply(&self, request: &mut Request) {
        if request.kind == Kind::Image
            && let (Some(width), Some(height)) = (self.width, self.height)
        {
            request.size = Some(size::Size { width, height });
        }
        if self.background.as_deref() == Some("transparent") && request.kind == Kind::Image && request.model.transparent
        {
            request.transparent = true;
        }
        if let Some(first) = &self.first_frame {
            request.frames.first = Some(first.clone());
        }
        if let Some(last) = &self.last_frame {
            request.frames.last = Some(last.clone());
        }
        if !self.frames.is_empty() || !self.references.is_empty() {
            request.frames.references.extend(self.frames.iter().cloned());
            request.frames.references.extend(self.references.iter().cloned());
        }
        let note = self.note();
        if !note.is_empty() && request.prompt.len() + note.len() + 1 <= MAX_PROMPT_BYTES {
            request.prompt.push(' ');
            request.prompt.push_str(&note);
        }
    }

    /// The parts a Sunra request can take: a clear background and the mode's extra inputs. Its
    /// frames come from the connected pictures, already read from the step's body.
    pub fn apply_sunra(&self, request: &mut sunra::Request) {
        if self.background.as_deref() == Some("transparent") && request.plan.transparent {
            request.transparent = true;
        }
        let note = self.note();
        if !note.is_empty() && request.prompt.len() + note.len() + 1 <= MAX_PROMPT_BYTES {
            request.prompt.push(' ');
            request.prompt.push_str(&note);
        }
    }
}

/// Reads and bounds the advanced inputs of an image step. A custom size needs both sides and stays
/// inside OpenBot's 64–4096 range; every id list is capped. Pure; an out-of-range value is refused
/// rather than silently clamped, so a saved step cannot ask for a picture the tools cannot make.
pub fn image_inputs(node: &Value) -> Result<ImageInputs> {
    let fields = node.get("fields").filter(|value| !value.is_null()).unwrap_or(node);
    let fields = fields.as_object().ok_or_else(|| anyhow::anyhow!("image inputs must be an object"))?;
    let id = |key: &str, max: usize| -> Result<Option<String>> {
        match fields.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(text)) => {
                ensure!(
                    !text.is_empty() && text.chars().count() <= max && !text.chars().any(char::is_control),
                    "`{key}` must be text of at most {max} characters"
                );
                Ok(Some(text.clone()))
            }
            _ => bail!("`{key}` must be text"),
        }
    };
    let side = |key: &str| -> Result<Option<u32>> {
        match fields.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Number(number)) => {
                let value = number
                    .as_u64()
                    .and_then(|value| u32::try_from(value).ok())
                    .filter(|value| (MEDIA_SIZE_MIN..=MEDIA_SIZE_MAX).contains(value));
                value.map(Some).ok_or_else(|| anyhow::anyhow!("`{key}` must be {MEDIA_SIZE_MIN} to {MEDIA_SIZE_MAX}"))
            }
            _ => bail!("`{key}` must be a whole number"),
        }
    };
    let background = id("background", MEDIA_OPTION_TEXT_MAX)?;
    if let Some(value) = &background {
        ensure!(value == "solid" || value == "transparent", "`background` must be solid or transparent");
    }
    let mode = id("mode", MEDIA_OPTION_TEXT_MAX)?;
    let list = |key: &str| -> Result<Vec<String>> {
        match fields.get(key) {
            None | Some(Value::Null) => Ok(Vec::new()),
            Some(Value::Array(items)) => {
                ensure!(items.len() <= MEDIA_INPUT_LIST_MAX, "`{key}` has at most {MEDIA_INPUT_LIST_MAX} entries");
                items
                    .iter()
                    .map(|item| {
                        let text = item.as_str().ok_or_else(|| anyhow::anyhow!("`{key}` must hold text"))?;
                        ensure!(
                            !text.is_empty()
                                && text.chars().count() <= MEDIA_STEP_LINK_MAX
                                && !text.chars().any(char::is_control),
                            "`{key}` holds text of at most {MEDIA_STEP_LINK_MAX} characters"
                        );
                        Ok(text.to_owned())
                    })
                    .collect()
            }
            _ => bail!("`{key}` must be a list"),
        }
    };
    let mut options = BTreeMap::new();
    if let Some(value) = fields.get("options").filter(|value| !value.is_null()) {
        let object = value.as_object().ok_or_else(|| anyhow::anyhow!("`options` must be an object"))?;
        ensure!(object.len() <= MEDIA_OPTIONS_MAX, "`options` has at most {MEDIA_OPTIONS_MAX} entries");
        for (name, value) in object {
            let text = value.as_str().ok_or_else(|| anyhow::anyhow!("option `{name}` must be text"))?;
            ensure!(
                !name.is_empty()
                    && name.chars().count() <= MEDIA_OPTION_TEXT_MAX
                    && !text.is_empty()
                    && text.chars().count() <= MEDIA_OPTION_TEXT_MAX
                    && !name.chars().any(char::is_control)
                    && !text.chars().any(char::is_control),
                "provider options have names and values of at most {MEDIA_OPTION_TEXT_MAX} characters"
            );
            options.insert(name.clone(), text.to_owned());
        }
    }
    let (width, height) = (side("width")?, side("height")?);
    ensure!(width.is_some() == height.is_some(), "`width` and `height` must be given together");
    Ok(ImageInputs {
        width,
        height,
        first_frame: id("firstFrame", MEDIA_STEP_LINK_MAX)?,
        last_frame: id("lastFrame", MEDIA_STEP_LINK_MAX)?,
        background,
        options,
        mode,
        frames: list("frames")?,
        references: list("references")?,
        videos: list("videos")?,
        audios: list("audios")?,
    })
}

/// Whether a request carries any advanced image input, so an update that omits them keeps the
/// saved ones. Pure; the host calls this before it rewrites a step's inputs.
pub fn has_image_inputs(node: &Value) -> bool {
    [
        "width",
        "height",
        "firstFrame",
        "lastFrame",
        "background",
        "options",
        "mode",
        "frames",
        "references",
        "videos",
        "audios",
    ]
    .iter()
    .any(|key| node.get(*key).is_some())
}

/// What a model makes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Image,
    Video,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Video => "video",
        }
    }
}

/// What a model makes, as the clients list it: a model never offers a flag it ignores.
pub fn capabilities(model: &catalog::Model) -> Value {
    catalog::capabilities_view(
        catalog::aspects(model),
        catalog::durations(model),
        catalog::resolutions(model),
        model.transparent,
        model.voices,
    )
}

/// The nearest value of `choices` to `asked`, or the first choice: a setting kept from another
/// model becomes one this one makes (port of `workflowMediaSpecs`).
pub fn nearest(choices: &[u32], asked: u32) -> u32 {
    choices
        .iter()
        .copied()
        .reduce(|best, value| if value.abs_diff(asked) <= best.abs_diff(asked) { value } else { best })
        .unwrap_or(asked)
}

/// The first words of a prompt as a safe, short file-name stem. Pure: only letters and digits
/// (of any script), `-` and `_` survive, so a path, quote or control character never reaches a name.
fn prompt_stem(prompt: &str) -> Option<String> {
    const WORDS: usize = 5;
    const CHARS: usize = 40;
    let stem: String = prompt
        .split_whitespace()
        .filter_map(|word| {
            let clean: String = word.chars().filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_').collect();
            (!clean.is_empty()).then_some(clean)
        })
        .take(WORDS)
        .collect::<Vec<_>>()
        .join("-");
    let stem: String = stem.chars().take(CHARS).collect::<String>().to_lowercase();
    let stem = stem.trim_matches(['-', '_']);
    (!stem.is_empty()).then(|| stem.to_owned())
}

/// OpenBot 0.72.0: a made file is named from the first words of its prompt, so the chat shows what
/// was asked for instead of `generated-video.mp4`. Pure; an empty or punctuation-only prompt falls
/// back to the generic name.
pub fn name_from_prompt(prompt: &str, ext: &str) -> String {
    format!("{}.{ext}", prompt_stem(prompt).unwrap_or_else(|| "generated".to_owned()))
}

/// The safe display name of a made file: `generated-image.png`, or `generated-video.mp4`. The
/// extension comes from what the tool wrote, and is one the clients can play or show.
pub fn name(kind: Kind, path: &str, index: usize) -> String {
    name_with_prompt(kind, path, index, None)
}

/// As [`name`], but named after the first words of the prompt when it says something.
pub fn name_with_prompt(kind: Kind, path: &str, index: usize, prompt: Option<&str>) -> String {
    let extension = path.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    let allowed: &[&str] = match kind {
        Kind::Image => &["png", "jpg", "jpeg", "webp", "gif", "avif"],
        Kind::Video => &["mp4", "webm", "mov"],
    };
    let extension = if allowed.contains(&extension.as_str()) {
        extension
    } else {
        match kind {
            Kind::Image => "png".to_owned(),
            Kind::Video => "mp4".to_owned(),
        }
    };
    let stem = prompt.and_then(prompt_stem).unwrap_or_else(|| format!("generated-{}", kind.as_str()));
    let suffix = if index == 0 { String::new() } else { format!("-{}", index + 1) };
    format!("{stem}{suffix}.{extension}")
}

/// A provider job can finish after the agent that asked for it was stopped. A stop ends the agent's
/// turn, not the file the job made: a finished result still goes to chat. Pure so the send path and
/// its test agree — a finished job's files are published either way, while a job that made nothing
/// has nothing to send (and, when it was stopped, is not reported as a result).
#[must_use]
pub fn publish_after_stop<T>(result: Option<&[T]>, cancelled: bool) -> bool {
    match result {
        Some(files) => !files.is_empty(),
        None => !cancelled,
    }
}

/// OpenBot inventory #28: a link to a known video site, recognised without fetching it. Other
/// hosts are refused, so no pure code can be used to probe arbitrary addresses outside egress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoSite {
    YouTube,
    Vimeo,
    TikTok,
    Instagram,
    Facebook,
}

/// The site a video link points to, or `None` when it is not a known video host.
pub fn video_link_kind(url: &str) -> Option<VideoSite> {
    let lower = url.trim().to_ascii_lowercase();
    if !lower.starts_with("https://") && !lower.starts_with("http://") {
        return None;
    }
    let host = lower.split("://").nth(1)?.split('/').next()?;
    let host = host.split('@').last()?.split(':').next()?;
    let site = if host == "youtu.be" || host.ends_with(".youtube.com") || host == "youtube.com" {
        VideoSite::YouTube
    } else if host == "vimeo.com" || host.ends_with(".vimeo.com") {
        VideoSite::Vimeo
    } else if host == "tiktok.com" || host.ends_with(".tiktok.com") {
        VideoSite::TikTok
    } else if host == "instagram.com" || host.ends_with(".instagram.com") {
        VideoSite::Instagram
    } else if host == "facebook.com" || host.ends_with(".facebook.com") || host == "fb.co" {
        VideoSite::Facebook
    } else {
        return None;
    };
    Some(site)
}

/// A bounded plain-text description of a video an agent was asked about. No URL, page text or
/// transcript is fetched here; the caller can fill these fields from an allowed browser snapshot.
pub fn video_info_text(title: &str, author: &str, counts: &str, frames: usize) -> String {
    let clean = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let (title, author, counts) = (clean(title), clean(author), clean(counts));
    let mut out = format!("Video: {}", title.chars().take(240).collect::<String>());
    if !author.is_empty() {
        out.push_str(&format!(" by {}", author.chars().take(120).collect::<String>()));
    }
    if !counts.is_empty() {
        out.push_str(&format!(" ({})", counts.chars().take(120).collect::<String>()));
    }
    if frames > 0 {
        out.push_str(&format!("; {frames} still frames available"));
    }
    out
}

/// A setting of a request that the model does not make, named for the person who asked.
pub fn unsupported(what: &str, value: &str, model: &catalog::Model) -> Result<()> {
    bail!("{} does not make {what} {value}; try another model", model.name)
}

/// The request a flow's media node asks for, checked against its model.
pub fn request(node: &crate::store::FlowMedia) -> Result<Request> {
    let request = check_settings(node)?;
    ensure!(!request.prompt.is_empty(), "the step has no description yet");
    command::check(&request)?;
    Ok(request)
}

/// A node's settings as a request, without needing its description yet.
pub fn check_settings(node: &crate::store::FlowMedia) -> Result<Request> {
    let kind = match node.kind.as_str() {
        "image" => Kind::Image,
        "video" => Kind::Video,
        other => bail!("unknown media kind `{other}`"),
    };
    let model = catalog::model(&node.model).ok_or_else(|| anyhow::anyhow!("unknown media model `{}`", node.model))?;
    ensure!(model.kinds.contains(&kind), "{} does not make a {}; pick another model", model.name, kind.as_str());
    let aspect = catalog::aspects(model)
        .iter()
        .find(|value| **value == node.aspect)
        .ok_or_else(|| anyhow::anyhow!("{} does not make the frame {}", model.name, node.aspect))?;
    let request = Request {
        model,
        kind,
        prompt: node.prompt.trim().to_owned(),
        aspect: (*aspect).to_owned(),
        batch: media_batch(node.batch),
        duration: node.duration,
        resolution: (kind == Kind::Video).then(|| {
            catalog::resolutions(model)
                .iter()
                .find(|value| **value == node.resolution)
                .map(|value| (*value).to_owned())
                .unwrap_or_default()
        }),
        transparent: node.transparent && kind == Kind::Image && model.transparent,
        voice: node
            .voice
            .clone()
            .filter(|voice| kind == Kind::Video && model.voices && VOICES.iter().any(|(id, _)| id == voice)),
        frames: Frames::default(),
        size: None,
    };
    if let Some(resolution) = &request.resolution {
        ensure!(!resolution.is_empty(), "{} does not make the size {}", model.name, node.resolution);
    }
    if kind == Kind::Video {
        // OpenBot 0.74.0: a flow step may pick any length in the model's range, not just its presets.
        ensure!(catalog::valid_duration(request.duration), "{} does not make {} seconds", model.name, node.duration);
    }
    if node.voice.is_some() && kind == Kind::Video && model.voices && request.voice.is_none() {
        bail!("unknown voice `{}`", node.voice.as_deref().unwrap_or_default());
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_keeps_a_shown_extension_and_falls_back_for_others() {
        assert_eq!(name(Kind::Image, "/tmp/a.webp", 0), "generated-image.webp");
        assert_eq!(name(Kind::Image, "/tmp/a.bmp", 0), "generated-image.png");
        assert_eq!(name(Kind::Video, "/tmp/a.mov", 1), "generated-video-2.mov");
        assert_eq!(name(Kind::Video, "/tmp/a.m4v", 0), "generated-video.mp4");
    }

    #[test]
    fn a_prompt_names_a_file_with_its_first_safe_words() {
        assert_eq!(name_from_prompt("A red fox in the snow, cinematic lighting", "mp4"), "a-red-fox-in-the.mp4");
        assert_eq!(name_from_prompt("  multiple   spaces\n and dashes  ", "png"), "multiple-spaces-and-dashes.png");
        assert_eq!(name_from_prompt("../etc/passwd \\ dangerous: name", "mp4"), "etcpasswd-dangerous-name.mp4");
        // Punctuation-only, empty and whitespace prompts keep the generic name.
        for prompt in ["", "   ", "!!! ???", "— —"] {
            assert_eq!(name_from_prompt(prompt, "mp4"), "generated.mp4", "{prompt}");
        }
        // Unicode letters survive, but a name is capped by characters, never cut mid-codepoint.
        let long = "狐狸 在 雪地 上 奔跑 ".repeat(20);
        let named = name_from_prompt(&long, "png");
        assert!(named.starts_with("狐狸-在-雪地-上-奔跑.png"), "{named}");
        assert!(named.chars().count() <= 40 + 4, "{named}");
        let capped = name_from_prompt(&"a".repeat(200), "mp4");
        assert_eq!(capped.chars().count(), 40 + 4, "five long words still cap at 40 characters");
        assert!(!capped.contains("--"), "the cap cannot leave a dangling separator");
    }

    #[test]
    fn a_named_file_keeps_its_extension_and_batch_suffix() {
        assert_eq!(
            name_with_prompt(Kind::Video, "/tmp/a.mov", 2, Some("a paper boat in a gutter")),
            "a-paper-boat-in-a-3.mov"
        );
        assert_eq!(name_with_prompt(Kind::Video, "/tmp/a.m4v", 0, None), "generated-video.mp4");
        assert_eq!(name_with_prompt(Kind::Image, "/tmp/a.bmp", 0, Some("   ")), "generated-image.png");
        assert_eq!(name(Kind::Image, "/tmp/a.webp", 0), "generated-image.webp", "the old path is unchanged");
    }

    #[test]
    fn a_length_moves_to_the_nearest_one_a_model_makes() {
        assert_eq!(nearest(&[4, 6, 8], 7), 8);
        assert_eq!(nearest(&[4, 6, 8], 1), 4);
        assert_eq!(nearest(&[], 9), 9);
    }

    #[test]
    fn an_unsupported_setting_names_the_model() {
        let model = catalog::model("gpt-image").unwrap();
        let error = unsupported("a video", "", model).unwrap_err().to_string();
        assert!(error.contains("GPT Image"), "{error}");
    }

    #[test]
    fn a_video_link_is_recognised_without_fetching_it() {
        use super::{VideoSite, video_info_text, video_link_kind};
        assert_eq!(video_link_kind("https://youtu.be/abc123"), Some(VideoSite::YouTube));
        assert_eq!(video_link_kind("https://www.youtube.com/watch?v=x"), Some(VideoSite::YouTube));
        assert_eq!(video_link_kind("https://vimeo.com/1"), Some(VideoSite::Vimeo));
        assert_eq!(video_link_kind("https://www.tiktok.com/@a/video/1"), Some(VideoSite::TikTok));
        assert_eq!(video_link_kind("https://instagram.com/reel/x"), Some(VideoSite::Instagram));
        assert_eq!(video_link_kind("https://facebook.com/watch/?v=1"), Some(VideoSite::Facebook));
        assert_eq!(video_link_kind("https://example.com/video"), None);
        assert_eq!(video_link_kind("file:///etc/passwd"), None);
        let text = video_info_text(" A  long\n title ", " Ana ", "1.2M views", 3);
        assert!(text.contains("A long title") && text.contains("Ana") && text.contains("1.2M views"));
        assert!(text.contains("3 still frames") && !text.contains('\n'));
    }

    #[test]
    fn a_finished_media_job_is_published_even_when_the_agent_was_stopped() {
        let made = ["picture.png"];
        assert!(publish_after_stop(Some(&made), false));
        assert!(publish_after_stop(Some(&made), true), "a stop does not discard the file the job made");
        assert!(!publish_after_stop(Some(&[] as &[&str]), true), "nothing made means nothing to publish");
        assert!(!publish_after_stop(None::<&[&str]>, true), "a stopped job with no result is not a result");
        assert!(publish_after_stop(None::<&[&str]>, false), "a running job is still on the normal path");
    }

    #[test]
    fn a_step_request_bounds_its_batch_and_needs_a_description() {
        let mut node = crate::store::flow_media::new_media("m".into(), "r".into(), "b".into());
        node.model = "gpt-image".into();
        node.batch = 9;
        assert!(check_settings(&node).is_err(), "a step without a description is not ready");
        node.prompt = "a red fox".into();
        assert_eq!(check_settings(&node).unwrap().batch, 4);
        node.batch = 0;
        assert_eq!(request(&node).unwrap().batch, 1);
    }

    #[test]
    fn advanced_image_inputs_are_bounded_and_reach_the_request() {
        let node = serde_json::json!({"fields": {
            "width": 1024, "height": 1280, "background": "transparent",
            "firstFrame": "media:m1", "lastFrame": "media:m2",
            "options": {"style": "vivid"}, "mode": "frames",
            "frames": ["/tmp/a.png"], "references": ["/tmp/b.png"],
            "videos": ["/tmp/c.mp4"], "audios": ["/tmp/d.mp3"]
        }});
        let inputs = image_inputs(&node).unwrap();
        assert_eq!((inputs.width, inputs.height), (Some(1024), Some(1280)));
        assert_eq!(inputs.first_frame.as_deref(), Some("media:m1"));
        assert_eq!(inputs.options["style"], "vivid");
        assert!(has_image_inputs(&node));
        assert!(!has_image_inputs(&serde_json::json!({})));

        let mut request = Request {
            model: catalog::model("gpt-image").unwrap(),
            kind: Kind::Image,
            prompt: "a red fox".into(),
            aspect: "1:1".into(),
            batch: 1,
            duration: 6,
            resolution: None,
            transparent: false,
            voice: None,
            frames: Frames::default(),
            size: None,
        };
        inputs.apply(&mut request);
        assert_eq!(request.size, Some(size::Size { width: 1024, height: 1280 }));
        assert!(request.frames.first.is_some() && request.frames.last.is_some());
        assert!(request.prompt.contains("Mode: frames"), "{}", request.prompt);

        let mut bad = node.clone();
        bad["fields"]["width"] = serde_json::json!(63);
        assert!(image_inputs(&bad).is_err(), "a side below the minimum is refused");
        bad["fields"]["width"] = serde_json::json!(1024);
        bad["fields"]["height"] = serde_json::json!(serde_json::Value::Null);
        assert!(image_inputs(&bad).is_err(), "a size needs both sides");
        bad["fields"]["height"] = serde_json::json!(1024);
        bad["fields"]["background"] = serde_json::json!("green");
        assert!(image_inputs(&bad).is_err(), "an unknown background is refused");
        bad["fields"]["background"] = serde_json::json!("solid");
        bad["fields"]["options"] = serde_json::json!({"style": "x".repeat(MEDIA_OPTION_TEXT_MAX + 1)});
        assert!(image_inputs(&bad).is_err(), "a long option is refused");
        bad["fields"]["options"] = serde_json::json!({});
        bad["fields"]["frames"] = serde_json::json!(vec!["x"; MEDIA_INPUT_LIST_MAX + 1]);
        assert!(image_inputs(&bad).is_err(), "too many frame inputs are refused");
    }
}
