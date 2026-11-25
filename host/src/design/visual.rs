//! Visual regression: render an artifact and compare it with the baseline stored beside its HTML.
//!
//! The render is the host's hidden one, the same headless Chromium and the same window a video's
//! stills use (`chat::video`): the artifact's first 1440×900, settled, exactly as the desktop's
//! own export starts. A baseline is one PNG at `artifacts/<id>/baseline.png`; the first test with
//! no baseline stores it, and `baseline: true` replaces it on purpose. `visualTestAll` runs the same
//! comparison over every published artifact of a bot and names the ones that moved.

use super::{bot_id, bot_row, published};
use crate::chat::artifacts::{self, Artifact};
use crate::hub::Hub;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The window the desktop's export opens before it grows: the still's first frame.
const WIDTH: u32 = 1440;
const HEIGHT: u32 = 900;
/// A channel may move by this much (anti-aliasing, font rasterization) and still count as the same pixel.
const TOLERANCE: u8 = 2;
const BASELINE: &str = "baseline.png";

/// `visual_test {botId, artifactId, baseline?}`: renders the artifact, stores the baseline when
/// there is none or `baseline` is true, and otherwise reports `{changed, percent, baseline}`.
pub async fn call(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let id = b["artifactId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`artifactId` is required")?;
    let artifact = published(hub, bot, id)?;
    let replace = b["baseline"].as_bool().unwrap_or(false);
    let comparison = compare(hub, bot, &artifact.id, replace).await?;
    let mut answer = json!({
        "changed": comparison.changed,
        "percent": comparison.percent,
        "baseline": comparison.baseline.display().to_string(),
        "stored": comparison.stored,
        "sha256": comparison.sha256,
        "artifactId": artifact.id,
    });
    if let Some(baseline_sha256) = comparison.baseline_sha256 {
        answer["baselineSha256"] = json!(baseline_sha256);
    }
    Ok(answer)
}

/// `visualTestAll {botId}`: renders every published artifact, writes the baseline of one that has
/// none, and answers `{changed: [{artifactId, percent}], total}`, most changed first.
pub async fn all(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    bot_row(hub, bot)?;
    let listed: Vec<Artifact> = artifacts::list(&hub.store, bot).into_iter().filter(Artifact::is_public).collect();
    let total = listed.len();
    let mut changed = Vec::new();
    let mut stored = 0usize;
    let mut failed = Vec::new();
    for artifact in &listed {
        match compare(hub, bot, &artifact.id, false).await {
            Ok(comparison) if comparison.stored => stored += 1,
            Ok(comparison) if comparison.changed => {
                changed.push(json!({"artifactId": artifact.id, "percent": comparison.percent}));
            }
            Ok(_) => {}
            Err(error) => failed.push(json!({"artifactId": artifact.id, "error": format!("{error:#}")})),
        }
    }
    Ok(summary(changed, total, stored, failed))
}

/// What comparing one artifact with its baseline found.
struct Comparison {
    percent: f64,
    changed: bool,
    /// A baseline was written (there was none, or `replace` asked for one).
    stored: bool,
    baseline: PathBuf,
    sha256: String,
    baseline_sha256: Option<String>,
}

/// Renders `id` and compares it with its baseline, storing the baseline when there is none or
/// `replace` is true.
async fn compare(hub: &Arc<Hub>, bot: &str, id: &str, replace: bool) -> Result<Comparison> {
    let html = artifacts::html_path(bot, id)?;
    let folder = artifacts::root(bot).join(id);
    let baseline = folder.join(BASELINE);
    let still = std::env::temp_dir().join(format!("codync-visual-{}.png", uuid::Uuid::new_v4()));
    if let Err(error) = crate::chat::video::capture_still(hub, &html, &still, WIDTH, HEIGHT).await {
        let _ = std::fs::remove_file(&still);
        return Err(error).context("rendering the artifact");
    }
    let rendered = std::fs::read(&still).with_context(|| format!("reading {}", still.display()));
    let _ = std::fs::remove_file(&still);
    let rendered = rendered?;
    let sha256 = crate::chat::files::digest_hex(&Sha256::digest(&rendered));
    if replace || !baseline.is_file() {
        write_baseline(&baseline, &rendered)?;
        return Ok(Comparison { percent: 0.0, changed: false, stored: true, baseline, sha256, baseline_sha256: None });
    }
    let stored = std::fs::read(&baseline).with_context(|| format!("reading {}", baseline.display()))?;
    let baseline_sha256 = crate::chat::files::digest_hex(&Sha256::digest(&stored));
    let percent = if baseline_sha256 == sha256 { 0.0 } else { percent_different(&rendered, &stored)? };
    Ok(Comparison {
        percent,
        changed: percent > 0.0,
        stored: false,
        baseline,
        sha256,
        baseline_sha256: Some(baseline_sha256),
    })
}

/// The batch's answer: the changed artifacts, most changed first, and how many were looked at,
/// stored and couldn't render.
pub(super) fn summary(mut changed: Vec<Value>, total: usize, stored: usize, failed: Vec<Value>) -> Value {
    changed.sort_by(|left, right| percent_of(right).total_cmp(&percent_of(left)));
    json!({"changed": changed, "total": total, "stored": stored, "failed": failed})
}

/// A batch entry's percentage, 0 when it carries none.
fn percent_of(value: &Value) -> f64 {
    value["percent"].as_f64().unwrap_or(0.0)
}

/// The baseline's PNG goes whole: a partial file and one rename, so a failed write never leaves a
/// half image the next test compares against.
fn write_baseline(path: &Path, bytes: &[u8]) -> Result<()> {
    let folder = path.parent().context("the baseline has no folder")?;
    std::fs::create_dir_all(folder).with_context(|| format!("creating {}", folder.display()))?;
    let partial = path.with_extension("partial");
    std::fs::write(&partial, bytes).with_context(|| format!("writing {}", partial.display()))?;
    std::fs::rename(&partial, path).with_context(|| format!("writing {}", path.display()))
}

/// The share of pixels that differ, as a percentage rounded to two decimals. A different size is
/// a different picture.
#[allow(clippy::cast_precision_loss)] // the picture is far below 2^53 pixels
fn percent_different(rendered: &[u8], baseline: &[u8]) -> Result<f64> {
    let rendered = image::load_from_memory(rendered).context("the rendered artifact isn't a PNG")?.to_rgba8();
    let baseline = image::load_from_memory(baseline).context("the stored baseline isn't a PNG")?.to_rgba8();
    if rendered.dimensions() != baseline.dimensions() {
        return Ok(100.0);
    }
    let mut different = 0u64;
    for (left, right) in rendered.pixels().zip(baseline.pixels()) {
        if left.0.iter().zip(right.0.iter()).any(|(left, right)| left.abs_diff(*right) > TOLERANCE) {
            different += 1;
        }
    }
    let total = u64::from(rendered.width()) * u64::from(rendered.height());
    let percent = if total == 0 { 100.0 } else { different as f64 * 100.0 / total as f64 };
    Ok((percent * 100.0).round() / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(pixels: &[[u8; 4]], width: u32) -> Vec<u8> {
        let height = u32::try_from(pixels.len()).unwrap() / width;
        let mut buffer = image::RgbaImage::new(width, height);
        for (index, pixel) in pixels.iter().enumerate() {
            let x = u32::try_from(index).unwrap() % width;
            let y = u32::try_from(index).unwrap() / width;
            buffer.put_pixel(x, y, image::Rgba(*pixel));
        }
        let mut bytes = Vec::new();
        image::DynamicImage::ImageRgba8(buffer)
            .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
            .expect("png");
        bytes
    }

    #[test]
    fn an_identical_picture_has_no_different_pixels() {
        let pixels = [[255, 255, 255, 255], [0, 0, 0, 255], [10, 20, 30, 255], [1, 2, 3, 255]];
        assert!(percent_different(&png(&pixels, 2), &png(&pixels, 2)).unwrap().abs() < 0.001);
    }

    #[test]
    fn a_changed_pixel_is_its_share_of_the_picture() {
        let before = [[255, 255, 255, 255], [0, 0, 0, 255], [10, 20, 30, 255], [1, 2, 3, 255]];
        let after = [[255, 255, 255, 255], [255, 0, 0, 255], [10, 20, 30, 255], [1, 2, 3, 255]];
        assert!((percent_different(&png(&after, 2), &png(&before, 2)).unwrap() - 25.0).abs() < 0.01);
        // A size change is a different picture, not a pixel count.
        assert!((percent_different(&png(&after, 2), &png(&before[..2], 2)).unwrap() - 100.0).abs() < 0.01);
    }
}
