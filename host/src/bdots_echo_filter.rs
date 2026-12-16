#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/NoteEcho.swift`: without headphones the
//! others' voices come out of the speakers and back into the microphone, and the transcriber writes
//! them as yours. The Mac's own sound is the reference: where the microphone holds no more energy
//! than the echo of that sound explains, what it heard is the others.
//!
//! Plain arithmetic on 16 kHz levels; nothing here opens a device. Only `botInsights` uses this.

use serde_json::{Value, json};

/// Levels are measured on 20 ms frames.
pub const FRAME_S: f64 = 0.02;

/// The sample rate the levels are measured at.
pub const SAMPLE_RATE: f64 = 16_000.0;

/// How much louder than the echo the microphone must be for a word to be yours (≈ 10 dB).
pub const MARGIN: f64 = 3.0;

/// The microphone lags behind what the Mac plays: searched from −100 ms to +500 ms, in frames.
pub const LAG_MIN: i32 = -5;
pub const LAG_MAX: i32 = 25;

/// How far around a word's edges a frame still counts (seconds).
pub const EDGE_PAD_S: f64 = 0.04;

/// The share of a word's active frames that must be echo for the word to count as the others'.
pub const ECHO_SHARE: f64 = 0.6;

/// A gap small enough to let a lone word go with its neighbours (seconds).
pub const NEIGHBOUR_GAP_S: f64 = 0.6;

/// The most a silent system must read before it counts as playing (a floor under the noise).
pub const SILENCE_FLOOR: f64 = 0.004;

/// How many active frames there must be to tell the echo from the voice at all.
pub const ACTIVE_MIN: usize = 50;

/// One word as the transcriber timed it.
#[derive(Clone, Debug, PartialEq)]
pub struct TimedWord {
    pub text: String,
    pub start: f64,
    pub end: f64,
}

/// How the Mac's sound reaches the microphone through the speakers.
#[derive(Clone, Debug, PartialEq)]
pub struct Analysis {
    /// The frames the microphone lags behind the Mac's sound.
    pub lag: i32,
    /// The microphone's level for one unit of the Mac's sound (≈ 0 with headphones).
    pub gain: f64,
    /// Below this, the Mac plays nothing.
    pub sys_active: f64,
    /// The microphone's level in silence.
    pub mic_floor: f64,
}

/// The RMS level of each 20 ms frame.
pub fn levels(samples: &[f64], sample_rate: f64) -> Vec<f64> {
    let size = (sample_rate * FRAME_S) as usize;
    if size == 0 || samples.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<f64> = Vec::with_capacity(samples.len() / size + 1);
    let mut index = 0;
    while index < samples.len() {
        let end = (index + size).min(samples.len());
        let sum: f64 = samples[index..end].iter().map(|sample| sample * sample).sum();
        out.push((sum / (end - index) as f64).sqrt());
        index = end;
    }
    out
}

/// A percentile of the values, rounding down to the nearest one.
pub fn percentile(values: &[f64], p: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let index = ((sorted.len() - 1) as f64 * p).max(0.0).min((sorted.len() - 1) as f64) as usize;
    sorted[index]
}

/// The Pearson correlation of two equal-length series (0 when either has no spread).
pub fn pearson(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len().min(ys.len());
    if n == 0 {
        return 0.0;
    }
    let mean_x: f64 = xs[..n].iter().sum::<f64>() / n as f64;
    let mean_y: f64 = ys[..n].iter().sum::<f64>() / n as f64;
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    let mut syy = 0.0;
    for index in 0..n {
        let dx = xs[index] - mean_x;
        let dy = ys[index] - mean_y;
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    if sxx <= 0.0 || syy <= 0.0 {
        return 0.0;
    }
    sxy / (sxx * syy).sqrt()
}

/// The level below which the Mac counts as playing nothing.
pub fn active_threshold(sys: &[f64]) -> f64 {
    (percentile(sys, 0.1) * 4.0).max(SILENCE_FLOOR)
}

/// How the Mac's sound reaches the microphone: the delay and the strength of its echo. `None` when
/// the Mac played too little sound to tell.
pub fn analyze(mic: &[f64], sys: &[f64]) -> Option<Analysis> {
    if mic.is_empty() || sys.is_empty() {
        return None;
    }
    let sys_active = active_threshold(sys);
    let active: Vec<usize> = (0..sys.len()).filter(|at| sys[*at] > sys_active).collect();
    if active.len() < ACTIVE_MIN {
        return None;
    }
    let mic_floor = percentile(mic, 0.1);
    // the delay: where the microphone's levels follow the Mac's best
    let mut best = (0_i32, f64::NEG_INFINITY);
    for lag in LAG_MIN..=LAG_MAX {
        let mut xs: Vec<f64> = Vec::new();
        let mut ys: Vec<f64> = Vec::new();
        for t in &active {
            let shifted = *t as i32 + lag;
            if shifted >= 0 && (shifted as usize) < mic.len() {
                xs.push(sys[*t]);
                ys.push(mic[shifted as usize]);
            }
        }
        if xs.len() < ACTIVE_MIN {
            continue;
        }
        let corr = pearson(&xs, &ys);
        if corr > best.1 {
            best = (lag, corr);
        }
    }
    // the echo's strength: while only the others speak, the microphone is the Mac's sound times this
    let mut ratios: Vec<f64> = Vec::new();
    for t in &active {
        let shifted = *t as i32 + best.0;
        if shifted >= 0 && (shifted as usize) < mic.len() && sys[*t] > 0.0 {
            ratios.push(mic[shifted as usize] / sys[*t]);
        }
    }
    if ratios.len() < ACTIVE_MIN {
        return None;
    }
    Some(Analysis { lag: best.0, gain: percentile(&ratios, 0.35), sys_active, mic_floor })
}

/// For one frame of the microphone: `None` when the Mac plays nothing then, else whether the
/// microphone holds no more than the echo of what it played.
pub fn is_echo(frame: i32, analysis: &Analysis, mic: &[f64], sys: &[f64]) -> Option<bool> {
    let t = frame - analysis.lag;
    if frame < 0
        || frame as usize >= mic.len()
        || t < 0
        || t as usize >= sys.len()
        || sys[t as usize] <= analysis.sys_active
    {
        return None;
    }
    Some(mic[frame as usize] <= MARGIN * analysis.gain * sys[t as usize] + 2.0 * analysis.mic_floor)
}

/// Which of the microphone's words are the echo of the others.
pub fn echo_words(words: &[TimedWord], analysis: &Analysis, mic: &[f64], sys: &[f64]) -> Vec<bool> {
    let mut flags: Vec<bool> = words
        .iter()
        .map(|word| {
            let first = (((word.start - EDGE_PAD_S) / FRAME_S).floor() as i32).max(0);
            let last = (((word.end + EDGE_PAD_S) / FRAME_S).ceil() as i32).max(first);
            let mut active = 0;
            let mut echo = 0;
            for frame in first..=last {
                let Some(is_echo) = is_echo(frame, analysis, mic, sys) else {
                    continue;
                };
                active += 1;
                if is_echo {
                    echo += 1;
                }
            }
            let frames = last - first + 1;
            active * 2 >= frames && echo as f64 >= active as f64 * ECHO_SHARE
        })
        .collect();
    // a lone word in the middle of the other kind, close to both neighbours, goes with them
    let original = flags.clone();
    if words.len() >= 3 {
        for index in 1..(words.len() - 1) {
            if original[index - 1] != original[index + 1] || original[index] == original[index - 1] {
                continue;
            }
            let gap_before = words[index].start - words[index - 1].end;
            let gap_after = words[index + 1].start - words[index].end;
            if gap_before < NEIGHBOUR_GAP_S && gap_after < NEIGHBOUR_GAP_S {
                flags[index] = original[index - 1];
            }
        }
    }
    flags
}

/// The microphone's words without the echo, from both recordings' levels.
pub fn removing(words: &[TimedWord], mic_levels: &[f64], sys_levels: &[f64]) -> (Vec<TimedWord>, usize) {
    let Some(analysis) = analyze(mic_levels, sys_levels) else {
        return (words.to_vec(), 0);
    };
    let flags = echo_words(words, &analysis, mic_levels, sys_levels);
    let kept: Vec<TimedWord> =
        words.iter().zip(&flags).filter(|(_, echo)| !**echo).map(|(word, _)| word.clone()).collect();
    let removed = words.len() - kept.len();
    (kept, removed)
}

/// The same, from the raw samples: their 20 ms levels are taken first.
pub fn removing_samples(words: &[TimedWord], mic_samples: &[f64], sys_samples: &[f64]) -> (Vec<TimedWord>, usize) {
    removing(words, &levels(mic_samples, SAMPLE_RATE), &levels(sys_samples, SAMPLE_RATE))
}

/// The line a card shows: how much of what was heard came from the speakers.
pub fn echo_line(kept: usize, removed: usize) -> String {
    if removed == 0 {
        return format!("{kept} words, none was the speakers");
    }
    format!("{kept} kept, {removed} of the speakers")
}

/// Summary rows for the card.
pub fn summary(kept: usize, removed: usize, gain: f64) -> Vec<(&'static str, String)> {
    vec![
        ("kept", crate::bdots_desk::compact_count(kept as u64)),
        ("removed", crate::bdots_desk::compact_count(removed as u64)),
        ("echo", format!("x{gain:.2}")),
        ("margin", format!("x{MARGIN:.0}")),
    ]
}

/// The state the card reads, from an analysis.
pub fn state(analysis: Option<&Analysis>, kept: usize, removed: usize) -> Value {
    json!({
        "lag": analysis.map(|found| found.lag),
        "gain": analysis.map(|found| found.gain),
        "floor": analysis.map(|found| found.mic_floor),
        "active": analysis.map(|found| found.sys_active),
        "kept": kept,
        "removed": removed,
        "line": echo_line(kept, removed),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, start: f64, end: f64) -> TimedWord {
        TimedWord { text: text.to_owned(), start, end }
    }

    /// A system signal that plays nothing for `quiet` frames, then a steady tone.
    fn system(quiet: usize, loud: usize, level: f64) -> Vec<f64> {
        let mut out = vec![0.0; quiet];
        out.extend(std::iter::repeat(level).take(loud));
        out
    }

    #[test]
    fn constants() {
        assert_eq!(FRAME_S, 0.02);
        assert_eq!(SAMPLE_RATE, 16_000.0);
        assert_eq!(MARGIN, 3.0);
        assert_eq!((LAG_MIN, LAG_MAX), (-5, 25));
        assert_eq!(EDGE_PAD_S, 0.04);
        assert_eq!(ACTIVE_MIN, 50);
    }

    #[test]
    fn levels_per_frame() {
        // 320 samples is one frame at 16 kHz: a constant 0.5 reads 0.5
        let samples = vec![0.5_f64; 640];
        let levels = levels(&samples, SAMPLE_RATE);
        assert_eq!(levels.len(), 2);
        assert!((levels[0] - 0.5).abs() < 1e-9);
        // a partial last frame still counts, averaged over what it holds
        let partial = levels(&vec![1.0_f64; 400], SAMPLE_RATE);
        assert_eq!(partial.len(), 2);
        assert!((partial[1] - 1.0).abs() < 1e-9);
        assert!(levels(&[], SAMPLE_RATE).is_empty());
        assert!(levels(&[1.0], 0.0).is_empty());
    }

    #[test]
    fn percentiles() {
        let values = vec![4.0, 1.0, 3.0, 2.0];
        assert_eq!(percentile(&values, 0.0), 1.0);
        assert_eq!(percentile(&values, 1.0), 4.0);
        assert_eq!(percentile(&values, 0.5), 2.0);
        assert_eq!(percentile(&values, 0.99), 4.0);
        assert_eq!(percentile(&[], 0.5), 0.0);
    }

    #[test]
    fn correlations() {
        assert!((pearson(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]) - 1.0).abs() < 1e-9);
        assert!((pearson(&[1.0, 2.0, 3.0], &[3.0, 2.0, 1.0]) + 1.0).abs() < 1e-9);
        assert_eq!(pearson(&[1.0, 1.0], &[1.0, 1.0]), 0.0);
        assert_eq!(pearson(&[], &[]), 0.0);
    }

    #[test]
    fn the_active_threshold() {
        // a quiet signal still has a floor under it
        assert_eq!(active_threshold(&vec![0.0; 100]), SILENCE_FLOOR);
        // a loud one is four times its tenth percentile
        assert!((active_threshold(&vec![0.5; 100]) - 2.0).abs() < 1e-9);
    }

    #[test]
    fn hearing_the_echo() {
        // the system plays 60 frames of a tone; the microphone hears it 2 frames later, a tenth as loud
        let sys = system(10, 60, 1.0);
        let mut mic = vec![0.01; 10];
        mic.extend(std::iter::repeat(0.1).take(62));
        let analysis = analyze(&mic, &sys).unwrap();
        assert_eq!(analysis.lag, 2);
        assert!((analysis.gain - 0.1).abs() < 1e-9);
        // with headphones there is nothing to find: the microphone never follows the Mac
        let flat = vec![0.1; 72];
        let headphones = analyze(&flat, &sys).unwrap();
        assert!(headphones.gain > 0.09);
        // too little sound to tell at all
        assert!(analyze(&vec![0.1; 10], &vec![0.0; 10]).is_none());
        assert!(analyze(&[], &sys).is_none());
        assert!(analyze(&mic, &[]).is_none());
    }

    #[test]
    fn telling_an_echo_frame() {
        let analysis = Analysis { lag: 2, gain: 0.1, sys_active: 0.004, mic_floor: 0.01 };
        let sys = vec![1.0; 10];
        // quiet in the microphone where the Mac was loud: the speakers
        let quiet = vec![0.01, 0.01, 0.05, 0.01, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0];
        assert_eq!(is_echo(2, &analysis, &quiet, &sys), Some(true));
        // louder than the echo explains: the person themselves
        let loud = vec![0.01, 0.01, 1.0, 0.01, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0];
        assert_eq!(is_echo(2, &analysis, &loud, &sys), Some(false));
        // the Mac plays nothing then
        let silent_sys = vec![0.0; 10];
        assert_eq!(is_echo(2, &analysis, &quiet, &silent_sys), None);
        // out of range
        assert_eq!(is_echo(-1, &analysis, &quiet, &sys), None);
        assert_eq!(is_echo(50, &analysis, &quiet, &sys), None);
    }

    #[test]
    fn words_of_the_speakers() {
        // 120 frames of system tone, and a microphone that only holds its echo
        let sys = vec![1.0; 120];
        let mic = vec![0.1; 120];
        let analysis = Analysis { lag: 0, gain: 0.1, sys_active: 0.004, mic_floor: 0.01 };
        let words = vec![word("hello", 0.2, 0.6), word("there", 1.0, 1.4)];
        let flags = echo_words(&words, &analysis, &mic, &sys);
        assert_eq!(flags, vec![true, true]);
        // a loud word in the middle is the person's
        let mut louder = mic.clone();
        for frame in 50..70 {
            louder[frame] = 1.0;
        }
        let words = vec![word("hello", 0.2, 0.6), word("mine", 1.0, 1.4), word("there", 1.8, 2.2)];
        let flags = echo_words(&words, &analysis, &louder, &sys);
        assert!(!flags[1], "the loud word must be kept");
    }

    #[test]
    fn a_lone_word_goes_with_its_neighbours() {
        let sys = vec![1.0; 400];
        let mic = vec![0.1; 400];
        let analysis = Analysis { lag: 0, gain: 0.1, sys_active: 0.004, mic_floor: 0.01 };
        // three echo words in a row: nothing to smooth
        let words = vec![word("a", 0.2, 0.4), word("b", 0.5, 0.7), word("c", 0.8, 1.0)];
        assert!(echo_words(&words, &analysis, &mic, &sys).iter().all(|echo| *echo));
        // one loud word alone between two echo words, close to both: it goes with them
        let mut louder = mic.clone();
        for frame in 25..35 {
            louder[frame] = 1.0;
        }
        let flags = echo_words(&words, &analysis, &louder, &sys);
        // the loud one was b; with gaps under 0.6 s it turns into its neighbours' answer
        assert_eq!(flags[1], flags[0]);
        // but a lone word far from its neighbours stays as it was
        let spaced = vec![word("a", 0.2, 0.4), word("b", 3.0, 3.2), word("c", 6.0, 6.2)];
        let mut only_middle = mic.clone();
        for frame in 150..160 {
            only_middle[frame] = 1.0;
        }
        let flags = echo_words(&spaced, &analysis, &only_middle, &sys);
        assert_ne!(flags[1], flags[0]);
    }

    #[test]
    fn removing_the_echo() {
        let sys = vec![1.0; 120];
        let mic = vec![0.1; 120];
        let words = vec![word("hello", 0.2, 0.6), word("there", 1.0, 1.4)];
        let (kept, removed) = removing(&words, &mic, &sys);
        assert_eq!(removed, 2);
        assert!(kept.is_empty());
        // with no system sound at all, nothing is removed
        let (kept, removed) = removing(&words, &mic, &vec![0.0; 120]);
        assert_eq!(removed, 0);
        assert_eq!(kept.len(), 2);
        // and from raw samples it comes to the same
        let samples: Vec<f64> = std::iter::repeat(0.1).take(120 * 320).collect();
        let quiet: Vec<f64> = std::iter::repeat(0.0).take(120 * 320).collect();
        assert_eq!(removing_samples(&words, &samples, &quiet).1, 0);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(echo_line(3, 0), "3 words, none was the speakers");
        assert_eq!(echo_line(3, 2), "3 kept, 2 of the speakers");
        let analysis = Analysis { lag: 2, gain: 0.1, sys_active: 0.004, mic_floor: 0.01 };
        let state = state(Some(&analysis), 3, 2);
        assert_eq!(state["lag"], 2);
        assert_eq!(state["kept"], 3);
        assert_eq!(state["removed"], 2);
        assert!(state(None, 0, 0)["lag"].is_null());
        assert_eq!(summary(3, 2, 0.1).len(), 4);
        assert_eq!(summary(3, 2, 0.1)[2].1, "x0.10");
    }
}
