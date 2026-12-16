#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/VoiceSettings.swift`: the voice feature's
//! preferences and permissions — whether it answers aloud, in which language it answers and in which it
//! listens, the voice and its pitch and speed, and whether the microphone and speech recognition are allowed.
//!
//! Speaking and captions default to on, the answer language to English and the listening one to automatic;
//! the two are independent, so a person may speak French and be answered in English. A stored pitch or speed
//! of zero means "never chosen", and either is kept inside its own range. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The stored key of each preference.
pub const KEYS: [(&str, &str); 13] = [
    ("enabled", "voiceEnabled"),
    ("speak", "voiceSpeakEnabled"),
    ("caption", "voiceCaptionEnabled"),
    ("language", "voiceLanguage"),
    ("listen", "voiceListenLanguage"),
    ("tts", "voiceTTSEngine"),
    ("gender", "voiceElevenGender"),
    ("rate", "voiceRate"),
    ("brain", "voiceClaudeBrain"),
    ("weather", "voiceWeatherEnabled"),
    ("city", "voiceWeatherCity"),
    ("pitchFemale", "voicePitchFemale"),
    ("pitchMale", "voicePitchMale"),
];

/// The default pitch of each voice type: the male one a little higher, so it sounds younger.
pub const PITCH: [(&str, f64); 2] = [("female", 1.1), ("male", 1.25)];

/// The pitch range the settings allow (the system's own goes wider).
pub const PITCH_RANGE: (f64, f64) = (0.8, 1.6);

/// The default speed, as a multiple of the system's rate.
pub const RATE_DEFAULT: f64 = 1.1;

/// The speed range.
pub const RATE_RANGE: (f64, f64) = (0.7, 1.5);

/// The voice engines.
pub const ENGINES: [&str; 2] = ["system", "elevenlabs"];

/// The elevenLabs voice types.
pub const GENDERS: [&str; 2] = ["female", "male"];

/// The languages Coucou answers in.
pub const ANSWERS: [&str; 2] = ["en", "fr"];

/// The languages Coucou listens to: "auto" is the Mac's dictation language.
pub const LISTENS: [&str; 3] = ["auto", "en", "fr"];

/// The permission states.
pub const PERMISSIONS: [&str; 3] = ["granted", "denied", "undetermined"];

/// The stored key of a preference.
pub fn key(name: &str) -> &'static str {
    KEYS.iter().find(|(known, _)| *known == name).map_or("", |(_, stored)| *stored)
}

/// Whether a voice engine is one of ours.
pub fn is_engine(engine: &str) -> bool {
    ENGINES.contains(&engine)
}

/// Whether a voice type is one of ours.
pub fn is_gender(gender: &str) -> bool {
    GENDERS.contains(&gender)
}

/// Whether an answer language is one of ours.
pub fn is_answer_language(language: &str) -> bool {
    ANSWERS.contains(&language)
}

/// The language Coucou answers in, falling back to English.
pub fn answer_language_of(stored: Option<&str>) -> &'static str {
    stored.and_then(|value| ANSWERS.iter().copied().find(|known| *known == value)).unwrap_or("en")
}

/// The language Coucou listens to, falling back to automatic.
pub fn listen_language_of(stored: Option<&str>) -> &'static str {
    stored.and_then(|value| LISTENS.iter().copied().find(|known| *known == value)).unwrap_or("auto")
}

/// The locale the answer is spoken in.
pub fn answer_locale(language: &str) -> &'static str {
    if language == "fr" { "fr-FR" } else { "en-US" }
}

/// Whether the answer is spoken in French.
pub fn is_french(language: &str) -> bool {
    language == "fr"
}

/// The default pitch of a voice type.
pub fn pitch_default(gender: &str) -> f64 {
    PITCH.iter().find(|(known, _)| *known == gender).map_or(1.1, |(_, value)| *value)
}

/// The stored key of a voice type's pitch.
pub fn pitch_key(gender: &str) -> &'static str {
    if gender == "male" { key("pitchMale") } else { key("pitchFemale") }
}

/// A stored pitch, kept inside its range; zero means it was never chosen.
pub fn clamp_pitch(value: f64, gender: &str) -> f64 {
    if value == 0.0 {
        return pitch_default(gender);
    }
    value.clamp(PITCH_RANGE.0, PITCH_RANGE.1)
}

/// A stored speed, kept inside its range; zero means it was never chosen.
pub fn clamp_rate(value: f64) -> f64 {
    if value == 0.0 {
        return RATE_DEFAULT;
    }
    value.clamp(RATE_RANGE.0, RATE_RANGE.1)
}

/// A switch that is on unless it was turned off: speaking, captions.
pub fn default_on(stored: Option<bool>) -> bool {
    stored.unwrap_or(true)
}

/// Whether both permissions are granted.
pub fn permissions_granted(mic: &str, speech: &str) -> bool {
    mic == "granted" && speech == "granted"
}

/// How a permission state reads.
pub fn permission_label(status: &str) -> &'static str {
    match status {
        "granted" => "Granted",
        "denied" => "Denied",
        _ => "Not asked",
    }
}

/// Whether the weather may be asked for: the switch is on and a city was set.
pub fn weather_ready(enabled: bool, city: &str) -> bool {
    enabled && !city.trim().is_empty()
}

/// The line a card shows: the answer language, the voice engine and the speed.
pub fn settings_line(language: &str, engine: &str, rate: f64) -> String {
    format!(
        "{} · {} · {rate:.1}x",
        answer_language_of(Some(language)),
        if is_engine(engine) { engine } else { "system" }
    )
}

/// Summary rows for the card.
pub fn summary(language: &str, gender: &str, rate: f64, mic: &str) -> Vec<(&'static str, String)> {
    vec![
        ("language", answer_language_of(Some(language)).to_owned()),
        ("voice", if is_gender(gender) { gender.to_owned() } else { "female".to_owned() }),
        ("rate", format!("{rate:.1}")),
        ("mic", permission_label(mic).to_owned()),
    ]
}

/// The state the card reads.
pub fn view(language: &str, listen: &str, engine: &str, gender: &str, rate: f64, mic: &str, speech: &str) -> Value {
    let answer = answer_language_of(Some(language));
    json!({
        "language": answer,
        "locale": answer_locale(answer),
        "french": is_french(answer),
        "listen": listen_language_of(Some(listen)),
        "engine": if is_engine(engine) { engine } else { "system" },
        "gender": if is_gender(gender) { gender } else { "female" },
        "rate": clamp_rate(rate),
        "pitch": clamp_pitch(0.0, gender),
        "mic": permission_label(mic),
        "speech": permission_label(speech),
        "allowed": permissions_granted(mic, speech),
        "line": settings_line(language, engine, clamp_rate(rate)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(KEYS.len(), 13);
        assert_eq!(PITCH, [("female", 1.1), ("male", 1.25)]);
        assert_eq!(PITCH_RANGE, (0.8, 1.6));
        assert_eq!((RATE_DEFAULT, RATE_RANGE), (1.1, (0.7, 1.5)));
        assert_eq!(ENGINES, ["system", "elevenlabs"]);
        assert_eq!(ANSWERS, ["en", "fr"]);
        assert_eq!(LISTENS, ["auto", "en", "fr"]);
        assert_eq!(PERMISSIONS, ["granted", "denied", "undetermined"]);
    }

    #[test]
    fn the_stored_keys() {
        assert_eq!(key("speak"), "voiceSpeakEnabled");
        assert_eq!(key("caption"), "voiceCaptionEnabled");
        assert_eq!(key("rate"), "voiceRate");
        assert_eq!(key("pitchMale"), "voicePitchMale");
        assert_eq!(key("nope"), "");
        assert_eq!(pitch_key("male"), "voicePitchMale");
        assert_eq!(pitch_key("female"), "voicePitchFemale");
        // anything else is the female voice
        assert_eq!(pitch_key("other"), "voicePitchFemale");
    }

    #[test]
    fn the_two_languages() {
        assert!(is_answer_language("fr"));
        assert!(!is_answer_language("es"));
        assert_eq!(answer_language_of(None), "en");
        assert_eq!(answer_language_of(Some("fr")), "fr");
        // a language we no longer answer in falls back to English
        assert_eq!(answer_language_of(Some("de")), "en");
        // listening keeps its own language, automatic by default
        assert_eq!(listen_language_of(None), "auto");
        assert_eq!(listen_language_of(Some("fr")), "fr");
        assert_eq!(listen_language_of(Some("de")), "auto");
        // the two are independent, and the locale follows the answer
        assert_eq!(answer_locale("fr"), "fr-FR");
        assert_eq!(answer_locale("en"), "en-US");
        assert_eq!(answer_locale("de"), "en-US");
        assert!(is_french("fr"));
        assert!(!is_french("en"));
    }

    #[test]
    fn the_engines_and_the_voices() {
        assert!(is_engine("system"));
        assert!(is_engine("elevenlabs"));
        assert!(!is_engine("other"));
        assert!(is_gender("male"));
        assert!(!is_gender("robot"));
        assert_eq!(pitch_default("male"), 1.25);
        assert_eq!(pitch_default("female"), 1.1);
        assert_eq!(pitch_default("other"), 1.1);
    }

    #[test]
    fn the_pitch_and_the_speed_stay_inside_their_ranges() {
        // zero means never chosen: the default of that voice
        assert_eq!(clamp_pitch(0.0, "male"), 1.25);
        assert_eq!(clamp_pitch(0.0, "female"), 1.1);
        assert_eq!(clamp_pitch(1.3, "male"), 1.3);
        assert_eq!(clamp_pitch(0.2, "male"), PITCH_RANGE.0);
        assert_eq!(clamp_pitch(9.0, "male"), PITCH_RANGE.1);

        assert_eq!(clamp_rate(0.0), RATE_DEFAULT);
        assert_eq!(clamp_rate(1.2), 1.2);
        assert_eq!(clamp_rate(0.1), RATE_RANGE.0);
        assert_eq!(clamp_rate(3.0), RATE_RANGE.1);
    }

    #[test]
    fn the_switches_that_start_on() {
        assert!(default_on(None));
        assert!(default_on(Some(true)));
        assert!(!default_on(Some(false)));
        assert!(weather_ready(true, "Annecy"));
        // no city, or blanks around it, means not ready
        assert!(!weather_ready(true, "   "));
        assert!(!weather_ready(false, "Annecy"));
    }

    #[test]
    fn the_permissions() {
        assert!(permissions_granted("granted", "granted"));
        assert!(!permissions_granted("granted", "denied"));
        assert!(!permissions_granted("undetermined", "granted"));
        assert_eq!(permission_label("granted"), "Granted");
        assert_eq!(permission_label("denied"), "Denied");
        assert_eq!(permission_label("undetermined"), "Not asked");
        assert_eq!(permission_label("other"), "Not asked");
    }

    #[test]
    fn the_lines_and_the_state() {
        assert_eq!(settings_line("fr", "system", 1.1), "fr · system · 1.1x");
        assert_eq!(settings_line("de", "other", 9.0), "en · system · 9.0x");
        assert_eq!(summary("fr", "male", 1.2, "granted").len(), 4);
        assert_eq!(summary("fr", "male", 1.2, "granted")[1].1, "male");

        let state = view("fr", "auto", "elevenlabs", "male", 1.2, "granted", "undetermined");
        assert_eq!(state["language"], "fr");
        assert_eq!(state["locale"], "fr-FR");
        assert_eq!(state["french"], true);
        assert_eq!(state["listen"], "auto");
        assert_eq!(state["engine"], "elevenlabs");
        assert_eq!(state["pitch"], 1.25);
        assert_eq!(state["mic"], "Granted");
        assert_eq!(state["speech"], "Not asked");
        assert_eq!(state["allowed"], false);
        assert_eq!(state["line"], "fr · elevenlabs · 1.2x");
    }
}
