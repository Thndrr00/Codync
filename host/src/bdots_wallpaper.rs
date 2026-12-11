#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `packages/client/src/lib/wallpaper.ts` (Apache 2.0): a conversation's
//! background — one behind every conversation, one per conversation that wins over it — what a stored value may
//! be, and how "auto" becomes a colour.
//!
//! Nothing chosen is no background, the app as it always was. A background a build does not know is dropped
//! rather than guessed. A photo is only one of mine: the server's own path, with its sixteen hex characters and
//! one of three formats; its darkening is kept between nothing and four fifths, and its point of interest
//! between 0 and 1. Only `botInsights` uses this.
//!
//! `bdots_chat_look` decides how the words are drawn; this is what is behind them.

use serde_json::{Value, json};

/// The agents' colours a background may take.
pub const HUES: [&str; 8] = ["sky", "indigo", "violet", "rose", "amber", "green", "teal", "graphite"];

/// The quiet colours of drawings and colour.
pub const NEUTRALS: [&str; 3] = ["paper", "mist", "sand"];

/// The kinds of background.
pub const KINDS: [&str; 6] = ["none", "sky", "drawings", "agents", "color", "photo"];

/// What the picker shows, family by family.
pub const CHOICES: [(&str, &[&str]); 3] = [
    ("sky", &["auto", "sky", "indigo", "violet", "rose", "amber", "green", "teal"]),
    ("drawings", &["auto", "paper", "sky", "violet", "rose", "green", "teal"]),
    ("color", &["paper", "mist", "sand", "sky", "violet", "rose", "green", "teal"]),
];

/// How dark a photo goes in the dark theme until the person moves it.
pub const DEFAULT_PHOTO_DIM: f64 = 0.45;

/// And how dark it may be made.
pub const MAX_PHOTO_DIM: f64 = 0.8;

/// Where the server keeps a person's photo.
pub const PHOTO_PREFIX: &str = "/api/app/wallpapers/";

/// A background.
#[derive(Clone, Debug, PartialEq)]
pub struct Wallpaper {
    /// One of `KINDS`.
    pub kind: String,
    /// "auto" or a hue, on a sky or drawings; a hue or a neutral on a colour.
    pub color: Option<String>,
    /// A photo's address on this server.
    pub url: Option<String>,
    pub dim: f64,
    /// The photo's point of interest, kept on screen.
    pub x: f64,
    pub y: f64,
}

impl Default for Wallpaper {
    fn default() -> Self {
        Self { kind: "none".to_owned(), color: None, url: None, dim: 0.0, x: 0.5, y: 0.5 }
    }
}

/// A person's choices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prefs {
    /// The background behind every conversation.
    pub wallpaper: Option<Wallpaper>,
    /// A conversation's own, by channel, over the one above.
    pub wallpapers: Vec<(String, Wallpaper)>,
}

/// Whether a name is one of the agents' colours.
pub fn is_hue(color: &str) -> bool {
    HUES.contains(&color)
}

/// Whether a name is one of the quiet colours.
pub fn is_neutral(color: &str) -> bool {
    NEUTRALS.contains(&color)
}

/// Whether a name is one of the kinds.
pub fn is_kind(kind: &str) -> bool {
    KINDS.contains(&kind)
}

/// Whether a colour means "this conversation's own".
pub fn is_auto(color: &str) -> bool {
    color == "auto"
}

/// A number kept between 0 and 1, when it is a number at all.
pub fn clamp_unit(value: f64) -> f64 {
    if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 }
}

/// Whether an address is one of the person's photos on this server.
pub fn photo_path_ok(url: &str) -> bool {
    let Some(rest) = url.strip_prefix(PHOTO_PREFIX) else {
        return false;
    };
    let Some((id, file)) = rest.split_once('/') else {
        return false;
    };
    if id.is_empty() || id.contains('/') {
        return false;
    }
    let Some((hash, extension)) = file.rsplit_once('.') else {
        return false;
    };
    matches!(extension, "jpg" | "png" | "webp") && hash.len() == 16 && hash.chars().all(|ch| ch.is_ascii_hexdigit())
}

/// A stored or sent value as a background this build knows; anything else is dropped.
pub fn wallpaper_of(value: &Value) -> Option<Wallpaper> {
    let kind = value.get("kind").and_then(Value::as_str)?;
    let color = value.get("color").and_then(Value::as_str);
    match kind {
        "none" => Some(Wallpaper { kind: "none".to_owned(), ..Wallpaper::default() }),
        "agents" => Some(Wallpaper { kind: "agents".to_owned(), ..Wallpaper::default() }),
        "sky" => match color {
            Some(color) if is_auto(color) || is_hue(color) => {
                Some(Wallpaper { kind: "sky".to_owned(), color: Some(color.to_owned()), ..Wallpaper::default() })
            }
            _ => None,
        },
        "drawings" => match color {
            Some(color) if is_auto(color) || is_hue(color) || is_neutral(color) => {
                Some(Wallpaper { kind: "drawings".to_owned(), color: Some(color.to_owned()), ..Wallpaper::default() })
            }
            _ => None,
        },
        "color" => match color {
            Some(color) if is_hue(color) || is_neutral(color) => {
                Some(Wallpaper { kind: "color".to_owned(), color: Some(color.to_owned()), ..Wallpaper::default() })
            }
            _ => None,
        },
        "photo" => {
            let url = value.get("url").and_then(Value::as_str)?;
            if !photo_path_ok(url) {
                return None;
            }
            let unit = |key: &str| value.get(key).and_then(Value::as_f64).map(clamp_unit);
            Some(Wallpaper {
                kind: "photo".to_owned(),
                color: None,
                url: Some(url.to_owned()),
                dim: unit("dim").map_or(DEFAULT_PHOTO_DIM, |dim| dim.min(MAX_PHOTO_DIM)),
                x: unit("x").unwrap_or(0.5),
                y: unit("y").unwrap_or(0.5),
            })
        }
        _ => None,
    }
}

/// Whether two backgrounds are the same choice (a picker's check mark).
pub fn same_wallpaper(left: Option<&Wallpaper>, right: Option<&Wallpaper>) -> bool {
    let (Some(left), Some(right)) = (left, right) else {
        return false;
    };
    if left.kind != right.kind {
        return false;
    }
    if left.kind == "photo" {
        return left.url == right.url;
    }
    left.color == right.color
}

/// The picker's choices in a family.
pub fn choices_of(family: &str) -> Vec<&'static str> {
    CHOICES.iter().find(|(known, _)| *known == family).map_or(Vec::new(), |(_, choices)| choices.to_vec())
}

/// Whether a colour is one of a family's choices.
pub fn is_choice(family: &str, color: &str) -> bool {
    choices_of(family).contains(&color)
}

/// The background behind every conversation: what the person chose, else none.
pub fn default_wallpaper(prefs: Option<&Prefs>) -> Wallpaper {
    prefs.and_then(|prefs| prefs.wallpaper.clone()).unwrap_or_default()
}

/// This conversation's own choice, when it has one.
pub fn conversation_wallpaper<'a>(prefs: Option<&'a Prefs>, channel: Option<&str>) -> Option<&'a Wallpaper> {
    let channel = channel?;
    prefs?.wallpapers.iter().find(|(id, _)| id == channel).map(|(_, wallpaper)| wallpaper)
}

/// The background a conversation shows: its own, or the one behind every conversation.
pub fn wallpaper_for(prefs: Option<&Prefs>, channel: Option<&str>) -> Wallpaper {
    conversation_wallpaper(prefs, channel).cloned().unwrap_or_else(|| default_wallpaper(prefs))
}

/// A background with "auto" made this conversation's colour, or the workspace's sky.
pub fn resolve_auto(wallpaper: &Wallpaper, own: Option<&str>) -> Wallpaper {
    if (wallpaper.kind == "sky" || wallpaper.kind == "drawings") && wallpaper.color.as_deref() == Some("auto") {
        let mut out = wallpaper.clone();
        out.color = Some(own.filter(|hue| is_hue(hue)).unwrap_or("sky").to_owned());
        return out;
    }
    wallpaper.clone()
}

/// How a kind reads.
pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "none" => "None",
        "sky" => "Sky",
        "drawings" => "Drawings",
        "agents" => "Agents",
        "color" => "Colour",
        "photo" => "Photo",
        _ => "",
    }
}

/// Summary rows for the card.
pub fn summary(prefs: Option<&Prefs>, channel: Option<&str>) -> Vec<(&'static str, String)> {
    let wallpaper = wallpaper_for(prefs, channel);
    vec![
        ("kind", kind_label(&wallpaper.kind).to_owned()),
        ("color", wallpaper.color.clone().unwrap_or_default()),
        ("hues", HUES.len().to_string()),
        ("perChannel", prefs.map_or(0, |prefs| prefs.wallpapers.len()).to_string()),
    ]
}

/// The state the card reads.
pub fn view(prefs: Option<&Prefs>, channel: Option<&str>) -> Value {
    let chosen = wallpaper_for(prefs, channel);
    let resolved = resolve_auto(&chosen, Some("rose"));
    json!({
        "kind": chosen.kind,
        "color": chosen.color,
        "label": kind_label(&chosen.kind),
        "resolved": resolved.color,
        "photo": chosen.url,
        "dim": chosen.dim,
        "own": conversation_wallpaper(prefs, channel).is_some(),
        "line": format!("{} · {}", kind_label(&chosen.kind), chosen.color.unwrap_or_default()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn photo(path: &str) -> Value {
        json!({ "kind": "photo", "url": path, "dim": 0.5, "x": 0.25, "y": 0.75 })
    }

    #[test]
    fn constants() {
        assert_eq!(HUES.len(), 8);
        assert_eq!(NEUTRALS.len(), 3);
        assert_eq!(KINDS.len(), 6);
        assert_eq!(CHOICES.len(), 3);
        assert_eq!((DEFAULT_PHOTO_DIM, MAX_PHOTO_DIM), (0.45, 0.8));
        assert_eq!(PHOTO_PREFIX, "/api/app/wallpapers/");
    }

    #[test]
    fn the_names() {
        assert!(is_hue("sky"));
        assert!(is_hue("graphite"));
        assert!(!is_hue("paper"));
        assert!(is_neutral("paper"));
        assert!(!is_neutral("rose"));
        assert!(is_kind("drawings"));
        assert!(!is_kind("stars"));
        assert!(is_auto("auto"));
        assert!(!is_auto("sky"));
    }

    #[test]
    fn the_choices() {
        // the sky has no graphite
        let sky = choices_of("sky");
        assert_eq!(sky.len(), 8);
        assert!(sky.contains(&"auto"));
        assert!(!sky.contains(&"graphite"));
        assert_eq!(choices_of("drawings").len(), 7);
        assert_eq!(choices_of("color").len(), 8);
        assert!(choices_of("nowhere").is_empty());
        assert!(is_choice("color", "sand"));
        assert!(!is_choice("sky", "graphite"));
    }

    #[test]
    fn what_a_stored_value_may_be() {
        assert_eq!(wallpaper_of(&json!({"kind": "none"})).unwrap().kind, "none");
        assert_eq!(wallpaper_of(&json!({"kind": "agents"})).unwrap().kind, "agents");
        assert_eq!(wallpaper_of(&json!({"kind": "sky", "color": "auto"})).unwrap().color.as_deref(), Some("auto"));
        assert_eq!(wallpaper_of(&json!({"kind": "sky", "color": "rose"})).unwrap().color.as_deref(), Some("rose"));
        // a sky may not take a neutral, but drawings and a colour may
        assert!(wallpaper_of(&json!({"kind": "sky", "color": "paper"})).is_none());
        assert!(wallpaper_of(&json!({"kind": "drawings", "color": "paper"})).is_some());
        assert!(wallpaper_of(&json!({"kind": "color", "color": "sand"})).is_some());
        assert!(wallpaper_of(&json!({"kind": "color", "color": "auto"})).is_none());
        // a kind we do not know, or nothing
        assert!(wallpaper_of(&json!({"kind": "stars"})).is_none());
        assert!(wallpaper_of(&json!({})).is_none());
        assert!(wallpaper_of(&json!("sky")).is_none());
    }

    #[test]
    fn a_photo_is_only_one_of_mine() {
        let good = photo("/api/app/wallpapers/abc/0123456789abcdef.jpg");
        let parsed = wallpaper_of(&good).unwrap();
        assert_eq!(parsed.kind, "photo");
        assert_eq!(parsed.dim, 0.5);
        assert_eq!((parsed.x, parsed.y), (0.25, 0.75));
        // the three formats
        for extension in ["jpg", "png", "webp"] {
            assert!(photo_path_ok(&format!("/api/app/wallpapers/abc/0123456789abcdef.{extension}")));
        }
        // not sixteen hex characters, another format, or another host
        assert!(!photo_path_ok("/api/app/wallpapers/abc/0123.jpg"));
        assert!(!photo_path_ok("/api/app/wallpapers/abc/0123456789abcdeg.jpg"));
        assert!(!photo_path_ok("/api/app/wallpapers/abc/0123456789abcdef.gif"));
        assert!(!photo_path_ok("https://evil.example/photo.jpg"));
        assert!(!photo_path_ok("/api/app/wallpapers//0123456789abcdef.jpg"));
        assert!(wallpaper_of(&photo("https://evil.example/x.jpg")).is_none());
    }

    #[test]
    fn the_photos_numbers() {
        // a missing darkening falls to the default, and a big one is capped
        let parsed =
            wallpaper_of(&json!({"kind": "photo", "url": "/api/app/wallpapers/a/0123456789abcdef.png"})).unwrap();
        assert_eq!(parsed.dim, DEFAULT_PHOTO_DIM);
        assert_eq!(parsed.x, 0.5);
        let dark = wallpaper_of(&json!({"kind": "photo", "url": "/api/app/wallpapers/a/0123456789abcdef.png", "dim": 0.99, "x": -1.0, "y": 9.0})).unwrap();
        assert_eq!(dark.dim, MAX_PHOTO_DIM);
        assert_eq!((dark.x, dark.y), (0.0, 1.0));
        assert_eq!(clamp_unit(f64::NAN), 0.0);
    }

    #[test]
    fn the_same_choice() {
        let sky = Wallpaper { kind: "sky".to_owned(), color: Some("rose".to_owned()), ..Wallpaper::default() };
        let other = Wallpaper { kind: "sky".to_owned(), color: Some("teal".to_owned()), ..Wallpaper::default() };
        assert!(same_wallpaper(Some(&sky), Some(&sky)));
        assert!(!same_wallpaper(Some(&sky), Some(&other)));
        // a photo is the same when it is the same file
        let a = wallpaper_of(&photo("/api/app/wallpapers/a/0123456789abcdef.jpg")).unwrap();
        let b = wallpaper_of(&photo("/api/app/wallpapers/a/0123456789abcdef.jpg")).unwrap();
        assert!(same_wallpaper(Some(&a), Some(&b)));
        assert!(!same_wallpaper(Some(&a), Some(&sky)));
        assert!(!same_wallpaper(None, Some(&sky)));
        assert!(!same_wallpaper(Some(&sky), None));
    }

    #[test]
    fn which_background_a_conversation_shows() {
        let shared = Wallpaper { kind: "sky".to_owned(), color: Some("teal".to_owned()), ..Wallpaper::default() };
        let own = Wallpaper { kind: "color".to_owned(), color: Some("sand".to_owned()), ..Wallpaper::default() };
        let prefs = Prefs { wallpaper: Some(shared.clone()), wallpapers: vec![("c1".to_owned(), own.clone())] };
        // its own wins
        assert_eq!(wallpaper_for(Some(&prefs), Some("c1")), own);
        // another conversation, or none, takes the shared one
        assert_eq!(wallpaper_for(Some(&prefs), Some("c2")), shared);
        assert_eq!(wallpaper_for(Some(&prefs), None), shared);
        // nothing chosen is no background
        assert_eq!(wallpaper_for(None, Some("c1")).kind, "none");
        assert_eq!(conversation_wallpaper(Some(&prefs), Some("c1")), Some(&own));
        assert_eq!(conversation_wallpaper(Some(&prefs), None), None);
        assert_eq!(default_wallpaper(None).kind, "none");
    }

    #[test]
    fn auto_becomes_a_colour() {
        let auto = Wallpaper { kind: "sky".to_owned(), color: Some("auto".to_owned()), ..Wallpaper::default() };
        assert_eq!(resolve_auto(&auto, Some("rose")).color.as_deref(), Some("rose"));
        // with no colour of its own, or one we do not know, the workspace's sky
        assert_eq!(resolve_auto(&auto, None).color.as_deref(), Some("sky"));
        assert_eq!(resolve_auto(&auto, Some("paper")).color.as_deref(), Some("sky"));
        // a drawings background takes the colour too, and a plain one is left as it is
        let drawings =
            Wallpaper { kind: "drawings".to_owned(), color: Some("auto".to_owned()), ..Wallpaper::default() };
        assert_eq!(resolve_auto(&drawings, Some("violet")).color.as_deref(), Some("violet"));
        let teal = Wallpaper { kind: "sky".to_owned(), color: Some("teal".to_owned()), ..Wallpaper::default() };
        assert_eq!(resolve_auto(&teal, Some("rose")).color.as_deref(), Some("teal"));
    }

    #[test]
    fn the_state() {
        let prefs = Prefs {
            wallpaper: Some(Wallpaper {
                kind: "sky".to_owned(),
                color: Some("auto".to_owned()),
                ..Wallpaper::default()
            }),
            wallpapers: Vec::new(),
        };
        let state = view(Some(&prefs), None);
        assert_eq!(state["kind"], "sky");
        assert_eq!(state["color"], "auto");
        assert_eq!(state["label"], "Sky");
        assert_eq!(state["resolved"], "rose");
        assert_eq!(state["own"], false);
        assert_eq!(state["line"], "Sky · auto");
        assert_eq!(kind_label("photo"), "Photo");
        assert_eq!(kind_label("nowhere"), "");
        assert_eq!(summary(Some(&prefs), None).len(), 4);
        assert_eq!(summary(Some(&prefs), None)[0].1, "Sky");
    }
}
