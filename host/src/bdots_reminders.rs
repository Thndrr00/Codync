#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/reminders/logic.ts` (Apache 2.0):
//! "Lembrar" — the quick times ("in an hour", "tonight", "tomorrow morning"), the custom day and time, the checks
//! the server also makes, and the ISO time with the device's offset it expects.
//!
//! Times are the device's local time, kept as milliseconds since the epoch plus the offset in minutes east of UTC;
//! nothing here reads a clock. "Tonight" is offered only while 19:00 is at least 15 minutes away, and the server
//! refuses more than a year ahead. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The quick times, in the order they are offered.
pub const REMINDER_PRESETS: &[&str] = &["inHour", "tonight", "tomorrowMorning"];

/// "Tonight" is at 19:00.
pub const TONIGHT_HOUR: i64 = 19;

/// "Tomorrow morning" is at 09:00.
pub const MORNING_HOUR: i64 = 9;

/// The minute stepper moves by this much.
pub const MINUTE_STEP: i64 = 15;

/// "Tonight" is offered only while 19:00 is at least this far away.
const TONIGHT_LEAD_MS: i64 = 15 * 60_000;

/// The server refuses more than a year ahead (`when.too_far`).
const MAX_AHEAD_MS: i64 = 365 * 86_400_000;

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 86_400_000;

/// A quick time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReminderPreset {
    InHour,
    Tonight,
    TomorrowMorning,
}

impl ReminderPreset {
    /// The name the app and the server use.
    pub fn as_str(self) -> &'static str {
        match self {
            ReminderPreset::InHour => "inHour",
            ReminderPreset::Tonight => "tonight",
            ReminderPreset::TomorrowMorning => "tomorrowMorning",
        }
    }

    /// A quick time from its name.
    pub fn of(name: &str) -> Option<ReminderPreset> {
        REMINDER_PRESETS.iter().find(|known| **known == name).and_then(|known| match *known {
            "inHour" => Some(ReminderPreset::InHour),
            "tonight" => Some(ReminderPreset::Tonight),
            "tomorrowMorning" => Some(ReminderPreset::TomorrowMorning),
            _ => None,
        })
    }
}

/// A time of day on the device's clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClockTime {
    pub hour: i64,
    pub minute: i64,
}

/// What the server says of a chosen time, checked before asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Ok,
    Past,
    TooFar,
}

impl Check {
    pub fn as_str(self) -> &'static str {
        match self {
            Check::Ok => "ok",
            Check::Past => "past",
            Check::TooFar => "tooFar",
        }
    }
}

/// The epoch millisecond of local midnight for the day `now` falls on.
pub fn day_start(now: i64, offset: i64) -> i64 {
    let local = now + offset * MINUTE_MS;
    let midnight = local - local.rem_euclid(DAY_MS);
    midnight - offset * MINUTE_MS
}

/// That local day at that hour and minute.
fn at_local_day(day: i64, hour: i64, minute: i64) -> i64 {
    day + hour * HOUR_MS + minute * MINUTE_MS
}

/// A quick time from its name, when it is one.
pub fn preset_of(name: &str) -> Option<ReminderPreset> {
    ReminderPreset::of(name)
}

/// When a quick time falls, from `now`; none when it is not offered ("tonight" after 18:45).
pub fn preset_at(preset: ReminderPreset, now: i64, offset: i64) -> Option<i64> {
    match preset {
        ReminderPreset::InHour => {
            let at = now + HOUR_MS;
            Some(at - at.rem_euclid(MINUTE_MS))
        }
        ReminderPreset::Tonight => {
            let at = at_local_day(day_start(now, offset), TONIGHT_HOUR, 0);
            (at - now >= TONIGHT_LEAD_MS).then_some(at)
        }
        ReminderPreset::TomorrowMorning => Some(at_local_day(day_start(now, offset) + DAY_MS, MORNING_HOUR, 0)),
    }
}

/// The quick times offered now, in order, with when each falls.
pub fn reminder_presets(now: i64, offset: i64) -> Vec<(ReminderPreset, i64)> {
    REMINDER_PRESETS
        .iter()
        .filter_map(|name| {
            let preset = ReminderPreset::of(name)?;
            preset_at(preset, now, offset).map(|at| (preset, at))
        })
        .collect()
}

/// Moves a time of day by `minutes`, around the clock (23:45 + 15 = 0:00).
pub fn step_time(time: ClockTime, minutes: i64) -> ClockTime {
    let total = (time.hour * 60 + time.minute + minutes).rem_euclid(1440);
    ClockTime { hour: total / 60, minute: total % 60 }
}

/// The days to pick from: today and the next ones, at local midnight.
pub fn day_choices(now: i64, offset: i64, count: usize) -> Vec<i64> {
    let start = day_start(now, offset);
    (0..count as i64).map(|day| start + day * DAY_MS).collect()
}

/// That day at that time.
pub fn at_day_time(day: i64, time: ClockTime) -> i64 {
    at_local_day(day, time.hour, time.minute)
}

/// Where the custom picker starts: two hours ahead on the hour, or tomorrow at 09:00 when that is late at night.
pub fn default_custom(now: i64, offset: i64) -> (i64, ClockTime) {
    let hour = clock_of(now, offset).hour + 2;
    if hour >= 22 { (1, ClockTime { hour: MORNING_HOUR, minute: 0 }) } else { (0, ClockTime { hour, minute: 0 }) }
}

/// Whole days from today to the day of `at` (0 = today, 1 = tomorrow), in local time.
pub fn day_offset_of(at: i64, now: i64, offset: i64) -> i64 {
    (day_start(at, offset) - day_start(now, offset)) / DAY_MS
}

/// The server's own checks, before asking: in the future, at most a year ahead.
pub fn check_when(at: i64, now: i64) -> Check {
    if at <= now + MINUTE_MS {
        Check::Past
    } else if at - now > MAX_AHEAD_MS {
        Check::TooFar
    } else {
        Check::Ok
    }
}

/// The local date from whole days since the epoch (Howard Hinnant's civil calendar).
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = if shifted >= 0 { shifted } else { shifted - 146_096 } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = if month_part < 10 { month_part + 3 } else { month_part - 9 };
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// `2026-10-17T19:00:00-03:00`: the local time with its offset (minutes east of UTC).
pub fn iso_with_offset(at: i64, offset: i64) -> String {
    let local = at + offset * MINUTE_MS;
    let days = local.div_euclid(DAY_MS);
    let rest = local.rem_euclid(DAY_MS);
    let (year, month, day) = civil_from_days(days);
    let hour = rest / HOUR_MS;
    let minute = (rest % HOUR_MS) / MINUTE_MS;
    let second = (rest % MINUTE_MS) / 1_000;
    let sign = if offset < 0 { '-' } else { '+' };
    let absolute = offset.abs();
    format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}{sign}{:02}:{:02}",
        absolute / 60,
        absolute % 60
    )
}

/// The time of day on the device's clock at `now`.
pub fn clock_of(now: i64, offset: i64) -> ClockTime {
    let rest = (now + offset * MINUTE_MS).rem_euclid(DAY_MS);
    ClockTime { hour: rest / HOUR_MS, minute: (rest % HOUR_MS) / MINUTE_MS }
}

/// A time of day as the picker shows it (`19:00`).
pub fn format_clock(time: ClockTime) -> String {
    format!("{:02}:{:02}", time.hour, time.minute)
}

/// Which friendly text an error code gets (`mobile.remind.error.*`).
pub fn reminder_error_key(code: Option<&str>) -> &'static str {
    match code {
        Some("reminder.no_agent") => "noAgent",
        Some("when.past") => "past",
        Some("when.too_far") => "tooFar",
        Some("reminder.text_required") => "noText",
        _ => "failed",
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_792_287_000_000_i64;
    let offset = -180_i64;
    let days = day_choices(now, offset, 7);
    let tomorrow = preset_at(ReminderPreset::TomorrowMorning, now, offset).unwrap_or(now);
    let stepper = step_time(ClockTime { hour: 23, minute: 45 }, MINUTE_STEP);
    let (default_offset, default_time) = default_custom(now, offset);
    let presets = reminder_presets(now, offset);
    json!({
        "headline": format!("{} quick times · {} days", presets.len(), days.len()),
        "tone": "accent",
        "icon": "bell.badge",
        "presets": presets
            .iter()
            .map(|(preset, at)| json!({ "preset": preset.as_str(), "at": at, "day": day_offset_of(*at, now, offset) }))
            .collect::<Vec<_>>(),
        "offered": REMINDER_PRESETS
            .iter()
            .map(|name| preset_of(name).is_some_and(|preset| preset_at(preset, now, offset).is_some()))
            .collect::<Vec<_>>(),
        "step": { "hour": stepper.hour, "minute": stepper.minute },
        "stepBack": {
            "hour": step_time(ClockTime { hour: 0, minute: 0 }, -MINUTE_STEP).hour,
            "minute": step_time(ClockTime { hour: 0, minute: 0 }, -MINUTE_STEP).minute,
        },
        "days": days,
        "firstDay": at_day_time(days.first().copied().unwrap_or(now), ClockTime { hour: TONIGHT_HOUR, minute: 0 }),
        "default": { "offset": default_offset, "time": { "hour": default_time.hour, "minute": default_time.minute } },
        "tomorrow": day_offset_of(tomorrow, now, offset),
        "checks": {
            "ok": check_when(tomorrow, now).as_str(),
            "past": check_when(now, now).as_str(),
            "tooFar": check_when(now + 400 * DAY_MS, now).as_str(),
        },
        "iso": iso_with_offset(now, offset),
        "clock": format_clock(clock_of(now, offset)),
        "errors": [
            reminder_error_key(Some("reminder.no_agent")),
            reminder_error_key(Some("when.past")),
            reminder_error_key(Some("when.too_far")),
            reminder_error_key(Some("reminder.text_required")),
            reminder_error_key(Some("other")),
        ],
        "line": format!("{} · {}", format_clock(clock_of(now, offset)), iso_with_offset(now, offset)),
        "summary": [
            { "key": "presets", "value": presets.len().to_string() },
            { "key": "days", "value": days.len().to_string() },
            { "key": "clock", "value": format_clock(clock_of(now, offset)) },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_792_287_000_000;
    const OFFSET: i64 = -180;

    #[test]
    fn the_names() {
        assert_eq!(REMINDER_PRESETS.len(), 3);
        assert_eq!((TONIGHT_HOUR, MORNING_HOUR, MINUTE_STEP), (19, 9, 15));
        assert_eq!(preset_of("inHour"), Some(ReminderPreset::InHour));
        assert_eq!(preset_of("tonight"), Some(ReminderPreset::Tonight));
        assert_eq!(preset_of("tomorrowMorning"), Some(ReminderPreset::TomorrowMorning));
        assert_eq!(preset_of("later"), None);
        assert_eq!(ReminderPreset::Tonight.as_str(), "tonight");
        assert_eq!(Check::TooFar.as_str(), "tooFar");
    }

    #[test]
    fn the_quick_times() {
        // 22:30: tonight has passed, the other two are offered
        let presets = reminder_presets(NOW, OFFSET);
        assert_eq!(presets.len(), 2);
        assert_eq!(presets[0].0, ReminderPreset::InHour);
        assert_eq!(presets[0].1, NOW + HOUR_MS);
        assert_eq!(presets[1].0, ReminderPreset::TomorrowMorning);
        assert_eq!(presets[1].1, at_local_day(day_start(NOW, OFFSET) + DAY_MS, 9, 0));
        assert_eq!(preset_at(ReminderPreset::Tonight, NOW, OFFSET), None);
        // mid-afternoon: tonight is offered at 19:00
        let afternoon = at_local_day(day_start(NOW, OFFSET), 15, 0);
        assert_eq!(
            preset_at(ReminderPreset::Tonight, afternoon, OFFSET),
            Some(at_local_day(day_start(NOW, OFFSET), 19, 0))
        );
        // 18:50 is too close
        let late = at_local_day(day_start(NOW, OFFSET), 18, 50);
        assert_eq!(preset_at(ReminderPreset::Tonight, late, OFFSET), None);
        // 18:45 exactly is still offered
        let edge = at_local_day(day_start(NOW, OFFSET), 18, 45);
        assert!(preset_at(ReminderPreset::Tonight, edge, OFFSET).is_some());
    }

    #[test]
    fn the_stepper_and_the_days() {
        assert_eq!(step_time(ClockTime { hour: 23, minute: 45 }, 15), ClockTime { hour: 0, minute: 0 });
        assert_eq!(step_time(ClockTime { hour: 0, minute: 0 }, -15), ClockTime { hour: 23, minute: 45 });
        assert_eq!(step_time(ClockTime { hour: 9, minute: 0 }, 0), ClockTime { hour: 9, minute: 0 });
        let days = day_choices(NOW, OFFSET, 3);
        assert_eq!(days.len(), 3);
        assert_eq!(days[1] - days[0], DAY_MS);
        assert_eq!(at_day_time(days[0], ClockTime { hour: 19, minute: 0 }), days[0] + 19 * HOUR_MS);
        // where the custom picker starts at 22:30: tomorrow at 09:00
        assert_eq!(default_custom(NOW, OFFSET), (1, ClockTime { hour: 9, minute: 0 }));
        // at 09:00: two hours ahead today
        let morning = at_local_day(day_start(NOW, OFFSET), 9, 0);
        assert_eq!(default_custom(morning, OFFSET), (0, ClockTime { hour: 11, minute: 0 }));
        // whole days between
        let tomorrow = at_local_day(day_start(NOW, OFFSET) + DAY_MS, 9, 0);
        assert_eq!(day_offset_of(tomorrow, NOW, OFFSET), 1);
        assert_eq!(day_offset_of(NOW, NOW, OFFSET), 0);
    }

    #[test]
    fn the_checks() {
        let tomorrow = at_local_day(day_start(NOW, OFFSET) + DAY_MS, 9, 0);
        assert_eq!(check_when(tomorrow, NOW), Check::Ok);
        // now, and anything inside the minute, is past
        assert_eq!(check_when(NOW, NOW), Check::Past);
        assert_eq!(check_when(NOW + MINUTE_MS, NOW), Check::Past);
        assert_eq!(check_when(NOW + MINUTE_MS + 1, NOW), Check::Ok);
        // more than a year ahead is refused
        assert_eq!(check_when(NOW + 400 * DAY_MS, NOW), Check::TooFar);
    }

    #[test]
    fn the_iso_time_and_the_errors() {
        assert_eq!(iso_with_offset(NOW, OFFSET), "2026-10-17T22:30:00-03:00");
        assert_eq!(iso_with_offset(NOW, 0), "2026-10-18T01:30:00+00:00");
        assert_eq!(iso_with_offset(NOW, 330), "2026-10-18T07:00:00+05:30");
        assert_eq!(format_clock(clock_of(NOW, OFFSET)), "22:30");
        assert_eq!(clock_of(NOW, OFFSET), ClockTime { hour: 22, minute: 30 });
        assert_eq!(reminder_error_key(Some("reminder.no_agent")), "noAgent");
        assert_eq!(reminder_error_key(Some("when.past")), "past");
        assert_eq!(reminder_error_key(Some("when.too_far")), "tooFar");
        assert_eq!(reminder_error_key(Some("reminder.text_required")), "noText");
        assert_eq!(reminder_error_key(Some("nope")), "failed");
        assert_eq!(reminder_error_key(None), "failed");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["presets"].as_array().unwrap().len(), 2);
        assert_eq!(state["presets"][0]["preset"], "inHour");
        assert_eq!(state["presets"][1]["day"], 1);
        assert_eq!(state["step"], json!({ "hour": 0, "minute": 0 }));
        assert_eq!(state["stepBack"], json!({ "hour": 23, "minute": 45 }));
        assert_eq!(state["days"].as_array().unwrap().len(), 7);
        assert_eq!(state["default"]["offset"], 1);
        assert_eq!(state["checks"]["ok"], "ok");
        assert_eq!(state["iso"], "2026-10-17T22:30:00-03:00");
        assert_eq!(state["clock"], "22:30");
        assert_eq!(state["errors"].as_array().unwrap().len(), 5);
        assert_eq!(state["summary"][0]["key"], "presets");
    }
}
