#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/core/sound.ts`: the 29 built-in WAVs, their
//! categories and the volume range. Only `botInsights` calls this.

use serde_json::Value;

/// All built-in sounds, in the order they are served and shown (SOUND_NAMES).
pub const SOUND_NAMES: [&str; 29] = [
    "peek", "open", "close", "hover", "blip", "slap", "annoyed", "dizzy", "greet", "work", "finish", "error",
    "approval", "question", "approve", "gulp", "tick", "send", "love", "pop", "proud", "wink", "yawn", "attach",
    "think", "search", "rate", "sleep", "greeting",
];

/// Default volume of the master gain (0.12).
pub const DEFAULT_VOLUME: f64 = 0.12;

/// Top of the volume slider (0.2).
pub const MAX_VOLUME: f64 = 0.2;

/// Where the WAVs are served from.
pub const SOUNDS_DIR: &str = "/sounds";

/// Sounds that are Mochi's expressions rather than UI feedback.
pub const MOCHI_SOUNDS: [&str; 14] = [
    "peek", "blip", "slap", "annoyed", "dizzy", "greet", "gulp", "love", "pop", "proud", "wink", "yawn", "sleep",
    "greeting",
];

/// Whether a name is one of the built-in sounds.
pub fn is_sound_name(name: &str) -> bool {
    SOUND_NAMES.contains(&name)
}

/// Number of built-in sounds.
pub fn sound_count() -> usize {
    SOUND_NAMES.len()
}

/// Index of a sound in the catalogue.
pub fn sound_index(name: &str) -> Option<usize> {
    SOUND_NAMES.iter().position(|candidate| *candidate == name)
}

/// Sound at an index, wrapping around.
pub fn sound_at(index: usize) -> &'static str {
    SOUND_NAMES.get(index % sound_count()).copied().unwrap_or("peek")
}

/// URL of a sound's WAV file.
pub fn sound_file(name: &str) -> String {
    format!("{SOUNDS_DIR}/{name}.wav")
}

/// Name of a sound from its URL, if it is a built-in one.
pub fn sound_name_from_file(path: &str) -> Option<&str> {
    let name = path.strip_prefix(SOUNDS_DIR)?.strip_prefix('/')?.strip_suffix(".wav")?;
    is_sound_name(name).then_some(name)
}

/// Volume clamped to the slider range.
pub fn clamp_volume(volume: f64) -> f64 {
    crate::bdots_anim::clamp(volume, 0.0, MAX_VOLUME)
}

/// Volume as a whole-number percentage of the slider range.
pub fn volume_percent(volume: f64) -> u64 {
    (clamp_volume(volume) / MAX_VOLUME * 100.0).round() as u64
}

/// Volume from a percentage of the slider range.
pub fn volume_from_percent(percent: u64) -> f64 {
    clamp_volume(percent as f64 / 100.0 * MAX_VOLUME)
}

/// Whether a volume is inside the slider range.
pub fn is_volume_valid(volume: f64) -> bool {
    (0.0..=MAX_VOLUME).contains(&volume)
}

/// Whether a sound has a user file replacing the built-in one.
pub fn is_customized(name: &str, customized: &[String]) -> bool {
    is_sound_name(name) && customized.iter().any(|entry| entry == name)
}

/// Customized names after adding a sound, without duplicates.
pub fn mark_customized(name: &str, customized: &[String]) -> Vec<String> {
    let mut out = customized.to_vec();
    if is_sound_name(name) && !is_customized(name, &out) {
        out.push(name.to_owned());
    }
    out
}

/// Whether a sound is one of Mochi's expressions.
pub fn is_mochi_sound(name: &str) -> bool {
    MOCHI_SOUNDS.contains(&name)
}

/// Category of a sound, for the card's grouping.
pub fn sound_category(name: &str) -> &'static str {
    if !is_sound_name(name) {
        "unknown"
    } else if is_mochi_sound(name) {
        "mochi"
    } else {
        "ui"
    }
}

/// Built-in sounds in a category.
pub fn sounds_in_category(category: &str) -> Vec<&'static str> {
    SOUND_NAMES.iter().copied().filter(|name| sound_category(name) == category).collect()
}

/// Human-readable name of a sound.
pub fn sound_label(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

/// One line describing a sound (soundLine).
pub fn sound_line(name: &str, customized: &[String]) -> String {
    let source = if is_customized(name, customized) { "custom" } else { "built-in" };
    format!("{} · {}", sound_label(name), source)
}

/// Enabled state after a toggle.
pub fn toggle_enabled(enabled: bool) -> bool {
    !enabled
}

/// Whether a sound can currently play.
pub fn is_playable(name: &str, enabled: bool) -> bool {
    enabled && is_sound_name(name)
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(customized: &[String], volume: f64, enabled: bool) -> Vec<(&'static str, String)> {
    vec![
        ("sounds", count_label(sound_count())),
        ("mochi", count_label(sounds_in_category("mochi").len())),
        ("custom", count_label(customized.len())),
        ("volume", format!("{}%", volume_percent(volume))),
        ("enabled", if enabled { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue() {
        assert_eq!(SOUND_NAMES.len(), 29);
        assert_eq!(DEFAULT_VOLUME, 0.12);
        assert_eq!(MAX_VOLUME, 0.2);
        assert!(is_sound_name("greet"));
        assert!(!is_sound_name("nope"));
        assert_eq!(sound_count(), 29);
        assert_eq!(sound_index("peek"), Some(0));
        assert_eq!(sound_index("nope"), None);
        assert_eq!(sound_at(0), "peek");
        assert_eq!(sound_at(29), "peek");
        assert_eq!(sound_file("greet"), "/sounds/greet.wav");
        assert_eq!(sound_name_from_file("/sounds/greet.wav"), Some("greet"));
        assert_eq!(sound_name_from_file("/sounds/nope.wav"), None);
    }

    #[test]
    fn volume() {
        assert_eq!(clamp_volume(1.0), MAX_VOLUME);
        assert_eq!(clamp_volume(-1.0), 0.0);
        assert_eq!(clamp_volume(DEFAULT_VOLUME), DEFAULT_VOLUME);
        assert_eq!(volume_percent(MAX_VOLUME), 100);
        assert_eq!(volume_percent(DEFAULT_VOLUME), 60);
        assert!(is_volume_valid(DEFAULT_VOLUME));
        assert!(!is_volume_valid(0.5));
        assert_eq!(volume_from_percent(50), 0.1);
    }

    #[test]
    fn categories_and_custom_sounds() {
        assert!(is_mochi_sound("yawn"));
        assert!(!is_mochi_sound("send"));
        assert_eq!(sound_category("send"), "ui");
        assert_eq!(sound_category("nope"), "unknown");
        assert_eq!(sounds_in_category("mochi").len(), 14);
        assert_eq!(sound_label("annoyed"), "Annoyed");
        let customized = mark_customized("greet", &[]);
        assert_eq!(customized, ["greet"]);
        assert!(is_customized("greet", &customized));
        assert_eq!(mark_customized("greet", &customized), customized);
        assert!(sound_line("greet", &customized).contains("custom"));
    }

    #[test]
    fn presentation() {
        assert!(!toggle_enabled(true));
        assert!(is_playable("greet", true));
        assert!(!is_playable("greet", false));
        assert!(!is_playable("nope", true));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&[], DEFAULT_VOLUME, true).len(), 5);
    }
}
