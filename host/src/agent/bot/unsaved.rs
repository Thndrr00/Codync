//! A turn whose end could not be saved (a full disk). It ends as interrupted the next time a write
//! succeeds, so the chat keeps no running answer forever and the messages behind it go on.
//! openbot 0.84.0 (#22579).

use super::{Actor, NoticeStyle};
use crate::store::Lane;
use serde_json::json;

/// The turn that lost its end, and what it answered.
pub(super) struct UnsavedTurnEnd {
    /// The turn number of the turn that ended.
    pub turn: i64,
    /// The lane the turn ran in, so its notice lands in the same chat.
    pub lane: Lane,
    /// The person's messages the turn answered, so their result lands on them.
    pub entries: Vec<String>,
}

impl Actor {
    /// Remembers that the end of the running turn did not reach the disk.
    pub(super) fn remember_unsaved_turn_end(&mut self, turn: i64) {
        self.unsaved_turn_end = Some(UnsavedTurnEnd {
            turn,
            lane: self.lane.clone(),
            entries: self.turn_entries.clone(),
        });
    }

    /// Ends the turn that lost its end as interrupted, now or later. A disk that is still full keeps
    /// it pending: the next write that succeeds settles it. openbot 0.84.0 (#22579).
    pub(super) fn settle_unsaved_turn_end(&mut self) {
        let Some(pending) = self.unsaved_turn_end.clone() else { return };
        let answer = match self.hub.store.open_answer_of_turn(&self.cfg.id, pending.turn) {
            Ok(answer) => answer,
            Err(error) => {
                tracing::warn!(
                    bot = %self.cfg.id,
                    error = format!("{error:#}"),
                    "couldn't settle a turn whose end was not saved"
                );
                return;
            }
        };
        // Close the answer that is still open: it is the row the chat shows as running.
        if let Some(id) = &answer {
            let Some(mut entry) = self.hub.store.entry(id) else { return };
            entry.data["final"] = true.into();
            if self.hub.set_entry(id, &entry.data).is_none() {
                // The disk is still full: the turn stays pending until a write succeeds.
                return;
            }
        }
        // The answer is closed: the person's message says the turn ended without one, and the chat
        // says why.
        for id in &pending.entries {
            if !self.write_turn_result(id, "interrupted", None, "unsaved_turn_end") {
                // The disk is still full: the turn stays pending until a write succeeds.
                return;
            }
        }
        if self
            .notice_in(&pending.lane, pending.turn, super::turn_rules::TURN_END_UNSAVED, NoticeStyle::Error)
            .is_none()
        {
            // The disk is still full: the notice waits with the turn.
            return;
        }
        self.unsaved_turn_end = None;
        // The running marker goes too, so a restart does not resume a turn that already ended.
        // A turn that started meanwhile owns the marker now.
        if self.turn.is_none() {
            self.set_inflight(false);
        }
    }
}

/// The result a turn leaves on the person's message: what it answered, or that it ended without one.
pub(super) fn turn_result(state: &str, text: Option<&str>, stop_reason: &str) -> serde_json::Value {
    json!({"version":1,"state":state,"text":text,"stopReason":stop_reason})
}
