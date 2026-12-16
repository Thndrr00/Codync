#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/upload/sequence.ts`: the upload bar's progress
//! curve, the drop timeline and Mochi's squeeze keyframes. Easing, segmentation and springs come
//! from `bdots_anim`. Only `botInsights` calls this.

/// Width of the reference island (USC.W).
pub const UPLOAD_W: f64 = 640.0;

/// Height of the reference island (USC.ISL_H).
pub const ISLAND_H: f64 = 176.0;

/// Width of the upload card (USC.CARD_W).
pub const CARD_W: f64 = 620.0;

/// Height of the upload card (USC.CARD_H).
pub const CARD_H: f64 = 124.0;

/// Leftmost drop-box centre (USC.FOLLOW_MIN).
pub const FOLLOW_MIN: f64 = 60.0;

/// Rightmost drop-box centre (USC.FOLLOW_MAX).
pub const FOLLOW_MAX: f64 = 580.0;

/// Drop time on the reference timeline (USC.T_DROP).
pub const T_DROP: f64 = 1.95;

/// Start of the suck phase (USC.T_SUCK_START).
pub const T_SUCK_START: f64 = 2.03;

/// End of the suck phase (USC.T_SUCK_END).
pub const T_SUCK_END: f64 = 2.33;

/// Start of the first chew (USC.T_CHEW1).
pub const T_CHEW1: f64 = 2.6;

/// End of the chew phase (USC.T_CHEW_END).
pub const T_CHEW_END: f64 = 2.88;

/// Start of the progress bar (USC.T_PROG_START).
pub const T_PROG_START: f64 = 3.25;

/// Simulation step (USC.DT).
pub const DT: f64 = 1.0 / 240.0;

/// Timeline markers of the drop choreography.
pub const PHASES: [(&str, f64); 7] = [
    ("drop", T_DROP),
    ("suck", T_SUCK_START),
    ("close", 2.42),
    ("chew", T_CHEW1),
    ("shrink", 3.23),
    ("bar", 3.0),
    ("progress", T_PROG_START),
];

/// The upload bar: quick to 60 %, an unhurried middle, then a last push (uploadProgressCurve).
pub fn upload_progress_curve(u: f64) -> f64 {
    use crate::bdots_anim as a;

    let u = a::clamp(u, 0.0, 1.0);
    if u < 0.4 {
        0.6 * a::ease_out(u / 0.4)
    } else if u < 0.85 {
        0.6 + 0.32 * a::ease_in_out((u - 0.4) / 0.45)
    } else {
        0.92 + 0.08 * a::ease_in((u - 0.85) / 0.15)
    }
}

/// Progress of the bar at a time between `start` and `end` (progressAt).
pub fn progress_at(t: f64, start: f64, end: f64) -> f64 {
    if t < start { 0.0 } else { upload_progress_curve(crate::bdots_anim::seg(t, start, end)) }
}

/// Vertical squeeze keyframe between suck end and the first chew (squeezeY).
pub fn squeeze_y(t: f64) -> f64 {
    use crate::bdots_anim as a;

    let (t1, t2, t3) = (T_SUCK_END + 0.07, T_SUCK_END + 0.2, T_CHEW1);
    if t <= T_SUCK_END {
        1.06
    } else if t <= t1 {
        a::lerp(1.06, 0.82, a::ease_out(a::seg(t, T_SUCK_END, t1)))
    } else if t <= t2 {
        a::lerp(0.82, 1.1, a::ease_out(a::seg(t, t1, t2)))
    } else if t <= t3 {
        a::lerp(1.1, 1.0, a::ease_in_out(a::seg(t, t2, t3)))
    } else {
        1.0
    }
}

/// Horizontal squeeze keyframe between suck end and the first chew (squeezeX).
pub fn squeeze_x(t: f64) -> f64 {
    use crate::bdots_anim as a;

    let (t1, t2, t3) = (T_SUCK_END + 0.07, T_SUCK_END + 0.2, T_CHEW1);
    if t <= T_SUCK_END {
        0.97
    } else if t <= t1 {
        a::lerp(0.97, 1.14, a::ease_out(a::seg(t, T_SUCK_END, t1)))
    } else if t <= t2 {
        a::lerp(1.14, 0.95, a::ease_out(a::seg(t, t1, t2)))
    } else if t <= t3 {
        a::lerp(0.95, 1.0, a::ease_in_out(a::seg(t, t2, t3)))
    } else {
        1.0
    }
}

/// Drop-box centre for a pointer position, kept inside the card.
pub fn clamp_follow(pointer: f64) -> f64 {
    crate::bdots_anim::clamp(pointer, FOLLOW_MIN, FOLLOW_MAX)
}

/// Another follow position, centred under the pointer.
pub fn follow_x(pointer: f64) -> f64 {
    clamp_follow(pointer)
}

/// Whether the drop is in its suck phase.
pub fn is_sucking(t: f64) -> bool {
    (T_SUCK_START..=T_SUCK_END).contains(&t)
}

/// Whether the drop is in its chew phase.
pub fn is_chewing(t: f64) -> bool {
    (T_CHEW1..=T_CHEW_END).contains(&t)
}

/// Progress of the drop from the drop time to the suck phase.
pub fn drop_progress(t: f64) -> f64 {
    crate::bdots_anim::seg(t, T_DROP, T_SUCK_START)
}

/// Progress of the bar over its first second.
pub fn bar_progress(t: f64) -> f64 {
    progress_at(t, T_PROG_START, T_PROG_START + 1.0)
}

/// One spring step with the choreography's response and damping.
pub fn spring_step_upload(value: f64, target: f64, velocity: f64, dt: f64) -> (f64, f64) {
    use crate::bdots_anim as a;

    a::spring_step(value, target, velocity, a::spring_omega(a::DEFAULT_RESPONSE), a::DEFAULT_DAMPING, dt)
}

/// Entry time of the drop: 0.40 s of following before it lands.
pub fn entry_offset() -> f64 {
    T_DROP - 0.4
}

/// Phase of the choreography at a time on the reference timeline.
pub fn phase_at(t: f64) -> &'static str {
    if t < T_DROP {
        "before"
    } else if t < T_SUCK_START {
        "drop"
    } else if t <= T_SUCK_END {
        "suck"
    } else if t < T_CHEW1 {
        "close"
    } else if t <= T_CHEW_END {
        "chew"
    } else if t < T_PROG_START {
        "shrink"
    } else if t < T_PROG_START + 1.0 {
        "bar"
    } else {
        "done"
    }
}

/// Number of timeline markers.
pub fn phase_count() -> usize {
    PHASES.len()
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(t: f64) -> Vec<(&'static str, String)> {
    vec![
        ("markers", count_label(phase_count())),
        (
            "progress",
            format!(
                "{:.0}%",
                upload_progress_curve(crate::bdots_anim::seg(t, T_PROG_START, T_PROG_START + 1.0)) * 100.0
            ),
        ),
        ("phase", phase_at(t).to_owned()),
        ("step", format!("{DT:.4}")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_and_timeline() {
        assert_eq!(UPLOAD_W, 640.0);
        assert_eq!(ISLAND_H, 176.0);
        assert_eq!(CARD_W, 620.0);
        assert_eq!(CARD_H, 124.0);
        assert_eq!(PHASES.len(), 7);
        assert_eq!(phase_count(), 7);
        assert_eq!(entry_offset(), 1.55);
        assert_eq!(phase_at(0.0), "before");
        assert_eq!(phase_at(2.0), "drop");
        assert_eq!(phase_at(2.1), "suck");
        assert_eq!(phase_at(2.7), "chew");
        assert_eq!(phase_at(5.0), "done");
    }

    #[test]
    fn progress_curve() {
        assert_eq!(upload_progress_curve(0.0), 0.0);
        assert_eq!(upload_progress_curve(1.0), 1.0);
        assert!(upload_progress_curve(0.4) > 0.5);
        assert!(upload_progress_curve(0.5) > upload_progress_curve(0.4));
        assert_eq!(progress_at(3.0, T_PROG_START, 4.25), 0.0);
        assert_eq!(progress_at(4.25, T_PROG_START, 4.25), 1.0);
        assert_eq!(bar_progress(3.0), 0.0);
        assert!(drop_progress(2.0) > 0.0);
        assert_eq!(drop_progress(1.0), 0.0);
    }

    #[test]
    fn squeeze_and_follow() {
        assert_eq!(squeeze_y(2.0), 1.06);
        assert_eq!(squeeze_x(2.0), 0.97);
        assert_eq!(squeeze_y(3.0), 1.0);
        assert_eq!(squeeze_x(3.0), 1.0);
        assert!(squeeze_y(2.35) < 1.06);
        assert_eq!(clamp_follow(0.0), FOLLOW_MIN);
        assert_eq!(clamp_follow(1000.0), FOLLOW_MAX);
        assert_eq!(follow_x(320.0), 320.0);
        assert!(is_sucking(2.1));
        assert!(!is_sucking(2.5));
        assert!(is_chewing(2.7));
        assert!(!is_chewing(2.5));
    }

    #[test]
    fn presentation() {
        let (value, velocity) = spring_step_upload(0.0, 1.0, 0.0, DT);
        assert!(value > 0.0 && velocity > 0.0);
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(3.5).len(), 4);
    }
}
