//! Whether a font a system asks for exists on this computer, and what CSS should use instead.
//!
//! A design system names stacks, not files. A page rendered here can therefore ask for a family
//! nobody installed (`Inter Tight` on a stock Windows machine); the host checks the platform's font
//! folders once, caches the answer, and the bot's profile carries one fallback line so the agent
//! renders with a family that exists. Nothing is downloaded or installed.

use super::tokens::Resolved;
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Families that resolve without a file, so a check never reports them missing.
const GENERIC: [&str; 16] = [
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
    "ui-sans-serif",
    "ui-serif",
    "ui-monospace",
    "ui-rounded",
    "emoji",
    "math",
    "fangsong",
    "-apple-system",
    "blinkmacsystemfont",
    "inherit",
];

/// Files the scan reads before it stops; a font folder past this is a project, not a system folder.
const MAX_FILES: usize = 12_000;
/// How deep a font folder is read (Linux distributions nest by foundry).
const MAX_DEPTH: u8 = 3;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub family: String,
    pub available: bool,
    /// True for `serif`, `ui-monospace` and the like, which need no installed file.
    pub generic: bool,
    /// A stack that works when `family` doesn't.
    pub fallback: String,
}

/// `fontAvailable {family}`: whether this computer has the family and what to use instead.
pub fn call(b: &Value) -> Result<Value> {
    let family = b["family"]
        .as_str()
        .map(str::trim)
        .map(unquote)
        .filter(|family| !family.is_empty())
        .context("`family` is required")?;
    ensure!(family.len() <= 80, "`family` must be at most 80 characters");
    Ok(serde_json::to_value(status(&family))?)
}

/// The cached answer for one family.
pub fn status(family: &str) -> Status {
    let family = unquote(family.trim());
    let generic = is_generic(&family);
    let available = generic || installed(&family);
    let fallback = if available { family.clone() } else { fallback_for(&family) };
    Status { family, available, generic, fallback }
}

/// One line per stack that names a family this computer lacks, capped by the caller.
pub fn brief_lines(tokens: &Resolved, limit: usize) -> Vec<String> {
    if limit == 0 {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut stacks: Vec<(&str, &str)> = Vec::new();
    if let Some(stack) = value(&tokens.type_scale, "font-heading") {
        stacks.push(("headings", stack));
    }
    if let Some(stack) = value(&tokens.type_scale, "font-body") {
        stacks.push(("body", stack));
    }
    for (role, stack) in stacks {
        let Some((family, rest)) = first_missing(stack) else { continue };
        if !seen.insert(family.to_lowercase()) {
            continue;
        }
        let fallback = if rest.is_empty() { fallback_for(&family) } else { rest.join(", ") };
        lines.push(format!(
            "Font fallback: {family:?} isn't installed on this computer; {role} fall back to {fallback}."
        ));
        if lines.len() >= limit {
            break;
        }
    }
    lines
}

/// The first missing family, but only when it comes before the first family that resolves: once a
/// stack reaches one that works, nothing later in it is reported.
fn first_missing(stack: &str) -> Option<(String, Vec<String>)> {
    let families: Vec<String> =
        stack.split(',').map(|family| unquote(family.trim())).filter(|family| !family.is_empty()).collect();
    let mut missing: Option<usize> = None;
    for (index, family) in families.iter().enumerate() {
        if is_generic(family) || installed(family) {
            return missing.map(|at| (families[at].clone(), families[index..].to_vec()));
        }
        if missing.is_none() {
            missing = Some(index);
        }
    }
    missing.map(|at| (families[at].clone(), Vec::new()))
}

fn value<'a>(group: &'a [(String, String)], name: &str) -> Option<&'a str> {
    group.iter().find(|(token, _)| token.as_str() == name).map(|(_, value)| value.as_str())
}

fn unquote(family: &str) -> String {
    family.trim().trim_matches(['"', '\''].as_slice()).trim().to_owned()
}

fn is_generic(family: &str) -> bool {
    let normalized = normalize(family);
    GENERIC.iter().any(|generic| normalize(*generic) == normalized)
}

/// A stack in the family's own character: serif-looking families fall back to serifs, code
/// families to monospace, everything else to the system's UI face.
pub fn fallback_for(family: &str) -> String {
    match category(family) {
        Category::Serif => "Georgia, \"Times New Roman\", serif".into(),
        Category::Mono => "ui-monospace, \"SF Mono\", Consolas, monospace".into(),
        Category::Sans => "ui-sans-serif, -apple-system, \"Segoe UI\", Roboto, Arial, sans-serif".into(),
    }
}

enum Category {
    Serif,
    Mono,
    Sans,
}

fn category(family: &str) -> Category {
    let name = normalize(family);
    const SERIFS: [&str; 19] = [
        "iowanoldstyle",
        "palatinolinotype",
        "palatino",
        "georgia",
        "timesnewroman",
        "times",
        "garamond",
        "baskerville",
        "bodoni",
        "didot",
        "cambria",
        "playfair",
        "lora",
        "merriweather",
        "dmserif",
        "sourceserif",
        "ptserif",
        "notoserif",
        "librebaskerville",
    ];
    const MONOS: [&str; 14] = [
        "mono",
        "code",
        "consol",
        "courier",
        "menlo",
        "monaco",
        "inconsolata",
        "fira",
        "cascadia",
        "sfmono",
        "jetbrains",
        "ibmplexmono",
        "spacemono",
        "robotomon",
    ];
    if SERIFS.iter().any(|serif| name.contains(*serif)) || name.contains("serif") {
        Category::Serif
    } else if MONOS.iter().any(|mono| name.contains(*mono)) {
        Category::Mono
    } else {
        Category::Sans
    }
}

/// The families installed here, read once and kept for the process.
fn installed(family: &str) -> bool {
    static INSTALLED: OnceLock<Mutex<Option<HashSet<String>>>> = OnceLock::new();
    let cell = INSTALLED.get_or_init(|| Mutex::new(None));
    let mut guard = cell.lock().unwrap_or_else(|error| error.into_inner());
    let set = guard.get_or_insert_with(scan);
    aliases(family)
        .iter()
        .any(|alias| set.contains(alias.as_str()) || set.iter().any(|stem| stem.starts_with(alias.as_str())))
}

/// The normalized names a family may be filed under, with the abbreviations font files use.
fn aliases(family: &str) -> Vec<String> {
    let name = normalize(family);
    let mut aliases = vec![name.clone()];
    for alias in match name.as_str() {
        "timesnewroman" => &["timesnewroman", "times"][..],
        "arial" => &["arial", "arialmt"][..],
        "helvetica" => &["helvetica", "helveticaneue"][..],
        "helveticaneue" => &["helveticaneue", "helvetica"][..],
        "couriernew" => &["couriernew", "cour"][..],
        "trebuchetms" => &["trebuc", "trebuchetms"][..],
        "consolas" => &["consola", "consolas"][..],
        "calibri" => &["calibri"][..],
        "cambria" => &["cambria"][..],
        "sfpro" | "sfprotext" => &["sfpro", "sfprotext", "sfprodisplay"][..],
        "sfprodisplay" => &["sfprodisplay", "sfprotext", "sfpro"][..],
        "iowanoldstyle" => &["iowanoldstyle", "iowanold"][..],
        "palatinolinotype" => &["palatinolinotype", "palatino", "pala"][..],
        "newyork" => &["newyork", "newyorker"][..],
        "segoeui" => &["segoeui"][..],
        "intertight" => &["intertight"][..],
        "dejavusans" => &["dejavusans"][..],
        "liberationsans" => &["liberationsans"][..],
        "notosans" => &["notosans"][..],
        "notoserif" => &["notoserif"][..],
        "notomonos" => &["notomono", "notomonos"][..],
        _ => &[][..],
    } {
        if !aliases.iter().any(|existing| existing.as_str() == *alias) {
            aliases.push((*alias).to_owned());
        }
    }
    aliases
}

fn normalize(name: &str) -> String {
    name.chars().filter(|ch| ch.is_ascii_alphanumeric()).map(|ch| ch.to_ascii_lowercase()).collect()
}

/// Every font file's stem, normalized, from the folders this platform keeps fonts in.
fn scan() -> HashSet<String> {
    let mut fonts = HashSet::new();
    let mut budget = MAX_FILES;
    for dir in font_dirs() {
        scan_dir(&dir, MAX_DEPTH, &mut fonts, &mut budget);
        if budget == 0 {
            break;
        }
    }
    fonts
}

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        let windir = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("C:\\Windows"));
        dirs.push(windir.join("Fonts"));
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(local).join("Microsoft").join("Windows").join("Fonts"));
        }
    } else if cfg!(target_os = "macos") {
        dirs.push(PathBuf::from("/System/Library/Fonts"));
        dirs.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
        dirs.push(PathBuf::from("/Library/Fonts"));
        if let Some(home) = dirs::home_dir() {
            dirs.push(home.join("Library").join("Fonts"));
        }
    } else {
        dirs.push(PathBuf::from("/usr/share/fonts"));
        dirs.push(PathBuf::from("/usr/local/share/fonts"));
        if let Some(home) = dirs::home_dir() {
            dirs.push(home.join(".fonts"));
            dirs.push(home.join(".local").join("share").join("fonts"));
        }
    }
    dirs
}

fn scan_dir(dir: &Path, depth: u8, fonts: &mut HashSet<String>, budget: &mut usize) {
    if depth == 0 || *budget == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if *budget == 0 {
            return;
        }
        *budget -= 1;
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            scan_dir(&entry.path(), depth - 1, fonts, budget);
        } else if kind.is_file() {
            if let Some(stem) = entry.path().file_stem().and_then(|stem| stem.to_str()) {
                fonts.insert(normalize(stem));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_families_need_no_file_and_keep_their_stack() {
        let serif = status("serif");
        assert!(serif.available && serif.generic);
        assert_eq!(serif.fallback, "serif");
        let mono = status("ui-monospace");
        assert!(mono.available && mono.generic);
    }

    #[test]
    fn a_family_nobody_installed_says_what_to_use_instead() {
        let made_up = status("Codync Definitely Not A Font 4242");
        assert!(!made_up.available);
        assert!(!made_up.generic);
        assert!(made_up.fallback.contains("sans-serif"), "{}", made_up.fallback);
        assert!(fallback_for("Iowan Old Style").starts_with("Georgia"));
        assert_eq!(status("\"Arial\"").family, "Arial", "quotes are not part of the family");
    }

    #[test]
    fn the_brief_names_a_missing_family_once() {
        let mut tokens = Resolved::of(super::super::catalog::get("neutral").expect("neutral"));
        for (name, value) in &mut tokens.type_scale {
            if name.as_str() == "font-heading" || name.as_str() == "font-body" {
                *value = "\"Codync Definitely Not A Font 4242\", Arial, sans-serif".into();
            }
        }
        let lines = brief_lines(&tokens, 2);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].contains("Codync Definitely Not A Font 4242"), "{lines:?}");
        assert!(lines[0].contains("isn't installed on this computer"), "{lines:?}");
    }
}
