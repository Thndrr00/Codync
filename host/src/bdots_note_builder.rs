#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/NoteModels.swift`: building the transcript of
//! a call from the two recordings — the microphone is you, the Mac's sound is the others, told apart by
//! the diarizer.
//!
//! The words are given to the voice speaking at that moment, grouped into lines that follow the pauses,
//! stripped of the echo that comes back through the speakers, and merged where the diarizer made a new
//! person out of a two-word "Yeah.". Only `botInsights` uses this.
//!
//! `bdots_echo_filter` holds `TimedWord` and the audio-based echo check; `bdots_flow_text` tokenises.

use serde_json::{Value, json};

pub use crate::bdots_echo_filter::TimedWord;

/// A pause longer than this starts a new line, in seconds.
pub const PAUSE_S: f64 = 1.4;

/// A line never runs longer than this, so the transcript stays readable.
pub const MAX_LINE_S: f64 = 40.0;

/// The id the person speaking on the microphone always gets.
pub const ME_ID: &str = "me";

/// The name the others fall back to when no voice fits.
pub const OTHERS: &str = "others";

/// A word this far from any turn still goes to the nearest one, in seconds.
pub const NEAREST_S: f64 = 2.0;

/// A voice that speaks this long in a row is real, not a fragment.
pub const FRAGMENT_LONGEST_S: f64 = 3.0;

/// A voice that speaks this share of the call overall is real too.
pub const FRAGMENT_SHARE: f64 = 0.1;

/// And never less than this, in seconds.
pub const FRAGMENT_MIN_TOTAL_S: f64 = 20.0;

/// How much of a line must be shared with the others' words to count as echo.
pub const ECHO_SHARE: f64 = 0.6;

/// A stretch of audio where one voice speaks.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub speaker: String,
    pub start: f64,
    pub end: f64,
}

/// One line of the transcript.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteLine {
    pub speaker: String,
    pub start: f64,
    pub end: f64,
    pub text: String,
}

/// One person in the call.
#[derive(Clone, Debug, PartialEq)]
pub struct Speaker {
    pub id: String,
    pub name: String,
    pub color: usize,
    pub is_me: bool,
}

/// How far a moment is from a turn: zero inside it.
pub fn distance(at: f64, turn: &Turn) -> f64 {
    if at < turn.start {
        turn.start - at
    } else if at > turn.end {
        at - turn.end
    } else {
        0.0
    }
}

/// The others' words, each given to the voice speaking at that moment, else the nearest one, else the
/// fallback name.
pub fn assign(words: &[TimedWord], turns: &[Turn], fallback: &str) -> Vec<(String, TimedWord)> {
    words
        .iter()
        .map(|word| {
            let mid = (word.start + word.end) / 2.0;
            if let Some(turn) = turns.iter().find(|turn| mid >= turn.start && mid <= turn.end) {
                return (turn.speaker.clone(), word.clone());
            }
            let nearest = turns.iter().min_by(|left, right| {
                distance(mid, left).partial_cmp(&distance(mid, right)).unwrap_or(std::cmp::Ordering::Equal)
            });
            match nearest {
                Some(turn) if distance(mid, turn) < NEAREST_S => (turn.speaker.clone(), word.clone()),
                _ => (fallback.to_owned(), word.clone()),
            }
        })
        .collect()
}

/// Whether two lines overlap, allowing a margin.
pub fn overlaps(left: &NoteLine, right: &NoteLine, margin: f64) -> bool {
    left.start < right.end + margin && right.start < left.end + margin
}

/// The words of a line, lowercased and stripped of punctuation.
pub fn tokens(text: &str) -> Vec<String> {
    crate::bdots_flow_text::tokens(text)
}

/// Consecutive words of the same speaker, close in time, make one line.
pub fn lines(words: &[(String, TimedWord)]) -> Vec<NoteLine> {
    let mut out: Vec<NoteLine> = Vec::new();
    for (speaker, word) in words {
        let extend = out.last().is_some_and(|last| {
            last.speaker == *speaker && word.start - last.end < PAUSE_S && word.end - last.start < MAX_LINE_S
        });
        if extend {
            let last = out.last_mut().expect("checked just above");
            last.text.push(' ');
            last.text.push_str(&word.text);
            last.end = word.end;
        } else {
            out.push(NoteLine { speaker: speaker.clone(), start: word.start, end: word.end, text: word.text.clone() });
        }
    }
    out
}

/// Your lines with the echo removed: a line whose words the others' recording also has, at the same
/// moment, is the microphone hearing the speakers.
pub fn removing_echo(mine: &[NoteLine], others: &[NoteLine]) -> Vec<NoteLine> {
    mine.iter()
        .filter(|line| {
            let words = tokens(&line.text);
            if words.len() < 2 {
                // a lone word is echo only when the others said exactly it at that moment
                let Some(first) = words.first() else {
                    return true;
                };
                return !others.iter().any(|other| overlaps(other, line, 0.8) && tokens(&other.text).contains(first));
            }
            let near: Vec<String> = others
                .iter()
                .filter(|other| overlaps(other, line, 1.5))
                .flat_map(|other| tokens(&other.text))
                .collect();
            if near.is_empty() {
                return true;
            }
            let shared = words.iter().filter(|word| near.contains(word)).count();
            (shared as f64) / (words.len() as f64) < ECHO_SHARE
        })
        .cloned()
        .collect()
}

/// Which voices are real: one that speaks `FRAGMENT_LONGEST_S` in a row, or enough overall.
pub fn solid_speakers(turns: &[Turn]) -> Vec<String> {
    let mut total: Vec<(String, f64)> = Vec::new();
    let mut longest: Vec<(String, f64)> = Vec::new();
    for turn in turns {
        let length = turn.end - turn.start;
        match total.iter_mut().find(|(speaker, _)| *speaker == turn.speaker) {
            Some(entry) => entry.1 += length,
            None => total.push((turn.speaker.clone(), length)),
        }
        match longest.iter_mut().find(|(speaker, _)| *speaker == turn.speaker) {
            Some(entry) => entry.1 = entry.1.max(length),
            None => longest.push((turn.speaker.clone(), length)),
        }
    }
    if total.len() <= 1 {
        return total.into_iter().map(|(speaker, _)| speaker).collect();
    }
    let all: f64 = total.iter().map(|(_, seconds)| *seconds).sum();
    total
        .iter()
        .filter(|(speaker, seconds)| {
            let longest_here = longest.iter().find(|(known, _)| known == speaker).map_or(0.0, |(_, value)| *value);
            longest_here >= FRAGMENT_LONGEST_S || *seconds >= FRAGMENT_MIN_TOTAL_S.max(all * FRAGMENT_SHARE)
        })
        .map(|(speaker, _)| speaker.clone())
        .collect()
}

/// The turns with every fragment given to the closest real voice by time (the fingerprint is not here:
/// it is audio, and this module is pure).
pub fn merging_fragments(turns: &[Turn]) -> Vec<Turn> {
    let solid = solid_speakers(turns);
    if solid.len() == turns.iter().map(|turn| turn.speaker.clone()).collect::<std::collections::BTreeSet<_>>().len() {
        return turns.to_vec();
    }
    let solid_turns: Vec<&Turn> = turns.iter().filter(|turn| solid.contains(&turn.speaker)).collect();
    if solid_turns.is_empty() {
        return turns.to_vec();
    }
    turns
        .iter()
        .map(|turn| {
            if solid.contains(&turn.speaker) {
                return turn.clone();
            }
            let mut merged = turn.clone();
            let mid = (turn.start + turn.end) / 2.0;
            if let Some(nearest) = solid_turns.iter().min_by(|left, right| {
                distance(mid, left).partial_cmp(&distance(mid, right)).unwrap_or(std::cmp::Ordering::Equal)
            }) {
                merged.speaker = nearest.speaker.clone();
            }
            merged
        })
        .collect()
}

/// The speakers in the order they first speak, you first when you said anything.
pub fn speakers_of(lines: &[NoteLine], me_name: &str, person: impl Fn(usize) -> String) -> Vec<Speaker> {
    let mut speakers = Vec::new();
    if lines.iter().any(|line| line.speaker == ME_ID) {
        speakers.push(Speaker { id: ME_ID.to_owned(), name: me_name.to_owned(), color: 0, is_me: true });
    }
    let mut others: Vec<&str> = Vec::new();
    for line in lines.iter().filter(|line| line.speaker != ME_ID) {
        if !others.contains(&line.speaker.as_str()) {
            others.push(&line.speaker);
        }
    }
    for (index, id) in others.iter().enumerate() {
        speakers.push(Speaker { id: (*id).to_owned(), name: person(index + 2), color: speakers.len(), is_me: false });
    }
    speakers
}

/// Each speaker's share of the talking, from the length of their lines.
pub fn shares(lines: &[NoteLine]) -> Vec<(String, f64)> {
    let mut time: Vec<(String, f64)> = Vec::new();
    for line in lines {
        let length = (line.end - line.start).max(0.1);
        match time.iter_mut().find(|(speaker, _)| *speaker == line.speaker) {
            Some(entry) => entry.1 += length,
            None => time.push((line.speaker.clone(), length)),
        }
    }
    let total: f64 = time.iter().map(|(_, seconds)| *seconds).sum();
    if total <= 0.0 {
        return Vec::new();
    }
    time.into_iter().map(|(speaker, seconds)| (speaker, seconds / total)).collect()
}

/// The whole transcript: your lines (echo removed) and the others', in time order.
pub fn build(mine: &[TimedWord], others: &[TimedWord], turns: &[Turn]) -> (Vec<Speaker>, Vec<NoteLine>) {
    let my_lines = lines(&mine.iter().map(|word| (ME_ID.to_owned(), word.clone())).collect::<Vec<_>>());
    let their_lines = lines(&assign(others, turns, OTHERS));
    let mut all = removing_echo(&my_lines, &their_lines);
    all.extend(their_lines);
    all.sort_by(|left, right| left.start.partial_cmp(&right.start).unwrap_or(std::cmp::Ordering::Equal));
    let speakers = speakers_of(&all, "You", |index| format!("Person {index}"));
    (speakers, all)
}

/// How long a line lasts, in words.
pub fn duration_label(line: &NoteLine) -> String {
    format!("{:.0} s", (line.end - line.start).max(0.0))
}

/// The line a card shows: how many lines the transcript holds and how long it ran.
pub fn transcript_line(lines: &[NoteLine]) -> String {
    if lines.is_empty() {
        return "Nothing heard".to_owned();
    }
    let end = lines.iter().map(|line| line.end).fold(0.0_f64, f64::max);
    format!("{} lines · {:.0} s", lines.len(), end)
}

/// Summary rows for the card.
pub fn summary(speakers: usize, lines: &[NoteLine]) -> Vec<(&'static str, String)> {
    vec![
        ("speakers", crate::bdots_desk::compact_count(speakers as u64)),
        ("lines", crate::bdots_desk::compact_count(lines.len() as u64)),
        ("echo", format!("{:.0}%", ECHO_SHARE * 100.0)),
        ("pause", format!("{PAUSE_S} s")),
    ]
}

/// The state the card reads.
pub fn state(speakers: &[Speaker], lines: &[NoteLine]) -> Value {
    let shares = shares(lines);
    json!({
        "speakers": speakers.len(),
        "lines": lines.len(),
        "mine": lines.iter().filter(|line| line.speaker == ME_ID).count(),
        "others": lines.iter().filter(|line| line.speaker != ME_ID).count(),
        "shares": shares.iter().map(|(speaker, share)| json!({ "speaker": speaker, "share": (share * 1000.0).round() / 1000.0 })).collect::<Vec<Value>>(),
        "line": transcript_line(lines),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, start: f64, end: f64) -> TimedWord {
        TimedWord { text: text.to_owned(), start, end }
    }

    fn turn(speaker: &str, start: f64, end: f64) -> Turn {
        Turn { speaker: speaker.to_owned(), start, end }
    }

    fn line(speaker: &str, start: f64, end: f64, text: &str) -> NoteLine {
        NoteLine { speaker: speaker.to_owned(), start, end, text: text.to_owned() }
    }

    #[test]
    fn constants() {
        assert_eq!(PAUSE_S, 1.4);
        assert_eq!(MAX_LINE_S, 40.0);
        assert_eq!(ME_ID, "me");
        assert_eq!(OTHERS, "others");
        assert_eq!(NEAREST_S, 2.0);
        assert_eq!(FRAGMENT_LONGEST_S, 3.0);
        assert_eq!(ECHO_SHARE, 0.6);
    }

    #[test]
    fn distance_from_a_turn() {
        let span = turn("a", 2.0, 5.0);
        assert_eq!(distance(3.0, &span), 0.0);
        assert_eq!(distance(2.0, &span), 0.0);
        assert_eq!(distance(5.0, &span), 0.0);
        assert_eq!(distance(1.0, &span), 1.0);
        assert_eq!(distance(6.5, &span), 1.5);
    }

    #[test]
    fn giving_words_to_voices() {
        let turns = vec![turn("alice", 0.0, 2.0), turn("bob", 2.0, 4.0)];
        let words =
            vec![word("hi", 0.5, 1.0), word("there", 2.5, 3.0), word("close", 5.0, 5.5), word("far", 20.0, 20.5)];
        let assigned = assign(&words, &turns, OTHERS);
        assert_eq!(assigned[0].0, "alice");
        assert_eq!(assigned[1].0, "bob");
        // 5.0 is one second past bob's turn: near enough
        assert_eq!(assigned[2].0, "bob");
        // 20 is far from everybody
        assert_eq!(assigned[3].0, OTHERS);
        // no turns at all
        assert!(assign(&words, &[], OTHERS).iter().all(|(speaker, _)| speaker == OTHERS));
    }

    #[test]
    fn grouping_words_into_lines() {
        let words = vec![
            ("me".to_owned(), word("hello", 0.0, 0.5)),
            ("me".to_owned(), word("there", 0.6, 1.0)),
            // a pause longer than PAUSE_S starts a new line for the same speaker
            ("me".to_owned(), word("again", 3.0, 3.4)),
            // a different speaker starts one at once
            ("bob".to_owned(), word("hi", 3.5, 3.8)),
        ];
        let out = lines(&words);
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].text, "hello there");
        assert_eq!((out[0].start, out[0].end), (0.0, 1.0));
        assert_eq!(out[1].text, "again");
        assert_eq!(out[2].speaker, "bob");
        assert!(lines(&[]).is_empty());
    }

    #[test]
    fn a_line_has_a_ceiling() {
        // words 30 s apart still join until the line reaches forty seconds
        let mut words = Vec::new();
        for step in 0..5 {
            let at = step as f64 * 10.0;
            words.push(("me".to_owned(), word("x", at, at + 1.0)));
        }
        let out = lines(&words);
        assert!(out.len() >= 2);
        assert!(out.iter().all(|line| line.end - line.start <= MAX_LINE_S));
    }

    #[test]
    fn removing_the_echo() {
        let mine = vec![line(ME_ID, 10.0, 12.0, "this is my own sentence"), line(ME_ID, 20.0, 21.0, "yes")];
        // the others said the same words at the same moment: echo
        let others =
            vec![line("alice", 10.0, 12.0, "this is my own sentence"), line("alice", 20.0, 21.0, "yes please")];
        let kept = removing_echo(&mine, &others);
        assert!(kept.is_empty());
        // a different sentence of mine stays
        let mine = vec![line(ME_ID, 30.0, 32.0, "a completely different thought")];
        assert_eq!(removing_echo(&mine, &others).len(), 1);
        // nothing the others said: everything stays
        assert_eq!(removing_echo(&mine, &[]).len(), 1);
    }

    #[test]
    fn a_lone_word_is_echo_only_when_they_said_it() {
        let mine = vec![line(ME_ID, 5.0, 5.4, "okay")];
        let same = vec![line("alice", 5.0, 5.6, "okay")];
        assert!(removing_echo(&mine, &same).is_empty());
        let different = vec![line("alice", 5.0, 5.6, "sure thing")];
        assert_eq!(removing_echo(&mine, &different).len(), 1);
        // a word nobody said at that moment
        let elsewhere = vec![line("alice", 40.0, 41.0, "okay")];
        assert_eq!(removing_echo(&mine, &elsewhere).len(), 1);
    }

    #[test]
    fn finding_the_real_voices() {
        // one voice spoke three seconds in a row: real
        let turns = vec![turn("alice", 0.0, 3.5), turn("frag", 3.6, 3.8)];
        assert_eq!(solid_speakers(&turns), ["alice"]);
        // one long-enough total also counts
        let turns = vec![turn("alice", 0.0, 3.5), turn("bob", 4.0, 25.0)];
        assert_eq!(solid_speakers(&turns), ["alice", "bob"]);
        // a single voice needs no test
        assert_eq!(solid_speakers(&[turn("solo", 0.0, 0.5)]), ["solo"]);
        assert!(solid_speakers(&[]).is_empty());
    }

    #[test]
    fn fragments_go_to_the_nearest_real_voice() {
        let turns = vec![turn("alice", 0.0, 4.0), turn("frag", 4.2, 4.4), turn("bob", 10.0, 15.0)];
        let merged = merging_fragments(&turns);
        assert_eq!(merged[0].speaker, "alice");
        // the fragment sits right after alice
        assert_eq!(merged[1].speaker, "alice");
        assert_eq!(merged[2].speaker, "bob");
        // a stretch where every voice is real is left alone
        let all_real = vec![turn("alice", 0.0, 4.0), turn("bob", 10.0, 15.0)];
        assert_eq!(merging_fragments(&all_real), all_real);
    }

    #[test]
    fn naming_the_speakers_in_order() {
        let lines = vec![
            line(ME_ID, 0.0, 1.0, "hello"),
            line("a", 1.5, 2.0, "hi"),
            line(ME_ID, 2.5, 3.0, "how are you"),
            line("b", 3.5, 4.0, "fine"),
        ];
        let speakers = speakers_of(&lines, "Edwin", |index| format!("Person {index}"));
        assert_eq!(speakers.len(), 3);
        assert_eq!(speakers[0].id, ME_ID);
        assert_eq!(speakers[0].name, "Edwin");
        assert!(speakers[0].is_me);
        assert_eq!(speakers[1].name, "Person 2");
        assert_eq!(speakers[2].name, "Person 3");
        // you did not speak: only the others
        let theirs = vec![line("a", 0.0, 1.0, "hi")];
        let speakers = speakers_of(&theirs, "Edwin", |index| format!("Person {index}"));
        assert_eq!(speakers.len(), 1);
        assert!(!speakers[0].is_me);
    }

    #[test]
    fn who_talked_the_most() {
        let lines = vec![line(ME_ID, 0.0, 4.0, "a"), line("a", 4.0, 6.0, "b"), line(ME_ID, 6.0, 8.0, "c")];
        let shares = shares(&lines);
        assert_eq!(shares.len(), 2);
        // me: 6 seconds, alice: 2, so three quarters and one quarter
        let me = shares.iter().find(|(speaker, _)| speaker == ME_ID).unwrap().1;
        assert!((me - 0.75).abs() < 1e-9);
        assert!(shares(&[]).is_empty());
    }

    #[test]
    fn the_whole_transcript() {
        let mine = vec![word("hello", 0.0, 0.4), word("team", 0.5, 0.9)];
        let others = vec![word("hello", 0.0, 0.4), word("team", 0.5, 0.9), word("thanks", 2.0, 2.4)];
        let turns = vec![turn("a", 0.0, 3.0)];
        let (speakers, lines) = build(&mine, &others, &turns);
        // the shared opening words were the echo, so only "thanks" is theirs
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "thanks");
        assert_eq!(lines[0].speaker, "a");
        assert_eq!(speakers.len(), 1);
        assert_eq!(speakers[0].name, "Person 2");
        // with nothing said
        let (speakers, lines) = build(&[], &[], &[]);
        assert!(lines.is_empty());
        assert!(speakers.is_empty());
    }

    #[test]
    fn words_and_state() {
        let one = line("me", 0.0, 3.0, "hello there");
        assert_eq!(duration_label(&one), "3 s");
        assert_eq!(transcript_line(&[one.clone()]), "1 lines · 3 s");
        assert_eq!(transcript_line(&[]), "Nothing heard");
        let speakers = speakers_of(&[one.clone()], "You", |index| format!("Person {index}"));
        let state = state(&speakers, &[one]);
        assert_eq!(state["speakers"], 1);
        assert_eq!(state["lines"], 1);
        assert_eq!(state["mine"], 1);
        assert_eq!(state["others"], 0);
        assert_eq!(summary(1, &[line("me", 0.0, 1.0, "x")]).len(), 4);
        assert_eq!(summary(1, &[])[2].1, "60%");
    }
}
