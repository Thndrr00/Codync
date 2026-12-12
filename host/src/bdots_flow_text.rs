#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowText.swift`: what a dictation does to
//! the words before pasting them, and the numbers of a dictation statistics page.
//!
//! The order matters and is the whole point: snippets are set aside first (their triggers are said as
//! they are), then the person's replacements, then the dictionary's spelling. `apply` runs the three.
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// How many words a person types in a minute, for telling what dictating saved.
pub const TYPING_WPM: f64 = 45.0;

/// The mark a snippet is held behind while the rest of the rewriting runs.
pub const MARK: (&str, &str) = ("«", "»");

/// The shortest word whose spelling the dictionary fixes (a single letter matches everything).
pub const PLAIN_MIN_LETTERS: usize = 2;

/// The point where short counts switch to thousands.
pub const SHORT_COUNT_MIN: u64 = 10_000;

/// The characters a plain word may have besides letters and digits.
pub const PLAIN_PUNCT: [char; 3] = [' ', '-', '\''];

/// The letters-and-digits runs of a phrase: "Rendez-vous !" → ["Rendez", "vous"].
pub fn tokens(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            current.push(ch);
        } else if !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// Whether a word is one the dictionary may fix: at least two letters, and nothing but letters,
/// digits, spaces, hyphens and apostrophes ("C++" would match every lone "c").
pub fn is_plain_word(word: &str) -> bool {
    let letters = word.chars().filter(|ch| ch.is_alphabetic() || ch.is_numeric()).count();
    letters >= PLAIN_MIN_LETTERS
        && word.chars().all(|ch| ch.is_alphanumeric() || PLAIN_PUNCT.contains(&ch) || ch == '\u{2019}')
}

/// Whether a character is part of a word (a phrase never matches inside one).
fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric()
}

/// Where every whole-word occurrence of `phrase` starts and ends in `text`, ignoring case and what
/// separates the phrase's words ("rendez vous", "Rendez-vous"), but never matching inside a word.
pub fn occurrences(text: &str, phrase: &str) -> Vec<(usize, usize)> {
    let wanted = tokens(phrase);
    if wanted.is_empty() {
        return Vec::new();
    }
    let chars: Vec<char> = text.chars().collect();
    let starts: Vec<usize> = (0..=chars.len()).filter(|at| *at == 0 || !is_word_char(chars[at - 1])).collect();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for start in starts {
        let mut at = start;
        let mut matched = true;
        for (index, token) in wanted.iter().enumerate() {
            if index > 0 {
                // the separator between two words: anything that isn't a word character
                let before = at;
                while at < chars.len() && !is_word_char(chars[at]) {
                    at += 1;
                }
                if at == before {
                    matched = false;
                    break;
                }
            }
            for ch in token.chars() {
                if at >= chars.len() || !chars[at].eq_ignore_ascii_case(&ch) {
                    matched = false;
                    break;
                }
                at += 1;
            }
            if !matched {
                break;
            }
        }
        if matched && (at == chars.len() || !is_word_char(chars[at])) {
            out.push((start, at));
        }
    }
    out
}

/// Whether a phrase appears as whole words.
pub fn contains_phrase(text: &str, phrase: &str) -> bool {
    !occurrences(text, phrase).is_empty()
}

/// Every whole-word occurrence of `phrase` replaced: the separators inside it keep their own text.
pub fn replace_phrase(text: &str, phrase: &str, replacement: &str) -> String {
    let spans = occurrences(text, phrase);
    if spans.is_empty() {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (start, end) in spans {
        out.extend(chars[last..start].iter());
        out.push_str(replacement);
        last = end;
    }
    out.extend(chars[last..].iter());
    out
}

/// The mark a snippet at `index` is held behind.
pub fn mark_for(index: usize) -> String {
    format!("{}{}{}", MARK.0, index + 1, MARK.1)
}

/// A dictation ready to paste, its snippets still set aside under marks.
pub fn prepare(
    text: &str,
    words: &[String],
    replacements: &[(String, String)],
    snippets: &[(String, String)],
) -> (String, Vec<(String, String)>) {
    let mut out = text.to_owned();
    let mut marks: Vec<(String, String)> = Vec::new();
    for (index, (trigger, snippet_text)) in snippets.iter().enumerate() {
        if snippet_text.is_empty() {
            continue;
        }
        let mark = mark_for(index);
        let replaced = replace_phrase(&out, trigger, &mark);
        if replaced != out {
            marks.push((mark, snippet_text.clone()));
            out = replaced;
        }
    }
    for (from, to) in replacements.iter().filter(|(_, to)| !to.is_empty()) {
        out = replace_phrase(&out, from, to);
    }
    for word in words.iter().filter(|word| is_plain_word(word)) {
        // its exact spelling: the same word, as the dictionary writes it
        out = replace_phrase(&out, word, word);
    }
    (out, marks)
}

/// The marks replaced by their snippets' text.
pub fn finish(text: &str, marks: &[(String, String)]) -> String {
    marks.iter().fold(text.to_owned(), |out, (mark, snippet)| out.replace(mark.as_str(), snippet))
}

/// Whether a rewritten text still has every mark (otherwise the rewrite is not used).
pub fn keeps_marks(text: &str, marks: &[(String, String)]) -> bool {
    marks.iter().all(|(mark, _)| text.contains(mark.as_str()))
}

/// Everything done at once: snippets, replacements and the dictionary.
pub fn apply(text: &str, words: &[String], replacements: &[(String, String)], snippets: &[(String, String)]) -> String {
    let (prepared, marks) = prepare(text, words, replacements, snippets);
    finish(&prepared, &marks)
}

/// Words as a person counts them: "c'est" is one, a lone "?" none.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().filter(|part| part.chars().any(|ch| ch.is_alphanumeric())).count()
}

/// The words a minute a dictation ran at (0 when it was under a second or had no words).
pub fn words_per_minute(words: usize, seconds: f64) -> u32 {
    if seconds < 1.0 || words == 0 || !seconds.is_finite() {
        return 0;
    }
    ((words as f64 / (seconds / 60.0)).round() as u32).max(0)
}

/// The minutes dictating saved: what typing the words would have taken, less the time spent speaking.
pub fn minutes_saved(words: usize, seconds: f64) -> f64 {
    if !seconds.is_finite() {
        return 0.0;
    }
    (words as f64 / TYPING_WPM - seconds / 60.0).max(0.0)
}

/// Days in a row with at least one dictation, ending today (or yesterday, if today has none yet).
pub fn streak(days: &[String], today: &str, yesterday: Option<&str>) -> usize {
    let mut at: Option<&str> = Some(today);
    if !days.iter().any(|day| day == today) {
        at = yesterday;
    }
    let mut count = 0;
    // walk back through the given days, which are in order from newest to oldest
    for day in days {
        match at {
            Some(wanted) if day == wanted => {
                count += 1;
                at = None;
            }
            _ => {
                if at.is_none() {
                    break;
                }
            }
        }
    }
    count
}

/// A day as the stats keep it: "2026-10-14".
pub fn day_key(year: u32, month: u32, day: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

/// A short count for a stat card: 9 999 stays whole; 36 800 reads "36.8K".
pub fn short_count(n: u64) -> String {
    if n < SHORT_COUNT_MIN {
        return n.to_string();
    }
    let thousands = n as f64 / 1_000.0;
    let rounded = if thousands >= 100.0 { thousands.round() } else { (thousands * 10.0).round() / 10.0 };
    if rounded.fract() == 0.0 { format!("{}K", rounded.round() as u64) } else { format!("{rounded:.1}K") }
}

/// The line a stats row shows: the rate and what it saved.
pub fn stats_line(words: usize, seconds: f64) -> String {
    if words == 0 {
        return "No words yet".to_owned();
    }
    let rate = words_per_minute(words, seconds);
    let saved = minutes_saved(words, seconds);
    if saved < 1.0 {
        format!("{words} words · {rate} wpm")
    } else {
        format!("{words} words · {rate} wpm · {saved:.0} min saved")
    }
}

/// Summary rows for the card.
pub fn summary(words: usize, streak_days: usize, saved: f64) -> Vec<(&'static str, String)> {
    vec![
        ("words", crate::bdots_desk::compact_count(words as u64)),
        ("streak", format!("{streak_days} d")),
        ("saved", format!("{saved:.0} min")),
        ("typing", format!("{TYPING_WPM:.0} wpm")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(left: &str, right: &str) -> (String, String) {
        (left.to_owned(), right.to_owned())
    }

    #[test]
    fn constants() {
        assert_eq!(TYPING_WPM, 45.0);
        assert_eq!(MARK, ("«", "»"));
        assert_eq!(PLAIN_MIN_LETTERS, 2);
        assert_eq!(SHORT_COUNT_MIN, 10_000);
        assert_eq!(PLAIN_PUNCT.len(), 3);
    }

    #[test]
    fn tokenising() {
        assert_eq!(tokens("Rendez-vous !"), ["Rendez", "vous"]);
        assert_eq!(tokens("c'est"), ["c", "est"]);
        assert!(tokens("?!...").is_empty());
        assert!(tokens("").is_empty());
        assert_eq!(tokens("a1 b2"), ["a1", "b2"]);
    }

    #[test]
    fn plain_words() {
        assert!(is_plain_word("supabase"));
        assert!(is_plain_word("Open AI"));
        assert!(is_plain_word("rendez-vous"));
        assert!(is_plain_word("c'est"));
        assert!(!is_plain_word("C++"));
        assert!(!is_plain_word("a"));
        assert!(!is_plain_word(""));
        assert!(!is_plain_word("with space!"));
    }

    #[test]
    fn matching_whole_words() {
        assert!(contains_phrase("I love Claude Code.", "claude code"));
        assert!(contains_phrase("le rendez vous est pris", "Rendez-vous"));
        assert!(contains_phrase("rendez-vous", "rendez vous"));
        assert!(!contains_phrase("partir", "art"));
        assert!(!contains_phrase("anything", ""));
        assert!(contains_phrase("CLOUD code works", "cloud code"));
    }

    #[test]
    fn replacing() {
        assert_eq!(replace_phrase("I love Claude Code.", "claude code", "Claude Code"), "I love Claude Code.");
        assert_eq!(replace_phrase("claude code and Claude Code", "CLAUDE CODE", "X"), "X and X");
        assert_eq!(replace_phrase("le rendez-vous !", "rendez vous", "RDV"), "le RDV !");
        assert_eq!(replace_phrase("partir", "art", "X"), "partir");
        assert_eq!(replace_phrase("nothing here", "absent", "X"), "nothing here");
        assert_eq!(replace_phrase("a b c", "b", ""), "a  c");
    }

    #[test]
    fn the_whole_flow() {
        let words = vec!["supabase".to_owned()];
        let replacements = vec![pair("cloud code", "Claude Code")];
        let snippets = vec![pair("ma signature", "Belle journée,\nLouis")];
        // the snippet's text never gets touched by the replacements
        let out = apply("ma signature et cloud code avec supabase", &words, &replacements, &snippets);
        assert_eq!(out, "Belle journée,\nLouis et Claude Code avec supabase");
        // a snippet with no text is left alone
        let empty = vec![pair("ma signature", "")];
        assert_eq!(apply("ma signature", &[], &[], &empty), "ma signature");
        // a trigger that never shows keeps no mark
        let unused = vec![pair("never said", "text")];
        let (prepared, marks) = prepare("nothing", &[], &[], &unused);
        assert_eq!(prepared, "nothing");
        assert!(marks.is_empty());
    }

    #[test]
    fn marks() {
        assert_eq!(mark_for(0), "«1»");
        assert_eq!(mark_for(11), "«12»");
        let marks = vec![pair("«1»", "one"), pair("«2»", "two")];
        assert_eq!(finish("a «1» b «2»", &marks), "a one b two");
        assert!(keeps_marks("a «1» b «2»", &marks));
        assert!(!keeps_marks("a «1» only", &marks));
        assert!(keeps_marks("nothing", &[]));
    }

    #[test]
    fn counting_words() {
        assert_eq!(word_count("c'est une phrase"), 3);
        assert_eq!(word_count("?"), 0);
        assert_eq!(word_count(""), 0);
        assert_eq!(word_count("  a  b  "), 2);
    }

    #[test]
    fn rates_and_savings() {
        assert_eq!(words_per_minute(0, 60.0), 0);
        assert_eq!(words_per_minute(45, 60.0), 45);
        assert_eq!(words_per_minute(90, 60.0), 90);
        assert_eq!(words_per_minute(10, 0.5), 0);
        assert_eq!(words_per_minute(10, f64::NAN), 0);
        // 90 words at 45 wpm is two minutes of typing, less one minute speaking
        assert!((minutes_saved(90, 60.0) - 1.0).abs() < 1e-9);
        assert_eq!(minutes_saved(0, 60.0), 0.0);
        assert_eq!(minutes_saved(10, 120.0), 0.0);
    }

    #[test]
    fn streaks_and_keys() {
        let days: Vec<String> =
            ["2026-10-14", "2026-10-13", "2026-10-12"].iter().map(|day| (*day).to_owned()).collect();
        assert_eq!(streak(&days, "2026-10-14", Some("2026-10-13")), 3);
        // today has none yet: it counts from yesterday
        assert_eq!(streak(&days, "2026-10-15", Some("2026-10-14")), 3);
        // a gap stops it
        let gapped: Vec<String> = ["2026-10-14", "2026-10-12"].iter().map(|day| (*day).to_owned()).collect();
        assert_eq!(streak(&gapped, "2026-10-14", None), 1);
        assert_eq!(streak(&[], "2026-10-14", None), 0);
        assert_eq!(day_key(2026, 1, 4), "2026-01-04");
        assert_eq!(day_key(2026, 12, 31), "2026-12-31");
    }

    #[test]
    fn short_numbers() {
        assert_eq!(short_count(0), "0");
        assert_eq!(short_count(9_999), "9999");
        assert_eq!(short_count(10_000), "10K");
        assert_eq!(short_count(36_800), "36.8K");
        assert_eq!(short_count(123_456), "123K");
        assert_eq!(short_count(1_500_000), "1500K");
    }

    #[test]
    fn words_of_a_row() {
        assert_eq!(stats_line(0, 10.0), "No words yet");
        assert_eq!(stats_line(10, 60.0), "10 words · 10 wpm");
        assert!(stats_line(90, 60.0).contains("1 min saved"));
        assert_eq!(summary(120, 4, 2.4).len(), 4);
        assert_eq!(summary(120, 4, 2.4)[1].1, "4 d");
    }
}
