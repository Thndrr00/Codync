//! Two classes of hold on one animation clock (agentes.chat, HASH 17d0ac85bb §Rule A).
//!
//! A strong hold freezes every face (a screen slide or the app going to the background). An idle
//! hold freezes only the idle faces (a list being dragged or gliding); the agent at work keeps its
//! animation. The "is anyone working" signal a client reports must ignore idle holds, or scrolling a
//! list would look like the agent stopped. Codync exposes the rule; the client keeps the frame state.

use serde_json::{Value, json};

pub const DEFAULT_FPS: u32 = 25;
pub const AURA_FPS: u32 = 30;

/// The clock runs only when nothing strong holds it and someone is listening whose faces are not held.
pub fn running(paused: bool, holds: u32, idle_holds: u32, work_listeners: u32, idle_listeners: u32) -> bool {
    !paused && holds == 0 && (work_listeners > 0 || (idle_listeners > 0 && idle_holds == 0))
}

/// On a tick, work listeners always fire; idle listeners fire only when the list is not held.
pub fn tick(idle_holds: u32, work_listeners: u32, idle_listeners: u32) -> Value {
    json!({"work": work_listeners > 0, "idle": idle_listeners > 0 && idle_holds == 0})
}

/// A strong hold or a pause is "still"; scrolling a list is not.
pub fn still(paused: bool, holds: u32) -> bool {
    paused || holds > 0
}

pub fn state(paused: bool, holds: u32, idle_holds: u32, work_listeners: u32, idle_listeners: u32) -> Value {
    json!({
        "running": running(paused, holds, idle_holds, work_listeners, idle_listeners),
        "still": still(paused, holds),
        "tick": tick(idle_holds, work_listeners, idle_listeners),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolling_the_list_freezes_idle_faces_but_not_the_agent_at_work() {
        let s = state(false, 0, 1, 1, 1);
        assert_eq!(s["running"], true);
        assert_eq!(s["tick"]["work"], true);
        assert_eq!(s["tick"]["idle"], false);
        assert_eq!(s["still"], false, "a scrolled list is not a stopped agent");
    }

    #[test]
    fn a_strong_hold_freezes_everything() {
        let s = state(false, 1, 0, 1, 1);
        assert_eq!(s["running"], false);
        assert_eq!(s["still"], true);
    }

    #[test]
    fn idle_listeners_alone_do_not_keep_a_held_clock_running() {
        assert!(!running(false, 0, 1, 0, 1));
        assert!(running(false, 0, 1, 1, 0));
    }
}
