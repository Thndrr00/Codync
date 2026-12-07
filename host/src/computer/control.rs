//! Who drives the computer: a bot that asks for help, the person who takes the wheel, and the
//! release that gives it back. The state machine here is pure (no I/O): every transition is
//! returned once, so the caller records each event exactly once, and an expired lease never keeps
//! the bot waiting.

use serde_json::{Value, json};
use std::sync::Mutex;

/// How long a person keeps the computer before the bot gets it back, unless they hand it back sooner.
pub const HOLD_MS: i64 = 10 * 60 * 1000;
/// How long a bot's help request waits for a person.
pub const REQUEST_MS: i64 = 30 * 60 * 1000;

/// The three things that happen around a human takeover, named as OpenBot names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The bot hit a step only a person can do and asked for help.
    HelpRequested,
    /// A person took control of the computer.
    ControlTaken,
    /// The person handed control back (or their lease ended).
    ControlReleased,
}

impl Event {
    pub const fn name(self) -> &'static str {
        match self {
            Self::HelpRequested => "computer.help_requested",
            Self::ControlTaken => "computer.control_taken",
            Self::ControlReleased => "computer.control_released",
        }
    }

    /// Whether the person, not the bot, is the actor of this event.
    pub const fn by_person(self) -> bool {
        !matches!(self, Self::HelpRequested)
    }
}

/// A bot's open help request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: String,
    pub bot: String,
    pub conversation: String,
    pub reason: String,
    pub url: Option<String>,
    pub requested_at: i64,
    pub expires_at: i64,
}

/// One transition, to be recorded and shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transition {
    pub event: Event,
    pub bot: String,
    pub conversation: String,
    pub request_id: String,
    pub at: i64,
}

/// The person currently driving.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Holder {
    bot: String,
    conversation: String,
    request_id: String,
    since: i64,
    until: i64,
}

#[derive(Default)]
struct State {
    request: Option<Request>,
    holder: Option<Holder>,
}

/// The takeover state of one computer.
#[derive(Default)]
pub struct Takeover {
    state: Mutex<State>,
}

impl Takeover {
    /// The bot asks for help in `conversation`. Returns the event once: a repeated request while
    /// one waits changes nothing and emits nothing.
    pub fn request(
        &self,
        bot: &str,
        conversation: &str,
        request_id: &str,
        reason: &str,
        url: Option<&str>,
        now: i64,
    ) -> Option<Transition> {
        let mut state = self.lock();
        if state.request.as_ref().is_some_and(|open| open.expires_at > now) {
            // One request waits at a time, and a retry of it is the same event, not a new one.
            return None;
        }
        state.request = Some(Request {
            id: request_id.to_owned(),
            bot: bot.to_owned(),
            conversation: conversation.to_owned(),
            reason: reason.to_owned(),
            url: url.map(str::to_owned),
            requested_at: now,
            expires_at: now + REQUEST_MS,
        });
        Some(Transition {
            event: Event::HelpRequested,
            bot: bot.to_owned(),
            conversation: conversation.to_owned(),
            request_id: request_id.to_owned(),
            at: now,
        })
    }

    /// A person takes the wheel: only while a request waits. Returns the event once.
    pub fn take(&self, now: i64) -> Option<Transition> {
        let mut state = self.lock();
        let request = state.request.take().filter(|request| request.expires_at > now)?;
        state.holder = Some(Holder {
            bot: request.bot.clone(),
            conversation: request.conversation.clone(),
            request_id: request.id.clone(),
            since: now,
            until: now + HOLD_MS,
        });
        Some(Transition {
            event: Event::ControlTaken,
            bot: request.bot,
            conversation: request.conversation,
            request_id: request.id,
            at: now,
        })
    }

    /// The person hands the computer back. Returns the event once; an already expired lease counts
    /// as released too, so a stale lease never blocks.
    pub fn release(&self, now: i64) -> Option<Transition> {
        let mut state = self.lock();
        let holder = state.holder.take()?;
        Some(Transition {
            event: Event::ControlReleased,
            bot: holder.bot,
            conversation: holder.conversation,
            request_id: holder.request_id,
            at: now.min(holder.until),
        })
    }

    /// Ends the person's lease when its time is up, so the sweep records the release exactly once.
    /// Blocking never waits for it: [`Self::held`] already treats an ended lease as over.
    pub fn expire(&self, now: i64) -> Option<Transition> {
        if !self.expired(now) {
            return None;
        }
        self.release(now)
    }

    fn expired(&self, now: i64) -> bool {
        self.lock().holder.as_ref().is_some_and(|holder| holder.until <= now)
    }

    /// Whether a person holds the computer at `now`; an ended lease is already over.
    pub fn held(&self, now: i64) -> bool {
        self.lock().holder.as_ref().is_some_and(|holder| holder.until > now)
    }

    /// The sentence a bot gets while a person drives, or `None` when the bot may act.
    pub fn refusal(&self, now: i64) -> Option<&'static str> {
        self.held(now).then_some(
            "A person is using the computer right now. Wait until they hand it back, or ask them what to do.",
        )
    }

    /// What clients show: who drives, since when, until when, and the open request.
    pub fn state(&self, now: i64) -> Value {
        let state = self.lock();
        let holder = state.holder.as_ref().filter(|holder| holder.until > now);
        let request = state.request.as_ref().filter(|request| request.expires_at > now);
        json!({
            "holder": if holder.is_some() { "person" } else { "bot" },
            "since": holder.map(|holder| holder.since),
            "expiresAt": holder.map(|holder| holder.until),
            "requested": request.is_some(),
            "request": request.map(|request| json!({
                "id": request.id,
                "botId": request.bot,
                "conversation": request.conversation,
                "reason": request.reason,
                "url": request.url,
                "requestedAt": request.requested_at,
                "expiresAt": request.expires_at,
            })),
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_event_is_emitted_once() {
        let takeover = Takeover::default();
        let asked = takeover.request("b1", "b1", "r1", "log in", None, 1_000).expect("asked");
        assert_eq!(asked.event, Event::HelpRequested);
        assert!(takeover.request("b1", "b1", "r1", "log in", None, 1_001).is_none(), "a retry emits nothing");
        assert!(takeover.request("b2", "b2", "r2", "other", None, 1_002).is_none(), "one request waits at a time");
        let taken = takeover.take(1_100).expect("taken");
        assert_eq!(taken.event, Event::ControlTaken);
        assert!(takeover.take(1_101).is_none(), "taking twice is nothing");
        let released = takeover.release(1_200).expect("released");
        assert_eq!(released.event, Event::ControlReleased);
        assert!(takeover.release(1_201).is_none(), "releasing twice is nothing");
    }

    #[test]
    fn a_person_driving_refuses_bot_actions_until_release() {
        let takeover = Takeover::default();
        assert!(takeover.refusal(0).is_none());
        takeover.request("b1", "b1", "r1", "2FA", None, 0);
        takeover.take(10);
        let refused = takeover.refusal(11).expect("refused while held");
        assert!(refused.contains("A person is using the computer"), "{refused}");
        takeover.release(12);
        assert!(takeover.refusal(13).is_none(), "the bot gets it back after release");
    }

    #[test]
    fn a_lease_expires_so_a_stale_takeover_never_blocks_forever() {
        let takeover = Takeover::default();
        takeover.request("b1", "b1", "r1", "x", None, 0);
        takeover.take(0);
        assert!(takeover.held(HOLD_MS - 1));
        assert!(!takeover.held(HOLD_MS), "the lease ends at its deadline");
        let released = takeover.expire(HOLD_MS).expect("the sweep releases it");
        assert_eq!(released.event, Event::ControlReleased);
        assert!(takeover.expire(HOLD_MS + 1).is_none(), "released once");
    }

    #[test]
    fn an_expired_request_cannot_be_taken() {
        let takeover = Takeover::default();
        takeover.request("b1", "b1", "r1", "x", None, 0);
        assert!(takeover.take(REQUEST_MS).is_none());
        assert!(!takeover.state(REQUEST_MS)["requested"].as_bool().unwrap_or(true));
    }
}
