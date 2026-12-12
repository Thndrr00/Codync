#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/documents/model.ts`
//! (Apache 2.0): the Markdown rules a document is read by — page breaks, a chart fence, headings,
//! rules, list markers and check boxes, Windows picture paths, run merging and the pictures a
//! document names. Only `botInsights` uses this. (The original walks mdast; the node types it
//! produces are the same ones these rules recognise.)

use serde_json::{Value, json};

/// The language tag that makes a fence a chart.
pub const CHART_LANG: &str = "chart";

/// The block kinds a document has.
pub const KINDS: [&str; 11] =
    ["heading", "paragraph", "list", "quote", "code", "table", "image", "chart", "rule", "pagebreak", "break"];

/// Longest heading level a document may ask for.
pub const HEADING_MAX: u32 = 6;

/// Indentation of one list level, in spaces.
pub const LIST_INDENT: usize = 2;

/// Whether a line on its own is a page break: `<!-- pagebreak -->`, `<!-- page-break -->`, `\pagebreak` or `\newpage`.
pub fn is_pagebreak(text: &str) -> bool {
    let trimmed = text.trim();
    let lower = trimmed.to_lowercase();
    if lower == "\\pagebreak" || lower == "\\newpage" {
        return true;
    }
    let Some(inner) = lower.strip_prefix("<!--").and_then(|rest| rest.strip_suffix("-->")) else {
        return false;
    };
    let word: String = inner.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
    word == "pagebreak"
}

/// Whether a fence's info string makes it a chart.
pub fn is_chart_fence(info: &str) -> bool {
    info.trim().split_whitespace().next().unwrap_or("").eq_ignore_ascii_case(CHART_LANG)
}

/// A heading's level and text, when the line is one (`#` to `######` then a space).
pub fn heading_of(line: &str) -> Option<(u32, &str)> {
    let trimmed = line.trim_start();
    let hashes = trimmed.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > HEADING_MAX as usize {
        return None;
    }
    let rest = &trimmed[hashes..];
    if rest.is_empty() {
        return Some((hashes as u32, ""));
    }
    rest.strip_prefix(' ').map(|text| (hashes as u32, text.trim_end()))
}

/// Whether a line is a horizontal rule (`---`, `***`, `___`), which a leading `-` list never is.
pub fn is_rule(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.len() < 3 {
        return false;
    }
    let mut marks: Vec<char> = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    if marks.len() < 3 {
        return false;
    }
    let first = marks[0];
    if !matches!(first, '-' | '*' | '_') {
        return false;
    }
    marks.dedup();
    marks.len() == 1
}

/// A fence's opening (` ``` ` or `~~~`), with its info string.
pub fn fence_open(line: &str) -> Option<(char, &str)> {
    let trimmed = line.trim_start();
    for marker in ['`', '~'] {
        let count = trimmed.chars().take_while(|c| *c == marker).count();
        if count >= 3 {
            return Some((marker, trimmed[count..].trim()));
        }
    }
    None
}

/// Whether a line closes the fence opened with `marker`.
pub fn fence_close(line: &str, marker: char) -> bool {
    let trimmed = line.trim();
    trimmed.chars().count() >= 3 && trimmed.chars().all(|c| c == marker)
}

/// A list marker: whether it is ordered, the number it starts at, and how deep it sits.
pub fn list_marker(line: &str) -> Option<(bool, u64, usize)> {
    let indent =
        line.chars().take_while(|c| *c == ' ' || *c == '\t').map(|c| if c == '\t' { 4 } else { 1 }).sum::<usize>();
    let rest = &line[indent.min(line.len())..];
    let mut chars = rest.chars();
    match chars.next()? {
        '-' | '*' | '+' => {
            let after = chars.next()?;
            (after == ' ').then_some((false, 1, indent / LIST_INDENT))
        }
        first if first.is_ascii_digit() => {
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            let after_digits = &rest[digits.len()..];
            let mut tail = after_digits.chars();
            let punct = tail.next()?;
            let space = tail.next()?;
            if matches!(punct, '.' | ')') && space == ' ' {
                Some((true, digits.parse::<u64>().unwrap_or(1), indent / LIST_INDENT))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// A list item's check box: `[ ]` is open, `[x]` (any case) is checked.
pub fn task_checked(text: &str) -> Option<bool> {
    let trimmed = text.trim_start();
    let rest = trimmed.strip_prefix('[')?;
    let bytes = rest.as_bytes();
    if bytes.len() < 2 || bytes[1] != b']' {
        return None;
    }
    let mark = bytes[0] as char;
    let after = &rest[2..];
    if !after.is_empty() && !after.starts_with(' ') {
        return None;
    }
    match mark {
        ' ' => Some(false),
        'x' | 'X' => Some(true),
        _ => None,
    }
}

/// What a line starts, before any parsing of its own.
pub fn line_kind(line: &str) -> &'static str {
    if line.trim().is_empty() {
        return "blank";
    }
    if heading_of(line).is_some() {
        return "heading";
    }
    if fence_open(line).is_some() {
        return "fence";
    }
    if is_pagebreak(line) {
        return "pagebreak";
    }
    if is_rule(line) {
        return "rule";
    }
    if list_marker(line).is_some() {
        return "list";
    }
    if line.trim_start().starts_with('>') {
        return "quote";
    }
    "paragraph"
}

/// Whether a block kind is one a document has.
pub fn kind_ok(kind: &str) -> bool {
    KINDS.contains(&kind)
}

/// A Windows picture path keeps its backslashes: Markdown would read `\.config` as an escaped dot, so the
/// path's own separators become `/` before parsing.
pub fn fix_windows_image(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("](") {
        let head_end = start + 2;
        out.push_str(&rest[..head_end]);
        let after = &rest[head_end..];
        let slash = after.chars().take_while(|c| *c == ' ' || *c == '<').count();
        out.push_str(&after[..slash]);
        let path = &after[slash..];
        let end = path.find([')', '>', '\n']).unwrap_or(path.len());
        let candidate = &path[..end];
        let is_windows = candidate.len() > 2
            && (candidate.as_bytes()[0].is_ascii_alphabetic() && candidate.as_bytes()[1] == b':'
                || candidate.starts_with("\\\\"));
        if is_windows {
            out.push_str(&candidate.replace('\\', "/"));
        } else {
            out.push_str(candidate);
        }
        rest = &path[end..];
    }
    out.push_str(rest);
    out
}

/// The text of a run list.
pub fn plain(runs: &[Value]) -> String {
    runs.iter().filter_map(|run| run["text"].as_str()).collect()
}

/// Runs with their neighbours in the same style joined into one.
pub fn merge_runs(runs: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for run in runs {
        let same = out.last().is_some_and(|last| style_of(last) == style_of(run));
        if same {
            let text = format!(
                "{}{}",
                out.last().and_then(|last| last["text"].as_str()).unwrap_or(""),
                run["text"].as_str().unwrap_or("")
            );
            if let Some(last) = out.last_mut() {
                last["text"] = Value::String(text);
            }
        } else {
            out.push(run.clone());
        }
    }
    out
}

/// The marks a run carries (not its text).
fn style_of(run: &Value) -> (bool, bool, bool, bool, Option<String>) {
    (
        run["bold"].as_bool() == Some(true),
        run["italic"].as_bool() == Some(true),
        run["code"].as_bool() == Some(true),
        run["strike"].as_bool() == Some(true),
        run["link"].as_str().map(str::to_owned),
    )
}

/// Every picture a document names, in order, each once (it walks quotes and list children too).
pub fn image_sources(blocks: &[Value]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    walk_images(blocks, &mut out);
    out
}

fn walk_images(blocks: &[Value], out: &mut Vec<String>) {
    for block in blocks {
        match block["kind"].as_str().unwrap_or("") {
            "image" => {
                if let Some(src) = block["src"].as_str().filter(|src| !src.is_empty()) {
                    if !out.iter().any(|seen| seen == src) {
                        out.push(src.to_owned());
                    }
                }
            }
            "quote" => walk_images(block["blocks"].as_array().map_or(&[][..], Vec::as_slice), out),
            "list" => {
                for item in block["items"].as_array().map_or(&[][..], Vec::as_slice) {
                    walk_images(item["children"].as_array().map_or(&[][..], Vec::as_slice), out);
                }
            }
            _ => {}
        }
    }
}

/// How many charts a document carries, walking the same places.
pub fn chart_count(blocks: &[Value]) -> usize {
    let mut count = 0;
    for block in blocks {
        match block["kind"].as_str().unwrap_or("") {
            "chart" => count += 1,
            "quote" => count += chart_count(block["blocks"].as_array().map_or(&[][..], Vec::as_slice)),
            "list" => {
                for item in block["items"].as_array().map_or(&[][..], Vec::as_slice) {
                    count += chart_count(item["children"].as_array().map_or(&[][..], Vec::as_slice));
                }
            }
            _ => {}
        }
    }
    count
}

/// The chart a fence holds, numbered in words, and why it can't be read when it can't.
pub fn chart_check(n: usize, body: &str) -> Result<Value, String> {
    match serde_json::from_str::<Value>(body) {
        Ok(Value::Object(object)) => Ok(Value::Object(object)),
        Ok(_) => Err(format!("Chart {n}: not a chart")),
        Err(error) => Err(format!("Chart {n} isn't valid JSON: {error}")),
    }
}

/// A block row for the card.
pub fn block_row(block: &Value, index: usize) -> Value {
    json!({
        "index": index + 1,
        "kind": block["kind"].as_str().unwrap_or(""),
        "known": kind_ok(block["kind"].as_str().unwrap_or("")),
        "runs": block["runs"].as_array().map_or(0, Vec::len),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(blocks: usize, charts: usize, images: usize) -> Vec<(&'static str, String)> {
    vec![
        ("blocks", count_label(blocks)),
        ("charts", count_label(charts)),
        ("images", count_label(images)),
        ("levels", count_label(HEADING_MAX as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaks_and_fences() {
        assert_eq!(CHART_LANG, "chart");
        assert_eq!(KINDS.len(), 11);
        assert_eq!(HEADING_MAX, 6);
        assert_eq!(LIST_INDENT, 2);
        assert!(is_pagebreak("<!-- pagebreak -->"));
        assert!(is_pagebreak("<!--page-break-->"));
        assert!(is_pagebreak("\\pagebreak"));
        assert!(is_pagebreak("  \\newpage  "));
        assert!(!is_pagebreak("<!-- other -->"));
        assert!(!is_pagebreak("text"));
        assert!(is_chart_fence("chart"));
        assert!(is_chart_fence(" Chart "));
        assert!(is_chart_fence("chart title=x"));
        assert!(!is_chart_fence("js"));
        assert_eq!(fence_open("```chart"), Some(('`', "chart")));
        assert_eq!(fence_open("~~~"), Some(('~', "")));
        assert_eq!(fence_open("  ```js\n"), Some(('`', "js")));
        assert!(fence_open("``").is_none());
        assert!(fence_close("```", '`'));
        assert!(fence_close("  ~~~  ", '~'));
        assert!(!fence_close("```", '~'));
        assert!(!fence_close("``", '`'));
    }

    #[test]
    fn headings_and_rules() {
        assert_eq!(heading_of("# Title"), Some((1, "Title")));
        assert_eq!(heading_of("###  Deep  "), Some((3, "Deep")));
        assert_eq!(heading_of("###### Six"), Some((6, "Six")));
        assert_eq!(heading_of("####### Seven"), None);
        assert_eq!(heading_of("#NoSpace"), None);
        assert_eq!(heading_of("#"), Some((1, "")));
        assert_eq!(heading_of("text #"), None);
        assert!(is_rule("---"));
        assert!(is_rule("***"));
        assert!(is_rule("_ _ _"));
        assert!(is_rule("- - -"));
        assert!(!is_rule("--"));
        assert!(!is_rule("--- x"));
        assert!(!is_rule("==="));
    }

    #[test]
    fn lists() {
        assert_eq!(list_marker("- item"), Some((false, 1, 0)));
        assert_eq!(list_marker("  * item"), Some((false, 1, 1)));
        assert_eq!(list_marker("1. first"), Some((true, 1, 0)));
        assert_eq!(list_marker("12) twelfth"), Some((true, 12, 0)));
        assert_eq!(list_marker("-no space"), None);
        assert_eq!(list_marker("1.no space"), None);
        assert_eq!(list_marker("text"), None);
        assert_eq!(task_checked("[ ] open"), Some(false));
        assert_eq!(task_checked("[x] done"), Some(true));
        assert_eq!(task_checked("[X] done"), Some(true));
        assert_eq!(task_checked("[-] nope"), None);
        assert_eq!(task_checked("[] nope"), None);
        assert_eq!(task_checked("plain"), None);
        assert_eq!(task_checked("[x]tight"), None);
    }

    #[test]
    fn kinds() {
        assert_eq!(line_kind(""), "blank");
        assert_eq!(line_kind("   "), "blank");
        assert_eq!(line_kind("# H"), "heading");
        assert_eq!(line_kind("```"), "fence");
        assert_eq!(line_kind("<!-- pagebreak -->"), "pagebreak");
        assert_eq!(line_kind("---"), "rule");
        assert_eq!(line_kind("- a"), "list");
        assert_eq!(line_kind("> quoted"), "quote");
        assert_eq!(line_kind("text"), "paragraph");
        assert!(kind_ok("pagebreak"));
        assert!(!kind_ok("other"));
    }

    #[test]
    fn markdown_bits() {
        assert_eq!(fix_windows_image("![a](C:\\Users\\x.png)"), "![a](C:/Users/x.png)");
        assert_eq!(fix_windows_image("![a](\\\\server\\share\\x.png)"), "![a](//server/share/x.png)");
        assert_eq!(fix_windows_image("![a](pics/x.png)"), "![a](pics/x.png)");
        assert_eq!(fix_windows_image("no image"), "no image");
        assert_eq!(fix_windows_image("![a](<C:\\x y.png>)"), "![a](<C:/x y.png>)");
        let runs = vec![
            json!({"text": "a"}),
            json!({"text": "b"}),
            json!({"text": "c", "bold": true}),
            json!({"text": "d", "bold": true}),
            json!({"text": "e", "link": "https://x"}),
            json!({"text": "f"}),
        ];
        let merged = merge_runs(&runs);
        assert_eq!(merged.len(), 4);
        assert_eq!(merged[0]["text"], "ab");
        assert_eq!(merged[1]["text"], "cd");
        assert_eq!(merged[2]["text"], "e");
        assert_eq!(plain(&merged), "abcdef");
        assert_eq!(plain(&[]), "");
    }

    #[test]
    fn pictures() {
        let blocks = vec![
            json!({"kind": "image", "src": "a.png"}),
            json!({"kind": "paragraph", "runs": []}),
            json!({"kind": "quote", "blocks": [json!({"kind": "image", "src": "b.png"})]}),
            json!({"kind": "list", "items": [{"children": [json!({"kind": "image", "src": "a.png"})]}]}),
            json!({"kind": "chart"}),
            json!({"kind": "quote", "blocks": [json!({"kind": "chart"})]}),
        ];
        assert_eq!(image_sources(&blocks), ["a.png", "b.png"]);
        assert_eq!(chart_count(&blocks), 2);
        assert!(chart_check(1, "{}").is_ok());
        assert!(chart_check(1, "[1]").is_err());
        assert!(chart_check(2, "not json").unwrap_err().contains("Chart 2"));
        let row = block_row(&blocks[0], 0);
        assert_eq!(row["kind"], "image");
        assert_eq!(row["known"], true);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(3, 1, 2).len(), 4);
    }
}
