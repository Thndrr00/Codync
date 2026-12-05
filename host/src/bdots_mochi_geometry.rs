#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/mochi/outfits.ts`: head geometry, projection,
//! eye frames and the body outline. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Exponent of the head's superellipse.
pub const EXP: f64 = 2.7;

/// Tilt of the accessory view.
pub const VIEW_TILT: f64 = -0.3;

/// How much of the head pitch accessories follow.
pub const ACC_PITCH: f64 = 0.4;

/// Eye width, in head radii.
pub const EYE_W: f64 = 0.25;

/// Eye height, in head radii.
pub const EYE_H: f64 = 0.27;

/// Eye separation, in head units.
pub const EYE_SP: f64 = 0.37;

/// Eye pitch offset.
pub const EYE_P: f64 = -0.12;

/// Below this radius the small details are left out.
pub const SIMPLIFY_BELOW_R: f64 = 16.0;

/// Horizontal radius factor of the head.
pub const RX_SCALE: f64 = 1.14;

/// Vertical radius factor of the head.
pub const RY_SCALE: f64 = 0.88;

/// A head's geometry and spring lag (makeHead).
pub fn make_head(radius: f64, yaw: f64, pitch: f64, phys_dx: f64, phys_dy: f64) -> Value {
    json!({
        "R": radius,
        "rx": radius * RX_SCALE,
        "ry": radius * RY_SCALE,
        "yaw": yaw,
        "pitch": pitch,
        "physDx": phys_dx,
        "physDy": phys_dy,
    })
}

/// Radius of the horizontal ring at height y, from -1 to 1 (ringR).
pub fn ring_r(y: f64) -> f64 {
    let a = y.abs().min(1.0);
    (1.0 - a.powf(EXP)).max(0.0).powf(1.0 / EXP)
}

/// Head-local point to body space, with depth (proj).
pub fn proj(head: &Value, x: f64, y: f64, z: f64) -> Value {
    let yaw = head["yaw"].as_f64().unwrap_or(0.0);
    let pitch = head["pitch"].as_f64().unwrap_or(0.0);
    let rx = head["rx"].as_f64().unwrap_or(0.0);
    let ry = head["ry"].as_f64().unwrap_or(0.0);
    let cy = yaw.cos();
    let sy = yaw.sin();
    let x1 = x * cy + z * sy;
    let z1 = -x * sy + z * cy;
    let view = VIEW_TILT + pitch * ACC_PITCH;
    let cp = view.cos();
    let sp = view.sin();
    let y2 = y * cp + z1 * sp;
    let z2 = -y * sp + z1 * cp;
    json!({"x": x1 * rx, "y": -y2 * ry, "z": z2})
}

/// Point on the head at height y and longitude lon (0 faces the viewer).
pub fn surf(y: f64, lon: f64, scale: f64) -> Value {
    let r = ring_r(y) * scale;
    json!([r * lon.sin(), y, r * lon.cos()])
}

/// The visible half of a projected closed ring, left to right (frontSilhouette).
pub fn front_silhouette(points: &[Value]) -> Vec<Value> {
    let count = points.len();
    if count < 2 {
        return points.to_vec();
    }
    let mut min_index = 0;
    let mut max_index = 0;
    for index in 1..count {
        if points[index]["x"].as_f64().unwrap_or(0.0) < points[min_index]["x"].as_f64().unwrap_or(0.0) {
            min_index = index;
        }
        if points[index]["x"].as_f64().unwrap_or(0.0) > points[max_index]["x"].as_f64().unwrap_or(0.0) {
            max_index = index;
        }
    }
    if min_index == max_index {
        return vec![points[min_index].clone()];
    }
    let walk = |step: i64| -> Vec<Value> {
        let mut out = Vec::new();
        let mut index = min_index as i64;
        loop {
            out.push(points[index as usize].clone());
            if index as usize == max_index || out.len() > count {
                break;
            }
            index = (index + step + count as i64) % count as i64;
        }
        out
    };
    let forward = walk(1);
    let backward = walk(-1);
    let depth = |list: &[Value]| -> f64 {
        list.iter().map(|point| point["z"].as_f64().unwrap_or(0.0)).sum::<f64>() / list.len().max(1) as f64
    };
    if depth(&forward) >= depth(&backward) { forward } else { backward }
}

/// Whether an eye is visible at a yaw and pitch.
pub fn eye_visible(yaw: f64, pitch: f64) -> bool {
    yaw.cos() * pitch.cos() > 0.04
}

/// X of an eye at a yaw and pitch.
pub fn eye_x(yaw: f64, pitch: f64, rx: f64) -> f64 {
    yaw.sin() * pitch.cos() * rx
}

/// Y of an eye at a pitch.
pub fn eye_y(pitch: f64, ry: f64) -> f64 {
    -pitch.sin() * ry
}

/// Fore-shortening factor, never below 0.18.
pub fn eye_scale(value: f64) -> f64 {
    value.max(0.18)
}

/// The two eye frames of a head (eyeFrames).
pub fn eye_frames(head: &Value) -> Vec<Value> {
    let yaw = head["yaw"].as_f64().unwrap_or(0.0);
    let pitch = head["pitch"].as_f64().unwrap_or(0.0);
    let rx = head["rx"].as_f64().unwrap_or(0.0);
    let ry = head["ry"].as_f64().unwrap_or(0.0);
    let radius = head["R"].as_f64().unwrap_or(0.0);
    [-1.0, 1.0]
        .iter()
        .map(|side| {
            let eye_yaw = side * EYE_SP + yaw;
            let eye_pitch = EYE_P + pitch;
            let cp = eye_pitch.cos();
            json!({
                "sd": side,
                "visible": eye_visible(eye_yaw, eye_pitch),
                "x": eye_x(eye_yaw, eye_pitch, rx),
                "y": eye_y(eye_pitch, ry),
                "fx": eye_scale(eye_yaw.cos()),
                "fy": eye_scale(cp),
                "w": radius * EYE_W,
                "h": radius * EYE_H,
            })
        })
        .collect()
}

/// Whether small details are left out at a radius.
pub fn simplify_below(radius: f64) -> bool {
    radius < SIMPLIFY_BELOW_R
}

/// One point of the body outline.
pub fn body_outline_point(rx: f64, ry: f64, index: usize, steps: usize) -> (f64, f64) {
    let angle = index as f64 / steps.max(1) as f64 * std::f64::consts::TAU;
    let cosine = angle.cos();
    let sine = angle.sin();
    let exponent = 2.0 / EXP;
    (rx * cosine.signum() * cosine.abs().powf(exponent), ry * sine.signum() * sine.abs().powf(exponent))
}

/// The whole closed body outline (bodyOutline).
pub fn body_outline(rx: f64, ry: f64, steps: usize) -> Vec<Value> {
    (0..=steps)
        .map(|index| {
            let (x, y) = body_outline_point(rx, ry, index, steps);
            json!({"x": x, "y": y})
        })
        .collect()
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(head: &Value, steps: usize) -> Vec<(&'static str, String)> {
    let frames = eye_frames(head);
    vec![
        ("eyes", count_label(frames.len())),
        ("radius", format!("{:.0}", head["R"].as_f64().unwrap_or(0.0))),
        ("points", count_label(steps + 1)),
        ("tilt", format!("{VIEW_TILT}")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head() -> Value {
        make_head(58.0, 0.0, 0.0, 0.0, 0.0)
    }

    #[test]
    fn head_and_rings() {
        assert_eq!(EXP, 2.7);
        assert_eq!(VIEW_TILT, -0.3);
        assert_eq!(ACC_PITCH, 0.4);
        assert_eq!(EYE_W, 0.25);
        assert_eq!(EYE_H, 0.27);
        assert_eq!(EYE_SP, 0.37);
        assert_eq!(EYE_P, -0.12);
        assert_eq!(SIMPLIFY_BELOW_R, 16.0);
        assert_eq!(RX_SCALE, 1.14);
        assert_eq!(RY_SCALE, 0.88);
        let head = head();
        assert_eq!(head["rx"], 58.0 * 1.14);
        assert_eq!(head["ry"], 58.0 * 0.88);
        assert!((ring_r(0.0) - 1.0).abs() < 0.001);
        assert!((ring_r(1.0)).abs() < 0.001);
        assert!(ring_r(0.5) > ring_r(0.8));
        let point = proj(&head, 0.0, 0.0, 0.0);
        assert!(point["x"].as_f64().unwrap_or(1.0).abs() < 0.001);
        let sphere = surf(0.0, 0.0, 1.0);
        assert!((sphere[2].as_f64().unwrap_or(0.0) - 1.0).abs() < 0.001);
    }

    #[test]
    fn silhouettes_and_outlines() {
        let ring = vec![
            json!({"x":0,"y":0,"z":0}),
            json!({"x":-1,"y":0,"z":1}),
            json!({"x":0,"y":0,"z":2}),
            json!({"x":1,"y":0,"z":0}),
        ];
        let front = front_silhouette(&ring);
        assert!(front.len() >= 2);
        assert_eq!(front_silhouette(&[json!({"x":1,"y":1,"z":1})]).len(), 1);
        let outline = body_outline(10.0, 8.0, 96);
        assert_eq!(outline.len(), 97);
        let first = body_outline_point(10.0, 8.0, 0, 96);
        assert!((first.0 - 10.0).abs() < 0.001);
        assert!(first.1.abs() < 0.001);
        assert!(simplify_below(10.0));
        assert!(!simplify_below(16.0));
    }

    #[test]
    fn eyes_and_presentation() {
        let head = head();
        let frames = eye_frames(&head);
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0]["sd"], -1.0);
        assert_eq!(frames[0]["w"], 58.0 * 0.25);
        assert!(eye_visible(0.0, 0.0));
        assert!(!eye_visible(std::f64::consts::PI, 0.0));
        assert_eq!(eye_scale(0.1), 0.18);
        assert_eq!(eye_scale(0.5), 0.5);
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&head, 96).len(), 4);
    }
}
