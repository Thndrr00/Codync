//! Image optimization: the `chat` server's `optimizeImage`.
//!
//! A file already in the bot's working directory is decoded, optionally scaled down, and encoded
//! again beside it as `<name>-optimized.<ext>`; the original is left untouched. The formats are the
//! `image` crate's own: JPEG is lossy at the requested quality, while PNG and WebP are written
//! lossless, so quality only moves the JPEG. AVIF is answered for exactly as the build allows it.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const TOOLS: [&str; 1] = ["optimizeImage"];

/// An image over this is refused before it is read; a decoded picture of it could be far larger.
const MAX_IMAGE: u64 = 20 * 1024 * 1024;
const DEFAULT_QUALITY: u8 = 80;
const MIN_WIDTH: u32 = 16;
const MAX_WIDTH: u32 = 8192;

/// The formats `optimizeImage` writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    WebP,
    Avif,
    Jpeg,
    Png,
}

impl Format {
    /// The `format` argument; absent means JPEG for a photo and PNG when the picture has
    /// transparency, which is decided once the image is decoded.
    fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "webp" => Ok(Self::WebP),
            "avif" => Ok(Self::Avif),
            "jpeg" => Ok(Self::Jpeg),
            "png" => Ok(Self::Png),
            other => bail!("format must be webp, avif, jpeg or png, not `{other}`"),
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Self::WebP => "webp",
            Self::Avif => "avif",
            Self::Jpeg => "jpg",
            Self::Png => "png",
        }
    }

    /// What the format is called when the tool talks about it.
    fn label(self) -> &'static str {
        match self {
            Self::WebP => "webp",
            Self::Avif => "AVIF",
            Self::Jpeg => "jpeg",
            Self::Png => "png",
        }
    }

    fn image_format(self) -> image::ImageFormat {
        match self {
            Self::WebP => image::ImageFormat::WebP,
            Self::Avif => image::ImageFormat::Avif,
            Self::Jpeg => image::ImageFormat::Jpeg,
            Self::Png => image::ImageFormat::Png,
        }
    }

    /// The one sentence a format this build of the `image` crate can't write gets. Only AVIF is
    /// missing today; the rest of the sentence still names what to use.
    fn supported(self) -> Result<()> {
        if self.image_format().writing_enabled() {
            return Ok(());
        }
        let fix = match self {
            Self::Avif => "save the image as webp, jpeg or png instead",
            _ => "choose another format",
        };
        bail!("{} isn't available in this build of Codync: {fix}.", self.label())
    }
}

pub fn tools() -> [Value; 1] {
    [json!({
        "name": TOOLS[0],
        "description": format!("Re-encode an image already in your working directory into a smaller copy beside it, named <name>-optimized.<ext>, and answer with the size before, the size after and the percent saved. By default a photo becomes a JPEG at quality {DEFAULT_QUALITY} and a picture with transparency stays a PNG; pass format to choose webp, avif, jpeg or png. quality applies to JPEG only, since PNG and WebP are written lossless here, and maxWidth scales the picture down when it is wider. The original is left untouched."),
        "inputSchema": {
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "The image to optimize, relative to your working directory or absolute inside it, at most 20 MiB."},
                "format": {"type": "string", "description": "webp, avif, jpeg or png. By default JPEG for a photo, PNG for an image with transparency."},
                "quality": {"type": "integer", "description": format!("JPEG quality, 1 to 100 (default {DEFAULT_QUALITY}); PNG and WebP are written lossless and ignore it.")},
                "maxWidth": {"type": "integer", "description": format!("Scale the image down to this width in pixels, {MIN_WIDTH} to {MAX_WIDTH}, keeping its proportions. A narrower image is left as it is.")}
            },
            "required": ["path"]
        },
        "annotations": {"readOnlyHint": false, "idempotentHint": false}
    })]
}

/// `optimizeImage {path, format?, quality?, maxWidth?}`.
pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    ensure!(name == TOOLS[0], "unknown image tool: {name}");
    let cwd = crate::chat::media::workspace(hub, bot, "optimized images")?;
    let path = args["path"].as_str().map(str::trim).filter(|path| !path.is_empty()).context("path is required")?;
    let requested = args["format"].as_str().map(Format::parse).transpose()?;
    let quality = checked_quality(&args["quality"])?;
    let max_width = checked_width(&args["maxWidth"])?;
    // A format this build can't write is refused before the file is even opened.
    if let Some(format) = requested {
        format.supported()?;
    }
    let (source, before) = crate::chat::media::capped_file(&cwd, path, "the image", MAX_IMAGE)?;
    let written = tokio::task::spawn_blocking(move || optimize(&source, requested, quality, max_width)).await??;
    let after = std::fs::metadata(&written).with_context(|| format!("reading {}", written.display()))?.len();
    Ok(json!({
        "path": written.display().to_string(),
        "before": before,
        "after": after,
        "savedPercent": crate::chat::media::saved_percent(before, after),
    }))
}

/// Blocking: decodes `source`, scales it down when asked, and writes the re-encoded copy beside it.
fn optimize(source: &Path, requested: Option<Format>, quality: u8, max_width: Option<u32>) -> Result<PathBuf> {
    let reader = image::ImageReader::open(source)
        .with_context(|| format!("reading {}", source.display()))?
        .with_guessed_format()
        .with_context(|| format!("reading the format of {}", source.display()))?;
    let image = reader.decode().with_context(|| format!("decoding {} as an image", source.display()))?;
    let format = match requested {
        Some(format) => format,
        None if image.color().has_alpha() => Format::Png,
        None => Format::Jpeg,
    };
    let image = match max_width {
        Some(width) if width < image.width() => image.resize(width, u32::MAX, image::imageops::FilterType::Lanczos3),
        _ => image,
    };
    let bytes = encode(&image, format, quality)?;
    crate::chat::media::write_beside(source, &bytes, "optimized", format.extension())
}

/// The image as the 8-bit pixels and color type the encoders take; 16-bit sources shrink with the
/// rest of the picture.
fn eight_bit(image: &image::DynamicImage) -> (Vec<u8>, image::ExtendedColorType) {
    if image.color().has_alpha() {
        (image.to_rgba8().into_raw(), image::ExtendedColorType::Rgba8)
    } else {
        (image.to_rgb8().into_raw(), image::ExtendedColorType::Rgb8)
    }
}

fn encode(image: &image::DynamicImage, format: Format, quality: u8) -> Result<Vec<u8>> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    match format {
        Format::Jpeg => {
            let rgb = image.to_rgb8();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, quality)
                .encode_image(&rgb)
                .context("re-encoding the image as JPEG")?;
        }
        Format::Png => {
            let (pixels, color) = eight_bit(image);
            image::ImageEncoder::write_image(
                image::codecs::png::PngEncoder::new_with_quality(
                    &mut bytes,
                    image::codecs::png::CompressionType::Best,
                    image::codecs::png::FilterType::Adaptive,
                ),
                &pixels,
                image.width(),
                image.height(),
                color,
            )
            .context("re-encoding the image as PNG")?;
        }
        Format::WebP => {
            let (pixels, color) = eight_bit(image);
            image::codecs::webp::WebPEncoder::new_lossless(&mut bytes)
                .encode(&pixels, image.width(), image.height(), color)
                .context("re-encoding the image as WebP")?;
        }
        // Only reached when the build has AVIF; otherwise `supported` refused it already.
        Format::Avif => {
            image.write_to(&mut bytes, format.image_format()).context("re-encoding the image as AVIF")?;
        }
    }
    Ok(bytes.into_inner())
}

/// `quality` 1 to 100; absent is 80.
fn checked_quality(value: &Value) -> Result<u8> {
    match value {
        Value::Null => Ok(DEFAULT_QUALITY),
        Value::Number(number) => {
            let quality = number.as_u64().filter(|quality| (1..=100).contains(quality));
            match quality.and_then(|quality| u8::try_from(quality).ok()) {
                Some(quality) => Ok(quality),
                None => bail!("quality must be a whole number from 1 to 100"),
            }
        }
        _ => bail!("quality must be a whole number from 1 to 100"),
    }
}

/// `maxWidth` in pixels; absent leaves the picture at its own size.
fn checked_width(value: &Value) -> Result<Option<u32>> {
    match value {
        Value::Null => Ok(None),
        Value::Number(number) => {
            let pixels = number.as_u64().context("maxWidth must be a whole number of pixels")?;
            ensure!(
                (u64::from(MIN_WIDTH)..=u64::from(MAX_WIDTH)).contains(&pixels),
                "maxWidth must be between {MIN_WIDTH} and {MAX_WIDTH} pixels"
            );
            Ok(Some(u32::try_from(pixels).context("maxWidth is out of range")?))
        }
        _ => bail!("maxWidth must be a whole number of pixels"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::media::test_bot;

    #[test]
    fn only_the_four_formats_are_accepted_and_avif_says_what_to_use() {
        assert_eq!(Format::parse("webp").unwrap(), Format::WebP);
        assert_eq!(Format::parse("AVIF").unwrap(), Format::Avif);
        assert_eq!(Format::parse(" Jpeg ").unwrap(), Format::Jpeg);
        assert_eq!(Format::parse("png").unwrap(), Format::Png);
        for bad in ["gif", "jpg", "avif2", "", "tiff"] {
            assert!(Format::parse(bad).is_err(), "accepted {bad}");
        }
        let error = Format::Avif.supported().unwrap_err().to_string();
        assert!(error.contains("AVIF isn't available"), "{error}");
        assert!(error.contains("webp"), "{error}");
        for format in [Format::WebP, Format::Jpeg, Format::Png] {
            assert!(format.supported().is_ok(), "{format:?} should be writable");
        }
    }

    #[test]
    fn quality_and_max_width_keep_their_range() {
        assert_eq!(checked_quality(&Value::Null).unwrap(), DEFAULT_QUALITY);
        assert_eq!(checked_quality(&json!(1)).unwrap(), 1);
        assert_eq!(checked_quality(&json!(100)).unwrap(), 100);
        for bad in [json!(0), json!(101), json!("80"), json!(80.5), json!(true)] {
            assert!(checked_quality(&bad).is_err(), "accepted {bad}");
        }
        assert_eq!(checked_width(&Value::Null).unwrap(), None);
        assert_eq!(checked_width(&json!(MIN_WIDTH)).unwrap(), Some(MIN_WIDTH));
        assert_eq!(checked_width(&json!(MAX_WIDTH)).unwrap(), Some(MAX_WIDTH));
        for bad in [json!(MIN_WIDTH - 1), json!(MAX_WIDTH + 1), json!("800"), json!(1024.5)] {
            assert!(checked_width(&bad).is_err(), "accepted {bad}");
        }
    }

    #[tokio::test]
    async fn an_image_outside_the_workspace_or_over_the_cap_is_refused() {
        let (hub, dir) = test_bot("optimize-paths");
        std::fs::File::create(dir.join("big.png")).unwrap().set_len(MAX_IMAGE + 1).unwrap();

        let error = call(&hub, "bot", "optimizeImage", &json!({"path": "../shot.png"})).await.unwrap_err().to_string();
        assert!(error.contains("leave your workspace"), "{error}");

        let error = call(&hub, "bot", "optimizeImage", &json!({"path": "missing.png"})).await.unwrap_err().to_string();
        assert!(error.contains("doesn't exist"), "{error}");

        let error = call(&hub, "bot", "optimizeImage", &json!({"path": "big.png"})).await.unwrap_err().to_string();
        assert!(error.contains("20 MiB"), "{error}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn a_written_copy_goes_beside_the_image_and_never_over_it() {
        let (hub, dir) = test_bot("optimize-write");
        let source = dir.join("shot.png");
        image::RgbImage::from_pixel(64, 32, image::Rgb([90, 120, 200])).save(&source).unwrap();
        let before = std::fs::metadata(&source).unwrap().len();

        let answer = call(&hub, "bot", "optimizeImage", &json!({"path": "shot.png", "format": "jpeg", "quality": 70}))
            .await
            .unwrap();
        let path = PathBuf::from(answer["path"].as_str().unwrap());
        assert_eq!(path, dir.join("shot-optimized.jpg").canonicalize().unwrap());
        assert!(path.is_file());
        assert_eq!(answer["before"].as_u64(), Some(before));
        assert_eq!(answer["after"].as_u64(), std::fs::metadata(&path).ok().map(|meta| meta.len()));
        assert!(answer["savedPercent"].is_number());
        assert!(source.is_file(), "the original stays");

        // A second run never replaces the first copy.
        let again =
            call(&hub, "bot", "optimizeImage", &json!({"path": "shot-optimized.jpg", "maxWidth": 16})).await.unwrap();
        let second = PathBuf::from(again["path"].as_str().unwrap());
        assert_eq!(second, dir.join("shot-optimized-2.jpg").canonicalize().unwrap());
        let scaled = image::ImageReader::open(&second).unwrap().with_guessed_format().unwrap().decode().unwrap();
        assert_eq!(scaled.width(), 16);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn avif_is_refused_with_one_sentence() {
        let (hub, dir) = test_bot("optimize-avif");
        image::RgbImage::from_fn(8, 8, |_, _| image::Rgb([1, 2, 3])).save(dir.join("shot.png")).unwrap();
        let error = call(&hub, "bot", "optimizeImage", &json!({"path": "shot.png", "format": "avif"}))
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("AVIF isn't available"), "{error}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
