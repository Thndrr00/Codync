#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/desktop/main.ts`: canvas sizing, frame pacing and
//! pointer/drag geometry. DPR handling reuses `bdots_mini_bots`. Only `botInsights` calls this.

/// Interval between frames while Mochi is awake (1000/30 ms).
pub const AWAKE_FRAME_MS: f64 = 1000.0 / 30.0;

/// Interval between frames while he is asleep (250 ms).
pub const ASLEEP_FRAME_MS: f64 = 250.0;

/// Fraction of the panel Mochi is drawn at (0.8).
pub const DRAW_SCALE: f64 = 0.8;

/// Largest time step given to the engine (0.05 s).
pub const MAX_DT: f64 = 0.05;

/// Room around the panel before a layer-shell drag is applied (20 px).
pub const DRAG_SLOP: f64 = 20.0;

/// Width Mochi is drawn at (DRAW_W = PANEL_SIZE * 0.8).
pub fn draw_width(panel_size: f64) -> f64 {
    panel_size * DRAW_SCALE
}

/// Margin on each side of the drawn body (SIDE).
pub fn side_margin(panel_size: f64) -> f64 {
    (panel_size - draw_width(panel_size)) / 2.0
}

/// Milliseconds between frames at a sleep state (schedule).
pub fn frame_interval(asleep: bool) -> f64 {
    if asleep { ASLEEP_FRAME_MS } else { AWAKE_FRAME_MS }
}

/// Time until the next frame is due, never negative.
pub fn next_due(last_draw: f64, now: f64, asleep: bool) -> f64 {
    (last_draw + frame_interval(asleep) - now).max(0.0)
}

/// Time step for a frame, clamped to zero and MAX_DT.
pub fn frame_delta(now: f64, last_draw: f64) -> f64 {
    (now - last_draw).max(0.0).min(MAX_DT)
}

/// Backing pixels of the desktop canvas.
pub fn canvas_pixels(panel_size: f64, device_dpr: f64) -> i64 {
    (panel_size * crate::bdots_mini_bots::effective_dpr(device_dpr)).round() as i64
}

/// Pointer in window coordinates, minus the drag offset (local).
pub fn local_point(client_x: f64, client_y: f64, offset_x: f64, offset_y: f64) -> (f64, f64) {
    (client_x - offset_x, client_y - offset_y)
}

/// Whether a frame uses the display's animation clock.
pub fn uses_animation_frame(asleep: bool) -> bool {
    !asleep
}

/// Scheduling mechanism for a frame.
pub fn schedule_kind(asleep: bool) -> &'static str {
    if asleep { "timer" } else { "rAF" }
}

/// Whether a new frame should be scheduled.
pub fn should_schedule(visible: bool, timer_running: bool) -> bool {
    visible && !timer_running
}

/// Whether a drag move is waiting for the animation frame.
pub fn is_move_pending(move_frame: bool, dragging: bool) -> bool {
    move_frame && dragging
}

/// Whether a layer-shell drag is applied to the window (Linux).
pub fn drag_applied(inner_width: f64, panel_size: f64) -> bool {
    inner_width > panel_size + DRAG_SLOP
}

/// Canvas offset from a drag's top-left and origin (setOffset).
pub fn offset_from_top_left(top_left: (f64, f64), origin: (f64, f64), applied: bool) -> (f64, f64) {
    if applied { top_left } else { (top_left.0 - origin.0, top_left.1 - origin.1) }
}

/// State shown by the engine at a frame.
pub fn sleeping_state(sleeping: bool, state: &str) -> &str {
    if sleeping { "sleeping" } else { state }
}

/// Whether a pointer position is recent enough to keep Mochi awake.
pub fn pointer_fresh(now_ms: f64, last_pointer_ms: f64) -> bool {
    now_ms - last_pointer_ms <= crate::bdots_mochi_desktop::POINTER_MEMORY_MS as f64
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(panel_size: f64, asleep: bool, dpr: f64) -> Vec<(&'static str, String)> {
    vec![
        ("panel", format!("{}", panel_size as i64)),
        ("draw", format!("{}", draw_width(panel_size) as i64)),
        ("cadence", format!("{}ms", frame_interval(asleep) as i64)),
        ("pixels", format!("{}", canvas_pixels(panel_size, dpr))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry() {
        assert!((AWAKE_FRAME_MS - 33.333).abs() < 0.01);
        assert_eq!(ASLEEP_FRAME_MS, 250.0);
        assert_eq!(DRAW_SCALE, 0.8);
        assert_eq!(MAX_DT, 0.05);
        assert_eq!(DRAG_SLOP, 20.0);
        assert_eq!(draw_width(120.0), 96.0);
        assert_eq!(side_margin(120.0), 12.0);
        assert_eq!(canvas_pixels(120.0, 3.0), 240);
        assert_eq!(local_point(100.0, 80.0, 10.0, 5.0), (90.0, 75.0));
        assert!(drag_applied(200.0, 120.0));
        assert!(!drag_applied(130.0, 120.0));
        assert_eq!(offset_from_top_left((10.0, 20.0), (4.0, 5.0), false), (6.0, 15.0));
        assert_eq!(offset_from_top_left((10.0, 20.0), (4.0, 5.0), true), (10.0, 20.0));
    }

    #[test]
    fn pacing() {
        assert_eq!(frame_interval(false), AWAKE_FRAME_MS);
        assert_eq!(frame_interval(true), ASLEEP_FRAME_MS);
        assert_eq!(next_due(100.0, 110.0, false), 0.0);
        assert_eq!(next_due(100.0, 100.0, true), 250.0);
        assert!((frame_delta(110.0, 100.0) - 0.01).abs() < 0.0001);
        assert_eq!(frame_delta(1000.0, 0.0), MAX_DT);
        assert_eq!(frame_delta(0.0, 100.0), 0.0);
        assert!(uses_animation_frame(false));
        assert!(!uses_animation_frame(true));
        assert_eq!(schedule_kind(false), "rAF");
        assert_eq!(schedule_kind(true), "timer");
        assert!(should_schedule(true, false));
        assert!(!should_schedule(true, true));
        assert!(!should_schedule(false, false));
    }

    #[test]
    fn state_and_presentation() {
        assert!(is_move_pending(true, true));
        assert!(!is_move_pending(true, false));
        assert_eq!(sleeping_state(true, "working"), "sleeping");
        assert_eq!(sleeping_state(false, "working"), "working");
        assert!(pointer_fresh(1000.0, 0.0));
        assert!(!pointer_fresh(5000.0, 0.0));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(120.0, false, 2.0).len(), 4);
    }
}
