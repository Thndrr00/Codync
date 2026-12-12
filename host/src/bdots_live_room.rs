#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/live-files/logic.ts` and `canvas/dots.ts` (Apache 2.0): a live
//! file on the phone — what its bar says about the connection, why it can't open, where a person or an agent is, the
//! faces a bar has room for and the "who's here" groups, how an Office upload is named, and the dotted plane's color.
//!
//! A view-only file says so before its unsent changes; offline says whether changes wait on the phone. The faces leave
//! this person out (the list puts them first in each group). Only `botInsights` uses this.
//!
//! `bdots_color_pick` reads a six-digit hex color.

use serde_json::{Value, json};

/// The faces a bar has room for; the rest is "+N".
pub const HERE_FACES: usize = 3;

/// What the bar says under a live file's name.
pub const LIVE_STATUS_WORDS: &[&str] = &["opening", "saved", "saving", "offline", "offlineKept", "readOnly"];

/// Why a file can't be opened.
pub const LIVE_CLOSED: &[&str] = &["missing", "signedOut", "broken"];

/// What an Office upload is, in the words over its preview.
pub const OFFICE_KINDS: &[&str] = &["excel", "ods", "csv", "powerpoint", "word"];

/// The canvas's dotted plane, one runtime shader.
pub const DOTS_SHADER: &str = r#"
uniform float2 off;
uniform float spacing;
uniform float r;
uniform float4 color;

half4 main(float2 p) {
  float2 m = mod(p - off, spacing);
  float2 d = min(m, spacing - m);
  float a = clamp(r + 0.5 - length(d), 0.0, 1.0) * color.a;
  return half4(color.rgb * a, a);
}
"#;

/// What the bar says under a live file's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveStatusWord {
    Opening,
    Saved,
    Saving,
    Offline,
    OfflineKept,
    ReadOnly,
}

impl LiveStatusWord {
    pub fn as_str(self) -> &'static str {
        match self {
            LiveStatusWord::Opening => "opening",
            LiveStatusWord::Saved => "saved",
            LiveStatusWord::Saving => "saving",
            LiveStatusWord::Offline => "offline",
            LiveStatusWord::OfflineKept => "offlineKept",
            LiveStatusWord::ReadOnly => "readOnly",
        }
    }
}

/// Why a file can't be opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveClosed {
    Missing,
    SignedOut,
    Broken,
}

impl LiveClosed {
    pub fn as_str(self) -> &'static str {
        match self {
            LiveClosed::Missing => "missing",
            LiveClosed::SignedOut => "signedOut",
            LiveClosed::Broken => "broken",
        }
    }
}

/// Someone in a file, as the faces and the list read them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PeerView {
    pub name: String,
    pub self_: bool,
    pub editing: bool,
}

/// Where someone is in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Where {
    Activity(String),
    Range { label: String, editing: bool },
    Slide { n: usize, editing: bool },
    Shapes(usize),
    Editing,
    Viewing,
}

/// A color as straight channels, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

/// The bar's status.
pub fn live_status_word(status: &str, mode: &str, unsent: bool, loaded: bool) -> LiveStatusWord {
    if !loaded {
        return if status == "offline" { LiveStatusWord::Offline } else { LiveStatusWord::Opening };
    }
    if status == "offline" || status == "connecting" {
        return if unsent { LiveStatusWord::OfflineKept } else { LiveStatusWord::Offline };
    }
    if mode == "view" {
        return LiveStatusWord::ReadOnly;
    }
    if unsent { LiveStatusWord::Saving } else { LiveStatusWord::Saved }
}

/// Why a file can't be opened, for the screen's empty state; none while it can.
pub fn live_closed(status: &str, error: Option<&str>) -> Option<LiveClosed> {
    if status != "closed" {
        return None;
    }
    Some(match error {
        Some("unauthorized") => LiveClosed::SignedOut,
        Some("invalid") => LiveClosed::Broken,
        _ => LiveClosed::Missing,
    })
}

/// An agent's activity key ("live.activity.writing" or "writing") as the key under `live.activity`.
pub fn activity_key(key: &str) -> String {
    key.strip_prefix("live.activity.").unwrap_or(key).to_owned()
}

/// A selection by its A1 range, with the sheet's name when the file has more than one.
pub fn sheet_range_label(range: Option<&str>, sheet: Option<&str>, multiple_sheets: bool) -> Option<String> {
    let range = range?;
    match (multiple_sheets, sheet) {
        (true, Some(sheet)) => Some(format!("{sheet}!{range}")),
        _ => Some(range.to_owned()),
    }
}

/// Where someone is in a file, first match: its activity, the range it selected, its slide, the shapes it edits.
pub fn where_in_file(
    activity: Option<&str>,
    range: Option<&str>,
    slide: Option<usize>,
    shapes: usize,
    editing: bool,
) -> Where {
    if let Some(activity) = activity {
        return Where::Activity(activity_key(activity));
    }
    if let Some(range) = range {
        return Where::Range { label: range.to_owned(), editing };
    }
    if let Some(n) = slide {
        return Where::Slide { n, editing };
    }
    if editing && shapes > 0 {
        return Where::Shapes(shapes);
    }
    if editing { Where::Editing } else { Where::Viewing }
}

/// Who the bar's faces show: everyone but this person, at most `max`; the rest is a count.
pub fn here_faces(peers: &[PeerView], max: usize) -> (Vec<PeerView>, usize) {
    let others: Vec<&PeerView> = peers.iter().filter(|peer| !peer.self_).collect();
    let shown = others.iter().take(max).map(|peer| (*peer).clone()).collect();
    (shown, others.len().saturating_sub(max))
}

/// The "who's here" groups: who edits, then who looks, this person first in each.
pub fn here_groups(peers: &[PeerView]) -> Vec<(&'static str, Vec<PeerView>)> {
    let own = |list: Vec<&PeerView>| {
        let mut out: Vec<PeerView> = list.iter().filter(|peer| peer.self_).map(|peer| (*peer).clone()).collect();
        out.extend(list.iter().filter(|peer| !peer.self_).map(|peer| (*peer).clone()));
        out
    };
    let editing: Vec<&PeerView> = peers.iter().filter(|peer| peer.editing).collect();
    let viewing: Vec<&PeerView> = peers.iter().filter(|peer| !peer.editing).collect();
    let mut groups = Vec::new();
    if !editing.is_empty() {
        groups.push(("editing", own(editing)));
    }
    if !viewing.is_empty() {
        groups.push(("viewing", own(viewing)));
    }
    groups
}

/// What an upload is, by its name, else by how it shows.
pub fn office_kind_of(name: &str, view: &str) -> &'static str {
    let extension = name
        .trim()
        .rsplit_once('.')
        .map(|(_, extension)| extension)
        .filter(|extension| {
            (1..=8).contains(&extension.len()) && extension.chars().all(|ch| ch.is_ascii_alphanumeric())
        })
        .map(str::to_lowercase)
        .unwrap_or_default();
    if extension == "ods" {
        return "ods";
    }
    if extension == "csv" || extension == "tsv" {
        return "csv";
    }
    if view == "deck" {
        return "powerpoint";
    }
    if view == "word" {
        return "word";
    }
    "excel"
}

/// A theme color as straight RGBA in 0..1; black when unreadable.
pub fn color_floats(css: &str) -> Rgba {
    let trimmed = css.trim();
    if let Some(rest) = trimmed.strip_prefix('#') {
        let full = if rest.len() == 3 && rest.chars().all(|ch| ch.is_ascii_hexdigit()) {
            rest.chars().flat_map(|ch| [ch, ch]).collect::<String>()
        } else {
            rest.to_owned()
        };
        if let Some(color) = crate::bdots_color_pick::hex_rgb(&full) {
            return Rgba { r: color.r / 255.0, g: color.g / 255.0, b: color.b / 255.0, a: 1.0 };
        }
    }
    let function = trimmed.strip_prefix("rgba").or_else(|| trimmed.strip_prefix("rgb"));
    if let Some(rest) = function {
        if let Some(inner) = rest.strip_prefix('(').and_then(|rest| rest.strip_suffix(')')) {
            let parts: Vec<f64> = inner.split(',').map(|part| part.trim().parse().unwrap_or(0.0)).collect();
            let part = |index: usize, fallback: f64| parts.get(index).copied().unwrap_or(fallback);
            let alpha = part(3, 1.0);
            return Rgba {
                r: part(0, 0.0) / 255.0,
                g: part(1, 0.0) / 255.0,
                b: part(2, 0.0) / 255.0,
                a: if alpha.is_finite() { alpha } else { 1.0 },
            };
        }
    }
    Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }
}

/// A where for the card.
fn where_json(place: &Where) -> Value {
    match place {
        Where::Activity(key) => json!({ "kind": "activity", "key": key }),
        Where::Range { label, editing } => json!({ "kind": "range", "label": label, "editing": editing }),
        Where::Slide { n, editing } => json!({ "kind": "slide", "n": n, "editing": editing }),
        Where::Shapes(count) => json!({ "kind": "shapes", "count": count }),
        Where::Editing => json!({ "kind": "editing" }),
        Where::Viewing => json!({ "kind": "viewing" }),
    }
}

/// A peer for the card.
fn peer_json(peer: &PeerView) -> Value {
    json!({ "name": peer.name, "own": peer.self_, "editing": peer.editing })
}

/// The state the card reads.
pub fn view() -> Value {
    let peers = vec![
        PeerView { name: "Ada".to_owned(), self_: true, editing: true },
        PeerView { name: "Bo".to_owned(), self_: false, editing: true },
        PeerView { name: "Cy".to_owned(), self_: false, editing: false },
        PeerView { name: "Di".to_owned(), self_: false, editing: false },
    ];
    let (shown, more) = here_faces(&peers, 2);
    let groups = here_groups(&peers);
    let red = color_floats("#ff0000");
    let short = color_floats("#f00");
    let alpha = color_floats("rgba(0, 128, 255, 0.5)");
    let plain = color_floats("rgb(10, 20, 30)");
    let bad = color_floats("nope");
    json!({
        "headline": format!("{} statuses · {} peers", LIVE_STATUS_WORDS.len(), peers.len()),
        "tone": "accent",
        "icon": "person.2.wave.2",
        "statuses": {
            "opening": live_status_word("saving", "edit", false, false).as_str(),
            "offlineLoading": live_status_word("offline", "edit", false, false).as_str(),
            "saved": live_status_word("ready", "edit", false, true).as_str(),
            "saving": live_status_word("ready", "edit", true, true).as_str(),
            "offline": live_status_word("connecting", "edit", false, true).as_str(),
            "kept": live_status_word("offline", "edit", true, true).as_str(),
            "readOnly": live_status_word("ready", "view", true, true).as_str(),
        },
        "words": LIVE_STATUS_WORDS,
        "closed": {
            "open": live_closed("ready", None).map(LiveClosed::as_str),
            "signedOut": live_closed("closed", Some("unauthorized")).map(LiveClosed::as_str),
            "broken": live_closed("closed", Some("invalid")).map(LiveClosed::as_str),
            "missing": live_closed("closed", Some("other")).map(LiveClosed::as_str),
        },
        "kinds": LIVE_CLOSED,
        "activity": {
            "full": activity_key("live.activity.writing"),
            "short": activity_key("writing"),
        },
        "range": {
            "one": sheet_range_label(Some("B4:C10"), Some("Ventas"), false),
            "many": sheet_range_label(Some("B4:C10"), Some("Ventas"), true),
            "none": sheet_range_label(None, Some("Ventas"), true),
        },
        "wheres": {
            "activity": where_json(&where_in_file(Some("live.activity.writing"), Some("B4"), Some(2), 3, true)),
            "range": where_json(&where_in_file(None, Some("B4:C10"), Some(2), 3, true)),
            "slide": where_json(&where_in_file(None, None, Some(3), 3, true)),
            "shapes": where_json(&where_in_file(None, None, None, 3, true)),
            "editing": where_json(&where_in_file(None, None, None, 0, true)),
            "viewing": where_json(&where_in_file(None, None, None, 0, false)),
        },
        "here": {
            "shown": shown.iter().map(peer_json).collect::<Vec<_>>(),
            "more": more,
            "groups": groups.iter().map(|(key, list)| json!({
                "key": key,
                "peers": list.iter().map(peer_json).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "room": HERE_FACES,
        },
        "office": {
            "sheets": office_kind_of("presupuesto.xlsx", "sheet"),
            "ods": office_kind_of("datos.ODS", "sheet"),
            "csv": office_kind_of("tabla.tsv", "sheet"),
            "deck": office_kind_of("charla.key", "deck"),
            "word": office_kind_of("carta.docx", "word"),
            "bad": office_kind_of("archivo.conextension", "sheet"),
        },
        "officeKinds": OFFICE_KINDS,
        "dots": {
            "shader": DOTS_SHADER.lines().count(),
            "red": rgba_json(red),
            "short": rgba_json(short),
            "alpha": rgba_json(alpha),
            "plain": rgba_json(plain),
            "bad": rgba_json(bad),
        },
        "line": format!("{} · {}", peers.len(), LIVE_STATUS_WORDS.len()),
        "summary": [
            { "key": "statuses", "value": LIVE_STATUS_WORDS.len().to_string() },
            { "key": "peers", "value": peers.len().to_string() },
            { "key": "office", "value": OFFICE_KINDS.len().to_string() },
        ],
    })
}

/// A color for the card.
fn rgba_json(color: Rgba) -> Value {
    json!({ "r": color.r, "g": color.g, "b": color.b, "a": color.a })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_word() {
        assert_eq!(live_status_word("saving", "edit", false, false), LiveStatusWord::Opening);
        assert_eq!(live_status_word("offline", "edit", false, false), LiveStatusWord::Offline);
        assert_eq!(live_status_word("ready", "edit", false, true), LiveStatusWord::Saved);
        assert_eq!(live_status_word("ready", "edit", true, true), LiveStatusWord::Saving);
        assert_eq!(live_status_word("connecting", "edit", false, true), LiveStatusWord::Offline);
        assert_eq!(live_status_word("offline", "edit", true, true), LiveStatusWord::OfflineKept);
        // a view-only file says so before its unsent changes
        assert_eq!(live_status_word("ready", "view", true, true), LiveStatusWord::ReadOnly);
        // why it can't open
        assert_eq!(live_closed("ready", None), None);
        assert_eq!(live_closed("closed", Some("unauthorized")), Some(LiveClosed::SignedOut));
        assert_eq!(live_closed("closed", Some("invalid")), Some(LiveClosed::Broken));
        assert_eq!(live_closed("closed", None), Some(LiveClosed::Missing));
        assert_eq!(live_closed("closed", Some("other")), Some(LiveClosed::Missing));
        assert_eq!(LiveStatusWord::OfflineKept.as_str(), "offlineKept");
        assert_eq!(LiveClosed::SignedOut.as_str(), "signedOut");
    }

    #[test]
    fn the_where() {
        assert_eq!(activity_key("live.activity.writing"), "writing");
        assert_eq!(activity_key("writing"), "writing");
        assert_eq!(sheet_range_label(Some("B4:C10"), Some("Ventas"), true).as_deref(), Some("Ventas!B4:C10"));
        assert_eq!(sheet_range_label(Some("B4:C10"), Some("Ventas"), false).as_deref(), Some("B4:C10"));
        assert_eq!(sheet_range_label(None, Some("Ventas"), true), None);
        // first match: activity, range, slide, the shapes it edits
        assert_eq!(
            where_in_file(Some("live.activity.writing"), Some("B4"), Some(2), 3, true),
            Where::Activity("writing".to_owned())
        );
        assert_eq!(
            where_in_file(None, Some("B4:C10"), Some(2), 3, true),
            Where::Range { label: "B4:C10".to_owned(), editing: true }
        );
        assert_eq!(where_in_file(None, None, Some(3), 3, true), Where::Slide { n: 3, editing: true });
        assert_eq!(where_in_file(None, None, None, 3, true), Where::Shapes(3));
        assert_eq!(where_in_file(None, None, None, 0, true), Where::Editing);
        assert_eq!(where_in_file(None, None, None, 3, false), Where::Viewing);
    }

    #[test]
    fn the_faces_and_the_groups() {
        let peer = |name: &str, self_: bool, editing: bool| PeerView { name: name.to_owned(), self_, editing };
        let peers =
            vec![peer("Ada", true, true), peer("Bo", false, true), peer("Cy", false, false), peer("Di", false, false)];
        let (shown, more) = here_faces(&peers, 2);
        assert_eq!(shown.iter().map(|peer| peer.name.as_str()).collect::<Vec<_>>(), ["Bo", "Cy"]);
        assert_eq!(more, 1);
        let (all, none) = here_faces(&peers, 10);
        assert_eq!(all.len(), 3);
        assert_eq!(none, 0);
        let groups = here_groups(&peers);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0, "editing");
        assert_eq!(groups[0].1.iter().map(|peer| peer.name.as_str()).collect::<Vec<_>>(), ["Ada", "Bo"]);
        assert_eq!(groups[1].0, "viewing");
        assert_eq!(groups[1].1.iter().map(|peer| peer.name.as_str()).collect::<Vec<_>>(), ["Cy", "Di"]);
        // an empty group is left out
        let only_viewing = here_groups(&peers[2..]);
        assert_eq!(only_viewing.len(), 1);
        assert_eq!(only_viewing[0].0, "viewing");
    }

    #[test]
    fn the_office_names() {
        assert_eq!(office_kind_of("presupuesto.xlsx", "sheet"), "excel");
        assert_eq!(office_kind_of("datos.ODS", "sheet"), "ods");
        assert_eq!(office_kind_of("tabla.tsv", "sheet"), "csv");
        assert_eq!(office_kind_of("tabla.csv", "sheet"), "csv");
        assert_eq!(office_kind_of("charla.key", "deck"), "powerpoint");
        assert_eq!(office_kind_of("carta.docx", "word"), "word");
        assert_eq!(office_kind_of("archivo.conextension", "sheet"), "excel");
        assert_eq!(office_kind_of("sin-extension", "deck"), "powerpoint");
        assert_eq!(office_kind_of("a.ods", "word"), "ods");
    }

    #[test]
    fn the_dotted_plane_color() {
        assert_eq!(color_floats("#ff0000"), Rgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 });
        assert_eq!(color_floats("#f00"), Rgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 });
        let alpha = color_floats("rgba(0, 128, 255, 0.5)");
        assert_eq!(alpha.r, 0.0);
        assert!((alpha.g - 128.0 / 255.0).abs() < 1e-9);
        assert_eq!(alpha.b, 1.0);
        assert_eq!(alpha.a, 0.5);
        let plain = color_floats("rgb(10, 20, 30)");
        assert!((plain.r - 10.0 / 255.0).abs() < 1e-9);
        assert_eq!(plain.a, 1.0);
        assert_eq!(color_floats("nope"), Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 });
        assert!(!DOTS_SHADER.is_empty());
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["statuses"]["saving"], "saving");
        assert_eq!(state["statuses"]["readOnly"], "readOnly");
        assert_eq!(state["closed"]["open"], null);
        assert_eq!(state["closed"]["broken"], "broken");
        assert_eq!(state["activity"]["short"], "writing");
        assert_eq!(state["range"]["many"], "Ventas!B4:C10");
        assert_eq!(state["range"]["none"], null);
        assert_eq!(state["wheres"]["activity"]["key"], "writing");
        assert_eq!(state["wheres"]["viewing"]["kind"], "viewing");
        assert_eq!(state["here"]["shown"][0]["name"], "Bo");
        assert_eq!(state["here"]["more"], 1);
        assert_eq!(state["here"]["groups"][0]["key"], "editing");
        assert_eq!(state["office"]["ods"], "ods");
        assert_eq!(state["dots"]["short"]["r"], 1.0);
        assert_eq!(state["summary"][0]["key"], "statuses");
    }
}
