#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/core/fonts.ts`: the script font stacks appended
//! before the generic family. Script and locale lookups come from `bdots_i18n`. Only `botInsights`
//! calls this.

/// Families that fill in scripts the interface fonts lack (SCRIPT_FONTS).
pub const SCRIPT_FONTS: &str = "\"Nirmala UI\", \"Microsoft YaHei UI\", \"Microsoft YaHei\", \"Noto Sans\", \"Noto Sans Devanagari\", \"Noto Sans Bengali\", \"Noto Sans Arabic\", \"Noto Sans CJK SC\", \"Noto Sans SC\", \"Droid Sans Fallback\"";

/// Individual script families, in stack order.
pub const SCRIPT_FAMILIES: [&str; 10] = [
    "Nirmala UI",
    "Microsoft YaHei UI",
    "Microsoft YaHei",
    "Noto Sans",
    "Noto Sans Devanagari",
    "Noto Sans Bengali",
    "Noto Sans Arabic",
    "Noto Sans CJK SC",
    "Noto Sans SC",
    "Droid Sans Fallback",
];

/// Families available on Windows.
pub const WINDOWS_FAMILIES: [&str; 3] = ["Nirmala UI", "Microsoft YaHei UI", "Microsoft YaHei"];

/// Families available on Linux.
pub const LINUX_FAMILIES: [&str; 6] =
    ["Noto Sans", "Noto Sans Devanagari", "Noto Sans Bengali", "Noto Sans Arabic", "Noto Sans CJK SC", "Noto Sans SC"];

/// Generic fallback family.
pub const GENERIC_FAMILY: &str = "sans-serif";

/// A family name quoted for a CSS font stack.
pub fn quote_family(name: &str) -> String {
    format!("\"{name}\"")
}

/// Full stack: the given families, then the script families, then the generic one.
pub fn font_stack(prefix: &[&str]) -> String {
    let mut families: Vec<String> = prefix.iter().map(|name| quote_family(name)).collect();
    for name in SCRIPT_FAMILIES {
        families.push(quote_family(name));
    }
    families.push(GENERIC_FAMILY.to_owned());
    families.join(", ")
}

/// The interface's system font stack (FONT).
pub fn system_font_stack() -> String {
    font_stack(&["system-ui", "Segoe UI Variable Display", "Segoe UI", "Cantarell", "Ubuntu"])
}

/// The island canvas's text font stack.
pub fn canvas_font_stack() -> String {
    font_stack(&["system-ui", "Segoe UI Variable Text", "Segoe UI"])
}

/// The monospace font stack (MONO).
pub fn mono_font_stack() -> String {
    format!("\"Cascadia Mono\", \"Consolas\", \"DejaVu Sans Mono\", ui-monospace, monospace")
}

/// Number of script families.
pub fn family_count() -> usize {
    SCRIPT_FAMILIES.len()
}

/// Whether a family is part of the script stack.
pub fn has_family(name: &str) -> bool {
    SCRIPT_FAMILIES.contains(&name)
}

/// Whether a stack contains a family.
pub fn contains_family(stack: &str, name: &str) -> bool {
    stack.contains(&quote_family(name))
}

/// Whether a family ships with Windows.
pub fn is_windows_family(name: &str) -> bool {
    WINDOWS_FAMILIES.contains(&name)
}

/// Whether a family ships with Linux.
pub fn is_linux_family(name: &str) -> bool {
    LINUX_FAMILIES.contains(&name)
}

/// Families useful for a script name.
pub fn families_for_script(script: &str) -> Vec<&'static str> {
    match script {
        "devanagari" | "bengali" => vec!["Nirmala UI", "Noto Sans Devanagari", "Noto Sans Bengali"],
        "arabic" => vec!["Segoe UI", "Noto Sans Arabic"],
        "han" | "cjk" => {
            vec!["Microsoft YaHei UI", "Microsoft YaHei", "Noto Sans CJK SC", "Noto Sans SC", "Droid Sans Fallback"]
        }
        "latin" | "cyrillic" => vec!["system-ui", "Segoe UI"],
        _ => Vec::new(),
    }
}

/// Whether a string needs a script font to render.
pub fn needs_script_font(text: &str) -> bool {
    crate::bdots_share_card::is_joined_script(text)
}

/// Font stack suited to an app locale code.
pub fn font_for_locale(code: &str) -> String {
    let script = crate::bdots_i18n::script_of(code);
    let families = families_for_script(script);
    font_stack(&families)
}

/// CSS font shorthand for a weight, size and stack.
pub fn font_shorthand(weight: u64, size: u64, stack: &str) -> String {
    format!("{weight} {size}px {stack}")
}

/// Fallback chain starting with a family and ending with the generic one.
pub fn fallback_chain(primary: &str) -> Vec<String> {
    let mut out = vec![primary.to_owned()];
    out.extend(SCRIPT_FAMILIES.iter().map(|name| (*name).to_owned()));
    out.push(GENERIC_FAMILY.to_owned());
    out
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(code: &str, text: &str) -> Vec<(&'static str, String)> {
    vec![
        ("families", count_label(family_count())),
        ("windows", count_label(WINDOWS_FAMILIES.len())),
        ("linux", count_label(LINUX_FAMILIES.len())),
        ("script", crate::bdots_i18n::script_of(code).to_owned()),
        ("joined", if needs_script_font(text) { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stacks() {
        assert_eq!(SCRIPT_FAMILIES.len(), 10);
        assert_eq!(WINDOWS_FAMILIES.len(), 3);
        assert_eq!(LINUX_FAMILIES.len(), 6);
        assert_eq!(GENERIC_FAMILY, "sans-serif");
        assert_eq!(quote_family("Nirmala UI"), "\"Nirmala UI\"");
        assert_eq!(family_count(), 10);
        assert!(has_family("Noto Sans Arabic"));
        assert!(!has_family("Segoe UI"));
        assert!(SCRIPT_FONTS.contains("Nirmala UI"));
        let stack = system_font_stack();
        assert!(stack.contains("Segoe UI Variable Display"));
        assert!(stack.contains("Droid Sans Fallback"));
        assert!(stack.ends_with(GENERIC_FAMILY));
        assert!(canvas_font_stack().contains("Segoe UI Variable Text"));
        assert!(mono_font_stack().contains("Cascadia Mono"));
        assert!(contains_family(&stack, "Noto Sans SC"));
        assert!(!contains_family(&stack, "Comic Sans MS"));
    }

    #[test]
    fn scripts() {
        assert!(is_windows_family("Microsoft YaHei"));
        assert!(!is_windows_family("Noto Sans"));
        assert!(is_linux_family("Noto Sans Devanagari"));
        assert!(!is_linux_family("Nirmala UI"));
        assert_eq!(families_for_script("arabic"), ["Segoe UI", "Noto Sans Arabic"]);
        assert_eq!(families_for_script("han").len(), 5);
        assert!(families_for_script("unknown").is_empty());
        assert!(needs_script_font("你好"));
        assert!(!needs_script_font("Hello"));
        assert!(font_for_locale("zh-Hans").contains("Microsoft YaHei"));
        assert!(font_shorthand(600, 24, &stack()).contains("24px"));
        assert_eq!(fallback_chain("Segoe UI").len(), 12);
    }

    fn stack() -> String {
        system_font_stack()
    }

    #[test]
    fn presentation() {
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary("zh-Hans", "Hello").len(), 5);
        assert_eq!(summary("en", "你好")[4].1, "yes");
    }
}
