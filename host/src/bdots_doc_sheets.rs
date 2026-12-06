#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/documents/html.ts`
//! (Apache 2.0): the paper a document is drawn on (A4 at 96 dpi with its margins), the tags each
//! block becomes, how a run's marks wrap, a workbook sheet's column letters and name, and the
//! preview's limits. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The monospace stack documents are set in.
pub const MONO: &str = "\"JetBrains Mono\",ui-monospace,SFMono-Regular,Menlo,Consolas,monospace";

/// The face Word and PowerPoint files use.
pub const OFFICE_FONT: &str = "Arial";

/// Its full stack.
pub const OFFICE_STACK: &str = "Arial,\"Helvetica Neue\",Helvetica,sans-serif";

/// A document's ink.
pub const INK: &str = "#1c1c1c";

/// A link's colour.
pub const LINK: &str = "#c4531d";

/// A4 portrait at 96 dpi.
pub const PAGE_PORTRAIT: u32 = 794;

/// A4 landscape at 96 dpi.
pub const PAGE_LANDSCAPE: u32 = 1123;

/// The page's height-to-width ratio.
pub const PAGE_RATIO: f64 = 297.0 / 210.0;

/// The page's top margin, in pixels (20 mm).
pub const MARGIN_TOP: u32 = 76;

/// The page's side margin, in pixels (18 mm).
pub const MARGIN_SIDE: u32 = 68;

/// The page's bottom margin, in pixels (22 mm).
pub const MARGIN_BOTTOM: u32 = 83;

/// Rows of a sheet the preview draws.
pub const PREVIEW_ROWS: usize = 300;

/// Columns of a sheet the preview draws.
pub const PREVIEW_COLS: usize = 40;

/// Longest sheet name Excel keeps.
pub const SHEET_NAME_MAX: usize = 31;

/// A page's width in pixels.
pub fn page_width(landscape: bool) -> u32 {
    if landscape { PAGE_LANDSCAPE } else { PAGE_PORTRAIT }
}

/// A page's height in pixels.
pub fn page_height(landscape: bool) -> u32 {
    let width = f64::from(page_width(landscape));
    let height = if landscape { width / PAGE_RATIO } else { width * PAGE_RATIO };
    height.round() as u32
}

/// The page's margins, in CSS order: top, sides, bottom.
pub fn margins() -> (u32, u32, u32) {
    (MARGIN_TOP, MARGIN_SIDE, MARGIN_BOTTOM)
}

/// Text escaped for HTML.
pub fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

/// A run's html: its own escapes, code first, then the marks from the inside out.
pub fn run_html(text: &str, code: bool, bold: bool, italic: bool, strike: bool, link: Option<&str>) -> String {
    let mut out = esc(text).replace('\n', "<br>");
    if code {
        out = format!("<code>{out}</code>");
    }
    if bold {
        out = format!("<strong>{out}</strong>");
    }
    if italic {
        out = format!("<em>{out}</em>");
    }
    if strike {
        out = format!("<s>{out}</s>");
    }
    if let Some(href) = link.filter(|href| is_safe_link(href)) {
        out = format!("<a href=\"{}\">{out}</a>", esc(href));
    }
    out
}

/// Whether a link may be written into a document.
pub fn is_safe_link(href: &str) -> bool {
    let lower = href.to_lowercase();
    lower.starts_with("http:") || lower.starts_with("https:") || lower.starts_with("mailto:")
}

/// The tag a block becomes (an empty string for a page break, which adds nothing).
pub fn block_tag(kind: &str) -> &'static str {
    match kind {
        "heading" => "h",
        "paragraph" => "p",
        "rule" => "hr",
        "pagebreak" => "",
        "code" => "pre",
        "quote" => "blockquote",
        "list" => "ul",
        "table" => "table",
        "image" | "chart" => "figure",
        _ => "div",
    }
}

/// A heading's tag, its level clamped to 1..=6.
pub fn heading_tag(level: u32) -> String {
    format!("h{}", level.clamp(1, 6))
}

/// A list's tag.
pub fn list_tag(ordered: bool) -> &'static str {
    if ordered { "ol" } else { "ul" }
}

/// A list's `start` attribute, when it doesn't start at one.
pub fn list_start(ordered: bool, start: u32) -> Option<u32> {
    if ordered && start != 1 { Some(start) } else { None }
}

/// The letters over a sheet's columns: 0 is A, 26 is AA.
pub fn column_letters(index: usize) -> String {
    let mut letters = String::new();
    let mut n = index + 1;
    while n > 0 {
        let rest = (n - 1) % 26;
        letters.insert(0, char::from(b'A' + rest as u8));
        n = (n - 1) / 26;
    }
    letters
}

/// How many columns the preview draws.
pub fn preview_columns(columns: usize) -> usize {
    columns.min(PREVIEW_COLS)
}

/// How many rows the preview draws.
pub fn preview_rows(rows: usize) -> usize {
    rows.min(PREVIEW_ROWS)
}

/// A sheet's width: the wider of its header and its first rows, within the preview's limit.
pub fn sheet_width(columns: usize, rows: &[Vec<Value>]) -> usize {
    let widest = rows.iter().map(|row| row.len().min(PREVIEW_COLS)).max().unwrap_or(0);
    columns.min(PREVIEW_COLS).max(widest)
}

/// A sheet's name as Excel takes it: no `[]:*?/\`, 31 characters at most, `SheetN` when nothing is left.
pub fn sheet_name(name: Option<&str>, index: usize) -> String {
    let cleaned: String = name
        .unwrap_or("")
        .chars()
        .map(|c| if matches!(c, '[' | ']' | ':' | '*' | '?' | '/' | '\\') { ' ' } else { c })
        .collect();
    let trimmed: String = cleaned.trim().chars().take(SHEET_NAME_MAX).collect();
    if trimmed.is_empty() { format!("Sheet{}", index + 1) } else { trimmed }
}

/// Whether a cell holds a number (and is drawn to the right).
pub fn cell_is_number(value: &Value) -> bool {
    value.is_number()
}

/// A formula stays a formula in the preview; anything else is its text.
pub fn cell_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) if text.starts_with('=') => text.clone(),
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(flag) => if *flag { "TRUE" } else { "FALSE" }.to_owned(),
        other => other.to_string(),
    }
}

/// A picture's data URL, as the preview writes it.
pub fn data_url(mime: &str, base64: &str) -> String {
    format!("data:{mime};base64,{base64}")
}

/// The drawing size of a chart inside a document.
pub fn chart_size(width: f64, height: f64) -> (u32, u32) {
    (width.max(1.0).round() as u32, height.max(1.0).round() as u32)
}

/// A sheet row for the card.
pub fn sheet_row(name: &str, columns: usize, rows: usize) -> Value {
    json!({
        "name": sheet_name(Some(name), 0),
        "columns": preview_columns(columns),
        "rows": preview_rows(rows),
        "letters": column_letters(0),
        "clipped": columns > PREVIEW_COLS || rows > PREVIEW_ROWS,
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(sheets: usize, rows: usize, clipped: bool) -> Vec<(&'static str, String)> {
    vec![
        ("sheets", count_label(sheets)),
        ("rows", count_label(preview_rows(rows))),
        ("cols", count_label(PREVIEW_COLS)),
        ("clipped", if clipped { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paper() {
        assert_eq!(PAGE_PORTRAIT, 794);
        assert_eq!(PAGE_LANDSCAPE, 1123);
        assert_eq!(page_width(false), 794);
        assert_eq!(page_width(true), 1123);
        assert_eq!(page_height(false), 1123);
        assert_eq!(page_height(true), 794);
        assert_eq!(margins(), (76, 68, 83));
        assert_eq!(PREVIEW_ROWS, 300);
        assert_eq!(PREVIEW_COLS, 40);
        assert_eq!(SHEET_NAME_MAX, 31);
        assert_eq!(OFFICE_FONT, "Arial");
        assert_eq!(INK, "#1c1c1c");
        assert!(MONO.contains("monospace"));
        assert!(OFFICE_STACK.starts_with("Arial"));
    }

    #[test]
    fn escaping_and_runs() {
        assert_eq!(esc("<a & b>"), "&lt;a &amp; b&gt;");
        assert_eq!(esc("q\"s 'x'"), "q&quot;s &#39;x&#39;");
        assert_eq!(esc("plain"), "plain");
        assert_eq!(run_html("hi", false, false, false, false, None), "hi");
        assert_eq!(run_html("a\nb", false, true, false, false, None), "<strong>a<br>b</strong>");
        assert_eq!(run_html("x", true, true, true, true, None), "<s><em><strong><code>x</code></strong></em></s>");
        assert_eq!(run_html("x", false, false, false, false, Some("https://x")), "<a href=\"https://x\">x</a>");
        assert_eq!(run_html("x", false, false, false, false, Some("javascript:alert(1)")), "x");
        assert!(is_safe_link("mailto:a@b.c"));
        assert!(!is_safe_link("file:///etc"));
    }

    #[test]
    fn blocks() {
        assert_eq!(block_tag("heading"), "h");
        assert_eq!(block_tag("paragraph"), "p");
        assert_eq!(block_tag("rule"), "hr");
        assert_eq!(block_tag("pagebreak"), "");
        assert_eq!(block_tag("code"), "pre");
        assert_eq!(block_tag("quote"), "blockquote");
        assert_eq!(block_tag("table"), "table");
        assert_eq!(block_tag("image"), "figure");
        assert_eq!(block_tag("chart"), "figure");
        assert_eq!(block_tag("weird"), "div");
        assert_eq!(heading_tag(1), "h1");
        assert_eq!(heading_tag(6), "h6");
        assert_eq!(heading_tag(9), "h6");
        assert_eq!(heading_tag(0), "h1");
        assert_eq!(list_tag(true), "ol");
        assert_eq!(list_tag(false), "ul");
        assert_eq!(list_start(true, 3), Some(3));
        assert_eq!(list_start(true, 1), None);
        assert_eq!(list_start(false, 3), None);
    }

    #[test]
    fn columns() {
        assert_eq!(column_letters(0), "A");
        assert_eq!(column_letters(25), "Z");
        assert_eq!(column_letters(26), "AA");
        assert_eq!(column_letters(27), "AB");
        assert_eq!(column_letters(51), "AZ");
        assert_eq!(column_letters(52), "BA");
        assert_eq!(column_letters(701), "ZZ");
        assert_eq!(column_letters(702), "AAA");
        assert_eq!(preview_columns(10), 10);
        assert_eq!(preview_columns(99), 40);
        assert_eq!(preview_rows(10), 10);
        assert_eq!(preview_rows(999), 300);
        let rows = vec![vec![json!(1); 5], vec![json!(1); 2]];
        assert_eq!(sheet_width(3, &rows), 5);
        assert_eq!(sheet_width(50, &rows), 50);
        assert_eq!(sheet_width(0, &[]), 0);
    }

    #[test]
    fn sheets_and_cells() {
        assert_eq!(sheet_name(Some("Costs"), 0), "Costs");
        assert_eq!(sheet_name(Some(" a[b]:c "), 1), "a b  c");
        assert_eq!(sheet_name(Some("   "), 1), "Sheet2");
        assert_eq!(sheet_name(None, 4), "Sheet5");
        assert_eq!(sheet_name(Some(&"x".repeat(50)), 0).len(), SHEET_NAME_MAX);
        assert!(cell_is_number(&json!(3)));
        assert!(!cell_is_number(&json!("3")));
        assert_eq!(cell_text(&json!(3.5)), "3.5");
        assert_eq!(cell_text(&json!("=A1+1")), "=A1+1");
        assert_eq!(cell_text(&json!(null)), "");
        assert_eq!(cell_text(&json!(true)), "TRUE");
        assert_eq!(data_url("image/png", "abc"), "data:image/png;base64,abc");
        assert_eq!(chart_size(640.0, 280.0), (640, 280));
        assert_eq!(chart_size(0.0, 0.0), (1, 1));
        let row = sheet_row("Costs", 5, 400);
        assert_eq!(row["name"], "Costs");
        assert_eq!(row["rows"], 300);
        assert_eq!(row["letters"], "A");
        assert_eq!(row["clipped"], true);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 400, true).len(), 4);
    }
}
