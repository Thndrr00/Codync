#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/NoteModels.swift` (the correction half): the
//! speech recogniser mishears names, brands and accented speech ("UG charging" for "EV charging"), and
//! Claude reads the whole call and fixes those words.
//!
//! What comes back is checked so it can only fix a line, never rewrite it: a correction that changes more
//! than about half the words, or replaces a line with a different sentence, is refused. A person is only
//! named when the call says the name, and only a "Person 2" made up by the diarizer is renamed, never one
//! the person named themselves. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The lines are cut in parts of about this many words, for a long call.
pub const BATCH_WORDS: usize = 2_500;

/// The most tokens a correction may take.
pub const MAX_TOKENS: u32 = 8_000;

/// A correction may change at most this share of a line's characters.
pub const FIX_SHARE: f64 = 0.45;

/// And never fewer than this many characters, so a short line may still be fixed.
pub const FIX_FLOOR: f64 = 6.0;

/// An empty line may be replaced by one of this many characters at most.
pub const EMPTY_MAX: usize = 12;

/// A name is at most this many characters, and at most this many words.
pub const NAME_MAX: usize = 40;
pub const NAME_WORDS: usize = 3;

/// The most terms a correction teaches for the next calls.
pub const VOCABULARY_MAX: usize = 400;

/// Hesitations left out when comparing a line with its correction.
pub const FILLERS: [&str; 13] = ["uh", "um", "umm", "uhm", "er", "erm", "ah", "eh", "hmm", "mmm", "mm", "euh", "bah"];

/// What the writer is told about fixing a transcript.
pub const CORRECTION_INSTRUCTIONS: &str = "You fix the speech-recognition errors in the transcript of a call. Each line is \"[n] Speaker: words\". For each line that needs it, write it as the person actually said it: fix the misheard words; remove hesitations and words repeated by accident; keep the speaker's own words, grammar and language; never invent a name, number, address or link; when a passage stays impossible to understand, keep it and add [?] after it. Reply ONLY with JSON: {\"lines\": {\"n\": \"the corrected words, without the speaker\"}, \"speakers\": {\"Speaker as written\": \"Name\"}} Put only the lines you changed.";

/// One line of the transcript, as the corrector sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub speaker: String,
    pub text: String,
    /// What the recogniser heard, once the line was fixed.
    pub raw: Option<String>,
}

/// What came back: the lines it fixed, by number, and the names it found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Correction {
    pub lines: Vec<(usize, String)>,
    pub speakers: Vec<(String, String)>,
}

/// The lines of the transcript in parts of about `words` words.
pub fn batches(lines: &[Line], words: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut count = 0;
    for (index, line) in lines.iter().enumerate() {
        count += line.text.split_whitespace().count();
        if count >= words {
            out.push((start, index + 1));
            start = index + 1;
            count = 0;
        }
    }
    if start < lines.len() {
        out.push((start, lines.len()));
    }
    out
}

/// "[12] Person 2: words", one per line.
pub fn numbered_transcript(lines: &[Line], from: usize, to: usize) -> String {
    (from..to.min(lines.len()))
        .map(|index| format!("[{index}] {}: {}", lines[index].speaker, lines[index].text))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The words of a line, lowercased and stripped of punctuation.
pub fn tokens(text: &str) -> Vec<String> {
    crate::bdots_flow_text::tokens(text)
}

/// Whether a word is a hesitation.
pub fn is_filler(word: &str) -> bool {
    FILLERS.contains(&word)
}

/// The characters two strings differ by, in the classic way.
pub fn edit_distance(left: &str, right: &str) -> usize {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    if left.is_empty() {
        return right.len();
    }
    if right.is_empty() {
        return left.len();
    }
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    let mut current = vec![0usize; right.len() + 1];
    for i in 1..=left.len() {
        current[0] = i;
        for j in 1..=right.len() {
            current[j] = if left[i - 1] == right[j - 1] {
                previous[j - 1]
            } else {
                1 + previous[j - 1].min(previous[j]).min(current[j - 1])
            };
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[right.len()]
}

/// Whether a corrected line is still the same line: a few words fixed, hesitations gone, not something
/// else written instead.
pub fn plausible_fix(original: &str, fixed: &str) -> bool {
    let before: String = tokens(original).into_iter().filter(|word| !is_filler(word)).collect::<Vec<_>>().join(" ");
    let after: String = tokens(fixed).into_iter().collect::<Vec<_>>().join(" ");
    if after.is_empty() {
        return false;
    }
    if before.is_empty() {
        return after.chars().count() <= EMPTY_MAX;
    }
    let longest = before.chars().count().max(after.chars().count());
    (edit_distance(&before, &after) as f64) <= (longest as f64 * FIX_SHARE).max(FIX_FLOOR)
}

/// Reads `{"lines": {"12": "…"}, "speakers": {"Person 2": "Pratap"}}`, even with text around it.
pub fn parse_correction(reply: &str) -> Option<Correction> {
    let open = reply.find('{')?;
    let close = reply.rfind('}')?;
    if open >= close {
        return None;
    }
    let value: Value = serde_json::from_str(&reply[open..=close]).ok()?;
    let mut correction = Correction::default();
    if let Some(lines) = value.get("lines").and_then(Value::as_object) {
        for (key, text) in lines {
            let digits: String = key.chars().filter(char::is_ascii_digit).collect();
            let Some(index) = digits.parse::<usize>().ok() else {
                continue;
            };
            let Some(text) = text.as_str() else {
                continue;
            };
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                correction.lines.push((index, trimmed.to_owned()));
            }
        }
    }
    if let Some(speakers) = value.get("speakers").and_then(Value::as_object) {
        for (key, name) in speakers {
            let Some(name) = name.as_str() else {
                continue;
            };
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                correction.speakers.push((key.clone(), trimmed.to_owned()));
            }
        }
    }
    Some(correction)
}

/// Whether a name may be given: short enough, and said somewhere in the call.
pub fn name_is_said(name: &str, spoken: &str) -> bool {
    name.chars().count() <= NAME_MAX
        && name.split_whitespace().count() <= NAME_WORDS
        && spoken.to_lowercase().contains(&name.to_lowercase())
}

/// Whether a speaker may be renamed: only a "Person N" the diarizer made up, never one the person named.
pub fn may_rename(shown: &str, person_name: impl Fn(usize) -> String) -> bool {
    let number: usize = match shown.strip_prefix("Person ").and_then(|rest| rest.parse().ok()) {
        Some(number) => number,
        None => return false,
    };
    (2..).take(1_000).any(|candidate| candidate == number && shown == person_name(candidate))
}

/// The note after a correction: the lines it plausibly fixed, and the people it named.
pub fn applying(lines: &[Line], correction: &Correction, person_name: impl Fn(usize) -> String) -> (Vec<Line>, usize) {
    let mut out = lines.to_vec();
    let mut fixed = 0;
    for (index, text) in &correction.lines {
        let Some(line) = out.get(*index) else {
            continue;
        };
        if *text == line.text || !plausible_fix(&line.text, text) {
            continue;
        }
        if out[*index].raw.is_none() {
            out[*index].raw = Some(line.text.clone());
        }
        out[*index].text = text.clone();
        fixed += 1;
    }
    let spoken = lines
        .iter()
        .flat_map(|line| [line.raw.clone().unwrap_or_else(|| line.text.clone()), line.text.clone()])
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    for (shown, name) in &correction.speakers {
        if !name_is_said(name, &spoken) || !may_rename(shown, person_name) {
            continue;
        }
        if let Some(line) = out.iter_mut().find(|line| line.speaker == *shown) {
            line.speaker = name.clone();
        }
    }
    (out, fixed)
}

/// The words a correction brought in, worth remembering for the next calls: names, brands, acronyms,
/// technical words ("UG charging" → "EV charging" teaches "EV").
pub fn new_terms(old: &str, new: &str) -> Vec<String> {
    let before: Vec<String> = tokens(old);
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for raw in new.split_whitespace() {
        let word = raw.trim_matches(|ch: char| !ch.is_alphanumeric() && ch != '+' && ch != '#');
        let key = tokens(word).join("");
        if key.is_empty() || before.contains(&key) || is_filler(&key) || seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let distinctive = word.chars().any(|ch| ch.is_uppercase() || ch.is_numeric())
            || word.contains('.')
            || word.chars().count() >= 7;
        if distinctive && word.chars().count() >= 2 {
            out.push(word.to_owned());
        }
    }
    out
}

/// The line a card shows: how many lines were fixed and how many names found.
pub fn correction_line(fixed: usize, lines: usize, names: usize) -> String {
    format!("{fixed} of {lines} lines fixed · {names} named")
}

/// Summary rows for the card.
pub fn summary(fixed: usize, lines: usize, terms: usize) -> Vec<(&'static str, String)> {
    vec![
        ("fixed", fixed.to_string()),
        ("lines", lines.to_string()),
        ("names", terms.to_string()),
        ("batch", BATCH_WORDS.to_string()),
    ]
}

/// The state the card reads.
pub fn state(lines: &[Line], fixed: usize, correction: &Correction) -> Value {
    json!({
        "lines": lines.len(),
        "fixed": fixed,
        "batches": batches(lines, BATCH_WORDS).len(),
        "names": correction.speakers.len(),
        "fixable": correction.lines.iter().filter(|(index, text)| lines.get(*index).is_some_and(|line| plausible_fix(&line.text, text))).count(),
        "line": correction_line(fixed, lines.len(), correction.speakers.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(speaker: &str, text: &str) -> Line {
        Line { speaker: speaker.to_owned(), text: text.to_owned(), raw: None }
    }

    #[test]
    fn constants() {
        assert_eq!(BATCH_WORDS, 2_500);
        assert_eq!(MAX_TOKENS, 8_000);
        assert_eq!(FIX_SHARE, 0.45);
        assert_eq!(FIX_FLOOR, 6.0);
        assert_eq!(EMPTY_MAX, 12);
        assert_eq!((NAME_MAX, NAME_WORDS), (40, 3));
        assert_eq!(VOCABULARY_MAX, 400);
        assert_eq!(FILLERS.len(), 13);
    }

    #[test]
    fn the_parts_of_a_long_call() {
        // each line twenty words, so 125 lines fill one batch of 2500
        let lines: Vec<Line> = (0..130).map(|_| line("me", &"word ".repeat(20))).collect();
        let batches = batches(&lines, BATCH_WORDS);
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0], (0, 125));
        assert_eq!(batches[1], (125, 130));
        // a short call is one part
        let short = vec![line("me", "a few words")];
        assert_eq!(batches(&short, BATCH_WORDS), [(0, 1)]);
        assert!(batches(&[], BATCH_WORDS).is_empty());
    }

    #[test]
    fn the_numbered_transcript() {
        let lines = vec![line("Person 2", "hello"), line("me", "hi")];
        assert_eq!(numbered_transcript(&lines, 0, 2), "[0] Person 2: hello\n[1] me: hi");
        // a part only numbers its own lines
        assert_eq!(numbered_transcript(&lines, 1, 2), "[1] me: hi");
        // past the end: nothing
        assert_eq!(numbered_transcript(&lines, 1, 9), "[1] me: hi");
    }

    #[test]
    fn reading_a_reply_with_text_around_it() {
        let reply = "Sure, here it is:\n{\"lines\": {\"12\": \"EV charging\", \"3\": \" hi \"}, \"speakers\": {\"Person 2\": \"Pratap\"}}\nDone.";
        let correction = parse_correction(reply).unwrap();
        assert_eq!(correction.lines.len(), 2);
        assert!(correction.lines.contains(&(12, "EV charging".to_owned())));
        // the text is trimmed
        assert!(correction.lines.contains(&(3, "hi".to_owned())));
        assert_eq!(correction.speakers, [("Person 2".to_owned(), "Pratap".to_owned())]);
    }

    #[test]
    fn a_reply_with_nothing_to_read() {
        assert!(parse_correction("no json here").is_none());
        assert!(parse_correction("").is_none());
        // empty objects: a correction with nothing in it
        let empty = parse_correction("{}").unwrap();
        assert!(empty.lines.is_empty());
        // blank text and a name that is not a string are skipped
        let partial = parse_correction("{\"lines\": {\"1\": \"   \"}, \"speakers\": {\"x\": 5}}").unwrap();
        assert!(partial.lines.is_empty());
        assert!(partial.speakers.is_empty());
    }

    #[test]
    fn a_line_is_fixed_not_rewritten() {
        // a couple of words swapped is a fix
        assert!(plausible_fix("UG charging is slow", "EV charging is slow"));
        // hesitations going away is a fix
        assert!(plausible_fix("uh the the report", "the report"));
        // a whole different sentence is not
        assert!(!plausible_fix("UG charging is slow", "We should call the client tomorrow morning"));
        // nothing at all is not
        assert!(!plausible_fix("something", ""));
        // an empty line may be filled with a short phrase
        assert!(plausible_fix("", "okay then"));
        assert!(!plausible_fix("", "a much longer sentence than twelve characters"));
    }

    #[test]
    fn the_edit_distance() {
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(edit_distance("", "abc"), 3);
        assert_eq!(edit_distance("same", "same"), 0);
    }

    #[test]
    fn nailing_a_person_only_when_the_call_says_it() {
        assert!(name_is_said("Pratap", "this is pratap speaking"));
        assert!(name_is_said("Ana Maria", "ana maria here"));
        // not said anywhere
        assert!(!name_is_said("Pratap", "someone else entirely"));
        // too long, or too many words
        assert!(!name_is_said(&"a".repeat(NAME_MAX + 1), &"a".repeat(NAME_MAX + 1)));
        assert!(!name_is_said("one two three four", "one two three four"));
    }

    #[test]
    fn renaming_only_the_numbered_people() {
        let person = |n: usize| format!("Person {n}");
        assert!(may_rename("Person 2", person));
        assert!(may_rename("Person 3", person));
        // a name the person gave is never replaced
        assert!(!may_rename("Pratap", person));
        assert!(!may_rename("me", person));
        // a "Person" that is not numbered that way
        assert!(!may_rename("Person x", person));
    }

    #[test]
    fn applying_a_correction() {
        let lines = vec![line("Person 2", "UG charging is slow"), line("me", "noted")];
        let correction = Correction {
            lines: vec![(0, "EV charging is slow".to_owned()), (9, "past the end".to_owned())],
            speakers: vec![("Person 2".to_owned(), "Pratap".to_owned())],
        };
        // the call never says "Pratap", so the name is refused
        let (out, fixed) = applying(&lines, &correction, |n| format!("Person {n}"));
        assert_eq!(fixed, 1);
        assert_eq!(out[0].text, "EV charging is slow");
        // what was heard is kept in raw
        assert_eq!(out[0].raw.as_deref(), Some("UG charging is slow"));
        assert_eq!(out[0].speaker, "Person 2");
        // a line past the end is ignored, not a crash
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn applying_a_name_the_call_says() {
        let lines = vec![line("Person 2", "Pratap here, talking about the budget")];
        let correction = Correction { lines: Vec::new(), speakers: vec![("Person 2".to_owned(), "Pratap".to_owned())] };
        let (out, _) = applying(&lines, &correction, |n| format!("Person {n}"));
        assert_eq!(out[0].speaker, "Pratap");
    }

    #[test]
    fn the_words_a_correction_teaches() {
        // a brand in caps and a name not heard before
        let terms = new_terms("UG charging", "EV charging in Elementor");
        assert!(terms.contains(&"EV".to_owned()));
        assert!(terms.contains(&"Elementor".to_owned()));
        // a word already there is not taught again
        assert!(!terms.contains(&"charging".to_owned()));
        // a plain lowercase short word is not distinctive
        assert!(!new_terms("a b", "a c").contains(&"c".to_owned()));
        // hesitations are never taught
        assert!(!new_terms("x", "uh").contains(&"uh".to_owned()));
    }

    #[test]
    fn words_and_state() {
        assert_eq!(correction_line(2, 5, 1), "2 of 5 lines fixed · 1 named");
        let lines = vec![line("me", "UG charging"), line("Person 2", "yes")];
        let correction = Correction {
            lines: vec![(0, "EV charging".to_owned()), (1, "a whole other sentence entirely".to_owned())],
            speakers: Vec::new(),
        };
        let (_, fixed) = applying(&lines, &correction, |n| format!("Person {n}"));
        let state = state(&lines, fixed, &correction);
        assert_eq!(state["lines"], 2);
        assert_eq!(state["fixed"], 1);
        assert_eq!(state["names"], 0);
        // only the plausible one counts as fixable
        assert_eq!(state["fixable"], 1);
        assert_eq!(summary(1, 2, 0).len(), 4);
        assert_eq!(summary(1, 2, 0)[1].1, "2");
    }
}
