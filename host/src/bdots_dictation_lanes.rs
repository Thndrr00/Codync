#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/AnalyzerDictation.swift`: dictation that
//! listens in several languages at once and keeps the one it was most sure about, plus the small
//! pieces around it (joining stretches of speech, resampling for the recognizer).
//!
//! `bdots_dictation` covers the engines and the audio level; `bdots_voice_text` reads numbers aloud.
//! Neither has the multi-language decision. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The most languages "Automatic" listens for at once.
pub const AUTOMATIC_MAX: usize = 3;

/// How long finishing waits for the words before it takes what it has (seconds).
pub const FINISH_TIMEOUT_S: u64 = 3;

/// The sample frames added to a converted buffer (room for the resampler).
pub const RESAMPLE_PAD: u32 = 64;

/// The languages offered when the person picks "Automatic".
pub const AUTOMATIC_LANGS: [&str; 3] = ["en-US", "fr-FR", "es-ES"];

/// What one language heard: its text and how sure it was (the mean over its words).
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    pub locale: String,
    pub text: String,
    pub confidence: f64,
}

/// Two stretches of speech, with one space between them (none if one is already there, or either is
/// empty).
pub fn join(left: &str, more: &str) -> String {
    let more = more.trim();
    if left.is_empty() {
        return more.to_owned();
    }
    if more.is_empty() {
        return left.to_owned();
    }
    format!("{left} {more}")
}

/// The mean confidence over `count` words, or 0 when none was heard.
pub fn mean_confidence(total: f64, count: u64) -> f64 {
    if count == 0 || !total.is_finite() {
        return 0.0;
    }
    let mean = total / count as f64;
    if mean.is_finite() { mean.clamp(0.0, 1.0) } else { 0.0 }
}

/// The languages to listen for: the one chosen, or the automatic set.
pub fn wanted_locales(language: Option<&str>) -> Vec<String> {
    match language.map(str::trim).filter(|text| !text.is_empty()) {
        Some(chosen) => vec![chosen.to_owned()],
        None => AUTOMATIC_LANGS.iter().map(|lang| (*lang).to_owned()).collect(),
    }
}

/// Whether this Mac can listen in every language asked for: each one supported, and installed.
pub fn can_listen(wanted: &[String], supported: &[String], installed: &[String]) -> bool {
    !wanted.is_empty() && wanted.iter().all(|lang| supported.contains(lang) && installed.contains(lang))
}

/// The language a recognizer offers for one asked for, ignoring case and the region's spelling.
pub fn match_locale(wanted: &str, supported: &[String]) -> Option<String> {
    let wanted = wanted.trim().to_lowercase().replace('_', "-");
    supported.iter().find(|lang| lang.to_lowercase().replace('_', "-") == wanted).cloned()
}

/// The language it was the most sure about, among the ones that heard something.
pub fn best_lane(lanes: &[Heard]) -> Option<Heard> {
    lanes
        .iter()
        .filter(|lane| !lane.text.trim().is_empty())
        .max_by(|a, b| a.confidence.partial_cmp(&b.confidence).unwrap_or(std::cmp::Ordering::Equal))
        .cloned()
}

/// What finishing yields: the best language's words, and whether it was chosen among several.
pub fn finish(lanes: &[Heard]) -> Value {
    let best = best_lane(lanes);
    json!({
        "text": best.as_ref().map(|lane| lane.text.clone()).unwrap_or_default(),
        "locale": best.as_ref().map(|lane| lane.locale.clone()),
        "confidence": best.as_ref().map(|lane| lane.confidence).unwrap_or(0.0),
        "chosen": best.is_some() && lanes.len() > 1,
    })
}

/// The ratio a source sample rate becomes the recognizer's.
pub fn resample_ratio(target_rate: f64, source_rate: f64) -> f64 {
    if source_rate <= 0.0 || !target_rate.is_finite() || !source_rate.is_finite() {
        return 0.0;
    }
    target_rate / source_rate
}

/// The frames a converted buffer may hold, for a source buffer and a ratio.
pub fn capacity_for(frames: u32, ratio: f64) -> u32 {
    if frames == 0 || !ratio.is_finite() || ratio <= 0.0 {
        return 0;
    }
    (f64::from(frames) * ratio).floor() as u32 + RESAMPLE_PAD
}

/// Whether a lane is still worth listening to: it heard something, or may yet.
pub fn keeps_lane(lane: &Heard, minimum: f64) -> bool {
    !lane.text.trim().is_empty() || lane.confidence >= minimum
}

/// The confidence a language needs before its words are taken.
pub const CONFIDENCE_MIN: f64 = 0.0;

/// The lanes that may win, in the order they were listened for.
pub fn candidates(lanes: &[Heard]) -> Vec<&Heard> {
    lanes.iter().filter(|lane| keeps_lane(lane, CONFIDENCE_MIN)).collect()
}

/// How many languages heard something.
pub fn heard_count(lanes: &[Heard]) -> usize {
    lanes.iter().filter(|lane| !lane.text.trim().is_empty()).count()
}

/// The languages to ask the Mac to install: the ones it supports but hasn't installed.
pub fn to_install(wanted: &[String], supported: &[String], installed: &[String]) -> Vec<String> {
    wanted
        .iter()
        .filter(|lang| supported.contains(lang) && !installed.iter().any(|has| same_locale(has, lang)))
        .cloned()
        .collect()
}

/// Whether two tags name the same locale, whatever the region's case or separator.
pub fn same_locale(left: &str, right: &str) -> bool {
    left.trim().to_lowercase().replace('_', "-") == right.trim().to_lowercase().replace('_', "-")
}

/// The words a finish yields once every language's text is joined for the one chosen: the best
/// language's own text, with what the others only heard as a fallback when it is empty.
pub fn fallback_text(lanes: &[Heard]) -> String {
    let mut ordered: Vec<&Heard> = lanes.iter().filter(|lane| !lane.text.trim().is_empty()).collect();
    ordered.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));
    ordered.first().map(|lane| lane.text.trim().to_owned()).unwrap_or_default()
}

/// The line a card shows: what it heard and from which language.
pub fn heard_line(lanes: &[Heard]) -> String {
    match best_lane(lanes) {
        None => "Nothing heard".to_owned(),
        Some(best) => format!(
            "{} · {} ({}%)",
            best.locale,
            crate::bdots_agent_input::clip(best.text.trim(), 60),
            (best.confidence * 100.0).round() as u64
        ),
    }
}

/// Summary rows for the card.
pub fn summary(lanes: usize, chosen: bool, automatic: bool) -> Vec<(&'static str, String)> {
    vec![
        ("lanes", crate::bdots_desk::compact_count(lanes as u64)),
        ("chosen", if chosen { "yes" } else { "no" }.to_owned()),
        ("automatic", if automatic { "on" } else { "off" }.to_owned()),
        ("max", crate::bdots_desk::compact_count(AUTOMATIC_MAX as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lane(locale: &str, text: &str, confidence: f64) -> Heard {
        Heard { locale: locale.to_owned(), text: text.to_owned(), confidence }
    }

    #[test]
    fn constants() {
        assert_eq!(AUTOMATIC_MAX, 3);
        assert_eq!(FINISH_TIMEOUT_S, 3);
        assert_eq!(RESAMPLE_PAD, 64);
        assert_eq!(AUTOMATIC_LANGS.len(), AUTOMATIC_MAX);
    }

    #[test]
    fn joining_speech() {
        assert_eq!(join("", "hello"), "hello");
        assert_eq!(join("hello", ""), "hello");
        assert_eq!(join("hello", "  "), "hello");
        assert_eq!(join("hello", " there "), "hello there");
        assert_eq!(join("", ""), "");
        assert_eq!(join("a", "b"), "a b");
    }

    #[test]
    fn confidences() {
        assert_eq!(mean_confidence(0.0, 0), 0.0);
        assert_eq!(mean_confidence(1.5, 2), 0.75);
        assert_eq!(mean_confidence(5.0, 2), 1.0);
        assert_eq!(mean_confidence(-1.0, 2), 0.0);
        assert_eq!(mean_confidence(f64::NAN, 2), 0.0);
        assert_eq!(mean_confidence(1.0, 0), 0.0);
    }

    #[test]
    fn which_languages() {
        assert_eq!(wanted_locales(Some("de-DE")), ["de-DE"]);
        assert_eq!(wanted_locales(Some("  ")).len(), AUTOMATIC_MAX);
        assert_eq!(wanted_locales(None).len(), AUTOMATIC_MAX);
        let wanted = vec!["en-US".to_owned()];
        assert!(can_listen(&wanted, &["en-US".to_owned()], &["en-US".to_owned()]));
        assert!(!can_listen(&wanted, &["en-US".to_owned()], &[]));
        assert!(!can_listen(&wanted, &[], &["en-US".to_owned()]));
        assert!(!can_listen(&[], &[], &[]));
        assert_eq!(match_locale("en_us", &["en-US".to_owned()]).as_deref(), Some("en-US"));
        assert_eq!(match_locale("fr-FR", &["en-US".to_owned()]), None);
    }

    #[test]
    fn the_best_language() {
        let lanes = vec![lane("en-US", "hello there", 0.7), lane("fr-FR", "bonjour", 0.9), lane("es-ES", "  ", 0.99)];
        let best = best_lane(&lanes).unwrap();
        assert_eq!(best.locale, "fr-FR");
        // a language that heard nothing never wins, whatever its confidence
        assert_ne!(best.locale, "es-ES");
        assert!(best_lane(&[]).is_none());
        assert!(best_lane(&[lane("en", " ", 1.0)]).is_none());
    }

    #[test]
    fn finishing() {
        let one = finish(&[lane("en-US", "hey", 0.5)]);
        assert_eq!(one["text"], "hey");
        assert_eq!(one["chosen"], false);
        let several = finish(&[lane("en-US", "hey", 0.5), lane("fr-FR", "salut", 0.8)]);
        assert_eq!(several["text"], "salut");
        assert_eq!(several["locale"], "fr-FR");
        assert_eq!(several["chosen"], true);
        let none = finish(&[]);
        assert_eq!(none["text"], "");
        assert!(none["locale"].is_null());
    }

    #[test]
    fn resampling() {
        assert_eq!(resample_ratio(16_000.0, 48_000.0), 1.0 / 3.0);
        assert_eq!(resample_ratio(16_000.0, 0.0), 0.0);
        assert_eq!(resample_ratio(f64::NAN, 48_000.0), 0.0);
        assert_eq!(capacity_for(1024, 0.5), 512 + RESAMPLE_PAD);
        assert_eq!(capacity_for(0, 1.0), 0);
        assert_eq!(capacity_for(100, 0.0), 0);
    }

    #[test]
    fn words() {
        assert_eq!(heard_line(&[]), "Nothing heard");
        assert_eq!(heard_line(&[lane("fr-FR", " bonjour ", 0.82)]), "fr-FR · bonjour (82%)");
        assert_eq!(summary(2, true, false).len(), 4);
        assert_eq!(summary(0, false, true)[2].1, "on");
    }

    #[test]
    fn keeping_and_counting() {
        assert!(keeps_lane(&lane("en", "hi", 0.0), CONFIDENCE_MIN));
        assert!(!keeps_lane(&lane("en", "  ", 0.0), 0.5));
        assert!(keeps_lane(&lane("en", "  ", 0.6), 0.5));
        let lanes = vec![lane("en", "hi", 0.4), lane("fr", "", 0.9), lane("es", "hola", 0.7)];
        assert_eq!(candidates(&lanes).len(), 2);
        assert_eq!(heard_count(&lanes), 2);
        assert_eq!(fallback_text(&lanes), "hola");
        assert_eq!(fallback_text(&[]), "");
        assert_eq!(fallback_text(&[lane("en", "  ", 0.9)]), "");
        assert!(same_locale("en_US", "en-us"));
        assert!(!same_locale("en", "fr"));
    }

    #[test]
    fn installing_languages() {
        let wanted = vec!["es-ES".to_owned(), "ja-JP".to_owned(), "en-US".to_owned()];
        let supported = vec!["es-ES".to_owned(), "en-US".to_owned()];
        let installed = vec!["en-us".to_owned()];
        assert_eq!(to_install(&wanted, &supported, &installed), ["es-ES"]);
        assert!(to_install(&[], &supported, &installed).is_empty());
    }
}
