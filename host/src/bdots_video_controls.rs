#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/files/video-controls.ts` (Apache 2.0): the video
//! player's rules — what a tap does in each phase, when the controls rest, the clock, where a touch on the timeline
//! lands and which parts of the bar fit its width.
//!
//! A touch can't hover, so on a playing video whose controls rest the first tap brings them back and the next pauses.
//! The knob's middle travels from half a knob in from each end, so it never hangs past the track. A moment at the very
//! end starts over. The clock is padded to its length's width so nothing beside it moves as it counts. Only
//! `botInsights` uses this.
//!
//! `bdots_file_view` owns `video_clock`; `bdots_picture_zoom` moves a still picture.

use serde_json::{Value, json};

/// The controls rest out of sight this long after the last touch, while it plays.
pub const BAR_REST_MS: i64 = 3_000;

/// A tile left at its end lets its player go after this long.
pub const ENDED_REST_MS: i64 = 10_000;

/// A screen reader's swipe on the timeline moves it this far.
pub const SEEK_STEP_S: f64 = 5.0;

/// How often the player says where it is.
pub const TIME_EVERY_S: f64 = 0.25;

/// The timeline's knob, across.
pub const KNOB: f64 = 12.0;

/// A moment this close to the end is the end.
pub const END_SLACK_S: f64 = 0.5;

/// A scrubbing finger's moment reaches the clock at most this often.
pub const SCRUB_TELL_MS: i64 = 120;

/// Where a video is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoPhase {
    Idle,
    Playing,
    Paused,
    Ended,
}

impl VideoPhase {
    /// The phase's key.
    pub fn as_str(self) -> &'static str {
        match self {
            VideoPhase::Idle => "idle",
            VideoPhase::Playing => "playing",
            VideoPhase::Paused => "paused",
            VideoPhase::Ended => "ended",
        }
    }
}

/// What a tap on the picture does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoTap {
    Show,
    Play,
    Pause,
    Replay,
}

impl VideoTap {
    /// The tap's key.
    pub fn as_str(self) -> &'static str {
        match self {
            VideoTap::Show => "show",
            VideoTap::Play => "play",
            VideoTap::Pause => "pause",
            VideoTap::Replay => "replay",
        }
    }
}

/// A tap on the picture: a rest of controls comes back first, then pauses; an end plays again from the start.
pub fn video_tap(phase: VideoPhase, shown: bool) -> VideoTap {
    match phase {
        VideoPhase::Playing => {
            if shown {
                VideoTap::Pause
            } else {
                VideoTap::Show
            }
        }
        VideoPhase::Ended => VideoTap::Replay,
        _ => VideoTap::Play,
    }
}

/// Whether the controls may rest out of sight: only while it plays, no finger on the timeline, no screen reader.
pub fn controls_rest(phase: VideoPhase, holding: bool, reader: bool) -> bool {
    phase == VideoPhase::Playing && !holding && !reader
}

/// The phase once the player says whether it plays: an end stays an end, a video that never started stays new.
pub fn phase_on_playing(playing: bool, before: VideoPhase) -> VideoPhase {
    if playing {
        return VideoPhase::Playing;
    }
    match before {
        VideoPhase::Ended | VideoPhase::Idle => before,
        _ => VideoPhase::Paused,
    }
}

/// The first phase: a video handed over paused at a moment waits there, anything else starts new.
pub fn first_phase(start_at: f64, auto_play: bool) -> VideoPhase {
    if !auto_play && start_at > 0.0 { VideoPhase::Paused } else { VideoPhase::Idle }
}

/// A clock padded to the length's width, so nothing beside it moves as it counts.
pub fn steady_clock(time: &str, widest: &str) -> String {
    let pad = widest.chars().count().saturating_sub(time.chars().count());
    let mut out = String::new();
    for ch in widest.chars().take(pad) {
        out.push(if ch.is_ascii_digit() { '\u{2007}' } else { '\u{2008}' });
    }
    out.push_str(time);
    out
}

/// The clock: where it is, as wide as its length, and the length after it where the bar has room.
pub fn video_time(seconds: f64, duration: f64, with_length: bool) -> String {
    let length = crate::bdots_file_view::video_clock(duration);
    let at = if duration > 0.0 { seconds.min(duration) } else { seconds };
    let now = steady_clock(&crate::bdots_file_view::video_clock(at), &length);
    if with_length { format!("{now} / {length}") } else { now }
}

/// The parts of the bar that fit its width: the length first, then the sound, then the clock.
pub fn bar_parts(width: f64, variant: &str) -> (bool, bool, bool) {
    (width >= 200.0, variant == "viewer" && width >= 320.0, width >= 280.0)
}

/// A number held between 0 and 1 (NaN as 0).
pub fn unit(x: f64) -> f64 {
    if x > 0.0 { x.min(1.0) } else { 0.0 }
}

/// Where a touch at `x` on a track `width` across lands, 0 to 1.
pub fn track_at(x: f64, width: f64, knob: f64) -> f64 {
    let room = width - knob;
    if room > 0.0 { unit((x - knob / 2.0) / room) } else { 0.0 }
}

/// The knob's left edge on the track for a fraction of the video.
pub fn knob_at(fraction: f64, width: f64, knob: f64) -> f64 {
    unit(fraction) * (width - knob).max(0.0)
}

/// The moment a fraction of the timeline stands for (0 while the length is unknown).
pub fn moment_at(fraction: f64, duration: f64) -> f64 {
    if duration > 0.0 && duration.is_finite() { unit(fraction) * duration } else { 0.0 }
}

/// Where a moment stands on the timeline, 0 to 1 (0 while the length is unknown).
pub fn fraction_of(seconds: f64, duration: f64) -> f64 {
    if duration > 0.0 && duration.is_finite() { unit(seconds / duration) } else { 0.0 }
}

/// Whether a scrubbing finger's new second goes to the clock now.
pub fn scrub_tells(second: f64, last_second: f64, now: i64, last_at: i64) -> bool {
    second != last_second && now - last_at >= SCRUB_TELL_MS
}

/// A screen reader's step on the timeline, kept inside the video.
pub fn stepped_moment(seconds: f64, direction: i32, duration: f64) -> f64 {
    let to = seconds + f64::from(direction) * SEEK_STEP_S;
    if duration > 0.0 { to.clamp(0.0, duration) } else { to.max(0.0) }
}

/// Where to go on from: an end, or a moment at the very end, starts over.
pub fn resume_at(seconds: f64, duration: f64, ended: bool) -> f64 {
    if ended || !seconds.is_finite() || seconds <= 0.0 {
        return 0.0;
    }
    if duration > 0.0 && seconds >= duration - END_SLACK_S { 0.0 } else { seconds }
}

/// Where a playing video is, to the whole second.
pub fn whole_second(seconds: f64) -> u64 {
    if seconds.is_finite() && seconds > 0.0 { seconds.floor() as u64 } else { 0 }
}

/// The whole second a new report brings, when it changed.
pub fn second_changed(current: u64, seconds: f64) -> Option<u64> {
    let whole = whole_second(seconds);
    if whole == current { None } else { Some(whole) }
}

/// The state the card reads.
pub fn view() -> Value {
    let taps = [
        (VideoPhase::Playing, true),
        (VideoPhase::Playing, false),
        (VideoPhase::Paused, true),
        (VideoPhase::Ended, true),
    ];
    json!({
        "headline": format!("{} · {:.0}ms rest", VideoPhase::Playing.as_str(), BAR_REST_MS),
        "tone": "accent",
        "icon": "play.rectangle",
        "taps": taps.iter().map(|(phase, shown)| json!({
            "phase": phase.as_str(), "shown": shown, "tap": video_tap(*phase, *shown).as_str(),
        })).collect::<Vec<_>>(),
        "rest": controls_rest(VideoPhase::Playing, false, false),
        "restsHeld": controls_rest(VideoPhase::Playing, true, false),
        "resumes": phase_on_playing(false, VideoPhase::Ended).as_str(),
        "first": first_phase(30.0, false).as_str(),
        "time": video_time(7.0, 90.0, true),
        "short": video_time(7.0, 90.0, false),
        "steady": steady_clock("9:59", "10:00"),
        "parts": {
            "viewer": bar_parts(360.0, "viewer"),
            "tile": bar_parts(300.0, "tile"),
            "narrow": bar_parts(150.0, "tile"),
        },
        "unit": { "half": unit(0.5), "high": unit(2.0), "bad": unit(f64::NAN) },
        "track": { "start": track_at(6.0, 106.0, 12.0), "half": track_at(53.0, 106.0, 12.0), "short": track_at(10.0, 10.0, 12.0) },
        "knob": knob_at(0.5, 112.0, 12.0),
        "moment": moment_at(0.5, 90.0),
        "fraction": fraction_of(45.0, 90.0),
        "scrub": { "soon": scrub_tells(2.0, 1.0, 1_000, 900), "later": scrub_tells(2.0, 1.0, 1_020, 900), "same": scrub_tells(1.0, 1.0, 1_020, 900) },
        "step": { "forward": stepped_moment(88.0, 1, 90.0), "back": stepped_moment(2.0, -1, 90.0) },
        "resume": { "middle": resume_at(45.0, 90.0, false), "nearEnd": resume_at(89.7, 90.0, false), "ended": resume_at(45.0, 90.0, true) },
        "second": { "whole": whole_second(3.9), "changed": second_changed(2, 3.1), "same": second_changed(2, 2.9) },
        "rests": { "bar": BAR_REST_MS, "ended": ENDED_REST_MS, "scrub": SCRUB_TELL_MS },
        "knobSize": KNOB,
        "stepSize": SEEK_STEP_S,
        "every": TIME_EVERY_S,
        "slack": END_SLACK_S,
        "line": format!("{} · {}", video_time(7.0, 90.0, true), VideoPhase::Playing.as_str()),
        "summary": [
            { "key": "tap", "value": video_tap(VideoPhase::Playing, true).as_str() },
            { "key": "time", "value": video_time(7.0, 90.0, true) },
            { "key": "track", "value": format!("{:.2}", track_at(53.0, 106.0, 12.0)) },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!((BAR_REST_MS, ENDED_REST_MS, SCRUB_TELL_MS), (3_000, 10_000, 120));
        assert_eq!((SEEK_STEP_S, TIME_EVERY_S, KNOB), (5.0, 0.25, 12.0));
        assert_eq!(END_SLACK_S, 0.5);
    }

    #[test]
    fn what_a_tap_does() {
        assert_eq!(video_tap(VideoPhase::Playing, true), VideoTap::Pause);
        // resting controls come back first
        assert_eq!(video_tap(VideoPhase::Playing, false), VideoTap::Show);
        assert_eq!(video_tap(VideoPhase::Paused, true), VideoTap::Play);
        assert_eq!(video_tap(VideoPhase::Idle, false), VideoTap::Play);
        assert_eq!(video_tap(VideoPhase::Ended, true), VideoTap::Replay);
        assert_eq!(VideoTap::Replay.as_str(), "replay");
        // the controls rest only while it plays, with no finger and no screen reader
        assert!(controls_rest(VideoPhase::Playing, false, false));
        assert!(!controls_rest(VideoPhase::Playing, true, false));
        assert!(!controls_rest(VideoPhase::Playing, false, true));
        assert!(!controls_rest(VideoPhase::Paused, false, false));
        // the player says whether it plays
        assert_eq!(phase_on_playing(true, VideoPhase::Paused), VideoPhase::Playing);
        assert_eq!(phase_on_playing(false, VideoPhase::Paused), VideoPhase::Paused);
        assert_eq!(phase_on_playing(false, VideoPhase::Ended), VideoPhase::Ended);
        assert_eq!(phase_on_playing(false, VideoPhase::Idle), VideoPhase::Idle);
        // the first phase
        assert_eq!(first_phase(30.0, false), VideoPhase::Paused);
        assert_eq!(first_phase(30.0, true), VideoPhase::Idle);
        assert_eq!(first_phase(0.0, false), VideoPhase::Idle);
    }

    #[test]
    fn the_clock() {
        assert_eq!(video_time(7.0, 90.0, false), "0:07");
        assert_eq!(video_time(7.0, 90.0, true), "0:07 / 1:30");
        // never past its length
        assert_eq!(video_time(100.0, 90.0, false), "1:30");
        // no length known: the time as it is
        assert_eq!(video_time(7.0, 0.0, true), "0:07 / 0:00");
        // padded to the widest, with figure spaces
        assert_eq!(steady_clock("0:07", "1:30"), "0:07");
        let padded = steady_clock("9:59", "10:00");
        assert_eq!(padded.chars().count(), 5);
        assert!(padded.starts_with('\u{2007}'));
        assert!(padded.ends_with("9:59"));
    }

    #[test]
    fn the_bar_parts() {
        assert_eq!(bar_parts(360.0, "viewer"), (true, true, true));
        // a tile never shows the length
        assert_eq!(bar_parts(360.0, "tile"), (true, false, true));
        assert_eq!(bar_parts(300.0, "tile"), (true, false, true));
        assert_eq!(bar_parts(150.0, "tile"), (false, false, false));
        assert_eq!(bar_parts(250.0, "viewer"), (true, false, false));
    }

    #[test]
    fn the_timeline() {
        assert_eq!(unit(0.5), 0.5);
        assert_eq!(unit(2.0), 1.0);
        assert_eq!(unit(-1.0), 0.0);
        assert_eq!(unit(f64::NAN), 0.0);
        // the knob's middle travels half a knob in from each end
        assert_eq!(track_at(6.0, 106.0, 12.0), 0.0);
        assert_eq!(track_at(53.0, 106.0, 12.0), 0.5);
        assert_eq!(track_at(100.0, 106.0, 12.0), 1.0);
        // past the ends it stays
        assert_eq!(track_at(-20.0, 106.0, 12.0), 0.0);
        // a track narrower than the knob lands at nothing
        assert_eq!(track_at(10.0, 10.0, 12.0), 0.0);
        assert_eq!(knob_at(0.5, 112.0, 12.0), 50.0);
        assert_eq!(knob_at(2.0, 112.0, 12.0), 100.0);
        assert_eq!(knob_at(0.5, 5.0, 12.0), 0.0);
        // a fraction and a moment
        assert_eq!(moment_at(0.5, 90.0), 45.0);
        assert_eq!(moment_at(0.5, 0.0), 0.0);
        assert_eq!(moment_at(0.5, f64::INFINITY), 0.0);
        assert_eq!(fraction_of(45.0, 90.0), 0.5);
        assert_eq!(fraction_of(90.0, 90.0), 1.0);
        assert_eq!(fraction_of(45.0, 0.0), 0.0);
    }

    #[test]
    fn the_scrubs_and_steps() {
        // a new second, but not sooner than 120 ms
        assert!(!scrub_tells(2.0, 1.0, 1_000, 900));
        assert!(scrub_tells(2.0, 1.0, 1_020, 900));
        assert!(!scrub_tells(2.0, 2.0, 2_000, 0));
        // steps inside the video
        assert_eq!(stepped_moment(30.0, 1, 90.0), 35.0);
        assert_eq!(stepped_moment(88.0, 1, 90.0), 90.0);
        assert_eq!(stepped_moment(2.0, -1, 90.0), 0.0);
        // no length: never under nothing
        assert_eq!(stepped_moment(1.0, -1, 0.0), 0.0);
        // going on from the end starts over
        assert_eq!(resume_at(45.0, 90.0, false), 45.0);
        assert_eq!(resume_at(89.7, 90.0, false), 0.0);
        assert_eq!(resume_at(45.0, 90.0, true), 0.0);
        assert_eq!(resume_at(f64::NAN, 90.0, false), 0.0);
        assert_eq!(resume_at(-1.0, 90.0, false), 0.0);
    }

    #[test]
    fn the_whole_seconds() {
        assert_eq!(whole_second(3.9), 3);
        assert_eq!(whole_second(0.0), 0);
        assert_eq!(whole_second(-3.0), 0);
        assert_eq!(whole_second(f64::NAN), 0);
        assert_eq!(second_changed(2, 2.9), None);
        assert_eq!(second_changed(2, 3.1), Some(3));
        assert_eq!(second_changed(3, 2.1), Some(2));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["taps"].as_array().unwrap().len(), 4);
        assert_eq!(state["taps"][0]["tap"], "pause");
        assert_eq!(state["taps"][1]["tap"], "show");
        assert_eq!(state["rest"], true);
        assert_eq!(state["restsHeld"], false);
        assert_eq!(state["resumes"], "ended");
        assert_eq!(state["first"], "paused");
        assert_eq!(state["time"], "0:07 / 1:30");
        assert_eq!(state["parts"]["narrow"], json!([false, false, false]));
        assert_eq!(state["track"]["half"], 0.5);
        assert_eq!(state["knob"], 50.0);
        assert_eq!(state["step"]["forward"], 90.0);
        assert_eq!(state["resume"]["nearEnd"], 0.0);
        assert_eq!(state["second"]["changed"], 3);
        assert_eq!(state["summary"][0]["key"], "tap");
    }
}
