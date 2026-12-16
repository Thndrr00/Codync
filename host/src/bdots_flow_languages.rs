#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowLanguages.swift`: the languages a dictation
//! can be pasted in, with what makes each regional variant different.
//!
//! Speak in any language and the words are pasted in the chosen one. British and American English, Swiss and
//! Quebec French, Rioplatense Spanish and the rest are their own entries, each with the hint Claude is told
//! on top of the language's name, so the text reads the way people there write it. Only `botInsights` uses
//! this.
//!
//! `bdots_flow_settings::translate_line` says whether a language was chosen; this says which ones there are.

use serde_json::{Value, json};

/// The value that means "paste it as spoken".
pub const AS_SPOKEN: &str = "";

/// The languages, as code, English name and the hint the model is told (empty when there is none).
pub const LANGUAGES: &[(&str, &str, &str)] = &[
    ("en-US", "English (United States)", "American spelling and vocabulary (color, organize, apartment)."),
    ("en-GB", "English (United Kingdom)", "British spelling and vocabulary (colour, organise, flat)."),
    ("en-AU", "English (Australia)", "Australian English: British spelling, Australian vocabulary."),
    ("en-CA", "English (Canada)", "Canadian English: colour and centre, but organize."),
    ("en-IE", "English (Ireland)", "Irish English, British spelling."),
    ("en-NZ", "English (New Zealand)", "New Zealand English, British spelling."),
    ("en-IN", "English (India)", "Indian English, British spelling."),
    ("en-ZA", "English (South Africa)", "South African English, British spelling."),
    ("fr-FR", "French (France)", "French as written in France."),
    (
        "fr-CA",
        "French (Canada)",
        "Quebec French: Quebecois vocabulary where it is natural (courriel, magasiner, fin de semaine), still written French.",
    ),
    ("fr-CH", "French (Switzerland)", "Swiss French: septante, huitante, nonante; dejeuner, diner, souper."),
    ("fr-BE", "French (Belgium)", "Belgian French: septante, nonante."),
    ("de-DE", "German (Germany)", "German as written in Germany."),
    (
        "de-CH",
        "German (Switzerland)",
        "Swiss Standard German: never write the sharp s, always ss; Swiss vocabulary where natural (Velo, parkieren).",
    ),
    ("de-AT", "German (Austria)", "Austrian German vocabulary where natural (Jaenner, heuer)."),
    ("es-ES", "Spanish (Spain)", "Spanish as written in Spain (vosotros)."),
    ("es-MX", "Spanish (Mexico)", "Mexican Spanish (ustedes, Mexican vocabulary)."),
    ("es-AR", "Spanish (Argentina)", "Rioplatense Spanish with voseo (vos tenes)."),
    ("es-CO", "Spanish (Colombia)", "Colombian Spanish."),
    ("es-419", "Spanish (Latin America)", "Neutral Latin American Spanish (ustedes)."),
    ("pt-BR", "Portuguese (Brazil)", "Brazilian Portuguese (voce, Brazilian spelling)."),
    ("pt-PT", "Portuguese (Portugal)", "European Portuguese (tu, European spelling)."),
    ("it-IT", "Italian (Italy)", "Italian as written in Italy."),
    ("it-CH", "Italian (Switzerland)", "Swiss Italian."),
    ("nl-NL", "Dutch (Netherlands)", "Dutch as written in the Netherlands."),
    ("nl-BE", "Dutch (Belgium)", "Flemish (Belgian Dutch)."),
    ("zh-Hans", "Chinese (Simplified)", "Simplified Chinese, as written in mainland China."),
    ("zh-Hant", "Chinese (Traditional)", "Traditional Chinese, as written in Taiwan."),
    ("zh-HK", "Chinese (Hong Kong)", "Traditional Chinese, as written in Hong Kong."),
    ("tr", "Turkish", ""),
    ("ar", "Arabic", "Modern Standard Arabic."),
    ("he", "Hebrew", ""),
    ("fa", "Persian", "Persian (Farsi)."),
    ("hi", "Hindi", "Hindi in Devanagari script."),
    ("bn", "Bengali", ""),
    ("ur", "Urdu", ""),
    ("ta", "Tamil", ""),
    ("te", "Telugu", ""),
    ("mr", "Marathi", ""),
    ("ja", "Japanese", "Natural Japanese, polite form unless the speaker is casual."),
    ("ko", "Korean", "Natural Korean, polite form unless the speaker is casual."),
    ("th", "Thai", ""),
    ("vi", "Vietnamese", ""),
    ("id", "Indonesian", ""),
    ("ms", "Malay", ""),
    ("fil", "Filipino", "Filipino (Tagalog)."),
    ("ru", "Russian", ""),
    ("uk", "Ukrainian", "Ukrainian."),
    ("pl", "Polish", ""),
    ("cs", "Czech", ""),
    ("sk", "Slovak", ""),
    ("hu", "Hungarian", ""),
    ("ro", "Romanian", ""),
    ("bg", "Bulgarian", ""),
    ("el", "Greek", ""),
    ("hr", "Croatian", ""),
    ("sr", "Serbian", "Serbian in Cyrillic script."),
    ("sl", "Slovenian", ""),
    ("lt", "Lithuanian", ""),
    ("lv", "Latvian", ""),
    ("et", "Estonian", ""),
    ("sv", "Swedish", ""),
    ("da", "Danish", ""),
    ("nb", "Norwegian Bokmal", "Norwegian Bokmal."),
    ("fi", "Finnish", ""),
    ("is", "Icelandic", ""),
    ("ca", "Catalan", "Catalan."),
    ("eu", "Basque", "Basque."),
    ("gl", "Galician", "Galician."),
    ("ga", "Irish", "Irish (Gaelic)."),
    ("cy", "Welsh", "Welsh."),
    ("sw", "Swahili", "Swahili."),
    ("af", "Afrikaans", "Afrikaans."),
];

/// Whether a code is one of ours.
pub fn is_language(code: &str) -> bool {
    LANGUAGES.iter().any(|(known, _, _)| *known == code)
}

/// The row of a code, when it is one of ours.
pub fn language(code: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    LANGUAGES.iter().find(|(known, _, _)| *known == code)
}

/// The English name of a code; the code itself when we do not know it.
pub fn english_name(code: &str) -> &str {
    language(code).map_or(code, |(_, name, _)| *name)
}

/// What the model is told on top of the name; nothing when there is no hint.
pub fn hint(code: &str) -> &str {
    language(code).map_or("", |(_, _, hint)| *hint)
}

/// The language a code belongs to: its part before the variant ("en-GB" gives "en").
pub fn base(code: &str) -> &str {
    code.split('-').next().unwrap_or(code)
}

/// The variant of a code ("en-GB" gives "GB"), when it names one.
pub fn subtag(code: &str) -> Option<&str> {
    code.split_once('-').map(|(_, rest)| rest)
}

/// Whether a code names a regional or script variant.
pub fn is_variant(code: &str) -> bool {
    subtag(code).is_some()
}

/// Whether two codes are the same language, whatever their variant.
pub fn same_language(left: &str, right: &str) -> bool {
    base(left) == base(right)
}

/// Every code of a language, in the order they are listed.
pub fn family(code: &str) -> Vec<&'static str> {
    let base = base(code);
    LANGUAGES.iter().filter(|(known, _, _)| base_of(known) == base).map(|(known, _, _)| *known).collect()
}

/// How many variants a language has besides the one given.
pub fn variants(code: &str) -> usize {
    family(code).iter().filter(|known| **known != code).count()
}

/// The codes, sorted by their English name.
pub fn sorted_codes() -> Vec<&'static str> {
    let mut codes: Vec<&'static str> = LANGUAGES.iter().map(|(code, _, _)| *code).collect();
    codes.sort_by(|left, right| english_name(left).cmp(english_name(right)));
    codes
}

/// Whether a code carries a hint for the model.
pub fn has_hint(code: &str) -> bool {
    !hint(code).is_empty()
}

/// How a code reads: its name, then its hint when it has one.
pub fn hint_line(code: &str) -> String {
    let hint = hint(code);
    if hint.is_empty() { english_name(code).to_owned() } else { format!("{} — {hint}", english_name(code)) }
}

/// The language a stored choice names; nothing means as spoken, and an unknown code is refused.
pub fn select(stored: Option<&str>) -> Option<&str> {
    stored.map(str::trim).filter(|code| !code.is_empty()).filter(|code| is_language(code))
}

/// How the chosen language reads: "As spoken", or its name.
pub fn selection_line(stored: Option<&str>) -> String {
    match select(stored) {
        Some(code) => english_name(code).to_owned(),
        None => "As spoken".to_owned(),
    }
}

/// How a language's family reads: "English: 8 variants".
pub fn family_line(code: &str) -> String {
    let count = family(code).len();
    if count <= 1 { english_name(code).to_owned() } else { format!("{}: {count} variants", english_name(base(code))) }
}

/// Summary rows for the card.
pub fn summary(chosen: Option<&str>, with_hint: usize) -> Vec<(&'static str, String)> {
    vec![
        ("chosen", selection_line(chosen)),
        ("languages", LANGUAGES.len().to_string()),
        ("variants", LANGUAGES.iter().filter(|(code, _, _)| is_variant(code)).count().to_string()),
        ("hints", with_hint.to_string()),
    ]
}

/// The state the card reads.
pub fn state(chosen: Option<&str>) -> Value {
    let with_hint = LANGUAGES.iter().filter(|(code, _, _)| has_hint(code)).count();
    json!({
        "chosen": selection_line(chosen),
        "known": select(chosen).is_some(),
        "languages": LANGUAGES.len(),
        "variants": LANGUAGES.iter().filter(|(code, _, _)| is_variant(code)).count(),
        "hints": with_hint,
        "chosenHint": select(chosen).map(hint_line),
        "family": select(chosen).map(family_line),
        "line": selection_line(chosen),
    })
}

/// The base of a code, for the family filter (kept out of the public surface).
fn base_of(code: &str) -> &str {
    base(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table() {
        assert_eq!(LANGUAGES.len(), 73);
        assert_eq!(AS_SPOKEN, "");
        // every code is unique
        let mut codes: Vec<&str> = LANGUAGES.iter().map(|(code, _, _)| *code).collect();
        codes.sort_unstable();
        let before = codes.len();
        codes.dedup();
        assert_eq!(codes.len(), before);
        // every row has a name
        assert!(LANGUAGES.iter().all(|(_, name, _)| !name.is_empty()));
    }

    #[test]
    fn the_families() {
        assert_eq!(family("en-GB").len(), 8);
        assert_eq!(family("fr-FR").len(), 4);
        assert_eq!(family("es-MX").len(), 5);
        assert_eq!(family("zh-Hant").len(), 3);
        assert_eq!(family("ja").len(), 1);
        // the variants of a language are all its own
        assert!(family("en-US").iter().all(|code| base(code) == "en"));
        // and its size is what is left besides the one given
        assert_eq!(variants("en-GB"), 7);
        assert_eq!(variants("ja"), 0);
    }

    #[test]
    fn the_parts_of_a_code() {
        assert_eq!(base("en-GB"), "en");
        assert_eq!(base("ja"), "ja");
        assert_eq!(subtag("en-GB"), Some("GB"));
        assert_eq!(subtag("zh-Hans"), Some("Hans"));
        assert_eq!(subtag("ja"), None);
        assert!(is_variant("pt-BR"));
        assert!(!is_variant("pt"));
        assert!(same_language("en-GB", "en-US"));
        assert!(!same_language("en-GB", "fr-FR"));
    }

    #[test]
    fn the_names_and_the_hints() {
        assert!(is_language("en-GB"));
        assert!(!is_language("en-XX"));
        assert_eq!(english_name("en-GB"), "English (United Kingdom)");
        assert_eq!(english_name("xx"), "xx");
        assert!(hint("en-GB").contains("colour"));
        assert!(hint("fr-CH").contains("septante"));
        assert!(hint("es-AR").contains("voseo"));
        // some rows have no hint at all
        assert!(!has_hint("tr"));
        assert!(has_hint("ar"));
        assert_eq!(hint_line("tr"), "Turkish");
        assert!(hint_line("ar").starts_with("Arabic — "));
    }

    #[test]
    fn the_sorted_codes() {
        let codes = sorted_codes();
        assert_eq!(codes.len(), LANGUAGES.len());
        // Afrikaans comes first, and the list is in name order
        assert_eq!(codes[0], "af");
        let names: Vec<&str> = codes.iter().map(|code| english_name(code)).collect();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted);
    }

    #[test]
    fn the_selection() {
        assert_eq!(select(None), None);
        assert_eq!(select(Some("")), None);
        assert_eq!(select(Some("   ")), None);
        // an unknown code is refused rather than used
        assert_eq!(select(Some("en-XX")), None);
        assert_eq!(select(Some("en-GB")), Some("en-GB"));
        assert_eq!(select(Some(" en-GB ")), Some("en-GB"));
        assert_eq!(selection_line(None), "As spoken");
        assert_eq!(selection_line(Some("")), "As spoken");
        assert_eq!(selection_line(Some("en-GB")), "English (United Kingdom)");
        assert_eq!(family_line("en-GB"), "English: 8 variants");
        assert_eq!(family_line("ja"), "Japanese");
    }

    #[test]
    fn the_state() {
        let state = state(Some("fr-CA"));
        assert_eq!(state["chosen"], "French (Canada)");
        assert_eq!(state["known"], true);
        assert_eq!(state["languages"], 73);
        assert_eq!(state["family"], "French: 4 variants");
        assert!(state["chosenHint"].as_str().unwrap().contains("Quebec"));
        // nothing chosen, and nothing known
        let none = state(None);
        assert_eq!(none["chosen"], "As spoken");
        assert_eq!(none["known"], false);
        assert!(none["chosenHint"].is_null());
        assert_eq!(summary(Some("en-GB"), 20).len(), 4);
        assert_eq!(summary(Some("en-GB"), 20)[0].1, "English (United Kingdom)");
    }
}
