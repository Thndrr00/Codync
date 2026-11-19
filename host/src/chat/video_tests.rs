use super::bins::{Stored, require_bins};
use super::*;

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("codync-video-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn arguments_are_checked_before_anything_runs() {
    let most = f64::from(MAX_DURATION_SECS);
    assert_eq!(checked_duration(&json!({}), DEFAULT_DURATION_SECS, most).unwrap(), DEFAULT_DURATION_SECS);
    assert_eq!(checked_duration(&json!({"duration": 1}), DEFAULT_DURATION_SECS, most).unwrap(), 1.0);
    assert_eq!(checked_duration(&json!({"duration": 60}), DEFAULT_DURATION_SECS, most).unwrap(), 60.0);
    for bad in [
        json!({"duration": 0.5}),
        json!({"duration": 61}),
        json!({"duration": -1}),
        json!({"duration": "10"}),
        json!({"duration": true}),
    ] {
        assert!(checked_duration(&bad, DEFAULT_DURATION_SECS, most).is_err(), "accepted {bad}");
    }

    assert_eq!(checked_fps(&json!({})).unwrap(), DEFAULT_FPS);
    for good in FPS_CHOICES {
        assert_eq!(checked_fps(&json!({"fps": good})).unwrap(), good);
    }
    for bad in [json!({"fps": 25}), json!({"fps": 12}), json!({"fps": "30"}), json!({"fps": 30.5})] {
        assert!(checked_fps(&bad).is_err(), "accepted {bad}");
    }

    assert_eq!(checked_side(&json!({}), "width", DEFAULT_WIDTH).unwrap(), DEFAULT_WIDTH);
    assert_eq!(checked_side(&json!({"height": MIN_SIDE}), "height", DEFAULT_HEIGHT).unwrap(), MIN_SIDE);
    assert_eq!(checked_side(&json!({"width": MAX_SIDE}), "width", DEFAULT_WIDTH).unwrap(), MAX_SIDE);
    for bad in [json!({"width": 319}), json!({"width": 3841}), json!({"width": "1920"})] {
        assert!(checked_side(&bad, "width", DEFAULT_WIDTH).is_err(), "accepted {bad}");
    }

    assert_eq!(frame_count(10.0, 30), 300);
    assert_eq!(frame_count(1.0, 24), 24);
    assert_eq!(frame_count(60.0, 60), 3600);
}

#[test]
fn a_narration_needs_words_and_an_optional_voice() {
    assert!(narration(&json!({})).unwrap().is_none());
    assert!(narration(&json!({"narration": null})).unwrap().is_none());

    let words = narration(&json!({"narration": {"text": "  A short welcome.  "}})).unwrap().unwrap();
    assert_eq!(words.text, "A short welcome.");
    assert!(words.voice.is_none());

    let voiced = narration(&json!({"narration": {"text": "Hi", "voice": "nova"}})).unwrap().unwrap();
    assert_eq!(voiced.voice.as_deref(), Some("nova"));

    for (bad, why) in [
        (json!({"narration": "hello"}), "must be an object"),
        (json!({"narration": {}}), "narration.text is required"),
        (json!({"narration": {"text": "   "}}), "narration.text is required"),
        (json!({"narration": {"text": "Hi", "voice": 3}}), "voice must be a string"),
    ] {
        let error = narration(&bad).unwrap_err().to_string();
        assert!(error.contains(why), "{bad}: {error}");
    }
}

#[test]
fn missing_binaries_name_what_to_install() {
    let stored = Stored::default();
    let ffmpeg = PathBuf::from("ffmpeg");
    let chromium = PathBuf::from("chrome");

    let missing_ffmpeg = require_bins(None, Some(chromium.clone()), &stored).unwrap_err().to_string();
    assert!(missing_ffmpeg.contains("ffmpeg"), "{missing_ffmpeg}");
    assert!(missing_ffmpeg.contains("install"), "{missing_ffmpeg}");

    let missing_chromium = require_bins(Some(ffmpeg), None, &stored).unwrap_err().to_string();
    assert!(missing_chromium.contains("Chromium"), "{missing_chromium}");
    assert!(missing_chromium.contains("install"), "{missing_chromium}");

    let both = require_bins(None, None, &stored).unwrap_err().to_string();
    assert!(both.contains("ffmpeg") && both.contains("Chromium"), "{both}");
    assert!(!both.contains('\n'), "{both}");

    let configured = Stored { ffmpeg: "C:/tools/ffmpeg".into(), chromium: String::new() };
    let configured = require_bins(None, Some(chromium), &configured).unwrap_err().to_string();
    assert!(configured.contains("C:/tools/ffmpeg"), "{configured}");
    assert!(configured.contains("Settings"), "{configured}");
}

#[test]
fn every_frame_opens_the_page_seeked_to_its_millisecond() {
    let path = std::env::temp_dir().join("a b.html");
    let url = seek_url(&path, 1500).unwrap();
    assert!(url.starts_with("file://"), "{url}");
    assert!(url.contains("a%20b.html"), "{url}");
    assert!(url.ends_with("?t=1500"), "{url}");

    let mut existing = Url::parse("https://example.test/a.html?scene=1").unwrap();
    add_seek(&mut existing, 0);
    assert_eq!(existing.as_str(), "https://example.test/a.html?scene=1&t=0");

    assert!(seek_url(Path::new("relative.html"), 0).is_err());
    assert_eq!(millis_for_frame(0, 60), 0);
    assert_eq!(millis_for_frame(59, 60), 983);
}

#[test]
fn a_composition_must_be_html_inside_the_workspace() {
    let dir = scratch_dir("paths");
    std::fs::create_dir_all(dir.join("nested")).unwrap();
    std::fs::write(dir.join("clip.html"), "<!doctype html>").unwrap();
    std::fs::write(dir.join("clip.txt"), "not html").unwrap();
    let cwd = dir.to_string_lossy().into_owned();

    let expected = dir.join("clip.html").canonicalize().unwrap();
    assert_eq!(html_path(&cwd, "clip.html").unwrap(), expected);
    assert!(html_path(&cwd, &dir.join("clip.html").to_string_lossy()).is_ok());
    assert!(html_path(&cwd, "nested/../clip.html").is_err(), "a parent step is refused even inside");

    for (path, why) in
        [("clip.txt", "html"), ("../outside.html", "leave your workspace"), ("missing.html", "doesn't exist")]
    {
        let error = html_path(&cwd, path).unwrap_err().to_string();
        assert!(error.contains(why), "{path}: {error}");
    }

    let outside = std::env::temp_dir().join(format!("codync-video-outside-{}.html", uuid::Uuid::new_v4()));
    std::fs::write(&outside, "<!doctype html>").unwrap();
    let error = html_path(&cwd, &outside.to_string_lossy()).unwrap_err().to_string();
    assert!(error.contains("leave your workspace"), "{error}");

    std::fs::remove_file(&outside).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
