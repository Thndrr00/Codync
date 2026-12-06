//! The rest of a multi-step turn goes into one thread under its first line (agentes.chat ADR 0261).
//!
//! A one-message turn stays inline. A finished thread closes itself, so quiet turns do not leave a
//! trail of open threads. When a channel has threads off, every part stays in the channel.

pub fn placement(parts: usize, threads_on: bool) -> &'static str {
    if threads_on && parts > 1 { "thread" } else { "inline" }
}

pub fn decision(parts: usize, threads_on: bool, finished: bool) -> serde_json::Value {
    let place = placement(parts, threads_on);
    serde_json::json!({
        "placement": place,
        "closed": finished && place == "thread",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_message_and_threads_off_stay_inline() {
        assert_eq!(placement(1, true), "inline");
        assert_eq!(placement(3, false), "inline");
    }

    #[test]
    fn a_finished_multi_step_thread_closes_itself() {
        let d = decision(3, true, true);
        assert_eq!(d["placement"], "thread");
        assert_eq!(d["closed"], true);
    }

    #[test]
    fn an_open_thread_stays_open() {
        assert_eq!(decision(3, true, false)["closed"], false);
    }
}
