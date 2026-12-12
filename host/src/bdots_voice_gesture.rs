#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/voice/logic.ts` (Apache 2.0): voice messages on
//! the phone, the part with no device in it — how a recording's gestures read, how levels become a wave, when the clock
//! counts down, and how an upload retries.
//!
//! A press records after a hold; sliding left deletes and up locks. Levels from the recorder's decibels become square
//! cells, and a played wave leaves room for its handle so it never covers a column. Only `botInsights` uses this.
//!
//! `bdots_voice_*` own what the voice assistant answers; `bdots_chat_pull` owns the message swipe.

use serde_json::{Value, json};

/// How long a press is held before it records.
pub const HOLD_MS: i64 = 220;

/// The take's start sound rings for under this long.
pub const START_SOUND_MS: i64 = 90;

/// How far left deletes.
pub const CANCEL_X: f64 = -110.0;

/// How far up locks.
pub const LOCK_Y: f64 = -70.0;

/// The wave's square cell.
pub const WAVE_CELL: f64 = 4.0;

/// The wave's column pitch.
pub const WAVE_PITCH: f64 = 6.0;

/// The square handle a played wave moves by.
pub const WAVE_HANDLE: f64 = 8.0;

/// The longest a voice message runs.
pub const VOICE_MAX_MS: i64 = 5 * 60_000;

/// The clock counts down over the last seconds.
pub const VOICE_COUNTDOWN_MS: i64 = 15_000;

/// Below this a recording is a slip of the finger.
pub const VOICE_MIN_MS: i64 = 700;

/// The player's speeds.
pub const VOICE_SPEEDS: &[f64] = &[1.0, 1.5, 2.0];

/// A played wave's columns and where the first starts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Played {
    pub count: usize,
    pub start: f64,
}

/// The room a played wave leaves around its handle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Room {
    pub left: f64,
    pub width: f64,
}

/// An upload's form, besides the recording itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Send {
    pub duration_ms: u64,
    pub peaks: Vec<f64>,
    pub client_id: String,
    pub thread_id: Option<String>,
    pub reply_to: Option<String>,
    pub language: Option<String>,
    pub text: Option<String>,
    pub artifact_ids: Vec<String>,
}

/// Whether the recorder still has to be prepared: Android's refuses a second prepare.
pub fn must_prepare(os: &str, can_record: bool) -> bool {
    os != "android" || !can_record
}

/// A level from 0 to 1 from the recorder's decibels; below -50 is silence.
pub fn level_of(db: Option<f64>) -> f64 {
    let Some(db) = db.filter(|db| db.is_finite()) else { return 0.04 };
    ((db + 50.0) / 50.0).clamp(0.04, 1.0)
}

/// A number in thousandths.
fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// `levels` in `n` bars, each the loudest of its stretch.
pub fn peaks_of(levels: &[f64], n: usize) -> Vec<f64> {
    if levels.is_empty() {
        return Vec::new();
    }
    if levels.len() <= n {
        return levels.iter().map(|level| round3(*level)).collect();
    }
    let mut out = Vec::with_capacity(n);
    for index in 0..n {
        let from = index * levels.len() / n;
        let to = (from + 1).max((index + 1) * levels.len() / n);
        let mut top: f64 = 0.0;
        for value in &levels[from..to.min(levels.len())] {
            top = top.max(*value);
        }
        out.push(round3(top));
    }
    out
}

/// How many columns fit in `width`.
pub fn columns_in(width: f64) -> usize {
    (((width + WAVE_PITCH - WAVE_CELL) / WAVE_PITCH).floor() as i64).max(1) as usize
}

/// A played wave's columns on `width`: how many, and where the first starts.
pub fn played_columns(width: f64) -> Played {
    let count = columns_in(width - 2.0 * (WAVE_HANDLE + 2.0));
    Played { count, start: ((width - (count as f64 * WAVE_PITCH - (WAVE_PITCH - WAVE_CELL))) / 2.0).round() }
}

/// Where a played wave's handle starts at `progress`: flush with its left end at 0:00, its right at the end.
pub fn handle_at(progress: f64, width: f64, handle: Option<f64>) -> f64 {
    progress * (width - handle.unwrap_or(WAVE_HANDLE))
}

/// The whole columns a played wave leaves out around its handle, `room` clear on each side.
pub fn handle_room(x: f64, start: f64, room: f64) -> Room {
    let from = ((x - room - WAVE_CELL - start) / WAVE_PITCH).floor() + 1.0;
    let to = ((x + WAVE_HANDLE + room - start) / WAVE_PITCH).ceil() - 1.0;
    if to < from {
        return Room { left: 0.0, width: 0.0 };
    }
    let left = start + from * WAVE_PITCH;
    Room { left, width: start + to * WAVE_PITCH + WAVE_CELL - left }
}

/// Where `x` falls on a played wave `width` wide: the handle's middle there, up to 0.999 at the end.
pub fn wave_at(x: f64, width: f64, handle: Option<f64>) -> f64 {
    let handle = handle.unwrap_or(WAVE_HANDLE);
    ((x - handle / 2.0) / (width - handle)).clamp(0.0, 0.999)
}

/// A finger's position during a hold: what it asks for now.
pub fn slide_intent(dx: f64, dy: f64) -> Option<&'static str> {
    if dx <= CANCEL_X {
        return Some("cancel");
    }
    if dy <= LOCK_Y { Some("lock") } else { None }
}

/// What the clock shows: seconds left near the limit, else nothing.
pub fn seconds_left(ms: i64) -> Option<u64> {
    let left = VOICE_MAX_MS - ms;
    if left <= VOICE_COUNTDOWN_MS { Some((((left as f64) / 1000.0).ceil().max(0.0)) as u64) } else { None }
}

/// The next player speed, round again.
pub fn next_speed(speed: f64) -> f64 {
    match VOICE_SPEEDS.iter().position(|known| *known == speed) {
        Some(at) => VOICE_SPEEDS[(at + 1) % VOICE_SPEEDS.len()],
        None => 1.0,
    }
}

/// A speed as a device kept it: one of the speeds, anything else 1×.
pub fn voice_speed_of(kept: Option<&str>) -> f64 {
    let kept = kept.and_then(|text| text.parse::<f64>().ok());
    kept.filter(|kept| VOICE_SPEEDS.contains(kept)).unwrap_or(1.0)
}

/// Waits between upload tries, while the phone has no way through.
pub fn retry_delay_ms(attempt: usize) -> i64 {
    [2_000, 5_000, 15_000, 30_000][attempt.min(3)]
}

/// An answer to an upload: done, wait and try again, or never going to work.
pub fn upload_verdict(status: u16) -> &'static str {
    if (200..300).contains(&status) {
        return "done";
    }
    if status == 408 || status == 429 || status >= 500 { "retry" } else { "refused" }
}

/// The upload's form fields besides the recording; an older server ignores the extras.
pub fn voice_fields(send: &Send) -> Vec<(String, String)> {
    let mut fields = vec![
        ("durationMs".to_owned(), send.duration_ms.to_string()),
        ("peaks".to_owned(), serde_json::to_string(&send.peaks).unwrap_or_default()),
        ("clientId".to_owned(), send.client_id.clone()),
    ];
    if let Some(thread) = &send.thread_id {
        fields.push(("threadId".to_owned(), thread.clone()));
    }
    if let Some(reply) = &send.reply_to {
        fields.push(("replyTo".to_owned(), reply.clone()));
    }
    if let Some(language) = &send.language {
        fields.push(("language".to_owned(), language.clone()));
    }
    if let Some(text) = send.text.as_deref().filter(|text| !text.trim().is_empty()) {
        fields.push(("text".to_owned(), text.to_owned()));
    }
    if !send.artifact_ids.is_empty() {
        fields.push(("attachments".to_owned(), serde_json::to_string(&send.artifact_ids).unwrap_or_default()));
    }
    fields
}

/// The state the card reads.
pub fn view() -> Value {
    let levels = vec![0.1, 0.9, 0.4, 0.7, 0.2, 0.8];
    let peaks = peaks_of(&levels, 3);
    let played = played_columns(320.0);
    let room = handle_room(60.0, played.start, 2.0);
    let send = Send {
        duration_ms: 12_400,
        peaks: peaks.clone(),
        client_id: "c1".to_owned(),
        text: Some("  hi  ".to_owned()),
        artifact_ids: vec!["a1".to_owned()],
        ..Send::default()
    };
    let fields = voice_fields(&send);
    json!({
        "headline": format!("{:.0}ms hold · {} columns", HOLD_MS as f64, played.count),
        "tone": "accent",
        "icon": "mic",
        "prepare": { "ios": must_prepare("ios", true), "android": must_prepare("android", false), "ready": must_prepare("android", true) },
        "levels": { "silence": level_of(Some(-60.0)), "loud": level_of(Some(0.0)), "none": level_of(None) },
        "peaks": peaks,
        "played": { "count": played.count, "start": played.start },
        "handle": { "start": handle_at(0.0, 320.0, None), "end": handle_at(1.0, 320.0, None) },
        "room": { "left": room.left, "width": room.width },
        "wave": { "start": wave_at(0.0, 320.0, None), "middle": wave_at(160.0, 320.0, None), "end": wave_at(400.0, 320.0, None) },
        "slide": { "cancel": slide_intent(CANCEL_X, 0.0), "lock": slide_intent(0.0, LOCK_Y), "none": slide_intent(0.0, 0.0) },
        "clock": { "near": seconds_left(VOICE_MAX_MS - 10_000), "far": seconds_left(VOICE_MAX_MS - 20_000), "over": seconds_left(VOICE_MAX_MS + 5_000) },
        "speed": { "next": next_speed(1.0), "last": next_speed(2.0), "kept": voice_speed_of(Some("1.5")) },
        "retry": [retry_delay_ms(0), retry_delay_ms(1), retry_delay_ms(9)],
        "verdict": { "ok": upload_verdict(202), "slow": upload_verdict(429), "gone": upload_verdict(404) },
        "fields": fields.iter().map(|(key, value)| json!({ "key": key, "value": value })).collect::<Vec<_>>(),
        "handles": { "cell": WAVE_CELL, "pitch": WAVE_PITCH, "handle": WAVE_HANDLE },
        "limits": { "max": VOICE_MAX_MS, "countdown": VOICE_COUNTDOWN_MS, "min": VOICE_MIN_MS },
        "speeds": VOICE_SPEEDS,
        "line": format!("{} fields · {:.2} wave", fields.len(), wave_at(160.0, 320.0, None)),
        "summary": [
            { "key": "played", "value": played.count.to_string() },
            { "key": "retry", "value": retry_delay_ms(0).to_string() },
            { "key": "fields", "value": fields.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!((HOLD_MS, START_SOUND_MS), (220, 90));
        assert_eq!((CANCEL_X, LOCK_Y), (-110.0, -70.0));
        assert_eq!((WAVE_CELL, WAVE_PITCH, WAVE_HANDLE), (4.0, 6.0, 8.0));
        assert_eq!((VOICE_MAX_MS, VOICE_COUNTDOWN_MS, VOICE_MIN_MS), (300_000, 15_000, 700));
        assert_eq!(VOICE_SPEEDS, [1.0, 1.5, 2.0]);
    }

    #[test]
    fn preparing_and_levels() {
        assert!(must_prepare("ios", true));
        // Android, with the recorder ready, needn't prepare again
        assert!(!must_prepare("android", true));
        assert!(must_prepare("android", false));
        // below -50 is silence
        assert_eq!(level_of(Some(-60.0)), 0.04);
        assert_eq!(level_of(Some(0.0)), 1.0);
        assert_eq!(level_of(Some(-25.0)), 0.5);
        assert_eq!(level_of(None), 0.04);
        assert_eq!(level_of(Some(f64::NAN)), 0.04);
    }

    #[test]
    fn the_peaks() {
        assert!(peaks_of(&[], 48).is_empty());
        // few levels: as they are, in thousandths
        assert_eq!(peaks_of(&[0.12345, 0.5], 48), [0.123, 0.5]);
        // many: each bar the loudest of its stretch
        assert_eq!(peaks_of(&[0.1, 0.9, 0.4, 0.7, 0.2, 0.8], 3), [0.9, 0.7, 0.8]);
        assert_eq!(peaks_of(&[0.2; 10], 2), [0.2, 0.2]);
    }

    #[test]
    fn the_wave_grid() {
        // a track 320 wide fits (320 + 2) / 6 columns
        assert_eq!(columns_in(320.0), 53);
        assert_eq!(columns_in(0.0), 1);
        let played = played_columns(320.0);
        assert_eq!(played.count, columns_in(320.0 - 20.0));
        // the handle's room and two at each end are left out
        assert!(played.start > 0.0);
        assert_eq!(played.start.fract(), 0.0);
        // the handle travels from the left end to the right
        assert_eq!(handle_at(0.0, 320.0, None), 0.0);
        assert_eq!(handle_at(1.0, 320.0, None), 312.0);
        assert_eq!(handle_at(0.5, 320.0, None), 156.0);
        // where the handle is: the handle's middle, up to 0.999
        assert_eq!(wave_at(4.0, 320.0, None), 0.0);
        assert_eq!(wave_at(160.0, 320.0, None), 0.5);
        assert_eq!(wave_at(400.0, 320.0, None), 0.999);
    }

    #[test]
    fn the_room_around_the_handle() {
        // a handle at 60 leaves the columns it covers out
        let room = handle_room(60.0, 20.0, 2.0);
        assert!(room.width > 0.0);
        assert!(room.left >= 20.0);
        // the room covers whole columns: its ends sit on the pitch
        assert_eq!((room.left - 20.0) % WAVE_PITCH, 0.0);
        assert_eq!((room.left + room.width - 20.0) % WAVE_PITCH, WAVE_CELL);
    }

    #[test]
    fn the_slide() {
        assert_eq!(slide_intent(-120.0, 0.0), Some("cancel"));
        assert_eq!(slide_intent(0.0, -80.0), Some("lock"));
        // left wins over up
        assert_eq!(slide_intent(-120.0, -80.0), Some("cancel"));
        assert_eq!(slide_intent(-50.0, -20.0), None);
    }

    #[test]
    fn the_clock_and_the_speeds() {
        // a countdown near the end, nothing before it
        assert_eq!(seconds_left(VOICE_MAX_MS - 10_000), Some(10));
        assert_eq!(seconds_left(VOICE_MAX_MS - 20_000), None);
        assert_eq!(seconds_left(VOICE_MAX_MS - 500), Some(1));
        assert_eq!(seconds_left(VOICE_MAX_MS), Some(0));
        assert_eq!(seconds_left(VOICE_MAX_MS + 5_000), Some(0));
        // the speeds, round
        assert_eq!(next_speed(1.0), 1.5);
        assert_eq!(next_speed(1.5), 2.0);
        assert_eq!(next_speed(2.0), 1.0);
        assert_eq!(next_speed(3.0), 1.0);
        assert_eq!(voice_speed_of(Some("1.5")), 1.5);
        assert_eq!(voice_speed_of(Some("3")), 1.0);
        assert_eq!(voice_speed_of(None), 1.0);
    }

    #[test]
    fn the_uploads() {
        assert_eq!(retry_delay_ms(0), 2_000);
        assert_eq!(retry_delay_ms(1), 5_000);
        assert_eq!(retry_delay_ms(2), 15_000);
        assert_eq!(retry_delay_ms(3), 30_000);
        assert_eq!(retry_delay_ms(9), 30_000);
        assert_eq!(upload_verdict(202), "done");
        assert_eq!(upload_verdict(200), "done");
        assert_eq!(upload_verdict(408), "retry");
        assert_eq!(upload_verdict(429), "retry");
        assert_eq!(upload_verdict(503), "retry");
        assert_eq!(upload_verdict(404), "refused");
        assert_eq!(upload_verdict(400), "refused");
    }

    #[test]
    fn the_form_fields() {
        let send = Send {
            duration_ms: 12_400,
            peaks: vec![0.1, 0.2],
            client_id: "c1".to_owned(),
            thread_id: Some("t1".to_owned()),
            reply_to: Some("m1".to_owned()),
            language: Some("fr".to_owned()),
            text: Some("  hi  ".to_owned()),
            artifact_ids: vec!["a1".to_owned()],
        };
        let fields = voice_fields(&send);
        let keys: Vec<&str> = fields.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(keys, ["durationMs", "peaks", "clientId", "threadId", "replyTo", "language", "text", "attachments"]);
        assert_eq!(fields[0].1, "12400");
        assert_eq!(fields[1].1, "[0.1,0.2]");
        assert_eq!(fields[6].1, "  hi  ");
        assert_eq!(fields[7].1, "[\"a1\"]");
        // a bare send: three fields, and a blank text is no field
        let bare = Send {
            text: Some("   ".to_owned()),
            ..Send { duration_ms: 1, peaks: vec![], client_id: "c1".to_owned(), ..Send::default() }
        };
        assert_eq!(voice_fields(&bare).len(), 3);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["prepare"]["ios"], true);
        assert_eq!(state["prepare"]["ready"], false);
        assert_eq!(state["levels"]["silence"], 0.04);
        assert_eq!(state["peaks"], json!([0.9, 0.7, 0.8]));
        assert_eq!(state["wave"]["middle"], 0.5);
        assert_eq!(state["slide"]["cancel"], "cancel");
        assert_eq!(state["clock"]["far"], Value::Null);
        assert_eq!(state["speed"]["next"], 1.5);
        assert_eq!(state["retry"][2], 30_000);
        assert_eq!(state["verdict"]["slow"], "retry");
        assert_eq!(state["fields"].as_array().unwrap().len(), 5);
        assert_eq!(state["summary"][0]["key"], "played");
    }
}
