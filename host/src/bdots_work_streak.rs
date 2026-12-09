#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from two files of Coucou: `NotchBuddy/Sources/App/WorkStreak.swift` — how long a
//! person has been working with their agents without a break, so the mascot gets sleepy after a long
//! stretch and fresh again after a pause — and `NotchBuddy/Sources/CoucouKit/ReviewPolicy.swift`, which
//! decides when the App Store may be asked for a rating.
//!
//! Both are timestamps and counters with no clock of their own: the caller says "now". Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// A pause at least this long is a break: the streak starts over (milliseconds).
pub const BREAK_GAP_MS: u64 = 20 * 60_000;

/// The mascot gets sleepy after this long working (milliseconds).
pub const SLEEPY_AFTER_MS: u64 = 2 * 3_600_000;

/// And very sleepy after this long.
pub const VERY_SLEEPY_AFTER_MS: u64 = 3 * 3_600_000;

/// How sleepy the mascot looks once the first stretch is reached, and once the second is.
pub const SLEEPY: f64 = 0.7;
pub const VERY_SLEEPY: f64 = 1.0;

/// Good moments a Mac needs before the first review ask.
pub const MAC_MOMENTS: u32 = 8;

/// Good moments an iPhone needs before the first review ask.
pub const PHONE_MOMENTS: u32 = 5;

/// Days after the first good moment before anything may be asked (milliseconds).
pub const MIN_DAYS_MS: u64 = 3 * 86_400_000;

/// How a stretch ends.
pub const MOODS: [&str; 3] = ["fresh", "sleepy", "very-sleepy"];

/// A work streak: when it started and when the agents last did something.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Streak {
    pub start: Option<u64>,
    pub last: Option<u64>,
}

impl Streak {
    /// A streak nobody has worked in yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the streak still runs: the agents and the person were both active within the break gap.
    pub fn is_going(&self, now: u64, user_idle_ms: u64) -> bool {
        let Some(last) = self.last else {
            return false;
        };
        self.start.is_some() && now.saturating_sub(last) < BREAK_GAP_MS && user_idle_ms < BREAK_GAP_MS
    }

    /// An agent did something. `user_idle_ms` is how long since the last keyboard or mouse event; a
    /// stretch that had stopped starts again now.
    pub fn activity(&mut self, now: u64, user_idle_ms: u64) {
        if !self.is_going(now, user_idle_ms) {
            self.start = Some(now);
        }
        self.last = Some(now);
    }

    /// How long the current stretch has run, or nothing when it has stopped.
    pub fn worked(&self, now: u64, user_idle_ms: u64) -> Option<u64> {
        if !self.is_going(now, user_idle_ms) {
            return None;
        }
        self.start.map(|start| now.saturating_sub(start))
    }

    /// How sleepy the mascot is, from 0 (fresh) to 1. A stopped stretch gives nothing.
    pub fn tiredness(&self, now: u64, user_idle_ms: u64) -> f64 {
        match self.worked(now, user_idle_ms) {
            None => 0.0,
            Some(worked) if worked >= VERY_SLEEPY_AFTER_MS => VERY_SLEEPY,
            Some(worked) if worked >= SLEEPY_AFTER_MS => SLEEPY,
            Some(_) => 0.0,
        }
    }
}

/// How a level of tiredness reads.
pub fn mood(tiredness: f64) -> &'static str {
    if tiredness >= VERY_SLEEPY {
        MOODS[2]
    } else if tiredness >= SLEEPY {
        MOODS[1]
    } else {
        MOODS[0]
    }
}

/// How long until the mascot gets sleepy, or nothing when it is already.
pub fn until_sleepy(worked: Option<u64>) -> Option<u64> {
    let worked = worked?;
    (worked < SLEEPY_AFTER_MS).then(|| SLEEPY_AFTER_MS - worked)
}

/// The review policy's memory: good moments, when the first came, and which version was asked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Review {
    pub moments: u32,
    pub first_seen: Option<u64>,
    pub asked_version: Option<String>,
}

impl Review {
    /// A policy that has never asked anything.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether now is the time to ask, given how many good moments this platform needs.
    pub fn should_ask(&self, needed: u32, now: u64, version: &str) -> bool {
        self.moments >= needed
            && self.first_seen.is_some_and(|first| now.saturating_sub(first) >= MIN_DAYS_MS)
            && self.asked_version.as_deref() != Some(version)
    }

    /// Records one good moment. Returns true when now is the time to ask; the version is then
    /// remembered and the count starts again.
    pub fn note(&mut self, needed: u32, now: u64, version: &str) -> bool {
        if self.asked_version.as_deref() == Some(version) {
            return false;
        }
        self.first_seen.get_or_insert(now);
        self.moments += 1;
        if !self.should_ask(needed, now, version) {
            return false;
        }
        self.asked_version = Some(version.to_owned());
        self.moments = 0;
        true
    }
}

/// How many good moments a platform needs.
pub fn moments_needed(platform: &str) -> u32 {
    if platform == "phone" { PHONE_MOMENTS } else { MAC_MOMENTS }
}

/// The line a card shows for the streak.
pub fn streak_line(streak: &Streak, now: u64, user_idle_ms: u64) -> String {
    match streak.worked(now, user_idle_ms) {
        None => "Fresh · no stretch running".to_owned(),
        Some(worked) => {
            let minutes = worked / 60_000;
            format!("{} · {minutes} min", mood(streak.tiredness(now, user_idle_ms)))
        }
    }
}

/// The line a card shows for the review ask.
pub fn review_line(review: &Review, needed: u32) -> String {
    if review.asked_version.is_some() {
        return format!("Asked at {}", review.asked_version.clone().unwrap_or_default());
    }
    format!("{} of {needed} moments", review.moments)
}

/// Summary rows for the card.
pub fn summary(streak: &Streak, now: u64, user_idle_ms: u64, needed: u32) -> Vec<(&'static str, String)> {
    vec![
        ("mood", mood(streak.tiredness(now, user_idle_ms)).to_owned()),
        ("worked", crate::bdots_desk::compact_count(streak.worked(now, user_idle_ms).unwrap_or(0) / 60_000)),
        ("break", format!("{} min", BREAK_GAP_MS / 60_000)),
        ("review", format!("{needed} moments")),
    ]
}

/// The state the card reads.
pub fn state(streak: &Streak, review: &Review, now: u64, user_idle_ms: u64) -> Value {
    let needed = MAC_MOMENTS;
    json!({
        "going": streak.is_going(now, user_idle_ms),
        "worked": streak.worked(now, user_idle_ms),
        "tiredness": streak.tiredness(now, user_idle_ms),
        "mood": mood(streak.tiredness(now, user_idle_ms)),
        "untilSleepy": until_sleepy(streak.worked(now, user_idle_ms)),
        "moments": review.moments,
        "needed": needed,
        "asked": review.asked_version,
        "shouldAsk": review.should_ask(needed, now, "2.4.0"),
        "line": streak_line(streak, now, user_idle_ms),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: u64 = 60_000;

    #[test]
    fn constants() {
        assert_eq!(BREAK_GAP_MS, 20 * MIN);
        assert_eq!(SLEEPY_AFTER_MS, 120 * MIN);
        assert_eq!(VERY_SLEEPY_AFTER_MS, 180 * MIN);
        assert_eq!((SLEEPY, VERY_SLEEPY), (0.7, 1.0));
        assert_eq!((MAC_MOMENTS, PHONE_MOMENTS), (8, 5));
        assert_eq!(MIN_DAYS_MS, 3 * 86_400_000);
        assert_eq!(MOODS.len(), 3);
        assert_eq!(Streak::default(), Streak::new());
        assert_eq!(Review::default(), Review::new());
    }

    #[test]
    fn a_stretch_starts_and_runs() {
        let mut streak = Streak::new();
        // nothing yet
        assert!(!streak.is_going(0, 0));
        assert_eq!(streak.worked(0, 0), None);
        // an agent does something
        streak.activity(1_000, 0);
        assert_eq!(streak.start, Some(1_000));
        assert_eq!(streak.last, Some(1_000));
        assert!(streak.is_going(2_000, 0));
        assert_eq!(streak.worked(2_000, 0), Some(1_000));
        // more activity keeps the same start
        streak.activity(10_000, 0);
        assert_eq!(streak.start, Some(1_000));
        assert_eq!(streak.worked(20_000, 0), Some(19_000));
    }

    #[test]
    fn a_break_starts_the_stretch_over() {
        let mut streak = Streak::new();
        streak.activity(0, 0);
        // twenty minutes without agent activity is a break
        let quiet = BREAK_GAP_MS + 1;
        assert!(!streak.is_going(quiet, 0));
        assert_eq!(streak.worked(quiet, 0), None);
        streak.activity(quiet, 0);
        assert_eq!(streak.start, Some(quiet));
        // so is twenty minutes away from the keyboard, even with agents working
        let mut away = Streak::new();
        away.activity(0, 0);
        assert!(away.is_going(MIN, 0));
        assert!(!away.is_going(MIN, BREAK_GAP_MS));
        // exactly at the gap the agent is still going, but the person is not
        assert!(!away.is_going(MIN, BREAK_GAP_MS));
    }

    #[test]
    fn sleepiness_climbs_in_two_steps() {
        let mut streak = Streak::new();
        streak.activity(0, 0);
        // under two hours: fresh
        assert_eq!(streak.tiredness(60 * MIN, 0), 0.0);
        assert_eq!(mood(streak.tiredness(60 * MIN, 0)), "fresh");
        // two hours: sleepy
        assert_eq!(streak.tiredness(SLEEPY_AFTER_MS, 0), SLEEPY);
        assert_eq!(mood(SLEEPY), "sleepy");
        // three hours: very sleepy
        assert_eq!(streak.tiredness(VERY_SLEEPY_AFTER_MS, 0), VERY_SLEEPY);
        assert_eq!(mood(VERY_SLEEPY), "very-sleepy");
        // past three hours it stays at the top
        assert_eq!(streak.tiredness(VERY_SLEEPY_AFTER_MS * 2, 0), VERY_SLEEPY);
    }

    #[test]
    fn a_stopped_stretch_shows_fresh() {
        let streak = Streak::new();
        assert_eq!(streak.tiredness(0, 0), 0.0);
        assert_eq!(streak_line(&streak, 0, 0), "Fresh · no stretch running");
        let mut worked = Streak { start: Some(0), last: Some(0) };
        assert_eq!(worked.tiredness(BREAK_GAP_MS + 1, 0), 0.0);
        // the activity that follows starts again from now, not from the old start
        worked.activity(BREAK_GAP_MS + 1, 0);
        assert_eq!(worked.start, Some(BREAK_GAP_MS + 1));
    }

    #[test]
    fn reading_the_clock_and_the_mood() {
        assert_eq!(mood(0.0), "fresh");
        assert_eq!(mood(0.69), "fresh");
        assert_eq!(mood(0.7), "sleepy");
        assert_eq!(mood(0.99), "sleepy");
        assert_eq!(mood(1.0), "very-sleepy");
        assert_eq!(until_sleepy(None), None);
        assert_eq!(until_sleepy(Some(0)), Some(SLEEPY_AFTER_MS));
        assert_eq!(until_sleepy(Some(60 * MIN)), Some(60 * MIN));
        assert_eq!(until_sleepy(Some(SLEEPY_AFTER_MS)), None);
        assert_eq!(until_sleepy(Some(VERY_SLEEPY_AFTER_MS)), None);
        let mut streak = Streak::new();
        streak.activity(0, 0);
        assert_eq!(streak_line(&streak, 30 * MIN, 0), "fresh · 30 min");
    }

    #[test]
    fn the_review_wait() {
        let mut review = Review::new();
        // no moments yet
        assert!(!review.should_ask(MAC_MOMENTS, 0, "2.4.0"));
        // eight moments on the same day: not yet, three days is the wait
        for index in 0..MAC_MOMENTS {
            review.note(MAC_MOMENTS, index as u64, "2.4.0");
        }
        assert_eq!(review.moments, MAC_MOMENTS);
        assert_eq!(review.first_seen, Some(0));
        assert!(!review.should_ask(MAC_MOMENTS, MIN, "2.4.0"));
        // three days later it is time
        assert!(review.should_ask(MAC_MOMENTS, MIN_DAYS_MS, "2.4.0"));
        // noting that moment asks
        assert!(review.note(MAC_MOMENTS, MIN_DAYS_MS, "2.4.0"));
        assert_eq!(review.asked_version.as_deref(), Some("2.4.0"));
        // and the count starts again
        assert_eq!(review.moments, 0);
    }

    #[test]
    fn one_ask_per_version() {
        let mut review = Review { moments: 0, first_seen: Some(0), asked_version: Some("2.4.0".to_owned()) };
        // already asked for this version: nothing more counts toward it
        for _ in 0..20 {
            assert!(!review.note(MAC_MOMENTS, MIN_DAYS_MS, "2.4.0"));
        }
        assert_eq!(review.moments, 0);
        // the next version starts counting again
        assert!(!review.note(MAC_MOMENTS, MIN_DAYS_MS, "2.5.0"));
        assert_eq!(review.moments, 1);
        assert!(!review.should_ask(MAC_MOMENTS, MIN_DAYS_MS, "2.5.0"));
    }

    #[test]
    fn the_phone_needs_fewer_moments() {
        assert_eq!(moments_needed("phone"), PHONE_MOMENTS);
        assert_eq!(moments_needed("mac"), MAC_MOMENTS);
        assert_eq!(moments_needed(""), MAC_MOMENTS);
        let mut review = Review { moments: PHONE_MOMENTS, first_seen: Some(0), asked_version: None };
        assert!(review.should_ask(PHONE_MOMENTS, MIN_DAYS_MS, "2.4.0"));
        // the same count is not enough for the Mac
        assert!(!review.should_ask(MAC_MOMENTS, MIN_DAYS_MS, "2.4.0"));
    }

    #[test]
    fn words_and_state() {
        let mut streak = Streak::new();
        streak.activity(0, 0);
        let mut review = Review { moments: 3, first_seen: Some(0), asked_version: None };
        assert_eq!(review_line(&review, MAC_MOMENTS), "3 of 8 moments");
        review.asked_version = Some("2.4.0".to_owned());
        assert_eq!(review_line(&review, MAC_MOMENTS), "Asked at 2.4.0");
        let state = state(&streak, &review, 30 * MIN, 0);
        assert_eq!(state["going"], true);
        assert_eq!(state["mood"], "fresh");
        assert_eq!(state["needed"], MAC_MOMENTS);
        assert_eq!(state["line"], "fresh · 30 min");
        assert_eq!(summary(&streak, 30 * MIN, 0, MAC_MOMENTS).len(), 4);
        assert_eq!(summary(&streak, 30 * MIN, 0, MAC_MOMENTS)[1].1, "30");
        assert_eq!(summary(&streak, 30 * MIN, 0, MAC_MOMENTS)[3].1, "8 moments");
    }
}
