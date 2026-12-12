#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/core/flow.ts`: dictation keys, speaker colours
//! and the clock label. Custom combos are normalized by `bdots_key_combos`. Only `botInsights`
//! calls this.

use serde_json::Value;

/// Keys Flow can listen for (FlowKey).
pub const FLOW_KEYS: [&str; 8] =
    ["right_ctrl", "right_alt", "right_shift", "left_ctrl_super", "left_ctrl", "left_alt", "left_shift", "custom"];

/// Edges where the dictation pill can sit (Edge).
pub const EDGES: [&str; 5] = ["bottom", "bottom-left", "bottom-right", "left", "right"];

/// Note styles (Style).
pub const STYLES: [&str; 3] = ["verbatim", "natural", "polished"];

/// One colour per person in a call (SPEAKER_COLORS).
pub const SPEAKER_COLORS: [&str; 6] = ["#3B9EFF", "#34D399", "#A78BFA", "#F7B32B", "#F472B6", "#22D3EE"];

/// A preference's key as the pages write it (flowKeyId).
pub fn flow_key_id(key: &str, combo: &[String]) -> String {
    if key == "custom" { format!("custom:{}", combo.join("+")) } else { key.to_owned() }
}

/// Whether a key is one Flow knows.
pub fn is_flow_key(key: &str) -> bool {
    FLOW_KEYS.contains(&key)
}

/// Whether an edge is known.
pub fn is_edge(edge: &str) -> bool {
    EDGES.contains(&edge)
}

/// Whether a style is known.
pub fn is_style(style: &str) -> bool {
    STYLES.contains(&style)
}

/// Colour of a speaker, cycling from the first (speakerColor).
pub fn speaker_color(index: i64) -> &'static str {
    let wrapped = (index.max(0) as usize) % SPEAKER_COLORS.len();
    SPEAKER_COLORS[wrapped]
}

/// Seconds as `m:ss` or `h:mm:ss` (clock).
pub fn clock(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as i64;
    let two = |value: i64| format!("{value:02}");
    if total >= 3600 {
        format!("{}:{}:{}", total / 3600, two((total % 3600) / 60), two(total % 60))
    } else {
        format!("{}:{}", total / 60, two(total % 60))
    }
}

/// Custom combo from key ids, using the shared combo rules.
pub fn custom_combo(keys: &[String]) -> Vec<String> {
    crate::bdots_key_combos::combo_from_keys(keys)
}

/// Whether an id describes a custom shortcut.
pub fn is_custom_key(id: &str) -> bool {
    id.starts_with("custom:")
}

/// Key part of an id.
pub fn key_from_id(id: &str) -> &str {
    if is_custom_key(id) { "custom" } else { id }
}

/// Combo part of a custom id.
pub fn combo_from_id(id: &str) -> Vec<String> {
    id.strip_prefix("custom:")
        .map_or_else(Vec::new, |combo| combo.split('+').filter(|key| !key.is_empty()).map(str::to_owned).collect())
}

/// Unknown or Wayland-held key ids stay as written.
pub fn normalize_key(id: &str) -> &str {
    if id.is_empty() || id == "wayland" || is_custom_key(id) || is_flow_key(id) { id } else { "" }
}

/// Whether the desktop holds the key (Wayland).
pub fn is_wayland(id: &str) -> bool {
    id == "wayland"
}

/// Index of a speaker among `count` participants.
pub fn speaker_index(count: usize, index: usize) -> Option<usize> {
    (index < count).then_some(index)
}

/// Alignment of the pill on an edge.
pub fn edge_alignment(edge: &str) -> &'static str {
    match edge {
        "bottom-left" | "left" => "leading",
        "bottom-right" | "right" => "trailing",
        _ => "center",
    }
}

/// Human label of a note style.
pub fn style_label(style: &str) -> &'static str {
    match style {
        "verbatim" => "Verbatim",
        "natural" => "Natural",
        "polished" => "Polished",
        _ => "",
    }
}

/// Whether a summary engine is known.
pub fn is_summary_engine(engine: &str) -> bool {
    engine == "claude" || engine == "off"
}

/// Whether the pill should be hidden until needed.
pub fn should_hide_pill(prefs: &Value) -> bool {
    prefs["hidePill"].as_bool().unwrap_or(false)
}

/// One line describing a flow preference.
pub fn flow_line(key: &str, edge: &str, style: &str) -> String {
    format!("{key} · {edge} · {}", style_label(style))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(key: &str, speakers: usize, style: &str, enabled: bool) -> Vec<(&'static str, String)> {
    vec![
        ("keys", count_label(FLOW_KEYS.len())),
        ("key", key.to_owned()),
        ("speakers", count_label(speakers)),
        ("style", style_label(style).to_owned()),
        ("enabled", if enabled { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_edges() {
        assert_eq!(FLOW_KEYS.len(), 8);
        assert_eq!(EDGES.len(), 5);
        assert_eq!(STYLES.len(), 3);
        assert_eq!(SPEAKER_COLORS.len(), 6);
        assert!(is_flow_key("right_ctrl"));
        assert!(!is_flow_key("space"));
        assert!(is_edge("bottom-left"));
        assert!(!is_edge("top"));
        assert!(is_style("polished"));
        assert!(!is_style("raw"));
        assert_eq!(edge_alignment("left"), "leading");
        assert_eq!(edge_alignment("right"), "trailing");
        assert_eq!(edge_alignment("bottom"), "center");
        assert_eq!(style_label("natural"), "Natural");
        assert_eq!(style_label("other"), "");
    }

    #[test]
    fn ids_and_combos() {
        assert_eq!(flow_key_id("right_ctrl", &[]), "right_ctrl");
        assert_eq!(flow_key_id("custom", &["ControlLeft".into(), "KeyF".into()]), "custom:ControlLeft+KeyF");
        assert!(is_custom_key("custom:ControlLeft+KeyF"));
        assert!(!is_custom_key("right_alt"));
        assert_eq!(key_from_id("custom:KeyF"), "custom");
        assert_eq!(key_from_id("wayland"), "wayland");
        assert_eq!(combo_from_id("custom:ControlLeft+KeyF"), ["ControlLeft", "KeyF"]);
        assert!(combo_from_id("right_ctrl").is_empty());
        assert_eq!(custom_combo(&["KeyF", "ControlLeft"]), ["ControlLeft", "KeyF"]);
        assert_eq!(normalize_key("unknown"), "");
        assert_eq!(normalize_key("wayland"), "wayland");
        assert!(is_wayland("wayland"));
    }

    #[test]
    fn colours_and_clock() {
        assert_eq!(speaker_color(0), "#3B9EFF");
        assert_eq!(speaker_color(6), "#3B9EFF");
        assert_eq!(speaker_color(-3), "#3B9EFF");
        assert_eq!(clock(75.0), "1:15");
        assert_eq!(clock(3725.0), "1:02:05");
        assert_eq!(clock(-10.0), "0:00");
        assert_eq!(speaker_index(2, 1), Some(1));
        assert_eq!(speaker_index(2, 2), None);
        assert!(is_summary_engine("claude"));
        assert!(!is_summary_engine("other"));
    }

    #[test]
    fn presentation() {
        assert!(should_hide_pill(&serde_json::json!({"hidePill": true})));
        assert!(!should_hide_pill(&serde_json::json!({})));
        assert!(flow_line("right_ctrl", "bottom", "natural").contains("Natural"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary("right_ctrl", 2, "natural", true).len(), 5);
    }
}
