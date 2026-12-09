#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/ShortcutLogic.swift`: a keyboard shortcut as
//! macOS stores it — a virtual key code plus the modifier bits — the default table of shortcuts, how one
//! reads ("⌃⌥T"), and how its bits turn into the Carbon mask the system registers.
//!
//! `bdots_shortcuts_coucou` holds the accelerator text of the other app (parse, clashes, navigation);
//! this holds the macOS side. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The modifier bits, as `NSEvent.ModifierFlags` reports them.
pub const CMD_BIT: u32 = 1 << 20;
pub const SHIFT_BIT: u32 = 1 << 17;
pub const OPT_BIT: u32 = 1 << 19;
pub const CTRL_BIT: u32 = 1 << 18;

/// Every modifier bit together.
pub const MOD_MASK: u32 = CMD_BIT | SHIFT_BIT | OPT_BIT | CTRL_BIT;

/// The two combinations most shortcuts use: ⌘⇧ and ⌃⌥.
pub const CMD_SHIFT: u32 = CMD_BIT | SHIFT_BIT;
pub const CTRL_OPT: u32 = CTRL_BIT | OPT_BIT;

/// How each modifier reads on a Mac.
pub const GLYPHS: [(u32, &str); 4] = [(CTRL_BIT, "⌃"), (OPT_BIT, "⌥"), (SHIFT_BIT, "⇧"), (CMD_BIT, "⌘")];

/// The key codes of the letters, digits, keys and arrows the app names.
pub const KEY_NAMES: [(u16, &str); 43] = [
    (0, "A"),
    (1, "S"),
    (2, "D"),
    (3, "F"),
    (4, "H"),
    (5, "G"),
    (6, "Z"),
    (7, "X"),
    (8, "C"),
    (9, "V"),
    (11, "B"),
    (12, "Q"),
    (13, "W"),
    (14, "E"),
    (15, "R"),
    (16, "Y"),
    (17, "T"),
    (31, "O"),
    (32, "U"),
    (33, "["),
    (34, "I"),
    (35, "P"),
    (37, "L"),
    (38, "J"),
    (40, "K"),
    (45, "N"),
    (46, "M"),
    (30, "]"),
    (49, "Space"),
    (36, "Return"),
    (51, "Delete"),
    (53, "Escape"),
    (123, "Left"),
    (124, "Right"),
    (125, "Down"),
    (126, "Up"),
    (18, "1"),
    (19, "2"),
    (20, "3"),
    (21, "4"),
    (23, "5"),
    (22, "6"),
    (26, "7"),
];

/// The shortcuts the app registers globally, in the order it defines them.
pub const ACTIONS: [&str; 14] = [
    "toggleIsland",
    "openChat",
    "goToAlert",
    "jumpToTerminal",
    "attachFrontWindow",
    "nextPill",
    "prevPill",
    "muteToggle",
    "desktopToggle",
    "wardrobeToggle",
    "talkToCoucou",
    "captureScreen",
    "quickScreenshot",
    "newSession",
];

/// A shortcut as macOS holds it: a virtual key code and the modifier bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Spec {
    pub key_code: u16,
    pub flags: u32,
}

impl Spec {
    /// A shortcut from a key code and its modifiers.
    pub fn new(key_code: u16, flags: u32) -> Self {
        Spec { key_code, flags }
    }

    /// Whether it holds at least one modifier: a bare key would fire on every keystroke.
    pub fn has_modifier(&self) -> bool {
        self.flags & MOD_MASK != 0
    }

    /// The Carbon mask the system registers.
    pub fn carbon(&self) -> u32 {
        carbon_from_flags(self.flags)
    }

    /// How a person reads it: "⌃⌥T".
    pub fn display(&self) -> String {
        display_string(*self)
    }

    /// The key's name, without its modifiers.
    pub fn key_name(&self) -> &'static str {
        key_name(self.key_code)
    }
}

/// The default shortcut of each action.
pub const DEFAULTS: [(&str, u16, u32); 14] = [
    ("toggleIsland", 45, CMD_SHIFT),
    ("openChat", 49, CTRL_OPT),
    ("goToAlert", 0, CTRL_OPT),
    ("jumpToTerminal", 17, CTRL_OPT),
    ("attachFrontWindow", 13, CTRL_OPT),
    ("nextPill", 30, CTRL_OPT),
    ("prevPill", 33, CTRL_OPT),
    ("muteToggle", 46, CTRL_OPT),
    ("desktopToggle", 2, CTRL_OPT),
    ("wardrobeToggle", 5, CTRL_OPT),
    ("talkToCoucou", 9, CTRL_OPT),
    ("captureScreen", 1, CMD_SHIFT),
    ("quickScreenshot", 19, CMD_SHIFT),
    ("newSession", 45, CTRL_OPT),
];

/// The shortcuts that start off, because they would take a key from the rest of the system.
pub const OFF_BY_DEFAULT: [&str; 2] = ["toggleIsland", "talkToCoucou"];

/// The shortcuts a Mac App Store build leaves out: they reach outside the app's own windows.
pub const NON_APPSTORE: [&str; 5] =
    ["attachFrontWindow", "talkToCoucou", "captureScreen", "quickScreenshot", "newSession"];

/// Whether an action is one the app knows.
pub fn is_action(action: &str) -> bool {
    ACTIONS.contains(&action)
}

/// The name of a virtual key code, or "?" for one nobody named.
pub fn key_name(code: u16) -> &'static str {
    KEY_NAMES.iter().find(|(known, _)| *known == code).map_or("?", |(_, name)| *name)
}

/// The Carbon modifier mask for a set of modifier bits (CarbonCore/Events.h).
pub fn carbon_from_flags(flags: u32) -> u32 {
    let mut mask = 0;
    if flags & CMD_BIT != 0 {
        mask |= 1 << 8;
    }
    if flags & SHIFT_BIT != 0 {
        mask |= 1 << 9;
    }
    if flags & OPT_BIT != 0 {
        mask |= 1 << 11;
    }
    if flags & CTRL_BIT != 0 {
        mask |= 1 << 12;
    }
    mask
}

/// How a shortcut reads: its modifiers in the Mac's own order, then the key.
pub fn display_string(spec: Spec) -> String {
    let mut out = String::new();
    for (bit, glyph) in GLYPHS {
        if spec.flags & bit != 0 {
            out.push_str(glyph);
        }
    }
    out.push_str(key_name(spec.key_code));
    out
}

/// The default shortcut of an action.
pub fn default_spec(action: &str) -> Option<Spec> {
    DEFAULTS.iter().find(|(known, _, _)| *known == action).map(|(_, code, flags)| Spec::new(*code, *flags))
}

/// Whether a shortcut is on unless the person turned it off.
pub fn enabled_by_default(action: &str) -> bool {
    !OFF_BY_DEFAULT.contains(&action)
}

/// Whether a Mac App Store build leaves the shortcut out.
pub fn is_non_appstore(action: &str) -> bool {
    NON_APPSTORE.contains(&action)
}

/// The preference key that holds a shortcut's key code.
pub fn storage_key(action: &str, suffix: &str) -> String {
    if action == "toggleIsland" {
        // the island's shortcut predates the others and keeps its own keys
        return match suffix {
            "keyCode" => "hotkeyCode".to_owned(),
            "flags" => "hotkeyFlags".to_owned(),
            _ => "hotkeyEnabled".to_owned(),
        };
    }
    format!("shortcut.{action}.{suffix}")
}

/// The actions whose shortcut is the same as another's, using the other module's clash check.
pub fn conflicts(specs: &[(String, Spec)]) -> Vec<String> {
    let pairs: Vec<(String, String)> =
        specs.iter().map(|(action, spec)| (action.clone(), format!("{}/{}", spec.key_code, spec.flags))).collect();
    crate::bdots_shortcuts_coucou::duplicates(&pairs)
}

/// How many shortcuts are on.
pub fn enabled_count(disabled: &[String]) -> usize {
    ACTIONS.iter().filter(|action| !disabled.contains(&action.to_string())).count()
}

/// The line a card shows: the action's shortcut, and a warning when it has no modifier.
pub fn shortcut_line(action: &str, spec: Option<Spec>) -> String {
    match spec {
        None => format!("{action} · not set"),
        Some(spec) if !spec.has_modifier() => format!("{action} · {} needs a modifier", spec.key_name()),
        Some(spec) => format!("{action} · {}", spec.display()),
    }
}

/// Summary rows for the card.
pub fn summary(spec: Spec, enabled: usize) -> Vec<(&'static str, String)> {
    vec![
        ("shortcut", spec.display()),
        ("carbon", format!("0x{:X}", spec.carbon())),
        ("on", crate::bdots_desk::compact_count(enabled as u64)),
        ("key", spec.key_name().to_owned()),
    ]
}

/// The state the card reads.
pub fn state(action: &str, disabled: &[String]) -> Value {
    let spec = default_spec(action);
    json!({
        "action": action,
        "known": is_action(action),
        "spec": spec.map(|spec| json!({ "keyCode": spec.key_code, "flags": spec.flags })),
        "display": spec.map(|spec| spec.display()),
        "carbon": spec.map(|spec| spec.carbon()),
        "enabled": enabled_by_default(action) && !disabled.contains(&action.to_string()),
        "nonAppStore": is_non_appstore(action),
        "line": shortcut_line(action, spec),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(CMD_BIT, 1_048_576);
        assert_eq!(SHIFT_BIT, 131_072);
        assert_eq!(OPT_BIT, 524_288);
        assert_eq!(CTRL_BIT, 262_144);
        assert_eq!(MOD_MASK, CMD_BIT | SHIFT_BIT | OPT_BIT | CTRL_BIT);
        assert_eq!(CMD_SHIFT, 1_179_648);
        assert_eq!(CTRL_OPT, 786_432);
        assert_eq!(ACTIONS.len(), 14);
        assert_eq!(DEFAULTS.len(), ACTIONS.len());
        assert_eq!(NON_APPSTORE.len(), 5);
        assert_eq!(OFF_BY_DEFAULT.len(), 2);
        assert_eq!(KEY_NAMES.len(), 43);
    }

    #[test]
    fn the_spec_holds_modifiers() {
        assert!(Spec::new(17, CTRL_OPT).has_modifier());
        assert!(Spec::new(45, CMD_SHIFT).has_modifier());
        assert!(!Spec::new(17, 0).has_modifier());
        // a bit that is not a modifier does not count
        assert!(!Spec::new(17, 1 << 3).has_modifier());
    }

    #[test]
    fn carbon_bits() {
        assert_eq!(carbon_from_flags(0), 0);
        assert_eq!(carbon_from_flags(CMD_BIT), 1 << 8);
        assert_eq!(carbon_from_flags(SHIFT_BIT), 1 << 9);
        assert_eq!(carbon_from_flags(OPT_BIT), 1 << 11);
        assert_eq!(carbon_from_flags(CTRL_BIT), 1 << 12);
        // a combination keeps both bits
        assert_eq!(carbon_from_flags(CTRL_OPT), (1 << 12) | (1 << 11));
        assert_eq!(carbon_from_flags(CMD_SHIFT), (1 << 8) | (1 << 9));
        assert_eq!(carbon_from_flags(MOD_MASK), (1 << 8) | (1 << 9) | (1 << 11) | (1 << 12));
    }

    #[test]
    fn key_names() {
        assert_eq!(key_name(17), "T");
        assert_eq!(key_name(49), "Space");
        assert_eq!(key_name(45), "N");
        assert_eq!(key_name(33), "[");
        assert_eq!(key_name(53), "Escape");
        assert_eq!(key_name(126), "Up");
        assert_eq!(key_name(999), "?");
        // every digit key is a digit
        for code in [18u16, 19, 20, 21, 23, 22, 26, 28, 25] {
            let name = key_name(code);
            assert!(name.chars().all(|ch| ch.is_ascii_digit()));
        }
    }

    #[test]
    fn a_shortcut_reads_like_a_mac() {
        // control, option, then the key
        assert_eq!(display_string(Spec::new(17, CTRL_OPT)), "⌃⌥T");
        // command-shift
        assert_eq!(display_string(Spec::new(45, CMD_SHIFT)), "⌘⇧N");
        // all four, in the Mac's own order
        assert_eq!(display_string(Spec::new(0, MOD_MASK)), "⌃⌥⇧⌘A");
        // a bare key
        assert_eq!(display_string(Spec::new(49, 0)), "Space");
        // an unknown key still reads
        assert_eq!(display_string(Spec::new(999, CMD_BIT)), "⌘?");
        assert_eq!(Spec::new(33, CTRL_OPT).display(), "⌃⌥[");
        assert_eq!(Spec::new(33, CTRL_OPT).key_name(), "[");
    }

    #[test]
    fn the_default_table() {
        assert_eq!(default_spec("toggleIsland"), Some(Spec::new(45, CMD_SHIFT)));
        assert_eq!(default_spec("jumpToTerminal"), Some(Spec::new(17, CTRL_OPT)));
        assert_eq!(default_spec("quickScreenshot"), Some(Spec::new(19, CMD_SHIFT)));
        assert_eq!(default_spec("newSession"), Some(Spec::new(45, CTRL_OPT)));
        assert!(default_spec("nonsense").is_none());
        // every action is known and has a default
        for action in ACTIONS {
            assert!(is_action(action));
            assert!(default_spec(action).is_some());
            assert!(default_spec(action).unwrap().has_modifier());
        }
    }

    #[test]
    fn on_by_default_and_appstore() {
        assert!(!enabled_by_default("toggleIsland"));
        assert!(!enabled_by_default("talkToCoucou"));
        assert!(enabled_by_default("openChat"));
        assert!(enabled_by_default("captureScreen"));
        assert!(is_non_appstore("newSession"));
        assert!(is_non_appstore("attachFrontWindow"));
        assert!(!is_non_appstore("toggleIsland"));
        assert!(!is_non_appstore("openChat"));
    }

    #[test]
    fn where_a_shortcut_is_stored() {
        // the island keeps the older keys
        assert_eq!(storage_key("toggleIsland", "keyCode"), "hotkeyCode");
        assert_eq!(storage_key("toggleIsland", "flags"), "hotkeyFlags");
        assert_eq!(storage_key("toggleIsland", "enabled"), "hotkeyEnabled");
        // the rest are namespaced
        assert_eq!(storage_key("openChat", "keyCode"), "shortcut.openChat.keyCode");
        assert_eq!(storage_key("openChat", "flags"), "shortcut.openChat.flags");
        assert_eq!(storage_key("openChat", "enabled"), "shortcut.openChat.enabled");
        // and every stored suffix has a key
        for suffix in ["keyCode", "flags", "enabled"] {
            assert!(!storage_key("muteToggle", suffix).is_empty());
        }
    }

    #[test]
    fn two_actions_cannot_share_a_shortcut() {
        let specs = vec![
            ("a".to_owned(), Spec::new(17, CTRL_OPT)),
            ("b".to_owned(), Spec::new(0, CTRL_OPT)),
            ("c".to_owned(), Spec::new(17, CTRL_OPT)),
        ];
        let clashes = conflicts(&specs);
        assert_eq!(clashes.len(), 2);
        assert!(clashes.contains(&"a".to_owned()));
        assert!(clashes.contains(&"c".to_owned()));
        assert!(!clashes.contains(&"b".to_owned()));
        // nobody sharing anything
        let alone = vec![("a".to_owned(), Spec::new(17, CTRL_OPT)), ("b".to_owned(), Spec::new(17, CMD_SHIFT))];
        assert!(conflicts(&alone).is_empty());
        assert!(conflicts(&[]).is_empty());
    }

    #[test]
    fn counting_what_is_on() {
        assert_eq!(enabled_count(&[]), ACTIONS.len());
        assert_eq!(enabled_count(&["openChat".to_owned()]), ACTIONS.len() - 1);
        assert_eq!(enabled_count(&ACTIONS.iter().map(|action| (*action).to_owned()).collect::<Vec<_>>()), 0);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(shortcut_line("jumpToTerminal", Some(Spec::new(17, CTRL_OPT))), "jumpToTerminal · ⌃⌥T");
        assert_eq!(shortcut_line("nonsense", None), "nonsense · not set");
        assert_eq!(shortcut_line("bare", Some(Spec::new(17, 0))), "bare · T needs a modifier");
        let state = state("openChat", &[]);
        assert_eq!(state["action"], "openChat");
        assert_eq!(state["known"], true);
        assert_eq!(state["display"], "⌃⌥Space");
        assert_eq!(state["enabled"], true);
        assert_eq!(state["nonAppStore"], false);
        // the island starts off
        assert_eq!(state("toggleIsland", &[])["enabled"], false);
        // and turning one off shows
        assert_eq!(state("openChat", &["openChat".to_owned()])["enabled"], false);
        assert_eq!(summary(Spec::new(17, CTRL_OPT), 12).len(), 4);
        assert_eq!(summary(Spec::new(17, CTRL_OPT), 12)[0].1, "⌃⌥T");
        assert_eq!(summary(Spec::new(17, CTRL_OPT), 12)[3].1, "T");
    }
}
