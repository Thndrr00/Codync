#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/VoiceGenderNames.swift` and
//! `VoiceSpeaker.swift`: which system voice to speak with — its gender when macOS doesn't say, the
//! best installed one for a language, and how its name reads in Settings.
//!
//! `bdots_voice_text` turns numbers into spoken words; this picks the voice that says them. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// The voices whose names are known to be female.
pub const FEMALE_NAMES: [&str; 45] = [
    "ava",
    "allison",
    "samantha",
    "susan",
    "victoria",
    "zoe",
    "karen",
    "kate",
    "moira",
    "serena",
    "tessa",
    "fiona",
    "veena",
    "isha",
    "catherine",
    "nicky",
    "joelle",
    "noelle",
    "kathy",
    "vicki",
    "agnes",
    "shelley",
    "sandy",
    "flo",
    "grandma",
    "martha",
    "stephanie",
    "siobhan",
    "matilda",
    "lee-ann",
    "princess",
    "kyoko",
    "sara",
    "helena",
    "amelie",
    "audrey",
    "aurelie",
    "marie",
    "virginie",
    "chantal",
    "juliette",
    "julie",
    "celine",
    "charlotte",
    "louise",
];

/// The voices whose names are known to be male.
pub const MALE_NAMES: [&str; 31] = [
    "alex",
    "aaron",
    "arthur",
    "daniel",
    "evan",
    "fred",
    "gordon",
    "lee",
    "malcolm",
    "nathan",
    "oliver",
    "reed",
    "rishi",
    "ralph",
    "tom",
    "jamie",
    "junior",
    "rocko",
    "eddy",
    "albert",
    "bruce",
    "grandpa",
    "james",
    "noah",
    "thomas",
    "nicolas",
    "jacques",
    "henri",
    "felix",
    "antoine",
    "sebastien",
];

/// The two genders a person may pick.
pub const GENDERS: [&str; 2] = ["female", "male"];

/// The voice qualities, best first.
pub const QUALITIES: [&str; 3] = ["premium", "enhanced", "default"];

/// How a voice reads in Settings.
pub const QUALITY_LABELS: [(&str, &str); 2] = [("premium", "Premium"), ("enhanced", "Enhanced")];

/// A system voice as the picker knows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
    pub name: String,
    pub identifier: String,
    pub language: String,
    /// "premium", "enhanced" or "default".
    pub quality: String,
    /// What the system said: "female", "male" or "" when it said nothing.
    pub gender: String,
    pub novelty: bool,
    pub personal: bool,
}

/// A voice's gender: the system's word, else its identifier ("siri_female_en-US"), else its first
/// name (Ava, Jamie…). `None` when nothing tells.
pub fn gender_of(voice: &Voice) -> Option<&'static str> {
    if voice.gender == "female" {
        return Some("female");
    }
    if voice.gender == "male" {
        return Some("male");
    }
    let id = voice.identifier.to_lowercase();
    if id.contains("female") {
        return Some("female");
    }
    if id.contains("_male") || id.contains(".male") || id.contains("-male") {
        return Some("male");
    }
    let first = voice.name.split([' ', '(']).next().unwrap_or(&voice.name);
    let key = fold(first);
    if FEMALE_NAMES.contains(&key.as_str()) {
        return Some("female");
    }
    if MALE_NAMES.contains(&key.as_str()) {
        return Some("male");
    }
    None
}

/// A name without accents or case ("Amélie" → "amelie").
pub fn fold(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect::<String>()
        .to_lowercase()
}

/// Whether a voice may be used: it isn't a novelty voice nor the person's own.
pub fn is_usable(voice: &Voice) -> bool {
    !voice.novelty && !voice.personal
}

/// Whether a voice speaks a language ("en" takes "en-US").
pub fn speaks(language: &str, wanted: &str) -> bool {
    let language = language.to_lowercase();
    let wanted = wanted.to_lowercase();
    language == wanted || language.starts_with(&format!("{wanted}-"))
}

/// The quality's rank, best first (unknown qualities count as the default).
pub fn quality_rank(quality: &str) -> u8 {
    match quality {
        "premium" => 2,
        "enhanced" => 1,
        _ => 0,
    }
}

/// The best voice for a language and a gender: quality first, then the same region; the other gender
/// when none of the chosen one is installed; novelty and personal voices never.
pub fn best_voice(voices: &[Voice], wanted: &str, region: Option<&str>, gender: &str) -> Option<Voice> {
    let exact = region.map(|region| format!("{wanted}-{region}"));
    let pool: Vec<&Voice> = voices.iter().filter(|voice| speaks(&voice.language, wanted) && is_usable(voice)).collect();
    if pool.is_empty() {
        return None;
    }
    let of_gender: Vec<&Voice> = pool
        .iter()
        .copied()
        .filter(|voice| gender_of(voice) == Some(if gender == "male" { "male" } else { "female" }))
        .collect();
    let chosen = if of_gender.is_empty() { pool } else { of_gender };
    chosen
        .into_iter()
        .max_by_key(|voice| {
            (quality_rank(&voice.quality), usize::from(exact.as_deref() == Some(voice.language.as_str())))
        })
        .cloned()
}

/// "Ava (Premium)": how the voice reads in Settings.
pub fn voice_label(voice: &Voice) -> String {
    match QUALITY_LABELS.iter().find(|(quality, _)| *quality == voice.quality) {
        Some((_, label)) => format!("{} ({label})", voice.name),
        None => voice.name.clone(),
    }
}

/// "Ava (Premium)", or a dash when no voice fits.
pub fn pick_label(voices: &[Voice], wanted: &str, region: Option<&str>, gender: &str) -> String {
    best_voice(voices, wanted, region, gender).map_or_else(|| "-".to_owned(), |voice| voice_label(&voice))
}

/// The line a card shows: the voice chosen and what it is.
pub fn pick_line(voices: &[Voice], wanted: &str, region: Option<&str>, gender: &str) -> String {
    match best_voice(voices, wanted, region, gender) {
        None => format!("No {gender} voice for {wanted}"),
        Some(voice) => {
            let spoken = gender_of(&voice).unwrap_or("ungendered");
            format!("{} · {spoken}", voice_label(&voice))
        }
    }
}

/// How many voices of a gender a language has.
pub fn count_for(voices: &[Voice], wanted: &str, gender: &str) -> usize {
    voices
        .iter()
        .filter(|voice| {
            speaks(&voice.language, wanted)
                && is_usable(voice)
                && gender_of(voice) == Some(if gender == "male" { "male" } else { "female" })
        })
        .count()
}

/// Whether a settings change to the gender still finds a voice.
pub fn gender_available(voices: &[Voice], wanted: &str, gender: &str) -> bool {
    count_for(voices, wanted, gender) > 0
}

/// How a quality reads in Settings ("Premium", or nothing for the default voice).
pub fn quality_label(quality: &str) -> Option<&'static str> {
    QUALITY_LABELS.iter().find(|(known, _)| *known == quality).map(|(_, label)| *label)
}

/// The voices that may be used, in the order they came.
pub fn usable(voices: &[Voice]) -> Vec<&Voice> {
    voices.iter().filter(|voice| is_usable(voice)).collect()
}

/// The voices that speak a language and may be used.
pub fn for_language(voices: &[Voice], wanted: &str) -> Vec<&Voice> {
    voices.iter().filter(|voice| speaks(&voice.language, wanted) && is_usable(voice)).collect()
}

/// Summary rows for the card.
pub fn summary(picked: Option<&Voice>, gender: &str) -> Vec<(&'static str, String)> {
    vec![
        ("voice", picked.map_or_else(|| "-".to_owned(), voice_label)),
        ("gender", if GENDERS.contains(&gender) { gender.to_owned() } else { "female".to_owned() }),
        ("quality", picked.map_or("none", |voice| voice.quality.as_str()).to_owned()),
        ("names", crate::bdots_desk::compact_count((FEMALE_NAMES.len() + MALE_NAMES.len()) as u64)),
    ]
}

/// The state the card reads.
pub fn state(voices: &[Voice], wanted: &str, gender: &str) -> Value {
    let picked = best_voice(voices, wanted, None, gender);
    json!({
        "language": wanted,
        "gender": gender,
        "picked": picked.as_ref().map(voice_label),
        "available": gender_available(voices, wanted, gender),
        "count": count_for(voices, wanted, gender),
        "line": pick_line(voices, wanted, None, gender),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(name: &str, identifier: &str, language: &str, quality: &str) -> Voice {
        Voice {
            name: name.to_owned(),
            identifier: identifier.to_owned(),
            language: language.to_owned(),
            quality: quality.to_owned(),
            gender: String::new(),
            novelty: false,
            personal: false,
        }
    }

    fn library() -> Vec<Voice> {
        vec![
            voice("Samantha", "com.apple.speech.voice.Samantha", "en-US", "default"),
            voice("Ava", "com.apple.speech.voice.Ava", "en-US", "premium"),
            voice("Zoe", "com.apple.speech.voice.Zoe", "en-US", "enhanced"),
            voice("Thomas", "com.apple.speech.voice.Thomas", "fr-FR", "default"),
            voice("Amélie", "com.apple.speech.voice.Amelie", "fr-FR", "premium"),
            voice("Bad News", "com.apple.speech.voice.BadNews", "en-US", "default"),
            voice("Zarvox", "com.apple.speech.voice.Zarvox", "en-US", "default"),
        ]
    }

    #[test]
    fn constants() {
        assert_eq!(GENDERS.len(), 2);
        assert_eq!(QUALITIES.len(), 3);
        assert!(FEMALE_NAMES.contains(&"ava"));
        assert!(MALE_NAMES.contains(&"jamie"));
        assert_eq!(QUALITY_LABELS.len(), 2);
    }

    #[test]
    fn genders_from_the_identifier() {
        let from_id = voice("Whatever", "com.apple.voice.siri_female_en-US", "en-US", "premium");
        assert_eq!(gender_of(&from_id), Some("female"));
        let male = voice("Whatever", "com.apple.voice.siri_male_en-US", "en-US", "premium");
        assert_eq!(gender_of(&male), Some("male"));
        let dotted = voice("Whatever", "com.apple.voice.x.male", "en-US", "default");
        assert_eq!(gender_of(&dotted), Some("male"));
        // the system's own word wins
        let said = Voice { gender: "male".to_owned(), ..voice("Ava", "x", "en", "premium") };
        assert_eq!(gender_of(&said), Some("male"));
    }

    #[test]
    fn genders_from_the_name() {
        let ava = voice("Ava (Premium)", "x", "en-US", "premium");
        assert_eq!(gender_of(&ava), Some("female"));
        let thomas = voice("Thomas", "y", "fr-FR", "default");
        assert_eq!(gender_of(&thomas), Some("male"));
        let accent = voice("Amélie", "z", "fr-FR", "premium");
        assert_eq!(gender_of(&accent), Some("female"));
        let unknown = voice("Zarvox", "w", "en-US", "default");
        assert_eq!(gender_of(&unknown), None);
    }

    #[test]
    fn folding_names() {
        assert_eq!(fold("Amélie"), "amelie");
        assert_eq!(fold("LEE-ANN"), "lee-ann");
        assert_eq!(fold("Ñu"), "nu");
    }

    #[test]
    fn languages_and_quality() {
        assert!(speaks("en-US", "en"));
        assert!(speaks("en", "en"));
        assert!(!speaks("fr-FR", "en"));
        assert!(!speaks("english", "en"));
        assert_eq!(quality_rank("premium"), 2);
        assert_eq!(quality_rank("enhanced"), 1);
        assert_eq!(quality_rank("default"), 0);
        assert_eq!(quality_rank("weird"), 0);
    }

    #[test]
    fn usable_voices() {
        assert!(is_usable(&voice("Ava", "x", "en-US", "premium")));
        let novelty = Voice { novelty: true, ..voice("Bad News", "x", "en-US", "default") };
        assert!(!is_usable(&novelty));
        let personal = Voice { personal: true, ..voice("Mine", "x", "en-US", "default") };
        assert!(!is_usable(&personal));
    }

    #[test]
    fn the_best_voice() {
        let voices = library();
        // quality first: Ava Premium beats Samantha
        assert_eq!(best_voice(&voices, "en-US", None, "female").unwrap().name, "Ava");
        // the region breaks a tie between two of the same quality
        let tied = vec![voice("Zoe", "a", "en-GB", "premium"), voice("Ava", "b", "en-US", "premium")];
        assert_eq!(best_voice(&tied, "en", Some("US"), "female").unwrap().name, "Ava");
        assert_eq!(best_voice(&tied, "en", Some("GB"), "female").unwrap().name, "Zoe");
        // the other gender when none of the chosen one is installed
        let only_male = vec![voice("Thomas", "t", "fr-FR", "default")];
        assert_eq!(best_voice(&only_male, "fr", None, "female").unwrap().name, "Thomas");
        // novelty and personal voices never win
        let hidden = vec![voice("Bad News", "b", "en-US", "premium")];
        assert!(best_voice(&hidden, "en-US", None, "female").is_none());
        // no voice for the language at all
        assert!(best_voice(&voices, "ja", None, "female").is_none());
        assert!(best_voice(&[], "en", None, "female").is_none());
    }

    #[test]
    fn counting_and_labels() {
        let voices = library();
        assert_eq!(count_for(&voices, "en-US", "female"), 3);
        assert_eq!(count_for(&voices, "fr-FR", "male"), 1);
        assert_eq!(count_for(&voices, "fr-FR", "female"), 1);
        assert!(gender_available(&voices, "en-US", "female"));
        assert!(!gender_available(&vec![voice("Thomas", "t", "fr", "default")], "fr", "female"));
        let ava = voice("Ava", "x", "en-US", "premium");
        assert_eq!(voice_label(&ava), "Ava (Premium)");
        assert_eq!(voice_label(&voice("Thomas", "x", "fr", "default")), "Thomas");
        assert_eq!(pick_label(&voices, "en-US", None, "female"), "Ava (Premium)");
        assert_eq!(pick_label(&voices, "ja", None, "female"), "-");
    }

    #[test]
    fn words_and_state() {
        let voices = library();
        assert_eq!(pick_line(&voices, "en-US", None, "female"), "Ava (Premium) · female");
        assert_eq!(pick_line(&voices, "ja", None, "female"), "No female voice for ja");
        let state = state(&voices, "en-US", "female");
        assert_eq!(state["picked"], "Ava (Premium)");
        assert_eq!(state["count"], 3);
        assert_eq!(state["available"], true);
        assert_eq!(summary(Some(&voices[1]), "female").len(), 4);
        assert_eq!(summary(None, "weird")[1].1, "female");
    }

    #[test]
    fn filtering() {
        let voices = library();
        let novelty = Voice { novelty: true, ..voice("Bad News", "b", "en-US", "default") };
        let mut with = voices.clone();
        with.push(novelty);
        assert_eq!(usable(&with).len(), voices.len());
        assert_eq!(for_language(&with, "en-US").len(), 3);
        assert_eq!(for_language(&with, "fr-FR").len(), 2);
        assert!(for_language(&with, "ja").is_empty());
        assert_eq!(quality_label("premium"), Some("Premium"));
        assert_eq!(quality_label("enhanced"), Some("Enhanced"));
        assert_eq!(quality_label("default"), None);
        assert_eq!(quality_label("weird"), None);
    }
}
