#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowKeyLogic.swift`: the key logic of a
//! push-to-talk dictation, the custom shortcut held like one key, what a shortcut may be, and the
//! frequency bands the pill's dots show.
//!
//! Everything is a state machine over the clock a caller passes in; nothing here reads the time or
//! the keyboard. Only `botInsights` uses this.

use serde_json::{Value, json};

/// A press shorter than this is a tap (seconds).
pub const HOLD_S: f64 = 0.30;

/// The second tap of a double tap comes within this (seconds).
pub const DOUBLE_TAP_S: f64 = 0.40;

/// The most keys a custom shortcut may hold.
pub const CHORD_MAX: usize = 6;

/// The modifiers on the left (Ctrl, Shift, Alt, Cmd) and fn.
pub const LEFT_MODIFIERS: [u16; 4] = [55, 56, 58, 59];

/// The same on the right.
pub const RIGHT_MODIFIERS: [u16; 4] = [54, 60, 61, 62];

/// The fn key.
pub const FN_KEY: u16 = 63;

/// The two shift keys (a shift alone only makes a capital).
pub const SHIFTS: [u16; 2] = [56, 60];

/// The keys that never type: alone, they make a fine shortcut (F1–F20 and friends).
pub const SILENT_KEYS: [u16; 25] = [
    122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80, 90, 114, 115, 119, 116, 121,
];

/// The keys a shortcut may not be: Esc cancels, Space and Delete act, Caps Lock stays on.
pub const FORBIDDEN: [u16; 4] = [53, 57, 36, 76];

/// The frequency bands the pill's dots show: how many, and the span they cover.
pub const BANDS: (usize, f64, f64) = (9, 90.0, 7_000.0);

/// The quietest and loudest a dot reads, in dB.
pub const LEVEL_DB: (f64, f64) = (-78.0, -30.0);

/// What the key does next.
pub const ACTIONS: [&str; 6] = ["none", "start", "lock", "finish", "cancel", "restart"];

/// Where the key's state machine stands.
pub const PHASES: [&str; 4] = ["idle", "holding", "tapWait", "locked"];

/// Where the dictation key stands after a press or a release.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyState {
    pub phase: &'static str,
    /// When the hold began (holding only).
    pub since: f64,
    /// When the second tap stops counting (tapWait only).
    pub until: f64,
    /// One short press is enough (a Flow setting).
    pub one_tap: bool,
}

impl KeyState {
    /// Before the key was touched.
    pub fn idle() -> Self {
        KeyState { phase: "idle", since: 0.0, until: 0.0, one_tap: false }
    }

    /// Whether a dictation is under way.
    pub fn is_active(&self) -> bool {
        self.phase != "idle"
    }
}

/// A key pressed: opens the microphone, waits for a second tap, restarts a stale wait, or finishes.
pub fn key_down(state: &KeyState, at: f64) -> (KeyState, &'static str) {
    let mut next = state.clone();
    match state.phase {
        "idle" => {
            next.phase = "holding";
            next.since = at;
            (next, "start")
        }
        // key repeat
        "holding" => (next, "none"),
        "tapWait" => {
            if at <= state.until {
                next.phase = "locked";
                (next, "lock")
            } else {
                // the wait ran out unnoticed: start afresh
                next.phase = "holding";
                next.since = at;
                (next, "restart")
            }
        }
        _ => {
            // locked: the next tap ends the hands-free dictation
            next.phase = "idle";
            (next, "finish")
        }
    }
}

/// A key released: a long enough hold finishes, a short one waits for the second tap (or locks when
/// one tap is enough).
pub fn key_up(state: &KeyState, at: f64) -> (KeyState, &'static str) {
    if state.phase != "holding" {
        return (state.clone(), "none");
    }
    let mut next = state.clone();
    if at - state.since >= HOLD_S {
        next.phase = "idle";
        return (next, "finish");
    }
    if state.one_tap {
        next.phase = "locked";
        return (next, "lock");
    }
    next.phase = "tapWait";
    next.until = at + DOUBLE_TAP_S;
    (next, "none")
}

/// Another key while this one is held, or between the two taps: it was a shortcut, not dictation.
pub fn other_key(state: &KeyState) -> (KeyState, &'static str) {
    match state.phase {
        "holding" | "tapWait" => {
            let mut next = state.clone();
            next.phase = "idle";
            (next, "cancel")
        }
        _ => (state.clone(), "none"),
    }
}

/// Esc cancels a dictation that is under way.
pub fn escape(state: &KeyState) -> (KeyState, &'static str) {
    if state.phase == "idle" {
        return (state.clone(), "none");
    }
    let mut next = state.clone();
    next.phase = "idle";
    (next, "cancel")
}

/// The double-tap window may have run out: a tap that got no second one is dropped.
pub fn tick(state: &KeyState, at: f64) -> (KeyState, &'static str) {
    if state.phase != "tapWait" || at <= state.until {
        return (state.clone(), "none");
    }
    let mut next = state.clone();
    next.phase = "idle";
    (next, "cancel")
}

/// Hands-free straight away (the pill's microphone button).
pub fn lock(state: &KeyState) -> KeyState {
    let mut next = state.clone();
    next.phase = "locked";
    next
}

/// The listen ended on its own.
pub fn reset(state: &KeyState) -> KeyState {
    KeyState { one_tap: state.one_tap, ..KeyState::idle() }
}

/// A custom shortcut held like one key: it goes down once all its keys are held and no other, and up
/// as soon as one of them is released.
#[derive(Clone, Debug, PartialEq)]
pub struct Chord {
    pub keys: Vec<u16>,
    pub held: Vec<u16>,
    pub is_down: bool,
}

impl Chord {
    /// A shortcut of these keys.
    pub fn new(keys: &[u16]) -> Self {
        Chord { keys: keys.to_vec(), held: Vec::new(), is_down: false }
    }

    /// A key pressed: down when the whole shortcut is held.
    pub fn press(&mut self, code: u16) -> &'static str {
        if !self.held.contains(&code) {
            self.held.push(code);
        }
        if self.is_down || self.keys.is_empty() || !same_set(&self.held, &self.keys) {
            return "none";
        }
        self.is_down = true;
        "down"
    }

    /// A key released: up when it was one of the shortcut's.
    pub fn release(&mut self, code: u16) -> &'static str {
        let Some(at) = self.held.iter().position(|held| *held == code) else {
            return "none";
        };
        self.held.remove(at);
        if !self.is_down || !self.keys.contains(&code) {
            return "none";
        }
        self.is_down = false;
        "up"
    }

    /// Keys that are no longer down although their release never came (a password field hides them):
    /// forgotten, and the shortcut goes up if one of them was in it.
    pub fn forget(&mut self, gone: &[u16]) -> &'static str {
        let lost: Vec<u16> = self.held.iter().copied().filter(|held| gone.contains(held)).collect();
        if lost.is_empty() {
            return "none";
        }
        self.held.retain(|held| !lost.contains(held));
        if !self.is_down || !lost.iter().any(|code| self.keys.contains(code)) {
            return "none";
        }
        self.is_down = false;
        "up"
    }

    /// Whether the press of this key belongs to the shortcut and must not reach the app in front.
    pub fn swallows(&self, code: u16) -> bool {
        if !self.keys.contains(&code) {
            return false;
        }
        if self.is_down {
            return true;
        }
        let mut next = self.held.clone();
        if !next.contains(&code) {
            next.push(code);
        }
        if next.iter().any(|held| !self.keys.contains(held)) {
            return false;
        }
        if same_set(&next, &self.keys) {
            return true;
        }
        // plain typing always goes through
        self.held.iter().any(|held| is_real_modifier(*held))
    }

    /// Forgets everything (the app lost focus).
    pub fn reset(&mut self) {
        self.held.clear();
        self.is_down = false;
    }
}

/// Whether two key sets are the same, whatever their order or repeats.
fn same_set(left: &[u16], right: &[u16]) -> bool {
    let mut left: Vec<u16> = left.to_vec();
    let mut right: Vec<u16> = right.to_vec();
    left.sort_unstable();
    left.dedup();
    right.sort_unstable();
    right.dedup();
    left == right
}

/// Whether a key is a modifier.
pub fn is_modifier(code: u16) -> bool {
    LEFT_MODIFIERS.contains(&code) || RIGHT_MODIFIERS.contains(&code) || code == FN_KEY
}

/// Whether a key keeps a key from typing (a shift only makes it a capital).
pub fn is_real_modifier(code: u16) -> bool {
    is_modifier(code) && !SHIFTS.contains(&code)
}

/// Why a shortcut isn't allowed, or nothing when it is.
pub fn shortcut_problem(keys: &[u16]) -> Option<&'static str> {
    let taken = chord_keys(keys);
    if taken.len() > CHORD_MAX {
        return Some("tooMany");
    }
    if taken.iter().any(|key| FORBIDDEN.contains(key)) {
        return Some("forbiddenKey");
    }
    let typing = taken.iter().filter(|key| !is_modifier(**key) && !SILENT_KEYS.contains(key)).count();
    if typing > 0 && !taken.iter().any(|key| is_real_modifier(*key)) {
        return Some("needsModifier");
    }
    if taken.len() == 1 && taken.iter().any(|key| LEFT_MODIFIERS.contains(key)) {
        return Some("tooCommon");
    }
    None
}

/// The keys of a shortcut, each once, in the order given.
fn chord_keys(keys: &[u16]) -> Vec<u16> {
    let mut out: Vec<u16> = Vec::new();
    for key in keys {
        if !out.contains(key) {
            out.push(*key);
        }
    }
    out
}

/// The device-dependent bit of a modifier key in an event's flags (none for a key that has none).
pub fn modifier_bit(code: u16) -> Option<u64> {
    Some(match code {
        59 => 0x0000_0001, // left control
        56 => 0x0000_0002, // left shift
        60 => 0x0000_0004, // right shift
        55 => 0x0000_0008, // left command
        54 => 0x0000_0010, // right command
        58 => 0x0000_0020, // left option
        61 => 0x0000_0040, // right option
        62 => 0x0000_2000, // right control
        63 => 0x0080_0000, // fn
        _ => return None,
    })
}

/// The `count + 1` band edges in Hz, spaced evenly on a log scale.
fn band_edges(count: usize, low: f64, high: f64) -> Vec<f64> {
    if count == 0 || low <= 0.0 || high <= 0.0 {
        return Vec::new();
    }
    (0..=count).map(|index| low * (high / low).powf(index as f64 / count as f64)).collect()
}

/// The FFT bins `[from, to)` of each band, for `fft_size` samples at `sample_rate`. Each band gets at
/// least one bin, and no two bands share one.
pub fn bin_ranges(fft_size: usize, sample_rate: f64, count: usize) -> Vec<(usize, usize)> {
    if fft_size == 0 || sample_rate <= 0.0 {
        return Vec::new();
    }
    let bin_hz = sample_rate / fft_size as f64;
    let max_bin = fft_size / 2;
    let edges = band_edges(count, BANDS.1, BANDS.2);
    let mut out: Vec<(usize, usize)> = Vec::with_capacity(count);
    let mut last = 1;
    for index in 0..count {
        let from = last.max((edges[index] / bin_hz).floor().max(0.0) as usize);
        let to = max_bin.min(from.saturating_add(1).max((edges[index + 1] / bin_hz).ceil() as usize));
        out.push((from, to));
        last = to;
    }
    out
}

/// A band's power in dB as 0–1 for the dot's height: silence stays low, a normal voice fills it.
pub fn band_level(db: f64, floor: f64, ceiling: f64) -> f64 {
    if !db.is_finite() || ceiling <= floor {
        return 0.0;
    }
    ((db - floor) / (ceiling - floor)).clamp(0.0, 1.0)
}

/// The line a card shows: what the key is doing and what a shortcut may be.
pub fn key_line(state: &KeyState) -> String {
    match state.phase {
        "holding" => "Listening while held".to_owned(),
        "tapWait" => "Tap again for hands-free".to_owned(),
        "locked" => "Hands-free: tap to finish".to_owned(),
        _ => "Ready".to_owned(),
    }
}

/// The state as the card reads it.
pub fn state(state: &KeyState) -> Value {
    json!({
        "phase": state.phase,
        "active": state.is_active(),
        "oneTap": state.one_tap,
        "holdingFor": if state.phase == "holding" { Value::from(state.since) } else { Value::Null },
        "until": if state.phase == "tapWait" { Value::from(state.until) } else { Value::Null },
        "line": key_line(state),
    })
}

/// Summary rows for the card.
pub fn summary(chords: usize, bands: usize, active: bool) -> Vec<(&'static str, String)> {
    vec![
        ("hold", format!("{HOLD_S:.2} s")),
        ("doubleTap", format!("{DOUBLE_TAP_S:.2} s")),
        ("chords", crate::bdots_desk::compact_count(chords as u64)),
        ("bands", if active { format!("{bands} on") } else { format!("{bands} off") }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(HOLD_S, 0.30);
        assert_eq!(DOUBLE_TAP_S, 0.40);
        assert_eq!(CHORD_MAX, 6);
        assert_eq!(LEFT_MODIFIERS.len(), 4);
        assert_eq!(RIGHT_MODIFIERS.len(), 4);
        assert_eq!(SILENT_KEYS.len(), 25);
        assert_eq!(FORBIDDEN.len(), 4);
        assert_eq!(BANDS.0, 9);
        assert_eq!(ACTIONS.len(), 6);
        assert_eq!(PHASES.len(), 4);
    }

    #[test]
    fn holding_the_key() {
        let idle = KeyState::idle();
        let (holding, action) = key_down(&idle, 0.0);
        assert_eq!(action, "start");
        assert_eq!(holding.phase, "holding");
        assert!(holding.is_active());
        // key repeat does nothing
        assert_eq!(key_down(&holding, 1.0).1, "none");
        // held long enough: it finishes on release
        let (done, action) = key_up(&holding, HOLD_S);
        assert_eq!(action, "finish");
        assert_eq!(done.phase, "idle");
        // released too soon: it waits for a second tap
        let (waiting, action) = key_up(&holding, 0.1);
        assert_eq!(action, "none");
        assert_eq!(waiting.phase, "tapWait");
        assert!((waiting.until - (0.1 + DOUBLE_TAP_S)).abs() < 1e-9);
    }

    #[test]
    fn two_quick_taps() {
        let (holding, _) = key_down(&KeyState::idle(), 0.0);
        let (waiting, _) = key_up(&holding, 0.1);
        let (locked, action) = key_down(&waiting, 0.3);
        assert_eq!(action, "lock");
        assert_eq!(locked.phase, "locked");
        // the next tap finishes
        let (done, action) = key_down(&locked, 5.0);
        assert_eq!(action, "finish");
        assert_eq!(done.phase, "idle");
    }

    #[test]
    fn one_tap_locks_immediately() {
        let mut idle = KeyState::idle();
        idle.one_tap = true;
        let (holding, _) = key_down(&idle, 0.0);
        let (locked, action) = key_up(&holding, 0.1);
        assert_eq!(action, "lock");
        assert_eq!(locked.phase, "locked");
        // a long hold still finishes, even with one tap
        let (holding, _) = key_down(&idle, 10.0);
        assert_eq!(key_up(&holding, 10.0 + HOLD_S).1, "finish");
    }

    #[test]
    fn a_stale_wait_restarts() {
        let (holding, _) = key_down(&KeyState::idle(), 0.0);
        let (waiting, _) = key_up(&holding, 0.1);
        // pressed after the window ran out, unnoticed
        let (fresh, action) = key_down(&waiting, 10.0);
        assert_eq!(action, "restart");
        assert_eq!(fresh.phase, "holding");
        assert!((fresh.since - 10.0).abs() < 1e-9);
    }

    #[test]
    fn cancelling() {
        let (holding, _) = key_down(&KeyState::idle(), 0.0);
        let (cancelled, action) = other_key(&holding);
        assert_eq!(action, "cancel");
        assert_eq!(cancelled.phase, "idle");
        // another key between the taps cancels too
        let (waiting, _) = key_up(&holding, 0.1);
        assert_eq!(other_key(&waiting).1, "cancel");
        // but not while locked (the dictation is hands-free)
        let mut locked = KeyState::idle();
        locked.phase = "locked";
        assert_eq!(other_key(&locked).1, "none");
        assert_eq!(escape(&holding).1, "cancel");
        assert_eq!(escape(&KeyState::idle()).1, "none");
        // Esc ends a hands-free dictation as well
        assert_eq!(escape(&locked).1, "cancel");
    }

    #[test]
    fn the_tap_window_running_out() {
        let (holding, _) = key_down(&KeyState::idle(), 0.0);
        let (waiting, _) = key_up(&holding, 0.1);
        assert_eq!(tick(&waiting, 0.2).1, "none");
        let (dropped, action) = tick(&waiting, 0.6);
        assert_eq!(action, "cancel");
        assert_eq!(dropped.phase, "idle");
        // ticking outside the wait does nothing
        assert_eq!(tick(&holding, 100.0).1, "none");
    }

    #[test]
    fn locking_and_resetting() {
        let mut idle = KeyState::idle();
        idle.one_tap = true;
        let locked = lock(&idle);
        assert_eq!(locked.phase, "locked");
        let fresh = reset(&locked);
        assert_eq!(fresh.phase, "idle");
        // the one-tap setting survives a reset
        assert!(fresh.one_tap);
    }

    #[test]
    fn a_chord_goes_down_and_up() {
        // Cmd + Shift + K
        let mut chord = Chord::new(&[55, 56, 40]);
        assert_eq!(chord.press(55), "none");
        assert_eq!(chord.press(56), "none");
        assert_eq!(chord.press(40), "down");
        assert!(chord.is_down);
        // a key outside the shortcut pressed meanwhile keeps it from going down
        let mut other = Chord::new(&[55, 40]);
        assert_eq!(other.press(55), "none");
        assert_eq!(other.press(12), "none");
        assert_eq!(other.press(40), "none");
        assert!(!other.is_down);
        // releasing one of its keys brings it up
        assert_eq!(chord.release(55), "up");
        assert!(!chord.is_down);
        // releasing a key it never had does nothing
        assert_eq!(chord.release(99), "none");
    }

    #[test]
    fn a_chord_of_no_keys_never_goes_down() {
        let mut empty = Chord::new(&[]);
        assert_eq!(empty.press(55), "none");
        assert!(!empty.is_down);
    }

    #[test]
    fn keys_lost_without_a_release() {
        let mut chord = Chord::new(&[55, 40]);
        chord.press(55);
        chord.press(40);
        assert!(chord.is_down);
        // the password field hid the keys: they are forgotten and the shortcut goes up
        assert_eq!(chord.forget(&[40]), "up");
        assert!(!chord.is_down);
        assert_eq!(chord.held, [55]);
        // forgetting a key the shortcut doesn't own doesn't bring it up
        let mut other = Chord::new(&[55, 40]);
        other.press(55);
        assert_eq!(other.forget(&[12]), "none");
        assert_eq!(other.forget(&[]), "none");
    }

    #[test]
    fn which_presses_the_shortcut_swallows() {
        let mut chord = Chord::new(&[55, 40]);
        // a key outside the shortcut is never swallowed
        assert!(!chord.swallows(12));
        // plain typing goes through
        assert!(!chord.swallows(40));
        // once a real modifier of the shortcut is held, its keys are
        chord.press(55);
        assert!(chord.swallows(40));
        // and the whole shortcut is
        chord.press(40);
        assert!(chord.swallows(40));
        assert!(chord.swallows(55));
    }

    #[test]
    fn modifiers() {
        for code in LEFT_MODIFIERS.iter().chain(RIGHT_MODIFIERS.iter()) {
            assert!(is_modifier(*code));
        }
        assert!(is_modifier(FN_KEY));
        assert!(!is_modifier(40));
        assert!(!is_real_modifier(56));
        assert!(!is_real_modifier(60));
        assert!(is_real_modifier(55));
        assert!(is_real_modifier(59));
        assert!(!is_real_modifier(40));
    }

    #[test]
    fn what_a_shortcut_may_be() {
        assert_eq!(shortcut_problem(&[55, 40]), None);
        assert_eq!(shortcut_problem(&[59, 56, 40]), None);
        // only a silent key is fine
        assert_eq!(shortcut_problem(&[122]), None);
        // too many keys
        assert_eq!(shortcut_problem(&[55, 56, 58, 59, 40, 41, 42]), Some("tooMany"));
        // a forbidden key
        assert_eq!(shortcut_problem(&[55, 53]), Some("forbiddenKey"));
        assert_eq!(shortcut_problem(&[57]), Some("forbiddenKey"));
        // a key that types with no real modifier held
        assert_eq!(shortcut_problem(&[40]), Some("needsModifier"));
        assert_eq!(shortcut_problem(&[56, 40]), Some("needsModifier"));
        // a lone modifier on the left is too common
        assert_eq!(shortcut_problem(&[59]), Some("tooCommon"));
        // and repeats don't count twice
        assert_eq!(shortcut_problem(&[122, 122]), None);
        assert_eq!(chord_keys(&[55, 55, 40]), [55, 40]);
    }

    #[test]
    fn modifier_bits() {
        assert_eq!(modifier_bit(59), Some(0x1));
        assert_eq!(modifier_bit(56), Some(0x2));
        assert_eq!(modifier_bit(63), Some(0x0080_0000));
        assert_eq!(modifier_bit(40), None);
        // every modifier has a bit, and none is zero
        for code in LEFT_MODIFIERS.iter().chain(RIGHT_MODIFIERS.iter()) {
            assert!(modifier_bit(*code).is_some_and(|bit| bit != 0));
        }
    }

    #[test]
    fn band_edges_and_bins() {
        let edges = band_edges(BANDS.0, BANDS.1, BANDS.2);
        assert_eq!(edges.len(), BANDS.0 + 1);
        assert!((edges[0] - BANDS.1).abs() < 1e-9);
        assert!((edges[BANDS.0] - BANDS.2).abs() < 1e-6);
        // evenly spaced on a log scale: each step multiplies by the same factor
        let step = edges[1] / edges[0];
        assert!((edges[2] / edges[1] - step).abs() < 1e-9);
        assert!(band_edges(0, 90.0, 7_000.0).is_empty());
        assert!(band_edges(9, 0.0, 7_000.0).is_empty());

        let ranges = bin_ranges(2048, 48_000.0, BANDS.0);
        assert_eq!(ranges.len(), BANDS.0);
        for (from, to) in &ranges {
            assert!(to > from, "a band must keep at least one bin");
            assert!(*from >= 1);
            assert!(*to <= 1024);
        }
        // no band overlaps the next
        for pair in ranges.windows(2) {
            assert!(pair[0].1 <= pair[1].0);
        }
        assert!(bin_ranges(0, 48_000.0, 9).is_empty());
        assert!(bin_ranges(2048, 0.0, 9).is_empty());
    }

    #[test]
    fn band_levels() {
        assert_eq!(band_level(LEVEL_DB.0, LEVEL_DB.0, LEVEL_DB.1), 0.0);
        assert_eq!(band_level(LEVEL_DB.1, LEVEL_DB.0, LEVEL_DB.1), 1.0);
        assert_eq!(band_level(0.0, LEVEL_DB.0, LEVEL_DB.1), 1.0);
        assert_eq!(band_level(-200.0, LEVEL_DB.0, LEVEL_DB.1), 0.0);
        let half = band_level(-54.0, LEVEL_DB.0, LEVEL_DB.1);
        assert!((half - 0.5).abs() < 1e-9);
        assert_eq!(band_level(f64::NAN, LEVEL_DB.0, LEVEL_DB.1), 0.0);
        assert_eq!(band_level(-50.0, 0.0, 0.0), 0.0);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(key_line(&KeyState::idle()), "Ready");
        let (holding, _) = key_down(&KeyState::idle(), 0.0);
        assert_eq!(key_line(&holding), "Listening while held");
        let (waiting, _) = key_up(&holding, 0.1);
        assert_eq!(key_line(&waiting), "Tap again for hands-free");
        assert_eq!(key_line(&lock(&waiting)), "Hands-free: tap to finish");
        let state = state(&holding);
        assert_eq!(state["phase"], "holding");
        assert_eq!(state["active"], true);
        assert!(state["until"].is_null());
        assert_eq!(state(&waiting)["holdingFor"], Value::Null);
        assert_eq!(summary(3, BANDS.0, true).len(), 4);
        assert!(summary(3, 9, true)[3].1.ends_with("on"));
    }
}
