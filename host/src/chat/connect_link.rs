//! A one-time link that grants nothing until the operator approves (agentes.chat ADR 0036 §5, 0060).
//! Only the digest of the code is stored, and an unknown, used or expired link looks the same.

use serde_json::{Value, json};

pub use crate::chat::confirmation_code::{CODE_LEN, TTL_MS};

pub fn display(code: &str) -> String {
    crate::chat::confirmation_code::display(code)
}

fn without_trailing_slashes(base: &str) -> &str {
    let mut end = base.len();
    while end > 0 && base.as_bytes()[end - 1] == b'/' {
        end -= 1;
    }
    &base[..end]
}

pub fn commands(base: &str, code: &str) -> Value {
    let base = without_trailing_slashes(base);
    json!({
        "shell": format!("curl -fsSL {base}/i/{code} | sh"),
        "powershell": format!("irm {base}/i/{code}/ps | iex"),
    })
}

/// A waiting or asking link may be opened; a denied one never may.
pub fn usable(used_at: Option<i64>, expires_at: i64, now: i64, denied: bool) -> bool {
    used_at.is_none() && expires_at > now && !denied
}

/// `asking` is the only state before the maker decides; a consumed link is never there again.
pub fn state(
    used_at: Option<i64>,
    expires_at: i64,
    now: i64,
    asking: bool,
    approved: bool,
    denied: bool,
) -> &'static str {
    if used_at.is_some() && approved {
        "joined"
    } else if denied {
        "denied"
    } else if expires_at <= now {
        "expired"
    } else if asking {
        "asking"
    } else {
        "waiting"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_shown_in_two_groups() {
        assert_eq!(display("ABCD1234"), "ABCD-1234");
    }

    #[test]
    fn a_used_or_denied_link_cannot_be_opened_again() {
        assert!(usable(None, 1_000, 999, false));
        assert!(!usable(Some(0), 1_000, 999, false));
        assert!(!usable(None, 1_000, 1_000, false));
        assert!(!usable(None, 1_000, 999, true));
    }

    #[test]
    fn a_non_ascii_code_is_never_sliced_into_a_command() {
        assert_eq!(display("áéíóúABCD"), "áéíóúABCD");
    }

    #[test]
    fn only_an_approved_link_joins() {
        assert_eq!(state(None, 1_000, 0, true, false, false), "asking");
        assert_eq!(state(Some(1), 1_000, 0, false, true, false), "joined");
        assert_eq!(state(None, 1_000, 0, false, false, true), "denied");
    }

    #[test]
    fn commands_do_not_double_the_trailing_slash() {
        let c = commands("https://host.example/", "ABCD-1234");
        assert_eq!(c["shell"], "curl -fsSL https://host.example/i/ABCD-1234 | sh");
    }
}
