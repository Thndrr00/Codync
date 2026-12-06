//! Filing a file is not the same as posting it, and a message has bounded attachment tiles
//! (agentes.chat ADR 0019). Codync uses the caps so a reply cannot flood a client with cards.

use serde_json::json;

pub const MAX_ATTACHED: usize = 10;
pub const MAX_TILES: usize = 5;

pub fn cap(files: usize) -> usize {
    files.min(MAX_ATTACHED)
}

pub fn tiles(count: usize) -> serde_json::Value {
    json!({
        "shown": count.min(MAX_TILES),
        "extra": count.saturating_sub(MAX_TILES),
    })
}

/// A file that was filed or moved is not attached; only an explicit reply or post is.
pub fn posts(kind: &str) -> bool {
    matches!(kind, "reply" | "post")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filing_never_attaches() {
        assert!(!posts("filed"));
        assert!(!posts("moved"));
        assert!(posts("reply"));
    }

    #[test]
    fn attachments_are_capped_and_tiles_summarize_the_rest() {
        assert_eq!(cap(40), 10);
        let t = tiles(8);
        assert_eq!(t["shown"], 5);
        assert_eq!(t["extra"], 3);
        assert_eq!(tiles(3)["extra"], 0);
    }
}
