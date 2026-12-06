//! A thin client's first screen comes in one boot read; a return reads only what shows, and a live
//! conversation asks only for new messages (agentes.chat ADR 0268). The host decides the read shape;
//! clients keep no copy of the lists.

use serde_json::{Value, json};

pub fn plan(returning: bool, live: bool) -> Value {
    if returning {
        json!({"read": "visible", "liveOnlyNew": live})
    } else {
        json!({"read": "boot", "liveOnlyNew": false})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_open_reads_the_boot_screen() {
        let p = plan(false, false);
        assert_eq!(p["read"], "boot");
        assert_eq!(p["liveOnlyNew"], false);
    }

    #[test]
    fn a_return_reads_only_what_shows_and_live_chats_ask_for_new_messages() {
        let p = plan(true, true);
        assert_eq!(p["read"], "visible");
        assert_eq!(p["liveOnlyNew"], true);
    }
}
