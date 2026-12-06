#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/files.ts`
//! (Apache 2.0): names every OS can save, unique paths in a folder, which paths an agent may
//! deliver, page names and view keys, and the limits of the file store. Only `botInsights` uses this.

/// Longest file name kept whole.
pub const NAME_MAX: usize = 180;

/// Longest extension kept when cutting a name.
pub const EXT_MAX: usize = 12;

/// Largest file an agent may deliver.
pub const DELIVER_MAX: u64 = 2 * 1024 * 1024 * 1024;

/// Records kept in the file store.
pub const STORE_MAX: usize = 5_000;

/// Default number of files listed.
pub const LIST_LIMIT: usize = 50;

/// Longest page name stem.
pub const PAGE_STEM_MAX: usize = 60;

/// Names Windows refuses as files.
pub const RESERVED: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2",
    "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// The name part of a path given with either separator.
pub fn base_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// The extension of a name, with its dot (`.mp3`), or "".
pub fn extension(name: &str) -> &str {
    match name.rfind('.') {
        Some(at) if at > 0 && at + 1 < name.len() => &name[at..],
        _ => "",
    }
}

/// A name every OS can save: no refused characters, no trailing dots or spaces, no device names.
pub fn safe_name(name: &str) -> String {
    let raw = if name.is_empty() { "file" } else { name };
    let base = base_name(&raw.replace('\\', "/"));
    let mut cleaned: String =
        base.chars()
            .map(|c| {
                if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                    '_'
                } else {
                    c
                }
            })
            .collect();
    cleaned = cleaned.trim().to_owned();
    while cleaned.ends_with('.') || cleaned.ends_with(' ') {
        cleaned.pop();
    }
    let stem_lower = cleaned.split('.').next().unwrap_or("").to_lowercase();
    if RESERVED.contains(&stem_lower.as_str()) {
        cleaned = format!("_{cleaned}");
    }
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        return "file".to_owned();
    }
    if cleaned.chars().count() <= NAME_MAX {
        return cleaned;
    }
    let ext: String = extension(&cleaned).chars().take(EXT_MAX).collect();
    let keep = NAME_MAX.saturating_sub(ext.chars().count());
    let stem: String = cleaned.chars().take(keep).collect();
    format!("{stem}{ext}")
}

/// Whether a name is usable as is.
pub fn name_is_safe(name: &str) -> bool {
    !name.is_empty()
        && safe_name(name) == name
        && !name.starts_with(|c: char| c.is_control())
        && !name.ends_with('.')
        && !name.ends_with(' ')
        && !name.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*'])
}

/// A name that does not collide: `a.txt`, then `a (2).txt`, `a (3).txt`…
pub fn unique_name(name: &str, taken: &[String]) -> String {
    if !taken.iter().any(|existing| existing == name) {
        return name.to_owned();
    }
    let ext = extension(name);
    let stem = &name[..name.len() - ext.len()];
    let mut index = 2;
    loop {
        let candidate = format!("{stem} ({index}){ext}");
        if !taken.iter().any(|existing| *existing == candidate) {
            return candidate;
        }
        index += 1;
    }
}

/// Whether a delivered path is absolute.
pub fn is_absolute(path: &str) -> bool {
    if path.starts_with('/') {
        return true;
    }
    let bytes = path.as_bytes();
    bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'\\' | b'/')
}

/// Whether a path sits under a root (both already absolute; Windows compares insensitive).
pub fn is_under(path: &str, root: &str, windows: bool) -> bool {
    let (path, root) = if windows {
        (path.replace('\\', "/").to_lowercase(), root.replace('\\', "/").to_lowercase())
    } else {
        (path.to_owned(), root.to_owned())
    };
    let root = root.trim_end_matches('/');
    path == root || path.strip_prefix(root).is_some_and(|rest| rest.starts_with('/'))
}

/// The roots an agent may deliver from.
pub fn deliver_roots(windows: bool) -> Vec<&'static str> {
    if windows { vec!["$HOME", "$TMP"] } else { vec!["$HOME", "/tmp", "/private/tmp", "$TMP"] }
}

/// Why a path may not be delivered, if it may not.
pub fn deliver_refusal(path: &str, exists: bool, is_file: bool, size: u64, under_root: bool) -> Option<&'static str> {
    if path.is_empty() || !is_absolute(path) {
        return Some("Path must be absolute");
    }
    if !exists {
        return Some("File not found");
    }
    if !under_root {
        return Some("Refusing to send files outside your home folder or the temp folder");
    }
    if !is_file {
        return Some("Not a file");
    }
    if size > DELIVER_MAX {
        return Some("File is larger than 2 GB");
    }
    None
}

/// A page's file name: a slug of its title and `.html`.
pub fn page_name(title: &str, fallback: &str) -> String {
    let mut stem = String::new();
    let mut last_dash = false;
    for ch in title.chars() {
        let lowered = ch.to_ascii_lowercase();
        if lowered.is_ascii_alphanumeric() {
            stem.push(lowered);
            last_dash = false;
        } else if !stem.is_empty() && !last_dash {
            stem.push('-');
            last_dash = true;
        }
        if stem.chars().count() >= PAGE_STEM_MAX {
            break;
        }
    }
    while stem.ends_with('-') {
        stem.pop();
    }
    if stem.is_empty() {
        stem = fallback.to_owned();
    }
    safe_name(&format!("{stem}.html"))
}

/// A stable view key for a page (not a secret, just a per-run token shape).
pub fn view_key(secret: u64, id: &str) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325u64 ^ secret;
    for byte in id.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// The path a stored page loads from.
pub fn page_view_path(id: &str, key: &str) -> String {
    format!("/pages/{id}?v={key}")
}

/// Whether a record's type needs a stored page.
pub fn is_html(mime: &str) -> bool {
    mime == "text/html"
}

/// The type of a stored file: the given one, unless it says nothing.
pub fn store_mime(given: Option<&str>, name: &str) -> String {
    match given {
        Some(mime) if !mime.trim().is_empty() && mime != "application/octet-stream" => mime.to_owned(),
        _ => mime_from_name(name).to_owned(),
    }
}

/// The type a file's extension suggests.
pub fn mime_from_name(name: &str) -> &'static str {
    match extension(name).to_lowercase().as_str() {
        ".txt" | ".md" | ".log" => "text/plain",
        ".html" | ".htm" => "text/html",
        ".css" => "text/css",
        ".js" | ".mjs" => "text/javascript",
        ".json" => "application/json",
        ".csv" => "text/csv",
        ".pdf" => "application/pdf",
        ".png" => "image/png",
        ".jpg" | ".jpeg" => "image/jpeg",
        ".gif" => "image/gif",
        ".webp" => "image/webp",
        ".svg" => "image/svg+xml",
        ".mp3" => "audio/mpeg",
        ".ogg" => "audio/ogg",
        ".wav" => "audio/wav",
        ".mp4" => "video/mp4",
        ".webm" => "video/webm",
        ".zip" => "application/zip",
        _ => "application/octet-stream",
    }
}

/// How many records the store keeps after a new one.
pub fn pruned_len(len: usize) -> usize {
    len.min(STORE_MAX)
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(files: usize, pages: usize, name: &str) -> Vec<(&'static str, String)> {
    vec![
        ("files", count_label(files)),
        ("pages", count_label(pages)),
        ("limit", count_label(STORE_MAX)),
        ("name", name.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(NAME_MAX, 180);
        assert_eq!(DELIVER_MAX, 2_147_483_648);
        assert_eq!(STORE_MAX, 5_000);
        assert_eq!(RESERVED.len(), 22);
        assert_eq!(base_name("C:\\a\\b.txt"), "b.txt");
        assert_eq!(base_name("/a/b"), "b");
        assert_eq!(extension("song.mp3"), ".mp3");
        assert_eq!(extension("noext"), "");
        assert_eq!(extension(".hidden"), "");
        assert_eq!(safe_name("What?.mp3"), "What_.mp3");
        assert_eq!(safe_name("a/b.txt"), "b.txt");
        assert_eq!(safe_name("  spaced.txt  "), "spaced.txt");
        assert_eq!(safe_name("dots..."), "dots");
        assert_eq!(safe_name("con"), "_con");
        assert_eq!(safe_name("CON.txt"), "_CON.txt");
        assert_eq!(safe_name(""), "file");
        assert_eq!(safe_name(".."), "file");
        let long = safe_name(&format!("{}.pdf", "x".repeat(300)));
        assert_eq!(long.chars().count(), NAME_MAX);
        assert!(long.ends_with(".pdf"));
        assert!(name_is_safe("report.pdf"));
        assert!(!name_is_safe("bad?.pdf"));
        assert!(!name_is_safe("trail."));
        assert!(!name_is_safe(""));
    }

    #[test]
    fn unique_names() {
        assert_eq!(unique_name("a.txt", &[]), "a.txt");
        assert_eq!(unique_name("a.txt", &["a.txt".to_owned()]), "a (2).txt");
        assert_eq!(unique_name("a.txt", &["a.txt".to_owned(), "a (2).txt".to_owned()]), "a (3).txt");
        assert_eq!(unique_name("noext", &["noext".to_owned()]), "noext (2)");
    }

    #[test]
    fn paths() {
        assert!(is_absolute("/tmp/a"));
        assert!(is_absolute("C:\\a"));
        assert!(is_absolute("c:/a"));
        assert!(!is_absolute("a/b"));
        assert!(!is_absolute("C:a"));
        assert!(is_under("/home/a/b", "/home/a", false));
        assert!(is_under("/home/a", "/home/a", false));
        assert!(!is_under("/home/ab", "/home/a", false));
        assert!(!is_under("/etc/passwd", "/home/a", false));
        assert!(is_under("C:\\Users\\Ann\\x", "c:\\users\\ann", true));
        assert!(!is_under("C:\\Users\\Annoyed\\x", "c:\\users\\ann", true));
        assert_eq!(deliver_roots(true).len(), 2);
        assert_eq!(deliver_roots(false).len(), 4);
        assert_eq!(deliver_refusal("a", true, true, 1, true), Some("Path must be absolute"));
        assert_eq!(deliver_refusal("/a", false, true, 1, true), Some("File not found"));
        assert_eq!(deliver_refusal("/a", true, true, 1, false).is_some(), true);
        assert_eq!(deliver_refusal("/a", true, false, 1, true), Some("Not a file"));
        assert_eq!(deliver_refusal("/a", true, true, DELIVER_MAX + 1, true), Some("File is larger than 2 GB"));
        assert_eq!(deliver_refusal("/a", true, true, DELIVER_MAX, true), None);
    }

    #[test]
    fn pages() {
        assert_eq!(page_name("Sales Report", "page"), "sales-report.html");
        assert_eq!(page_name("  ", "page"), "page.html");
        assert_eq!(page_name("Ncode", "page"), "ncode.html");
        assert_eq!(page_name("x y", "page"), "x-y.html");
        let key = view_key(7, "file_1");
        assert_eq!(key.len(), 16);
        assert_eq!(key, view_key(7, "file_1"));
        assert_ne!(key, view_key(8, "file_1"));
        assert_eq!(page_view_path("file_1", &key), format!("/pages/file_1?v={key}"));
        assert!(is_html("text/html"));
        assert!(!is_html("text/plain"));
        assert_eq!(store_mime(Some("image/png"), "a.png"), "image/png");
        assert_eq!(store_mime(Some("application/octet-stream"), "a.txt"), "text/plain");
        assert_eq!(pruned_len(4_999), 4_999);
        assert_eq!(pruned_len(5_001), STORE_MAX);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1, "a.txt").len(), 4);
    }
}
