#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure bookkeeping ported from Coucou's `NotchBuddy/Sources/App/AndroidLink/AndroidLinkAdmission.swift`
//! (the same numbers as its Rust `admission.rs`): who may open a link before saying who they are.
//!
//! A link accepts connections before it knows who is calling, so one noisy or hostile device could
//! fill every slot with silent connections and keep the paired phone out. The rules: one address may
//! hold two connections that have not yet said hello, strangers (addresses that never authenticated)
//! share four of those, an address that authenticated before is remembered (eight of them, in memory
//! only) and leaves the stranger pool, and when the pool tightens the handshake gets three seconds
//! instead of ten. No sockets and no clock, so every rule is a unit test.
//!
//! `bdots_pair_grants` holds who was granted access; this holds the slots before that. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// Connections the link serves at once (authenticated or not).
pub const MAX_CONNECTIONS: usize = 8;

/// Connections from one address that have not yet sent a valid hello.
pub const MAX_UNAUTH_PER_ADDRESS: usize = 2;

/// Unauthenticated connections from addresses that never authenticated, all together.
pub const MAX_UNAUTH_STRANGERS: usize = 4;

/// Addresses remembered as "authenticated before".
pub const KNOWN_ADDRESSES: usize = 8;

/// The handshake's patience while the pool is free, and when it tightens (milliseconds).
pub const PATIENT_MS: u64 = 10_000;
pub const HURRIED_MS: u64 = 3_000;

/// A slot handed to one caller.
#[derive(Clone, Debug, PartialEq)]
pub struct Ticket {
    /// The caller's canonical textual address.
    pub address: String,
    /// Whether this address had never authenticated before.
    pub stranger: bool,
    /// How long the handshake and the hello may take.
    pub wait_ms: u64,
}

/// The link's slots, as a value: nothing else may alias the state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Admission {
    pub total: usize,
    pub strangers_unauth: usize,
    /// Address → connections that have not said hello yet.
    pub unauth: Vec<(String, usize)>,
    /// Addresses that authenticated before, most recent first.
    pub known: Vec<String>,
}

impl Admission {
    /// A link with nothing connected.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many connections from this address have not said hello yet.
    pub fn unauth_for(&self, address: &str) -> usize {
        self.unauth.iter().find(|(known, _)| known == address).map_or(0, |(_, count)| *count)
    }

    fn bump_unauth(&mut self, address: &str, delta: isize) {
        if let Some(entry) = self.unauth.iter_mut().find(|(known, _)| known == address) {
            let next = entry.1 as isize + delta;
            if next <= 0 {
                self.unauth.retain(|(known, _)| known != address);
            } else {
                entry.1 = next as usize;
            }
        } else if delta > 0 {
            self.unauth.push((address.to_owned(), delta as usize));
        }
    }

    /// A slot for this caller, or `None`: the connection is closed unserved.
    pub fn admit(&mut self, address: &str) -> Option<Ticket> {
        if self.total >= MAX_CONNECTIONS {
            return None;
        }
        if self.unauth_for(address) >= MAX_UNAUTH_PER_ADDRESS {
            return None;
        }
        let stranger = !self.knows(address);
        if stranger && self.strangers_unauth >= MAX_UNAUTH_STRANGERS {
            return None;
        }
        // Looked at before this caller is counted: "is the pool getting full already?"
        let hurried = would_be_hurried(self.total, self.strangers_unauth);
        self.total += 1;
        self.bump_unauth(address, 1);
        if stranger {
            self.strangers_unauth += 1;
        }
        Some(Ticket { address: address.to_owned(), stranger, wait_ms: if hurried { HURRIED_MS } else { PATIENT_MS } })
    }

    /// The address said a valid hello: its unauthenticated slot is freed and it is remembered.
    pub fn authenticated(&mut self, address: &str, stranger: bool) {
        if stranger {
            self.strangers_unauth = self.strangers_unauth.saturating_sub(1);
        }
        self.bump_unauth(address, -1);
        self.known.retain(|known| known != address);
        self.known.insert(0, address.to_owned());
        self.known.truncate(KNOWN_ADDRESSES);
    }

    /// The connection ended, however it ended: its slot goes back.
    pub fn release(&mut self, address: &str, stranger: bool, unauthenticated: bool) {
        self.total = self.total.saturating_sub(1);
        if unauthenticated {
            if stranger {
                self.strangers_unauth = self.strangers_unauth.saturating_sub(1);
            }
            self.bump_unauth(address, -1);
        }
    }

    /// Whether this address authenticated before.
    pub fn knows(&self, address: &str) -> bool {
        self.known.iter().any(|known| known == address)
    }

    /// (total connections, unauthenticated strangers).
    pub fn counts(&self) -> (usize, usize) {
        (self.total, self.strangers_unauth)
    }

    /// Why a caller would be refused, without handing it a slot.
    pub fn refuse_reason(&self, address: &str) -> Option<&'static str> {
        if self.total >= MAX_CONNECTIONS {
            return Some("every slot is taken");
        }
        if self.unauth_for(address) >= MAX_UNAUTH_PER_ADDRESS {
            return Some("too many silent connections from this address");
        }
        if !self.knows(address) && self.strangers_unauth >= MAX_UNAUTH_STRANGERS {
            return Some("strangers are already filling their share");
        }
        None
    }
}

/// Whether the pool is getting full: two slots left, or half the strangers' share taken.
pub fn would_be_hurried(total: usize, strangers_unauth: usize) -> bool {
    total + 2 >= MAX_CONNECTIONS || strangers_unauth * 2 >= MAX_UNAUTH_STRANGERS
}

/// How many slots are still free.
pub fn slots_free(total: usize) -> usize {
    MAX_CONNECTIONS.saturating_sub(total)
}

/// How many stranger slots are still free.
pub fn strangers_free(strangers_unauth: usize) -> usize {
    MAX_UNAUTH_STRANGERS.saturating_sub(strangers_unauth)
}

/// How many more silent connections this address may open.
pub fn per_address_free(admission: &Admission, address: &str) -> usize {
    MAX_UNAUTH_PER_ADDRESS.saturating_sub(admission.unauth_for(address))
}

/// Whether the link is serving everything it can.
pub fn is_full(total: usize) -> bool {
    total >= MAX_CONNECTIONS
}

/// "1 known address" / "3 known addresses".
pub fn known_label(known: usize) -> String {
    let noun = if known == 1 { "known address" } else { "known addresses" };
    format!("{known} {noun}")
}

/// How an admit went, in words.
pub fn admit_label(admission: &Admission, address: &str) -> String {
    match admission.refuse_reason(address) {
        None => format!(
            "admitted · {}",
            wait_label(if would_be_hurried(admission.total, admission.strangers_unauth) {
                HURRIED_MS
            } else {
                PATIENT_MS
            })
        ),
        Some(reason) => format!("refused: {reason}"),
    }
}

/// The ticket the card reads.
pub fn ticket_state(ticket: &Ticket) -> Value {
    json!({
        "address": ticket.address,
        "stranger": ticket.stranger,
        "wait": ticket.wait_ms,
        "label": wait_label(ticket.wait_ms),
    })
}

/// How the pool reads: "free", "tight" or "full".
pub fn pressure(total: usize) -> &'static str {
    if total >= MAX_CONNECTIONS {
        "full"
    } else if would_be_hurried(total, 0) {
        "tight"
    } else {
        "free"
    }
}

/// How long a handshake may take, in words.
pub fn wait_label(wait_ms: u64) -> String {
    if wait_ms >= PATIENT_MS {
        format!("{} s to say hello", PATIENT_MS / 1_000)
    } else {
        format!("{} s to say hello", wait_ms / 1_000)
    }
}

/// The line a card shows: how full the link is.
pub fn admission_line(total: usize, strangers_unauth: usize) -> String {
    format!(
        "{} of {MAX_CONNECTIONS} slots, {strangers_unauth} of {MAX_UNAUTH_STRANGERS} for strangers · {}",
        total,
        pressure(total)
    )
}

/// Summary rows for the card.
pub fn summary(total: usize, strangers_unauth: usize, known: usize) -> Vec<(&'static str, String)> {
    vec![
        ("slots", crate::bdots_desk::compact_count(total as u64)),
        ("free", slots_free(total).to_string()),
        ("strangers", format!("{strangers_unauth}/{MAX_UNAUTH_STRANGERS}")),
        ("known", format!("{known}/{KNOWN_ADDRESSES}")),
    ]
}

/// The state the card reads.
pub fn state(admission: &Admission) -> Value {
    let (total, strangers) = admission.counts();
    json!({
        "slots": total,
        "free": slots_free(total),
        "strangers": strangers,
        "known": admission.known.len(),
        "pressure": pressure(total),
        "hurried": would_be_hurried(total, strangers),
        "line": admission_line(total, strangers),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(MAX_CONNECTIONS, 8);
        assert_eq!(MAX_UNAUTH_PER_ADDRESS, 2);
        assert_eq!(MAX_UNAUTH_STRANGERS, 4);
        assert_eq!(KNOWN_ADDRESSES, 8);
        assert_eq!((PATIENT_MS, HURRIED_MS), (10_000, 3_000));
        assert_eq!(Admission::new(), Admission::default());
    }

    #[test]
    fn one_address_may_not_hold_three_silent_connections() {
        let mut admission = Admission::new();
        assert!(admission.admit("10.0.0.5").is_some());
        assert!(admission.admit("10.0.0.5").is_some());
        assert!(admission.admit("10.0.0.5").is_none());
        assert_eq!(admission.unauth_for("10.0.0.5"), 2);
        assert_eq!(admission.counts(), (2, 2));
    }

    #[test]
    fn strangers_share_four_slots() {
        let mut admission = Admission::new();
        // four strangers, two each: each address's own limit is two, theirs together is four
        assert!(admission.admit("10.0.0.1").is_some());
        assert!(admission.admit("10.0.0.2").is_some());
        assert!(admission.admit("10.0.0.3").is_some());
        assert!(admission.admit("10.0.0.4").is_some());
        // a fifth stranger is refused while nobody has authenticated
        assert!(admission.admit("10.0.0.9").is_none());
        assert_eq!(admission.counts(), (4, 4));
    }

    #[test]
    fn a_known_address_leaves_the_stranger_pool() {
        let mut admission = Admission::new();
        for address in ["10.0.0.1", "10.0.0.2", "10.0.0.3", "10.0.0.4"] {
            admission.admit(address);
        }
        // 10.0.0.1 says hello: it is remembered and no longer a stranger
        admission.authenticated("10.0.0.1", true);
        assert!(admission.knows("10.0.0.1"));
        assert_eq!(admission.counts(), (4, 3));
        assert_eq!(admission.unauth_for("10.0.0.1"), 0);
        // now a new stranger may take a slot
        assert!(admission.admit("10.0.0.9").is_some());
        // and the known address brings a fresh connection without touching the pool
        assert!(admission.admit("10.0.0.1").is_some());
        assert_eq!(admission.counts(), (6, 4));
    }

    #[test]
    fn every_slot_can_fill() {
        let mut admission = Admission::new();
        for index in 0..MAX_CONNECTIONS {
            let address = format!("10.0.1.{index}");
            // after four strangers the pool is full, so the rest must be known addresses
            if index < 4 {
                assert!(admission.admit(&address).is_some());
            } else {
                admission.authenticated(&address, false);
                assert!(admission.admit(&address).is_some());
            }
        }
        assert_eq!(admission.total, MAX_CONNECTIONS);
        assert!(admission.admit("10.0.2.1").is_none());
        assert_eq!(admission.refuse_reason("10.0.2.1"), Some("every slot is taken"));
        assert_eq!(slots_free(admission.total), 0);
    }

    #[test]
    fn releasing_gives_the_slot_back() {
        let mut admission = Admission::new();
        admission.admit("10.0.0.1");
        admission.admit("10.0.0.1");
        admission.release("10.0.0.1", true, true);
        assert_eq!(admission.counts(), (1, 1));
        assert_eq!(admission.unauth_for("10.0.0.1"), 1);
        // an authenticated connection ending does not touch the unauth counts
        admission.admit("10.0.0.2");
        admission.authenticated("10.0.0.2", true);
        admission.release("10.0.0.2", true, false);
        assert_eq!(admission.counts(), (1, 1));
        // releasing below zero never wraps
        admission.release("10.0.0.9", true, true);
        assert_eq!(admission.counts(), (0, 0));
        assert_eq!(admission.unauth_for("10.0.0.9"), 0);
    }

    #[test]
    fn the_handshake_hurries_when_the_pool_tightens() {
        assert!(!would_be_hurried(0, 0));
        // two slots left is tight
        assert!(would_be_hurried(6, 0));
        // half the strangers' share taken is tight too
        assert!(would_be_hurried(0, 2));
        assert!(!would_be_hurried(0, 1));
        let mut admission = Admission::new();
        // known addresses so the stranger pool never blocks the fill
        for index in 0..8 {
            admission.authenticated(&format!("10.0.0.{index}"), false);
        }
        let mut patient = 0;
        let mut hurried = 0;
        for index in 0..8 {
            let ticket = admission.admit(&format!("10.0.0.{index}")).unwrap();
            // the caller that brings the total to 6 leaves two slots: from then on, hurried
            if ticket.wait_ms == PATIENT_MS {
                patient += 1;
            } else {
                hurried += 1;
            }
        }
        assert_eq!(patient, 6);
        assert_eq!(hurried, 2);
    }

    #[test]
    fn only_the_last_eight_addresses_are_remembered() {
        let mut admission = Admission::new();
        for index in 0..10 {
            admission.authenticated(&format!("10.0.0.{index}"), false);
        }
        assert_eq!(admission.known.len(), KNOWN_ADDRESSES);
        assert!(admission.knows("10.0.0.9"));
        assert!(admission.knows("10.0.0.2"));
        assert!(!admission.knows("10.0.0.0"));
        // re-authenticating moves an address to the front, it does not duplicate it
        admission.authenticated("10.0.0.5", false);
        assert_eq!(admission.known[0], "10.0.0.5");
        assert_eq!(admission.known.iter().filter(|known| *known == "10.0.0.5").count(), 1);
    }

    #[test]
    fn reasons_pressure_and_words() {
        let mut admission = Admission::new();
        assert_eq!(admission.refuse_reason("10.0.0.1"), None);
        admission.admit("10.0.0.1");
        admission.admit("10.0.0.1");
        assert_eq!(admission.refuse_reason("10.0.0.1"), Some("too many silent connections from this address"));
        for address in ["10.0.0.2", "10.0.0.3", "10.0.0.4"] {
            admission.admit(address);
        }
        assert_eq!(admission.refuse_reason("10.0.0.9"), Some("strangers are already filling their share"));
        assert_eq!(pressure(0), "free");
        assert_eq!(pressure(6), "tight");
        assert_eq!(pressure(8), "full");
        assert_eq!(wait_label(PATIENT_MS), "10 s to say hello");
        assert_eq!(wait_label(HURRIED_MS), "3 s to say hello");
        assert_eq!(admission_line(2, 1), "2 of 8 slots, 1 of 4 for strangers · free");
        assert_eq!(admission_line(8, 4), "8 of 8 slots, 4 of 4 for strangers · full");
    }

    #[test]
    fn the_state_the_card_reads() {
        let mut admission = Admission::new();
        admission.admit("10.0.0.1");
        admission.authenticated("10.0.0.2", false);
        let state = state(&admission);
        assert_eq!(state["slots"], 1);
        assert_eq!(state["free"], 7);
        assert_eq!(state["known"], 1);
        assert_eq!(state["pressure"], "free");
        assert_eq!(summary(1, 1, 1).len(), 4);
        assert_eq!(summary(8, 4, 8)[1].1, "0");
        assert_eq!(summary(1, 1, 1)[2].1, "1/4");
    }

    #[test]
    fn the_extra_readers() {
        assert_eq!(strangers_free(1), 3);
        assert_eq!(strangers_free(9), 0);
        assert_eq!(per_address_free(&Admission::new(), "10.0.0.1"), 2);
        let mut admission = Admission::new();
        admission.admit("10.0.0.1");
        assert_eq!(per_address_free(&admission, "10.0.0.1"), 1);
        admission.admit("10.0.0.1");
        assert_eq!(per_address_free(&admission, "10.0.0.1"), 0);
        assert!(!is_full(7));
        assert!(is_full(8));
        assert_eq!(known_label(1), "1 known address");
        assert_eq!(known_label(3), "3 known addresses");
        assert_eq!(admit_label(&Admission::new(), "10.0.0.1"), "admitted · 10 s to say hello");
        assert_eq!(admit_label(&admission, "10.0.0.1"), "refused: too many silent connections from this address");
        let ticket = Ticket { address: "10.0.0.7".to_owned(), stranger: true, wait_ms: HURRIED_MS };
        let state = ticket_state(&ticket);
        assert_eq!(state["stranger"], true);
        assert_eq!(state["label"], "3 s to say hello");
    }
}
