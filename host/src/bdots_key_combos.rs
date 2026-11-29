#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/hub/keys.ts`: known keyboard codes and the
//! ordered, capped shortcut combo. Only `botInsights` calls this.

use serde_json::Value;

/// Longest shortcut a user can record (MAX_COMBO).
pub const MAX_COMBO: usize = 4;

/// Modifier codes, in the order a combo places them (MODIFIERS).
pub const MODIFIER_CODES: [&str; 8] =
    ["ControlLeft", "ControlRight", "AltLeft", "AltRight", "ShiftLeft", "ShiftRight", "MetaLeft", "MetaRight"];

/// Non-modifier codes the picker accepts (OTHERS).
pub const OTHER_CODES: [&str; 7] = ["Space", "Backquote", "Insert", "Pause", "ScrollLock", "CapsLock", "ContextMenu"];

/// Whether a code is a modifier key.
pub fn is_modifier(code: &str) -> bool {
    MODIFIER_CODES.contains(&code)
}

/// Whether a code is one of the other accepted keys.
pub fn is_other(code: &str) -> bool {
    OTHER_CODES.contains(&code)
}

/// Whether a code is `Key[A-Z]`.
pub fn is_letter(code: &str) -> bool {
    code.len() == 4 && code.starts_with("Key") && code.as_bytes()[3].is_ascii_uppercase()
}

/// Whether a code is `Digit[0-9]`.
pub fn is_digit(code: &str) -> bool {
    code.len() == 6 && code.starts_with("Digit") && code.as_bytes()[5].is_ascii_digit()
}

/// Whether a code is `F1` through `F24`.
pub fn is_function(code: &str) -> bool {
    let Some(digits) = code.strip_prefix('F') else {
        return false;
    };
    if digits.is_empty() || digits.len() > 2 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    digits.parse::<u8>().is_ok_and(|n| (1..=24).contains(&n))
}

/// Whether the shortcut picker accepts a code (knownCode).
pub fn is_known_code(code: &str) -> bool {
    is_modifier(code) || is_other(code) || is_letter(code) || is_digit(code) || is_function(code)
}

/// Kind of a code, for the card's grouping.
pub fn code_kind(code: &str) -> &'static str {
    if is_modifier(code) {
        "modifier"
    } else if is_other(code) {
        "other"
    } else if is_letter(code) {
        "letter"
    } else if is_digit(code) {
        "digit"
    } else if is_function(code) {
        "function"
    } else {
        "unknown"
    }
}

/// Aliases to their KeyboardEvent code, so stored shortcuts stay comparable.
pub fn normalize_code(code: &str) -> &str {
    match code {
        "Control" => "ControlLeft",
        "Alt" => "AltLeft",
        "Shift" => "ShiftLeft",
        "Meta" | "Command" | "Cmd" => "MetaLeft",
        "Spacebar" => "Space",
        "Caps Lock" => "CapsLock",
        _ => code,
    }
}

/// Held keys without duplicates, in the order pressed.
pub fn dedupe(held: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for code in held {
        if !out.contains(code) {
            out.push(code.clone());
        }
    }
    out
}

/// Known held codes, modifiers first and then the rest, capped at MAX_COMBO (comboFromKeys).
pub fn combo_from_keys(held: &[String]) -> Vec<String> {
    let known: Vec<String> = dedupe(held).into_iter().filter(|code| is_known_code(code)).collect();
    let mut mods: Vec<String> = MODIFIER_CODES
        .iter()
        .filter(|code| known.iter().any(|held| held == **code))
        .map(|code| (*code).to_owned())
        .collect();
    let rest: Vec<String> = known.into_iter().filter(|code| !is_modifier(code)).collect();
    mods.extend(rest);
    mods.truncate(MAX_COMBO);
    mods
}

/// A combo parsed from a JSON array of codes.
pub fn combo_from_value(value: &Value) -> Vec<String> {
    let held: Vec<String> = value
        .as_array()
        .map(|array| array.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    combo_from_keys(&held)
}

/// A combo parsed from a `+`-separated string such as `ControlLeft+KeyS`.
pub fn parse_combo(text: &str) -> Vec<String> {
    let parts: Vec<String> = text.split('+').filter(|part| !part.is_empty()).map(str::to_owned).collect();
    combo_from_keys(&parts)
}

/// Stable identifier of a combo, ignoring modifier side (e.g. `ctrl+keys`).
pub fn combo_id(combo: &[String]) -> String {
    let mut codes: Vec<String> = combo.iter().map(|code| normalize_code(code).to_owned()).collect();
    codes.sort_unstable();
    codes.dedup();
    codes.join("+").to_ascii_lowercase()
}

/// Whether two combos describe the same keys, regardless of order or modifier side.
pub fn combo_conflicts(left: &[String], right: &[String]) -> bool {
    !left.is_empty() && combo_id(left) == combo_id(right)
}

/// Human-readable label of a combo (comboLabel).
pub fn combo_label(combo: &[String]) -> String {
    combo
        .iter()
        .map(|code| match normalize_code(code) {
            "ControlLeft" | "ControlRight" => "Ctrl",
            "AltLeft" | "AltRight" => "Alt",
            "ShiftLeft" | "ShiftRight" => "Shift",
            "MetaLeft" | "MetaRight" => "Win",
            "Space" => "Space",
            other => other.strip_prefix("Key").unwrap_or(other.strip_prefix("Digit").unwrap_or(other)),
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// Bit mask of a combo's modifiers: ctrl=1, alt=2, shift=4, meta=8.
pub fn modifier_mask(combo: &[String]) -> u8 {
    let mut mask = 0;
    for code in combo {
        mask |= match normalize_code(code) {
            "ControlLeft" | "ControlRight" => 1,
            "AltLeft" | "AltRight" => 2,
            "ShiftLeft" | "ShiftRight" => 4,
            "MetaLeft" | "MetaRight" => 8,
            _ => 0,
        };
    }
    mask
}

/// Whether a combo holds a given modifier.
pub fn has_modifier(combo: &[String], modifier: &str) -> bool {
    let expected = normalize_code(modifier);
    combo.iter().any(|code| normalize_code(code) == expected)
}

/// First key of a combo that is not a modifier.
pub fn first_non_modifier(combo: &[String]) -> Option<&str> {
    combo.iter().find(|code| !is_modifier(code)).map(String::as_str)
}

/// Number of keys in a combo.
pub fn combo_length(combo: &[String]) -> usize {
    combo.len().min(MAX_COMBO)
}

/// Whether a combo has reached MAX_COMBO.
pub fn is_combo_full(combo: &[String]) -> bool {
    combo.len() >= MAX_COMBO
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(codes: usize, combos: usize, clashes: usize) -> Vec<(&'static str, String)> {
    vec![
        ("codes", count_label(codes)),
        ("combos", count_label(combos)),
        ("max", count_label(MAX_COMBO)),
        ("clashes", count_label(clashes)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_validation() {
        assert_eq!(MAX_COMBO, 4);
        assert_eq!(MODIFIER_CODES.len(), 8);
        assert_eq!(OTHER_CODES.len(), 7);
        assert!(is_modifier("ControlLeft"));
        assert!(is_other("Space"));
        assert!(is_letter("KeyA"));
        assert!(!is_letter("Keyab"));
        assert!(is_digit("Digit9"));
        assert!(!is_digit("Digit10"));
        assert!(is_function("F1"));
        assert!(is_function("F24"));
        assert!(!is_function("F0"));
        assert!(!is_function("F25"));
        assert!(is_known_code("KeyA"));
        assert!(!is_known_code("ArrowUp"));
        assert_eq!(code_kind("F12"), "function");
        assert_eq!(code_kind("nope"), "unknown");
    }

    #[test]
    fn combos() {
        let held: Vec<String> = ["KeyS", "ControlLeft", "KeyS", "ShiftRight", "AltLeft", "KeyA"]
            .iter()
            .map(|code| (*code).to_owned())
            .collect();
        let combo = combo_from_keys(&held);
        assert_eq!(combo, ["ControlLeft", "ShiftRight", "AltLeft", "KeyS"]);
        assert!(is_combo_full(&combo));
        assert_eq!(combo_length(&combo), 4);
        assert_eq!(first_non_modifier(&combo), Some("KeyS"));
        assert_eq!(combo_label(&combo), "Ctrl+Shift+Alt+S");
        assert_eq!(modifier_mask(&combo), 1 | 2 | 4);
        assert!(has_modifier(&combo, "Control"));
        assert_eq!(combo_id(&combo), "altleft+controlleft+keys+shiftright");
        assert!(combo_conflicts(&combo, &parse_combo("KeyS+ControlLeft+ShiftRight+AltLeft")));
        assert_eq!(combo_from_value(&serde_json::json!(["KeyA", "bad"])), ["KeyA"]);
        assert!(parse_combo("").is_empty());
        assert_eq!(normalize_code("Cmd"), "MetaLeft");
    }

    #[test]
    fn presentation() {
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(120, 12, 1).len(), 4);
        assert_eq!(combo_label(&parse_combo("Digit1")), "1");
        assert_eq!(dedupe(&["KeyA".into(), "KeyA".into(), "KeyB".into()]).len(), 2);
    }
}
