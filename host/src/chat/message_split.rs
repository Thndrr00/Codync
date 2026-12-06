//! A long agent reply is split without breaking a fenced markdown block or a UTF-8 character
//! (agentes.chat, HASH e0a95ac325). Only the first part notifies; only the last part is routed.

use serde_json::{Value, json};

pub const MAX_MESSAGE_LENGTH: usize = 100_000;

fn fence_of(line: &str) -> Option<char> {
    let line = line.trim_start();
    let first = line.chars().next()?;
    if (first == '`' || first == '~') && line.chars().take_while(|c| *c == first).count() >= 3 {
        Some(first)
    } else {
        None
    }
}

fn closes(line: &str, open: char) -> bool {
    let line = line.trim();
    line.len() >= 3 && line.chars().all(|c| c == open)
}

/// Break an overlong line at the last space that is not near its start; never inside a character.
fn cut_line(line: &str, max: usize) -> Vec<String> {
    if line.len() <= max {
        return vec![line.to_owned()];
    }
    let mut parts = Vec::new();
    let mut rest = line;
    while rest.len() > max {
        let mut cut = max;
        while !rest.is_char_boundary(cut) {
            cut -= 1;
        }
        if let Some(space) = rest[..cut].rfind(' ') {
            if space >= cut / 2 {
                cut = space;
            }
        }
        parts.push(rest[..cut].to_owned());
        rest = rest[cut..].strip_prefix(' ').unwrap_or(&rest[cut..]);
    }
    if !rest.is_empty() {
        parts.push(rest.to_owned());
    }
    parts
}

pub fn split(text: &str, max: usize) -> Vec<String> {
    if text.len() <= max {
        return vec![text.to_owned()];
    }
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut fence: Option<char> = None;
    for line in text.lines() {
        if fence.is_some_and(|open| closes(line, open)) {
            fence = None;
        }
        let needed = current.len() + usize::from(!current.is_empty()) + line.len();
        if needed <= max {
            if !current.is_empty() {
                current.push('\n');
            }
            current.push_str(line);
        } else {
            if !current.is_empty() {
                parts.push(std::mem::take(&mut current));
            }
            for piece in cut_line(line, max) {
                if piece.len() >= max {
                    parts.push(piece);
                } else {
                    current = piece;
                }
            }
        }
        if fence.is_none() {
            fence = fence_of(line);
        }
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts
}

/// Posting rule for one part: notify once, route and attach metadata once, on the last part.
pub fn posting(parts: usize, index: usize) -> Value {
    let last = index + 1 == parts;
    json!({"notify": index == 0, "route": last, "meta": last})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_reply_is_one_message() {
        assert_eq!(split("hello", MAX_MESSAGE_LENGTH), ["hello"]);
    }

    #[test]
    fn a_fenced_block_is_kept_with_its_open_and_close_in_one_part() {
        let text = "```\nalpha\nbeta\n```";
        assert_eq!(split(text, MAX_MESSAGE_LENGTH), [text]);
    }

    #[test]
    fn a_long_reply_splits_into_bounded_parts() {
        let text = "word ".repeat(100);
        let parts = split(&text, 80);
        assert!(parts.len() > 1);
        assert!(parts.iter().all(|p| p.len() <= 80));
        assert_eq!(parts.concat().replace('\n', " ").split_whitespace().count(), 100);
    }

    #[test]
    fn only_the_first_part_notifies_and_only_the_last_is_routed() {
        assert_eq!(posting(3, 0)["notify"], true);
        assert_eq!(posting(3, 0)["route"], false);
        assert_eq!(posting(3, 2)["route"], true);
        assert_eq!(posting(3, 2)["notify"], false);
    }
}
