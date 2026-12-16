#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/voice.ts` (Apache 2.0): voice messages, the half the web and the phone
//! share (ADR 0100).
//!
//! A message's recording (its clip, its length, its wave, when it expires, whether its words are kept, the text typed
//! beside it); its two halves (what was typed, and the words said, for the player's transcript); the text a list or a
//! quote shows (of a voice message only what was typed, never its words); whether its date passed; its clock ("0:12");
//! the words that stand for it ("voice word", with its time); its length in a message's or a preview's `meta`, and
//! whether that `meta` is a voice one; the path and the URL it plays from, with each part escaped; its wave (the loudness
//! of equal slices, the loudest at 1); whether the composer shows the microphone, and what the first press asks where
//! voice doesn't become text yet; a slip of the finger, the countdown, a take past the longest; and the next speed the
//! player offers.
//!
//! Reuses `bdots_timeline::created_ms` for the expiry and `bdots_voice_gesture::voice_speed_of` for a kept speed. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

use crate::bdots_timeline::created_ms;
use crate::bdots_voice_gesture::voice_speed_of;

/// The longest recording, as the server takes it.
pub const VOICE_MAX_MS: i64 = 5 * 60_000;

/// The clock counts down over the last seconds.
pub const VOICE_COUNTDOWN_MS: i64 = 15_000;

/// Below this a recording is a slip of the finger.
pub const VOICE_MIN_MS: i64 = 700;

/// Bars of the wave sent with a recording.
pub const VOICE_PEAKS: usize = 48;

/// The speeds a voice message plays at, 1x first.
pub const VOICE_SPEEDS: [f64; 3] = [1.0, 1.5, 2.0];

/// A message's voice recording, read the way the server writes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Voice {
    pub clip_id: String,
    pub duration_ms: i64,
    pub peaks: Vec<f64>,
    pub expires_at: Option<String>,
    /// A take with typed text: its words aren't kept.
    pub no_words: bool,
    /// What was typed beside the take.
    pub text: Option<String>,
}

/// A voice message's two halves.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    /// What was typed beside the take, shown above the player.
    pub typed: String,
    /// The words said, for the player's transcript; none when there are none to open.
    pub words: Option<String>,
}

/// Who answers for the workspace's voice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Speaker {
    pub user_id: String,
    pub name: String,
}

/// The workspace's voice switches, as the composer reads them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VoiceSettings {
    /// The workspace's switch for voice messages.
    pub voice_messages: bool,
    /// An older server records only with an engine.
    pub voice_available: bool,
    /// `ready`, `pending` or another; absent from older servers.
    pub speech_state: Option<String>,
    pub speech_owner: Option<Speaker>,
}

/// What the first press of the microphone asks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ask {
    pub is_owner: bool,
    pub owner: Option<Speaker>,
}

/// A message's voice recording; none for any other message.
pub fn voice_of(meta: Option<&Value>) -> Option<Voice> {
    let voice = meta?.get("voice")?;
    if !voice.is_object() {
        return None;
    }
    let clip_id = voice.get("clipId")?.as_str()?.to_owned();
    let duration = voice.get("durationMs")?.as_f64()?;
    let peaks: Vec<f64> = voice
        .get("peaks")
        .and_then(Value::as_array)
        .map(|peaks| peaks.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default();
    let text = voice.get("text").and_then(Value::as_str).filter(|text| !text.is_empty()).map(str::to_owned);
    Some(Voice {
        clip_id,
        duration_ms: duration.round() as i64,
        peaks,
        expires_at: voice.get("expiresAt").and_then(Value::as_str).map(str::to_owned),
        no_words: voice.get("noWords").and_then(Value::as_bool) == Some(true)
            || voice.get("unheard").and_then(Value::as_bool) == Some(true),
        text,
    })
}

/// A voice message's two halves: the text typed beside the take, and the words said. The server writes `body` as the
/// typed text, a blank line, then the words; a body that doesn't start that way is all words.
pub fn voice_parts(body: &str, meta: Option<&Value>) -> Parts {
    let voice = voice_of(meta);
    let typed = voice.as_ref().and_then(|voice| voice.text.clone()).unwrap_or_default();
    if voice.is_some_and(|voice| voice.no_words) {
        return Parts { typed, words: None };
    }
    let words = if typed.is_empty() {
        body.to_owned()
    } else if body == typed {
        String::new()
    } else if let Some(rest) = body.strip_prefix(&format!("{typed}\n\n")) {
        rest.to_owned()
    } else {
        body.to_owned()
    };
    Parts { typed, words: if words.trim().is_empty() { None } else { Some(words) } }
}

/// A message's text where a list or a quote shows it: of a voice message only what was typed beside it.
pub fn listed_text(body: &str, meta: Option<&Value>) -> String {
    match voice_of(meta) {
        Some(voice) => voice.text.unwrap_or_default(),
        None => body.to_owned(),
    }
}

/// Whether its date passed.
pub fn voice_expired(voice: &Voice, now_ms: i64) -> bool {
    voice.expires_at.as_deref().and_then(created_ms).is_some_and(|at| at <= now_ms)
}

/// Its length as a clock: "0:12".
pub fn voice_clock(ms: i64) -> String {
    let seconds = (ms.max(0) as f64 / 1_000.0).round() as i64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// What stands for a voice message where its text would show: the key of "voice word with its time", or the plain one
/// when there is no length.
pub fn voice_word(duration_ms: Option<i64>) -> (&'static str, Option<String>) {
    match duration_ms.filter(|ms| *ms > 0) {
        Some(ms) => ("voice.wordTime", Some(voice_clock(ms))),
        None => ("voice.word", None),
    }
}

/// A voice message's length in a message's `meta` or a list's preview `meta`; none for any other.
pub fn voice_length(meta: Option<&Value>) -> Option<i64> {
    meta?.get("voice")?.get("durationMs")?.as_f64().map(|ms| ms.round() as i64)
}

/// Whether a message's `meta` or a preview's says it is a voice message.
pub fn is_voice_meta(meta: Option<&Value>) -> bool {
    voice_length(meta).is_some()
}

/// A component of a URL, escaped as `encodeURIComponent` does.
pub fn encode_component(text: &str) -> String {
    const KEPT: &str = "-_.!~*'()";
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        let kept = byte.is_ascii_alphanumeric() || KEPT.as_bytes().contains(&byte);
        if kept {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Where a recording plays from, as a path on the server.
pub fn voice_audio_path(org_id: &str, clip_id: &str) -> String {
    format!("/api/app/organizations/{}/voice/{}/audio", encode_component(org_id), encode_component(clip_id))
}

/// Where a recording plays from. `base` is the server for the phone app (empty on the web: the same origin).
pub fn voice_audio_url(base: &str, path: &str) -> String {
    format!("{}{path}", base.trim_end_matches('/'))
}

/// A sound's wave as a voice message draws it: the loudness (RMS) of `bars` equal slices, the loudest one at 1, so a
/// quiet file still shows its shape.
pub fn wave_peaks(samples: &[f64], bars: usize) -> Vec<f64> {
    let count = bars.min(samples.len());
    if count == 0 {
        return Vec::new();
    }
    let levels: Vec<f64> = (0..count)
        .map(|index| {
            let from = index * samples.len() / count;
            let to = (index + 1) * samples.len() / count;
            let slice = samples.get(from..to).unwrap_or_default();
            let sum: f64 = slice.iter().map(|sample| sample * sample).sum();
            (sum / slice.len().max(1) as f64).sqrt()
        })
        .collect();
    let top = levels.iter().copied().fold(0.0_f64, f64::max);
    levels.iter().map(|level| if top > 0.0 { (level / top * 1_000.0).round() / 1_000.0 } else { 0.0 }).collect()
}

/// Whether the composer shows the microphone: the workspace's switch. A server older than `speechState` records only
/// with an engine.
pub fn mic_shown(settings: Option<&VoiceSettings>) -> bool {
    settings.is_some_and(|settings| {
        (settings.speech_state.is_some() || settings.voice_available) && settings.voice_messages
    })
}

/// What the first press of the microphone asks where voice doesn't become text yet: what the owner chose, or who to ask
/// and whether that is me. None: it records.
pub fn voice_setup_ask(settings: Option<&VoiceSettings>, me_id: Option<&str>, fresh: bool) -> Option<Ask> {
    let Some(settings) = settings else { return None };
    let me_id = me_id.filter(|id| !id.is_empty())?;
    if !fresh || settings.speech_state.as_deref().is_none_or(|state| state.is_empty() || state == "ready") {
        return None;
    }
    let owner = settings.speech_owner.clone();
    Some(Ask { is_owner: owner.as_ref().is_some_and(|owner| owner.user_id == me_id), owner })
}

/// Below the shortest take: a slip of the finger.
pub fn is_slip(ms: i64) -> bool {
    ms < VOICE_MIN_MS
}

/// Whether the clock counts down: the last seconds of a take.
pub fn counts_down(ms: i64) -> bool {
    ms <= VOICE_COUNTDOWN_MS
}

/// Whether a take is past the longest the server takes.
pub fn over_max(ms: i64) -> bool {
    ms > VOICE_MAX_MS
}

/// The next speed the player offers, the last wrapping to 1x; an unknown one starts over at 1x.
pub fn next_speed(current: f64) -> f64 {
    let index = VOICE_SPEEDS.iter().position(|speed| *speed == current);
    match index {
        Some(index) => VOICE_SPEEDS[(index + 1) % VOICE_SPEEDS.len()],
        None => 1.0,
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let meta = json!({ "voice": {
        "clipId": "v1",
        "durationMs": 12_000,
        "peaks": [0.2, 0.5, 1.0],
        "expiresAt": "2026-01-20T00:00:00Z",
        "text": "Hola",
    }});
    let taken = voice_of(Some(&meta)).unwrap_or_default();
    let closed = json!({ "voice": { "clipId": "v2", "durationMs": 4_000, "noWords": true, "text": "Solo texto" } });
    let gone = json!({ "voice": { "clipId": "v3", "durationMs": 9_000, "expiresAt": "2025-01-01T00:00:00Z" } });
    let parts = voice_parts("Hola\n\nEsto es lo dicho", Some(&meta));
    let owner = Speaker { user_id: "u9".to_owned(), name: "Ana".to_owned() };
    let settings = VoiceSettings {
        voice_messages: true,
        voice_available: false,
        speech_state: Some("pending".to_owned()),
        speech_owner: Some(owner.clone()),
    };
    let (word_key, word_time) = voice_word(Some(taken.duration_ms));
    let (plain_key, plain_time) = voice_word(None);
    let ask_other = voice_setup_ask(Some(&settings), Some("u1"), true);
    let ask_owner = voice_setup_ask(Some(&settings), Some("u9"), true);
    json!({
        "headline": format!("{} voice · {}", if is_voice_meta(Some(&meta)) { 1 } else { 0 }, voice_clock(taken.duration_ms)),
        "tone": "accent",
        "icon": "waveform",
        "limits": {
            "maxMs": VOICE_MAX_MS,
            "minMs": VOICE_MIN_MS,
            "countdownMs": VOICE_COUNTDOWN_MS,
            "peaks": VOICE_PEAKS,
            "speeds": VOICE_SPEEDS,
        },
        "voice": {
            "clip": taken.clip_id,
            "duration": taken.duration_ms,
            "peaks": taken.peaks,
            "expiresAt": taken.expires_at,
            "noWords": taken.no_words,
            "text": taken.text,
            "clock": voice_clock(taken.duration_ms),
            "expired": voice_expired(&taken, 1_769_000_000_000),
        },
        "closed": {
            "noWords": voice_of(Some(&closed)).map(|voice| voice.no_words),
            "length": voice_length(Some(&closed)),
        },
        "gone": {
            "expired": voice_of(Some(&gone)).map(|voice| voice_expired(&voice, 1_769_000_000_000)),
            "length": voice_length(Some(&gone)),
        },
        "parts": { "typed": parts.typed, "words": parts.words },
        "listed": listed_text("Hola\n\nEsto es lo dicho", Some(&meta)),
        "word": { "key": word_key, "time": word_time },
        "plain": { "key": plain_key, "time": plain_time },
        "store": {
            "path": voice_audio_path("o 1", "c/1"),
            "url": voice_audio_url("https://codync.app/", &voice_audio_path("o1", "v1")),
        },
        "wave": wave_peaks(&[0.0, 0.5, 1.0, 0.5], 2),
        "checks": {
            "slip": is_slip(500),
            "countsDown": counts_down(VOICE_COUNTDOWN_MS),
            "overMax": over_max(VOICE_MAX_MS + 1),
            "next": [next_speed(1.0), next_speed(2.0), next_speed(1.25)],
            "kept": voice_speed_of(Some("1.5")),
            "mic": [mic_shown(Some(&settings)), mic_shown(None)],
            "askOther": ask_other.as_ref().map(|ask| ask.is_owner),
            "askOwner": ask_owner.as_ref().map(|ask| ask.is_owner),
            "askFresh": voice_setup_ask(Some(&settings), Some("u1"), false).is_some(),
            "askReady": voice_setup_ask(
                Some(&VoiceSettings { speech_state: Some("ready".to_owned()), ..settings.clone() }),
                Some("u1"),
                true
            )
            .is_some(),
        },
        "line": format!("{} · {}", voice_clock(taken.duration_ms), parts.typed),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta() -> Value {
        json!({ "voice": {
            "clipId": "v1",
            "durationMs": 12_000,
            "peaks": [0.2, 0.5, 1.0],
            "expiresAt": "2026-01-20T00:00:00Z",
            "text": "Hola",
        }})
    }

    fn settings() -> VoiceSettings {
        VoiceSettings {
            voice_messages: true,
            voice_available: false,
            speech_state: Some("pending".to_owned()),
            speech_owner: Some(Speaker { user_id: "u9".to_owned(), name: "Ana".to_owned() }),
        }
    }

    #[test]
    fn the_recording_and_its_halves() {
        // a message's recording, read as the server writes it
        let voice = voice_of(Some(&meta())).unwrap_or_default();
        assert_eq!(voice.clip_id, "v1");
        assert_eq!(voice.duration_ms, 12_000);
        assert_eq!(voice.peaks, [0.2, 0.5, 1.0]);
        assert_eq!(voice.expires_at.as_deref(), Some("2026-01-20T00:00:00Z"));
        assert!(!voice.no_words);
        assert_eq!(voice.text.as_deref(), Some("Hola"));
        assert_eq!(voice_of(None), None);
        assert_eq!(voice_of(Some(&json!({}))), None);
        assert_eq!(voice_of(Some(&json!({ "voice": "nope" }))), None);
        assert_eq!(voice_of(Some(&json!({ "voice": { "clipId": "v1" } }))), None);
        let unheard = voice_of(Some(&json!({ "voice": { "clipId": "v2", "durationMs": 1, "unheard": true } })));
        assert!(unheard.is_some_and(|voice| voice.no_words));
        // its two halves: what was typed, then the words
        let parts = voice_parts("Hola\n\nEsto es lo dicho", Some(&meta()));
        assert_eq!(parts.typed, "Hola");
        assert_eq!(parts.words.as_deref(), Some("Esto es lo dicho"));
        let only_typed = voice_parts("Hola", Some(&meta()));
        assert_eq!(only_typed.words, None);
        let all_words = voice_parts("Esto es lo dicho", Some(&json!({ "voice": { "clipId": "v3", "durationMs": 1 } })));
        assert_eq!(all_words.typed, "");
        assert_eq!(all_words.words.as_deref(), Some("Esto es lo dicho"));
        let closed = json!({ "voice": { "clipId": "v4", "durationMs": 1, "noWords": true, "text": "Solo texto" } });
        assert_eq!(voice_parts("Solo texto\n\nnada", Some(&closed)).words, None);
        assert_eq!(voice_parts("   ", Some(&json!({ "voice": { "clipId": "v5", "durationMs": 1 } }))).words, None);
        // only what was typed shows in a list or a quote
        assert_eq!(listed_text("Hola\n\nEsto es lo dicho", Some(&meta())), "Hola");
        assert_eq!(listed_text("Texto", None), "Texto");
        // whether its date passed
        assert!(voice_expired(&voice, 1_769_000_000_000));
        assert!(!voice_expired(&voice, 1_700_000_000_000));
        assert!(!voice_expired(&Voice::default(), 1_769_000_000_000));
    }

    #[test]
    fn the_word_and_the_store() {
        // its clock
        assert_eq!(voice_clock(0), "0:00");
        assert_eq!(voice_clock(12_000), "0:12");
        assert_eq!(voice_clock(65_000), "1:05");
        assert_eq!(voice_clock(-5), "0:00");
        // the words that stand for it
        assert_eq!(voice_word(Some(12_000)), ("voice.wordTime", Some("0:12".to_owned())));
        assert_eq!(voice_word(Some(0)), ("voice.word", None));
        assert_eq!(voice_word(None), ("voice.word", None));
        // its length, and whether a meta is a voice one
        assert_eq!(voice_length(Some(&meta())), Some(12_000));
        assert_eq!(voice_length(Some(&json!({ "voice": { "clipId": "v1" } }))), None);
        assert_eq!(voice_length(None), None);
        assert!(is_voice_meta(Some(&meta())));
        assert!(!is_voice_meta(Some(&json!({}))));
        // where it plays from
        assert_eq!(encode_component("o 1"), "o%201");
        assert_eq!(encode_component("c/1"), "c%2F1");
        assert_eq!(encode_component("a-b_c.d!*'()"), "a-b_c.d!*'()");
        assert_eq!(voice_audio_path("o1", "v1"), "/api/app/organizations/o1/voice/v1/audio");
        assert_eq!(
            voice_audio_url("https://codync.app/", "/api/app/organizations/o1/voice/v1/audio"),
            "https://codync.app/api/app/organizations/o1/voice/v1/audio"
        );
        assert_eq!(voice_audio_url("", "/p"), "/p");
    }

    #[test]
    fn the_wave_and_the_microphone() {
        // the wave: equal slices, the loudest at 1
        assert_eq!(wave_peaks(&[0.0, 0.5, 1.0, 0.5], 2), [0.447, 1.0]);
        assert_eq!(wave_peaks(&[0.0, 0.0], 2), [0.0, 0.0]);
        assert_eq!(wave_peaks(&[], 4), Vec::<f64>::new());
        assert_eq!(wave_peaks(&[1.0, 1.0, 1.0], 10).len(), 3);
        // whether the composer shows the microphone
        assert!(mic_shown(Some(&settings())));
        assert!(!mic_shown(None));
        let older = VoiceSettings { speech_state: None, voice_available: true, ..settings() };
        assert!(mic_shown(Some(&older)));
        let off = VoiceSettings { voice_messages: false, ..settings() };
        assert!(!mic_shown(Some(&off)));
        let neither = VoiceSettings { speech_state: None, voice_available: false, ..settings() };
        assert!(!mic_shown(Some(&neither)));
        // what the first press asks
        let ask = voice_setup_ask(Some(&settings()), Some("u1"), true).unwrap_or_default();
        assert!(!ask.is_owner);
        assert_eq!(ask.owner.as_ref().map(|owner| owner.user_id.as_str()), Some("u9"));
        let ask = voice_setup_ask(Some(&settings()), Some("u9"), true).unwrap_or_default();
        assert!(ask.is_owner);
        assert_eq!(voice_setup_ask(Some(&settings()), Some("u1"), false), None);
        assert_eq!(voice_setup_ask(Some(&settings()), None, true), None);
        assert_eq!(voice_setup_ask(Some(&settings()), Some(""), true), None);
        assert_eq!(voice_setup_ask(None, Some("u1"), true), None);
        let ready = VoiceSettings { speech_state: Some("ready".to_owned()), ..settings() };
        assert_eq!(voice_setup_ask(Some(&ready), Some("u1"), true), None);
        let without = VoiceSettings { speech_state: None, ..settings() };
        assert_eq!(voice_setup_ask(Some(&without), Some("u1"), true), None);
        let ownerless = VoiceSettings { speech_owner: None, ..settings() };
        let ask = voice_setup_ask(Some(&ownerless), Some("u1"), true).unwrap_or_default();
        assert!(!ask.is_owner);
        assert_eq!(ask.owner, None);
    }

    #[test]
    fn the_limits_and_the_speeds() {
        assert!(is_slip(VOICE_MIN_MS - 1));
        assert!(!is_slip(VOICE_MIN_MS));
        assert!(counts_down(VOICE_COUNTDOWN_MS));
        assert!(!counts_down(VOICE_COUNTDOWN_MS + 1));
        assert!(over_max(VOICE_MAX_MS + 1));
        assert!(!over_max(VOICE_MAX_MS));
        assert_eq!(next_speed(1.0), 1.5);
        assert_eq!(next_speed(1.5), 2.0);
        assert_eq!(next_speed(2.0), 1.0);
        assert_eq!(next_speed(1.25), 1.0);
        assert_eq!(voice_speed_of(Some("2")), 2.0);
        assert_eq!(voice_speed_of(None), 1.0);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["maxMs"], 300_000);
        assert_eq!(state["limits"]["minMs"], 700);
        assert_eq!(state["limits"]["countdownMs"], 15_000);
        assert_eq!(state["limits"]["peaks"], 48);
        assert_eq!(state["limits"]["speeds"], json!([1.0, 1.5, 2.0]));
        assert_eq!(state["voice"]["clip"], "v1");
        assert_eq!(state["voice"]["clock"], "0:12");
        assert_eq!(state["voice"]["expired"], true);
        assert_eq!(state["voice"]["peaks"], json!([0.2, 0.5, 1.0]));
        assert_eq!(state["closed"]["noWords"], true);
        assert_eq!(state["gone"]["expired"], true);
        assert_eq!(state["parts"]["typed"], "Hola");
        assert_eq!(state["parts"]["words"], "Esto es lo dicho");
        assert_eq!(state["listed"], "Hola");
        assert_eq!(state["word"], json!({ "key": "voice.wordTime", "time": "0:12" }));
        assert_eq!(state["plain"], json!({ "key": "voice.word", "time": null }));
        assert_eq!(state["store"]["path"], "/api/app/organizations/o%201/voice/c%2F1/audio");
        assert_eq!(state["store"]["url"], "https://codync.app/api/app/organizations/o1/voice/v1/audio");
        assert_eq!(state["wave"], json!([0.447, 1.0]));
        assert_eq!(state["checks"]["slip"], true);
        assert_eq!(state["checks"]["countsDown"], true);
        assert_eq!(state["checks"]["overMax"], true);
        assert_eq!(state["checks"]["next"], json!([1.5, 1.0, 1.0]));
        assert_eq!(state["checks"]["kept"], 1.5);
        assert_eq!(state["checks"]["mic"], json!([true, false]));
        assert_eq!(state["checks"]["askOther"], false);
        assert_eq!(state["checks"]["askOwner"], true);
        assert_eq!(state["checks"]["askFresh"], false);
        assert_eq!(state["checks"]["askReady"], false);
        assert_eq!(state["line"], "0:12 · Hola");
    }
}
