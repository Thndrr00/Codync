#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/NowPlayingViews.swift`: the thin bar under a
//! track — where its knob sits, what the two little times say, and what happens while a finger drags it.
//!
//! While dragging, the knob follows the finger and not the player: the times show where the drag would
//! land, and only the release asks the player to seek. Otherwise the knob would jump back to the playing
//! position on every tick. Only `botInsights` uses this.
//!
//! `bdots_spotify` holds the clock format and the volume icon; this holds the drag.

use serde_json::{Value, json};

/// The bar's height when nobody touches it, in points.
pub const BAR_IDLE_H: f64 = 3.0;

/// And when the pointer is over it or dragging.
pub const BAR_ACTIVE_H: f64 = 4.0;

/// How thick the knob is while dragging.
pub const KNOB_SIZE: f64 = 9.0;

/// The narrowest a bar may be laid out, so a zero width never divides by it.
pub const MIN_WIDTH: f64 = 1.0;

/// The volume bar's width, in points.
pub const VOLUME_WIDTH: f64 = 44.0;

/// How long the hover state holds after the pointer leaves, in milliseconds.
pub const HOVER_FADE_MS: u64 = 120;

/// Where the bar is, as the drag sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    /// Seconds already played.
    pub position: f64,
    /// The track's length in seconds; 0 when nothing plays.
    pub duration: f64,
    /// Where the finger is, while it drags.
    pub drag: Option<f64>,
    pub can_seek: bool,
}

impl Bar {
    /// A bar for a track.
    pub fn new(position: f64, duration: f64, can_seek: bool) -> Self {
        Bar { position, duration, drag: None, can_seek }
    }
}

/// The fraction the knob sits at: the drag's while dragging, else the player's, always within 0 and 1.
pub fn fraction(bar: &Bar) -> f64 {
    if let Some(drag) = bar.drag {
        return drag.clamp(0.0, 1.0);
    }
    if bar.duration <= 0.0 {
        return 0.0;
    }
    (bar.position / bar.duration).clamp(0.0, 1.0)
}

/// Where a pointer at `x` of `width` points on the track, within 0 and 1.
pub fn fraction_at(x: f64, width: f64) -> f64 {
    let width = width.max(MIN_WIDTH);
    (x / width).clamp(0.0, 1.0)
}

/// The second the drag would land on, given the release at that fraction.
pub fn seek_seconds(bar: &Bar, released_at: f64) -> f64 {
    let seconds = released_at.clamp(0.0, 1.0) * bar.duration.max(0.0);
    (seconds * 1_000.0).round() / 1_000.0
}

/// Whether a seek may be made: only when the player allows it and something is loaded.
pub fn can_seek(bar: &Bar) -> bool {
    bar.can_seek && bar.duration > 0.0
}

/// The elapsed label, which follows the drag while there is one.
pub fn elapsed_label(bar: &Bar) -> String {
    crate::bdots_spotify::format_time(fraction(bar) * bar.duration)
}

/// The remaining label, or nothing when no track is loaded.
pub fn remaining_label(bar: &Bar) -> String {
    if bar.duration <= 0.0 {
        return String::new();
    }
    let left = (bar.duration - fraction(bar) * bar.duration).max(0.0);
    format!("-{}", crate::bdots_spotify::format_time(left))
}

/// The bar's thickness: thicker while the pointer is over it or a drag is going.
pub fn bar_height(hovering: bool, bar: &Bar) -> f64 {
    if hovering || bar.drag.is_some() { BAR_ACTIVE_H } else { BAR_IDLE_H }
}

/// Whether the knob shows.
pub fn shows_knob(hovering: bool, bar: &Bar) -> bool {
    bar.can_seek && (hovering || bar.drag.is_some())
}

/// Whether a press at this fraction starts a drag rather than a plain seek.
pub fn starts_drag(bar: &Bar) -> bool {
    can_seek(bar)
}

/// Where the volume bar sits, from a level out of 100.
pub fn volume_fraction(volume: f64) -> f64 {
    (volume / 100.0).clamp(0.0, 1.0)
}

/// The volume a release at that fraction sets, rounded to a whole percent.
pub fn volume_at(released_at: f64) -> u8 {
    (released_at.clamp(0.0, 1.0) * 100.0).round() as u8
}

/// The icon a level shows, from the shared table.
pub fn volume_glyph(volume: f64) -> &'static str {
    crate::bdots_spotify::volume_icon(volume)
}

/// The line a card shows: where the track is and whether a drag is going.
pub fn bar_line(bar: &Bar) -> String {
    if bar.duration <= 0.0 {
        return "Nothing playing".to_owned();
    }
    let state = if bar.drag.is_some() { "dragging" } else { "playing" };
    format!("{} · {} of {}", state, elapsed_label(bar), crate::bdots_spotify::format_time(bar.duration))
}

/// Summary rows for the card.
pub fn summary(bar: &Bar, volume: f64) -> Vec<(&'static str, String)> {
    vec![
        ("elapsed", elapsed_label(bar)),
        ("left", remaining_label(bar)),
        ("volume", format!("{:.0}%", volume.clamp(0.0, 100.0))),
        ("seek", if can_seek(bar) { "yes" } else { "no" }.to_owned()),
    ]
}

/// The state the card reads.
pub fn state(bar: &Bar, volume: f64, hovering: bool) -> Value {
    json!({
        "fraction": (fraction(bar) * 1_000.0).round() / 1_000.0,
        "elapsed": elapsed_label(bar),
        "left": remaining_label(bar),
        "dragging": bar.drag.is_some(),
        "canSeek": can_seek(bar),
        "height": bar_height(hovering, bar),
        "knob": shows_knob(hovering, bar),
        "volume": volume_at(volume_fraction(volume)),
        "glyph": volume_glyph(volume),
        "line": bar_line(bar),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing() -> Bar {
        Bar::new(30.0, 120.0, true)
    }

    #[test]
    fn constants() {
        assert_eq!(BAR_IDLE_H, 3.0);
        assert_eq!(BAR_ACTIVE_H, 4.0);
        assert_eq!(KNOB_SIZE, 9.0);
        assert_eq!(MIN_WIDTH, 1.0);
        assert_eq!(VOLUME_WIDTH, 44.0);
        assert_eq!(HOVER_FADE_MS, 120);
    }

    #[test]
    fn where_the_knob_sits() {
        // 30 of 120 is a quarter
        assert_eq!(fraction(&playing()), 0.25);
        // the drag wins while there is one
        let dragging = Bar { drag: Some(0.8), ..playing() };
        assert_eq!(fraction(&dragging), 0.8);
        // a drag past either end is clamped
        assert_eq!(fraction(&Bar { drag: Some(1.4), ..playing() }), 1.0);
        assert_eq!(fraction(&Bar { drag: Some(-0.2), ..playing() }), 0.0);
        // nothing loaded
        assert_eq!(fraction(&Bar::new(10.0, 0.0, true)), 0.0);
        // a position past the end
        assert_eq!(fraction(&Bar::new(500.0, 120.0, true)), 1.0);
    }

    #[test]
    fn where_a_pointer_points() {
        assert_eq!(fraction_at(50.0, 100.0), 0.5);
        assert_eq!(fraction_at(0.0, 100.0), 0.0);
        assert_eq!(fraction_at(150.0, 100.0), 1.0);
        assert_eq!(fraction_at(-10.0, 100.0), 0.0);
        // a zero width never divides by zero
        assert_eq!(fraction_at(5.0, 0.0), 1.0);
    }

    #[test]
    fn releasing_seeks() {
        let bar = playing();
        assert_eq!(seek_seconds(&bar, 0.5), 60.0);
        assert_eq!(seek_seconds(&bar, 0.0), 0.0);
        assert_eq!(seek_seconds(&bar, 1.0), 120.0);
        // a release outside the bar is clamped
        assert_eq!(seek_seconds(&bar, 1.5), 120.0);
        // nothing loaded: nothing to seek
        assert_eq!(seek_seconds(&Bar::new(0.0, 0.0, true), 0.5), 0.0);
    }

    #[test]
    fn when_a_seek_is_allowed() {
        assert!(can_seek(&playing()));
        assert!(!can_seek(&Bar::new(30.0, 120.0, false)));
        assert!(!can_seek(&Bar::new(0.0, 0.0, true)));
        assert!(starts_drag(&playing()));
        assert!(!starts_drag(&Bar::new(0.0, 0.0, true)));
    }

    #[test]
    fn the_two_times() {
        assert_eq!(elapsed_label(&playing()), "0:30");
        assert_eq!(remaining_label(&playing()), "-1:30");
        // while dragging, both follow the finger
        let dragging = Bar { drag: Some(0.5), ..playing() };
        assert_eq!(elapsed_label(&dragging), "1:00");
        assert_eq!(remaining_label(&dragging), "-1:00");
        // at the very end there is nothing left
        assert_eq!(remaining_label(&Bar { drag: Some(1.0), ..playing() }), "-0:00");
        // nothing playing
        assert_eq!(remaining_label(&Bar::new(0.0, 0.0, true)), "");
        // a long track reads with hours
        let long = Bar::new(4_000.0, 8_000.0, true);
        assert_eq!(elapsed_label(&long), "1:06:40");
    }

    #[test]
    fn the_thickness_and_the_knob() {
        let bar = playing();
        assert_eq!(bar_height(false, &bar), BAR_IDLE_H);
        assert_eq!(bar_height(true, &bar), BAR_ACTIVE_H);
        assert_eq!(bar_height(false, &Bar { drag: Some(0.2), ..playing() }), BAR_ACTIVE_H);
        // the knob shows only where a seek is allowed
        assert!(shows_knob(true, &bar));
        assert!(!shows_knob(false, &bar));
        assert!(!shows_knob(true, &Bar { can_seek: false, ..playing() }));
        assert!(shows_knob(false, &Bar { drag: Some(0.3), ..playing() }));
    }

    #[test]
    fn the_volume_bar() {
        assert_eq!(volume_fraction(0.0), 0.0);
        assert_eq!(volume_fraction(50.0), 0.5);
        assert_eq!(volume_fraction(100.0), 1.0);
        assert_eq!(volume_fraction(150.0), 1.0);
        assert_eq!(volume_at(0.0), 0);
        assert_eq!(volume_at(0.5), 50);
        assert_eq!(volume_at(0.334), 33);
        assert_eq!(volume_at(1.0), 100);
        // the icons come from the shared table
        assert_eq!(volume_glyph(0.0), "speaker.slash.fill");
        assert_eq!(volume_glyph(100.0), "speaker.wave.3.fill");
    }

    #[test]
    fn words_and_state() {
        assert_eq!(bar_line(&playing()), "playing · 0:30 of 2:00");
        assert_eq!(bar_line(&Bar { drag: Some(0.5), ..playing() }), "dragging · 1:00 of 2:00");
        assert_eq!(bar_line(&Bar::new(0.0, 0.0, true)), "Nothing playing");
        let state = state(&playing(), 50.0, false);
        assert_eq!(state["fraction"], 0.25);
        assert_eq!(state["elapsed"], "0:30");
        assert_eq!(state["left"], "-1:30");
        assert_eq!(state["dragging"], false);
        assert_eq!(state["canSeek"], true);
        assert_eq!(state["height"], BAR_IDLE_H);
        assert_eq!(state["knob"], false);
        assert_eq!(state["volume"], 50);
        assert_eq!(summary(&playing(), 50.0).len(), 4);
        assert_eq!(summary(&playing(), 50.0)[2].1, "50%");
    }
}
