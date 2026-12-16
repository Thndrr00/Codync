#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/EnergyVAD.swift`: an energy-based
//! voice-activity detector. It learns the room's noise floor for half a second, then says when speech
//! starts and when it has gone quiet, so the microphone can stop listening instead of running on noise.
//!
//! The tunables are frame counts at a reference 43 frames a second; a device that delivers buffers at
//! another rate keeps the same *durations* (0.5 s of calibration, 0.8 s of silence, 30 s at most) and
//! the same smoothing per second. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The frame rate the frame counts are written for.
pub const REFERENCE_RATE: f64 = 43.0;

/// Frames of calibration before anything may trigger (about half a second).
pub const CALIB_FRAMES: usize = 22;

/// How far above the noise floor speech must be to start a segment.
pub const RISE_RATIO: f64 = 8.0;

/// How far below the noise floor silence is counted.
pub const FALL_RATIO: f64 = 2.0;

/// Frames of silence that end a segment (about two thirds of a second).
pub const SILENCE_FRAMES: usize = 35;

/// The longest a segment may last, so the detector never stays on forever (about thirty seconds).
pub const MAX_ACTIVE_FRAMES: usize = 1_300;

/// What feeding a frame did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    None,
    Start,
    End,
}

impl Event {
    /// How an event reads.
    pub fn name(self) -> &'static str {
        match self {
            Event::None => "none",
            Event::Start => "start",
            Event::End => "end",
        }
    }
}

/// The detector's state.
#[derive(Clone, Debug, PartialEq)]
pub struct Vad {
    /// Buffers delivered per second (43 at the reference).
    pub frame_rate: f64,
    /// The learnt noise floor.
    pub noise_power: f64,
    /// Whether a speech segment is open.
    pub is_active: bool,
    /// How many frames have been used for calibration.
    pub calib_count: usize,
    pub silent_count: usize,
    pub active_count: usize,
    /// Sum of the powers heard in the open segment, and how many there were.
    pub segment_sum: f64,
    pub segment_count: usize,
}

impl Vad {
    /// A detector that has not heard anything yet.
    pub fn new() -> Self {
        Vad {
            frame_rate: REFERENCE_RATE,
            noise_power: 1e-7,
            is_active: false,
            calib_count: 0,
            silent_count: 0,
            active_count: 0,
            segment_sum: 0.0,
            segment_count: 0,
        }
    }

    /// Calibration frames for this buffer rate.
    pub fn calib_limit(&self) -> usize {
        calib_limit(self.frame_rate)
    }

    /// Silence frames for this buffer rate (the silence that ends a segment).
    pub fn silence_limit(&self) -> usize {
        silence_limit(self.frame_rate)
    }

    /// Active frames for this buffer rate (the segment's ceiling).
    pub fn active_limit(&self) -> usize {
        active_limit(self.frame_rate)
    }

    /// Whether the detector is still learning the room.
    pub fn is_calibrating(&self) -> bool {
        self.calib_count < self.calib_limit()
    }

    /// Feed one frame's mean-square power.
    pub fn feed(&mut self, power: f64) -> Event {
        // Phase 1: fast calibration toward the ambient level.
        if self.is_calibrating() {
            self.calib_count += 1;
            self.noise_power = drift(self.noise_power, power, smoothing(0.15, self.frame_rate));
            return Event::None;
        }
        if !self.is_active {
            self.noise_power = drift(self.noise_power, power, smoothing(0.005, self.frame_rate));
            if is_speech(power, self.noise_power, RISE_RATIO) {
                self.is_active = true;
                self.silent_count = 0;
                self.active_count = 0;
                self.segment_sum = power;
                self.segment_count = 1;
                return Event::Start;
            }
            return Event::None;
        }
        self.active_count += 1;
        self.segment_sum += power;
        self.segment_count += 1;
        if self.active_count >= self.active_limit() {
            // Continuous noise (music, a fan) becomes the new ambient level: the segment's average.
            if self.segment_count > 0 {
                self.noise_power = self.segment_sum / self.segment_count as f64;
            }
            self.is_active = false;
            self.silent_count = 0;
            self.active_count = 0;
            self.segment_sum = 0.0;
            self.segment_count = 0;
            return Event::End;
        }
        if is_speech(power, self.noise_power, FALL_RATIO) {
            self.silent_count = 0;
            return Event::None;
        }
        self.silent_count += 1;
        self.noise_power = drift(self.noise_power, power, smoothing(0.001, self.frame_rate));
        if self.silent_count >= self.silence_limit() {
            self.is_active = false;
            self.silent_count = 0;
            self.active_count = 0;
            return Event::End;
        }
        Event::None
    }

    /// A detector that has not heard anything yet.
    pub fn reset(&mut self) {
        self.is_active = false;
        self.silent_count = 0;
        self.active_count = 0;
        self.segment_sum = 0.0;
        self.segment_count = 0;
        // the noise floor stays: calibration is done and the room is known
    }
}

impl Default for Vad {
    fn default() -> Self {
        Vad::new()
    }
}

/// Whether a power is above the noise floor by the given ratio.
pub fn is_speech(power: f64, noise: f64, ratio: f64) -> bool {
    noise > 0.0 && power > noise * ratio
}

/// A frame count rescaled to another buffer rate, keeping its duration.
pub fn scaled_frames(frames: usize, frame_rate: f64) -> usize {
    if frame_rate <= 1.0 {
        return frames;
    }
    let scaled = (frames as f64 * frame_rate / REFERENCE_RATE).round();
    (scaled as usize).max(1)
}

/// Calibration frames at a buffer rate.
pub fn calib_limit(frame_rate: f64) -> usize {
    scaled_frames(CALIB_FRAMES, frame_rate)
}

/// Silence frames at a buffer rate.
pub fn silence_limit(frame_rate: f64) -> usize {
    scaled_frames(SILENCE_FRAMES, frame_rate)
}

/// The segment's ceiling in frames at a buffer rate.
pub fn active_limit(frame_rate: f64) -> usize {
    scaled_frames(MAX_ACTIVE_FRAMES, frame_rate)
}

/// How much one frame moves a smoothed value, so that a second of frames moves it the same at any rate.
pub fn smoothing(per_reference_frame: f64, frame_rate: f64) -> f64 {
    if frame_rate <= 1.0 {
        return per_reference_frame;
    }
    let ratio = frame_rate / REFERENCE_RATE;
    1.0 - (1.0 - per_reference_frame).powf(1.0 / ratio)
}

/// One smoothing step: the old value moves towards the new one by `k`.
pub fn drift(old: f64, power: f64, k: f64) -> f64 {
    old * (1.0 - k) + power * k
}

/// How long a frame count lasts at a buffer rate, in milliseconds.
pub fn duration_ms(frames: usize, frame_rate: f64) -> u64 {
    if frame_rate <= 0.0 {
        return 0;
    }
    (frames as f64 / frame_rate * 1_000.0).round() as u64
}

/// How a power reads next to the floor: "3.2x the floor".
pub fn power_label(power: f64, noise: f64) -> String {
    if noise <= 0.0 {
        return "no floor".to_owned();
    }
    format!("{:.1}x the floor", power / noise)
}

/// The line a card shows: whether the detector is listening now and how far it is from its limits.
pub fn vad_line(vad: &Vad) -> String {
    if vad.is_calibrating() {
        return format!("Learning the room · {}/{}", vad.calib_count, vad.calib_limit());
    }
    if vad.is_active {
        return format!("Listening · {} of {} frames", vad.active_count, vad.active_limit());
    }
    format!("Quiet · {} of {} silent frames", vad.silent_count, vad.silence_limit())
}

/// Summary rows for the card.
pub fn summary(vad: &Vad) -> Vec<(&'static str, String)> {
    vec![
        ("state", if vad.is_active { "listening" } else { "quiet" }.to_owned()),
        ("calibration", format!("{}/{}", vad.calib_count.min(vad.calib_limit()), vad.calib_limit())),
        ("silence", format!("{} ms", duration_ms(vad.silence_limit(), vad.frame_rate))),
        ("ceiling", format!("{} ms", duration_ms(vad.active_limit(), vad.frame_rate))),
    ]
}

/// The state the card reads.
pub fn state(vad: &Vad, power: f64) -> Value {
    json!({
        "active": vad.is_active,
        "calibrating": vad.is_calibrating(),
        "noise": vad.noise_power,
        "power": power_label(power, vad.noise_power),
        "ratio": if vad.noise_power > 0.0 { (power / vad.noise_power * 10.0).round() / 10.0 } else { 0.0 },
        "rate": vad.frame_rate,
        "calib": [vad.calib_count.min(vad.calib_limit()), vad.calib_limit()],
        "silence": [vad.silent_count, vad.silence_limit()],
        "activeFrames": [vad.active_count, vad.active_limit()],
        "line": vad_line(vad),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(REFERENCE_RATE, 43.0);
        assert_eq!(CALIB_FRAMES, 22);
        assert_eq!((RISE_RATIO, FALL_RATIO), (8.0, 2.0));
        assert_eq!(SILENCE_FRAMES, 35);
        assert_eq!(MAX_ACTIVE_FRAMES, 1_300);
        assert_eq!(Event::None.name(), "none");
        assert_eq!(Event::Start.name(), "start");
        assert_eq!(Event::End.name(), "end");
        assert_eq!(Vad::default(), Vad::new());
    }

    #[test]
    fn rescaling_keeps_the_durations() {
        // at the reference rate nothing changes
        assert_eq!(calib_limit(REFERENCE_RATE), CALIB_FRAMES);
        assert_eq!(silence_limit(REFERENCE_RATE), SILENCE_FRAMES);
        assert_eq!(active_limit(REFERENCE_RATE), MAX_ACTIVE_FRAMES);
        // half the rate takes half the frames
        assert_eq!(calib_limit(REFERENCE_RATE / 2.0), 11);
        // twice the rate takes twice the frames
        assert_eq!(calib_limit(REFERENCE_RATE * 2.0), 44);
        // a rate that is not usable leaves the count alone
        assert_eq!(scaled_frames(CALIB_FRAMES, 0.0), CALIB_FRAMES);
        assert_eq!(scaled_frames(CALIB_FRAMES, 1.0), CALIB_FRAMES);
        // never below one frame
        assert_eq!(scaled_frames(1, 2.0), 1);
        // the durations hold: 22 frames at 43 Hz is about half a second
        assert_eq!(duration_ms(CALIB_FRAMES, REFERENCE_RATE), 512);
        assert_eq!(duration_ms(0, REFERENCE_RATE), 0);
        assert_eq!(duration_ms(10, 0.0), 0);
    }

    #[test]
    fn smoothing_matches_the_reference_per_second() {
        // at the reference rate the step is the one written down
        assert!((smoothing(0.15, REFERENCE_RATE) - 0.15).abs() < 1e-9);
        // more frames a second means a smaller step each
        assert!(smoothing(0.15, REFERENCE_RATE * 4.0) < 0.15);
        // a rate that is not usable leaves the step alone
        assert_eq!(smoothing(0.15, 1.0), 0.15);
        assert_eq!(smoothing(0.15, 0.0), 0.15);
        // one step moves a value towards the new one, never past it
        assert!((drift(1.0, 3.0, 0.5) - 2.0).abs() < 1e-9);
        assert_eq!(drift(1.0, 3.0, 0.0), 1.0);
        assert_eq!(drift(1.0, 3.0, 1.0), 3.0);
    }

    #[test]
    fn what_counts_as_speech() {
        assert!(is_speech(1e-4, 1e-5, RISE_RATIO));
        assert!(!is_speech(1e-5, 1e-5, RISE_RATIO));
        // a floor of zero makes any comparison meaningless, so nothing triggers
        assert!(!is_speech(1.0, 0.0, RISE_RATIO));
        assert!(is_speech(2.5e-5, 1e-5, FALL_RATIO));
        assert!(!is_speech(1.5e-5, 1e-5, FALL_RATIO));
    }

    #[test]
    fn calibration_never_triggers() {
        let mut vad = Vad::new();
        for _ in 0..CALIB_FRAMES {
            assert_eq!(vad.feed(1e-4), Event::None);
        }
        assert!(!vad.is_calibrating());
        assert!(!vad.is_active);
    }

    #[test]
    fn ambient_never_triggers_but_speech_does() {
        let mut vad = Vad::new();
        for _ in 0..CALIB_FRAMES {
            vad.feed(1e-5);
        }
        // the same low power keeps quiet
        for _ in 0..100 {
            assert_eq!(vad.feed(1e-5), Event::None);
        }
        assert!(!vad.is_active);
        // a jump above the floor starts a segment
        let mut started = false;
        for _ in 0..10 {
            if vad.feed(1e-4) == Event::Start {
                started = true;
                break;
            }
        }
        assert!(started);
        assert!(vad.is_active);
    }

    #[test]
    fn silence_ends_a_segment() {
        let mut vad = Vad::new();
        for _ in 0..CALIB_FRAMES {
            vad.feed(1e-5);
        }
        while vad.feed(1e-4) != Event::Start {}
        // a few silent frames are not enough
        for _ in 0..(SILENCE_FRAMES - 2) {
            assert_eq!(vad.feed(1e-6), Event::None);
        }
        // the rest of them close the segment
        assert_eq!(vad.feed(1e-6), Event::End);
        assert!(!vad.is_active);
        // and the floor went down, so the next speech still stands out
        assert!(vad.noise_power < 1e-5);
    }

    #[test]
    fn the_ceiling_forces_an_end() {
        let mut vad = Vad::new();
        for _ in 0..CALIB_FRAMES {
            vad.feed(1e-5);
        }
        while vad.feed(1e-3) != Event::Start {}
        // loud, steady sound: the segment ends when the ceiling is reached, not before
        let mut ended_at = None;
        for frame in 0..(MAX_ACTIVE_FRAMES + 10) {
            if vad.feed(1e-3) == Event::End {
                ended_at = Some(frame);
                break;
            }
        }
        assert_eq!(ended_at, Some(MAX_ACTIVE_FRAMES - 1));
        // the loud stretch became the new floor (its average, which here equals the steady power)
        assert!((vad.noise_power - 1e-3).abs() < 1e-12);
        assert_eq!(vad.segment_count, 0);
    }

    #[test]
    fn reset_keeps_the_learned_floor() {
        let mut vad = Vad::new();
        for _ in 0..CALIB_FRAMES {
            vad.feed(1e-5);
        }
        while vad.feed(1e-4) != Event::Start {}
        let floor = vad.noise_power;
        vad.reset();
        assert!(!vad.is_active);
        assert_eq!(vad.active_count, 0);
        assert_eq!(vad.silent_count, 0);
        assert_eq!(vad.noise_power, floor);
        // after a reset the next speech triggers at once, with no new calibration
        assert!(!vad.is_calibrating());
        assert_eq!(vad.feed(1e-3), Event::Start);
    }

    #[test]
    fn a_slower_buffer_keeps_the_same_durations() {
        let mut slow = Vad::new();
        slow.frame_rate = REFERENCE_RATE / 2.0;
        assert_eq!(slow.calib_limit(), 11);
        assert_eq!(slow.silence_limit(), 18);
        assert_eq!(slow.active_limit(), 650);
        // and it still needs roughly half a second of frames to calibrate
        for _ in 0..slow.calib_limit() {
            slow.feed(1e-5);
        }
        assert!(!slow.is_calibrating());
    }

    #[test]
    fn words_and_state() {
        let mut vad = Vad::new();
        assert_eq!(vad_line(&vad), "Learning the room · 0/22");
        for _ in 0..CALIB_FRAMES {
            vad.feed(1e-5);
        }
        assert!(vad_line(&vad).starts_with("Quiet · 0 of 35"));
        while vad.feed(1e-3) != Event::Start {}
        assert!(vad_line(&vad).starts_with("Listening · 0 of 1300"));
        let state = state(&vad, 1e-3);
        assert_eq!(state["active"], true);
        assert_eq!(state["calibrating"], false);
        assert_eq!(state["rate"], REFERENCE_RATE);
        assert_eq!(power_label(4e-5, 1e-5), "4.0x the floor");
        assert_eq!(power_label(1.0, 0.0), "no floor");
        assert_eq!(summary(&vad).len(), 4);
        assert_eq!(summary(&vad)[0].1, "listening");
    }
}
