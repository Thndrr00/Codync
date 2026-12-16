#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowStore.swift` (the settings half): which
//! recogniser runs, how long the history is kept, and which style each app writes in.
//!
//! An app keeps its own style: mails are polished, chats natural, code and AI chats verbatim, and every
//! other app takes the default style. The history is kept thirty days by default, forever when the days are
//! negative, and not at all when they are zero. A stored value that is no longer one we know falls back to
//! the default rather than breaking the page. Only `botInsights` uses this.
//!
//! `bdots_flow` owns the styles and their labels; this adds the per-app table and the persisted settings.

use serde_json::{Value, json};

/// Where the recogniser is stored.
pub const ENGINE_KEY: &str = "flowEngine";

/// Where the days the history is kept are stored.
pub const HISTORY_KEY: &str = "flowKeepDays";

/// Where the clean-up switch is stored.
pub const CLEANUP_KEY: &str = "flowCleanup";

/// Where the prompt-mode switch is stored.
pub const PROMPT_KEY: &str = "flowPromptMode";

/// Where the language to translate into is stored (nothing means as spoken).
pub const TRANSLATE_KEY: &str = "flowTranslateTo";

/// Where the default style is stored.
pub const STYLE_KEY: &str = "flowDefaultStyle";

/// The recognisers, in the order the settings offer them.
pub const ENGINES: [&str; 2] = ["parakeet", "apple"];

/// The days the history is kept when nothing was chosen.
pub const HISTORY_DEFAULT: i64 = 30;

/// Kept forever.
pub const HISTORY_FOREVER: i64 = -1;

/// Not kept at all.
pub const HISTORY_NEVER: i64 = 0;

/// One day, in milliseconds.
pub const DAY_MS: u64 = 86_400_000;

/// An app with its own style.
#[derive(Clone, Debug, PartialEq)]
pub struct AppStyle {
    pub bundle: String,
    pub name: String,
    pub style: String,
}

/// The apps that get a style from the start.
pub fn default_app_styles() -> Vec<AppStyle> {
    [
        ("com.apple.mail", "Mail", "polished"),
        ("com.tinyspeck.slackmacgap", "Slack", "natural"),
        ("com.apple.MobileSMS", "Messages", "natural"),
        ("net.whatsapp.WhatsApp", "WhatsApp", "natural"),
        ("com.anthropic.claudefordesktop", "Claude", "verbatim"),
        ("com.apple.Terminal", "Terminal", "verbatim"),
        ("com.googlecode.iterm2", "iTerm", "verbatim"),
        ("com.microsoft.VSCode", "Visual Studio Code", "verbatim"),
        ("com.todesktop.230313mzl4w4u92", "Cursor", "verbatim"),
    ]
    .into_iter()
    .map(|(bundle, name, style)| AppStyle { bundle: bundle.to_owned(), name: name.to_owned(), style: style.to_owned() })
    .collect()
}

/// The style an app was given, when it has one.
pub fn app_style<'a>(bundle: &str, app_styles: &'a [AppStyle]) -> Option<&'a AppStyle> {
    app_styles.iter().find(|entry| entry.bundle == bundle)
}

/// The style an app writes in: its own, or the default.
pub fn style_for(bundle: Option<&str>, app_styles: &[AppStyle], default_style: &str) -> String {
    if let Some(entry) = bundle.and_then(|bundle| app_style(bundle, app_styles)) {
        if crate::bdots_flow::is_style(&entry.style) {
            return entry.style.clone();
        }
    }
    stored_style(Some(default_style)).to_owned()
}

/// The style a stored value names, falling back to natural.
pub fn stored_style(stored: Option<&str>) -> &'static str {
    stored
        .and_then(|value| crate::bdots_flow::STYLES.iter().copied().find(|style| *style == value))
        .unwrap_or("natural")
}

/// Whether a recogniser is one the settings offer.
pub fn is_engine(engine: &str) -> bool {
    ENGINES.contains(&engine)
}

/// The recogniser a stored value names, falling back to Parakeet.
pub fn engine_of(stored: Option<&str>) -> &'static str {
    stored.and_then(|value| ENGINES.iter().copied().find(|engine| *engine == value)).unwrap_or("parakeet")
}

/// The days a stored value names, falling back to thirty.
pub fn stored_history(stored: Option<i64>) -> i64 {
    match stored {
        Some(days) if days >= 0 || days == HISTORY_FOREVER => days,
        _ => HISTORY_DEFAULT,
    }
}

/// Whether the history is kept at all.
pub fn keeps_history(days: i64) -> bool {
    days != HISTORY_NEVER
}

/// Whether the history is kept with no limit.
pub fn keeps_forever(days: i64) -> bool {
    days < 0
}

/// How the retention reads: "Not kept", "Kept forever" or "Kept 30 days".
pub fn history_label(days: i64) -> String {
    match days {
        HISTORY_NEVER => "Not kept".to_owned(),
        d if d < 0 => "Kept forever".to_owned(),
        1 => "Kept 1 day".to_owned(),
        d => format!("Kept {d} days"),
    }
}

/// The oldest moment still kept: none when forever, now when the history is not kept.
pub fn cutoff(days: i64, now: u64) -> Option<u64> {
    match days {
        d if d < 0 => None,
        HISTORY_NEVER => Some(now),
        d => Some(now.saturating_sub(d as u64 * DAY_MS)),
    }
}

/// Whether a dictation of that moment is still kept.
pub fn kept(at: u64, days: i64, now: u64) -> bool {
    match cutoff(days, now) {
        None => true,
        Some(oldest) => at >= oldest,
    }
}

/// The language the words are pasted in: "As spoken", or the code it translates to.
pub fn translate_line(code: &str) -> String {
    if code.trim().is_empty() { "As spoken".to_owned() } else { format!("Translate to {}", code.trim()) }
}

/// How one app's style reads: "Mail · Polished".
pub fn app_style_line(entry: &AppStyle) -> String {
    let label = crate::bdots_flow::style_label(&entry.style);
    format!("{} · {}", entry.name, if label.is_empty() { "Default" } else { label })
}

/// The line a card shows: the recogniser, the default style and the retention.
pub fn settings_line(engine: &str, style: &str, days: i64) -> String {
    format!("{} · {} · {}", engine_of(Some(engine)), crate::bdots_flow::style_label(style), history_label(days))
}

/// The line a card shows for the per-app styles: how many apps are set, and for which styles.
pub fn styles_line(app_styles: &[AppStyle]) -> String {
    if app_styles.is_empty() {
        return "No app has its own style".to_owned();
    }
    let mut out: Vec<String> = Vec::new();
    for style in crate::bdots_flow::STYLES {
        let count = app_styles.iter().filter(|entry| entry.style == style).count();
        if count > 0 {
            out.push(format!("{count} {}", crate::bdots_flow::style_label(style).to_lowercase()));
        }
    }
    out.join(" · ")
}

/// Summary rows for the card.
pub fn summary(engine: &str, style: &str, days: i64, apps: usize) -> Vec<(&'static str, String)> {
    vec![
        ("engine", engine_of(Some(engine)).to_owned()),
        ("style", crate::bdots_flow::style_label(style).to_owned()),
        ("history", history_label(days)),
        ("apps", apps.to_string()),
    ]
}

/// The state the card reads.
pub fn state(engine: &str, style: &str, days: i64, app_styles: &[AppStyle]) -> Value {
    json!({
        "engine": engine_of(Some(engine)),
        "known": is_engine(engine),
        "style": stored_style(Some(style)),
        "days": days,
        "kept": keeps_history(days),
        "forever": keeps_forever(days),
        "history": history_label(days),
        "apps": app_styles.len(),
        "styles": styles_line(app_styles),
        "line": settings_line(engine, style, days),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(ENGINE_KEY, "flowEngine");
        assert_eq!(HISTORY_KEY, "flowKeepDays");
        assert_eq!(CLEANUP_KEY, "flowCleanup");
        assert_eq!(PROMPT_KEY, "flowPromptMode");
        assert_eq!(TRANSLATE_KEY, "flowTranslateTo");
        assert_eq!(STYLE_KEY, "flowDefaultStyle");
        assert_eq!(ENGINES, ["parakeet", "apple"]);
        assert_eq!((HISTORY_DEFAULT, HISTORY_FOREVER, HISTORY_NEVER), (30, -1, 0));
        assert_eq!(DAY_MS, 86_400_000);
    }

    #[test]
    fn the_recognisers() {
        assert!(is_engine("parakeet"));
        assert!(is_engine("apple"));
        assert!(!is_engine("whisper"));
        assert_eq!(engine_of(None), "parakeet");
        assert_eq!(engine_of(Some("apple")), "apple");
        // an engine that no longer exists, or a blank one, falls back
        assert_eq!(engine_of(Some("whisper")), "parakeet");
        assert_eq!(engine_of(Some("")), "parakeet");
    }

    #[test]
    fn the_styles_fall_back() {
        assert_eq!(stored_style(None), "natural");
        assert_eq!(stored_style(Some("polished")), "polished");
        assert_eq!(stored_style(Some("fancy")), "natural");
        assert_eq!(stored_style(Some("")), "natural");
    }

    #[test]
    fn the_apps_that_start_with_a_style() {
        let styles = default_app_styles();
        assert_eq!(styles.len(), 9);
        // mails are polished, code and AI chats verbatim
        assert_eq!(app_style("com.apple.mail", &styles).unwrap().style, "polished");
        assert_eq!(app_style("com.apple.Terminal", &styles).unwrap().style, "verbatim");
        assert_eq!(app_style("com.apple.MobileSMS", &styles).unwrap().style, "natural");
        // the bundle ids are unique
        let mut bundles: Vec<&str> = styles.iter().map(|entry| entry.bundle.as_str()).collect();
        bundles.sort_unstable();
        let before = bundles.len();
        bundles.dedup();
        assert_eq!(bundles.len(), before);
    }

    #[test]
    fn the_style_an_app_writes_in() {
        let styles = default_app_styles();
        // its own style
        assert_eq!(style_for(Some("com.apple.mail"), &styles, "natural"), "polished");
        // an app with none, or no app at all, takes the default
        assert_eq!(style_for(Some("com.example.thing"), &styles, "polished"), "polished");
        assert_eq!(style_for(None, &styles, "verbatim"), "verbatim");
        // an unknown default falls back too
        assert_eq!(style_for(None, &styles, "fancy"), "natural");
        // a made-up style in the table is not trusted: the default wins
        let odd = vec![AppStyle { bundle: "x".to_owned(), name: "X".to_owned(), style: "fancy".to_owned() }];
        assert_eq!(style_for(Some("x"), &odd, "natural"), "natural");
        assert_eq!(app_style_line(&odd[0]), "X · Default");
    }

    #[test]
    fn the_days_the_history_is_kept() {
        assert_eq!(stored_history(None), 30);
        assert_eq!(stored_history(Some(7)), 7);
        assert_eq!(stored_history(Some(-1)), -1);
        assert_eq!(stored_history(Some(0)), 0);
        // a nonsense value falls back
        assert_eq!(stored_history(Some(-5)), 30);
        assert!(keeps_history(30));
        assert!(keeps_history(-1));
        assert!(!keeps_history(0));
        assert!(keeps_forever(-1));
        assert!(!keeps_forever(30));
    }

    #[test]
    fn how_a_retention_reads() {
        assert_eq!(history_label(0), "Not kept");
        assert_eq!(history_label(-1), "Kept forever");
        assert_eq!(history_label(1), "Kept 1 day");
        assert_eq!(history_label(30), "Kept 30 days");
    }

    #[test]
    fn the_oldest_moment_kept() {
        let now = 10 * DAY_MS;
        // thirty days back
        assert_eq!(cutoff(1, now), Some(9 * DAY_MS));
        assert_eq!(cutoff(-1, now), None);
        assert_eq!(cutoff(0, now), Some(now));
        // never before the epoch
        assert_eq!(cutoff(30, 10), Some(0));
        assert!(kept(9 * DAY_MS, 1, now));
        assert!(!kept(9 * DAY_MS - 1, 1, now));
        // forever keeps everything, and not-kept keeps only this instant
        assert!(kept(0, -1, now));
        assert!(kept(now, 0, now));
        assert!(!kept(now - 1, 0, now));
    }

    #[test]
    fn the_lines() {
        assert_eq!(translate_line(""), "As spoken");
        assert_eq!(translate_line("  "), "As spoken");
        assert_eq!(translate_line("es"), "Translate to es");
        let styles = default_app_styles();
        assert_eq!(app_style_line(&styles[0]), "Mail · Polished");
        assert_eq!(settings_line("apple", "verbatim", 30), "apple · Verbatim · Kept 30 days");
        assert_eq!(settings_line("whisper", "natural", 0), "parakeet · Natural · Not kept");
        assert_eq!(styles_line(&styles), "5 verbatim · 3 natural · 1 polished");
        assert_eq!(styles_line(&[]), "No app has its own style");
    }

    #[test]
    fn the_state() {
        let styles = default_app_styles();
        let state = state("parakeet", "polished", 30, &styles);
        assert_eq!(state["engine"], "parakeet");
        assert_eq!(state["known"], true);
        assert_eq!(state["style"], "polished");
        assert_eq!(state["days"], 30);
        assert_eq!(state["kept"], true);
        assert_eq!(state["forever"], false);
        assert_eq!(state["apps"], 9);
        assert_eq!(state["line"], "parakeet · Polished · Kept 30 days");
        assert_eq!(state("apple", "natural", -1, &[])["forever"], true);
        assert_eq!(summary("apple", "natural", 7, 2).len(), 4);
        assert_eq!(summary("apple", "natural", 7, 2)[0].1, "apple");
    }
}
