#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/documents.ts`
//! (Apache 2.0): the formats a bot can make, the size of a PNG/JPEG/GIF/WebP from its first bytes,
//! the names they land under, the limits of an image or a sheet, and which inputs a format needs.
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// A picture bigger than this stays out of a document.
pub const IMAGE_MAX: u64 = 25 * 1024 * 1024;

/// Rows a sheet made from a query takes at most.
pub const SHEET_ROWS: usize = 200_000;

/// Longest document title.
pub const TITLE_MAX: usize = 120;

/// Longest document file name stem.
pub const NAME_MAX: usize = 120;

/// The formats a bot can make.
pub const FORMATS: [&str; 4] = ["pdf", "docx", "xlsx", "pptx"];

/// The picture types a document takes.
pub const IMAGE_MIMES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

/// Whether a format is one a bot can make.
pub fn format_ok(format: &str) -> bool {
    FORMATS.contains(&format)
}

/// Whether a format is made from Markdown text.
pub fn is_text_format(format: &str) -> bool {
    matches!(format, "pdf" | "docx")
}

/// Whether a format is made from slides.
pub fn is_slide_format(format: &str) -> bool {
    format == "pptx"
}

/// Whether a format is made from sheets.
pub fn is_sheet_format(format: &str) -> bool {
    format == "xlsx"
}

/// Whether an image type is one a document takes.
pub fn image_ok(mime: &str) -> bool {
    IMAGE_MIMES.contains(&mime)
}

/// Whether an image is small enough to go inside a document.
pub fn image_fits(size: u64) -> bool {
    size <= IMAGE_MAX
}

/// What a format needs of its input, in words (none when nothing is missing).
pub fn missing_input(
    format: &str,
    has_content: bool,
    has_slides: bool,
    has_sheets: bool,
    has_data: bool,
    uses_sql: bool,
) -> Option<&'static str> {
    match format {
        "pdf" | "docx" if !has_content => Some("needs `content`: the document as Markdown"),
        "pptx" if !has_slides => Some("needs `slides`"),
        "xlsx" if !has_sheets => Some("needs `sheets`"),
        "xlsx" if uses_sql && !has_data => Some("needs `data`: the files its query reads"),
        _ => None,
    }
}

/// The picture's size from its first bytes, and its type (imageSize).
pub fn image_size(bytes: &[u8]) -> Option<(u32, u32, &'static str)> {
    // PNG: a fixed signature, then IHDR's width and height
    if bytes.len() > 24 && bytes[..4] == [0x89, b'P', b'N', b'G'] {
        let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        return Some((width, height, "image/png"));
    }
    // GIF: its header, then a little-endian size
    if bytes.len() > 10 && &bytes[..3] == b"GIF" {
        let width = u32::from(u16::from_le_bytes([bytes[6], bytes[7]]));
        let height = u32::from(u16::from_le_bytes([bytes[8], bytes[9]]));
        return Some((width, height, "image/gif"));
    }
    // WebP: RIFF and its chunk
    if bytes.len() > 30 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        match &bytes[12..16] {
            b"VP8X" => {
                let width = 1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]);
                let height = 1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]);
                return Some((width, height, "image/webp"));
            }
            b"VP8L" => {
                let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
                let width = 1 + (bits & 0x3fff);
                let height = 1 + ((bits >> 14) & 0x3fff);
                return Some((width, height, "image/webp"));
            }
            b"VP8 " => {
                let width = u32::from(u16::from_le_bytes([bytes[26], bytes[27]])) & 0x3fff;
                let height = u32::from(u16::from_le_bytes([bytes[28], bytes[29]])) & 0x3fff;
                return Some((width, height, "image/webp"));
            }
            _ => {}
        }
    }
    // JPEG: walk the markers to its frame header
    if bytes.len() > 4 && bytes[0] == 0xff && bytes[1] == 0xd8 {
        let mut index = 2;
        while index + 9 < bytes.len() {
            if bytes[index] != 0xff {
                index += 1;
                continue;
            }
            let marker = bytes[index + 1];
            if (0xc0..=0xcf).contains(&marker) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
                let height = u32::from(u16::from_be_bytes([bytes[index + 5], bytes[index + 6]]));
                let width = u32::from(u16::from_be_bytes([bytes[index + 7], bytes[index + 8]]));
                return Some((width, height, "image/jpeg"));
            }
            let length = usize::from(u16::from_be_bytes([bytes[index + 2], bytes[index + 3]]));
            index += 2 + length.max(2);
        }
    }
    None
}

/// A picture source a document may read: a path on this computer, never the web or a data URL.
pub fn image_source_ok(src: &str) -> bool {
    let lower = src.to_lowercase();
    !(lower.starts_with("http:") || lower.starts_with("https:") || lower.starts_with("data:"))
}

/// A `file://` URL's path, or the path as it came.
pub fn local_path(src: &str) -> String {
    match src.strip_prefix("file://") {
        Some(rest) => percent_decode(rest),
        None => src.to_owned(),
    }
}

/// Percent-decoded text (enough for a path).
pub fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let high = (bytes[index + 1] as char).to_digit(16);
            let low = (bytes[index + 2] as char).to_digit(16);
            if let (Some(high), Some(low)) = (high, low) {
                out.push((high * 16 + low) as u8);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// What is left of a title once its file extension is gone.
pub fn stem_of(name: &str) -> &str {
    let lower = name.to_lowercase();
    for ext in [".pdf", ".docx", ".xlsx", ".pptx"] {
        if lower.ends_with(ext) {
            return &name[..name.len() - ext.len()];
        }
    }
    name
}

/// A document's file name: its own name or title, safe and with the format's extension.
pub fn document_name(name: Option<&str>, title: &str, format: &str) -> String {
    let raw = name.map(str::trim).filter(|name| !name.is_empty()).unwrap_or(title);
    let stem = crate::bdots_files::safe_name(stem_of(raw));
    let stem: String = stem.chars().take(NAME_MAX).collect();
    crate::bdots_files::safe_name(&format!("{stem}.{format}"))
}

/// A sheet's name: its own, or `Sheet N` for the Nth (1-based in words).
pub fn sheet_name(name: Option<&str>, index: usize) -> String {
    match name.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => crate::bdots_agent_input::clip(name, 31),
        None => format!("Sheet {}", index + 1),
    }
}

/// Whether a sheet's rows fit.
pub fn sheet_fits(rows: usize) -> bool {
    rows <= SHEET_ROWS
}

/// A preview line for the card.
pub fn format_label(format: &str, title: &str, extra: Option<u64>) -> String {
    let title = crate::bdots_agent_input::clip(title, TITLE_MAX);
    match extra {
        Some(bytes) => format!("{title} · {format} · {}", crate::bdots_desk::compact_count(bytes)),
        None => format!("{title} · {format}"),
    }
}

/// A format row for the card.
pub fn format_row(format: &str, made: usize) -> Value {
    json!({
        "format": format,
        "made": made,
        "text": is_text_format(format),
        "slides": is_slide_format(format),
        "sheets": is_sheet_format(format),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(made: usize, images: usize, skipped: usize) -> Vec<(&'static str, String)> {
    vec![
        ("made", count_label(made)),
        ("images", count_label(images)),
        ("skipped", count_label(skipped)),
        ("limit", count_label((IMAGE_MAX / (1024 * 1024)) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&[0; 8]);
        bytes
    }

    #[test]
    fn formats() {
        assert_eq!(IMAGE_MAX, 26_214_400);
        assert_eq!(SHEET_ROWS, 200_000);
        assert_eq!(FORMATS.len(), 4);
        assert_eq!(IMAGE_MIMES.len(), 4);
        assert!(format_ok("xlsx"));
        assert!(!format_ok("odt"));
        assert!(is_text_format("pdf"));
        assert!(is_text_format("docx"));
        assert!(!is_text_format("pptx"));
        assert!(is_slide_format("pptx"));
        assert!(is_sheet_format("xlsx"));
        assert!(image_ok("image/webp"));
        assert!(!image_ok("image/bmp"));
        assert!(image_fits(IMAGE_MAX));
        assert!(!image_fits(IMAGE_MAX + 1));
        assert_eq!(
            missing_input("pdf", false, false, false, false, false),
            Some("needs `content`: the document as Markdown")
        );
        assert_eq!(missing_input("pdf", true, false, false, false, false), None);
        assert_eq!(missing_input("pptx", true, false, false, false, false), Some("needs `slides`"));
        assert_eq!(missing_input("xlsx", true, false, false, false, false), Some("needs `sheets`"));
        assert_eq!(
            missing_input("xlsx", true, false, true, false, true),
            Some("needs `data`: the files its query reads")
        );
        assert_eq!(missing_input("xlsx", true, false, true, true, true), None);
        assert_eq!(missing_input("xlsx", true, false, true, false, false), None);
    }

    #[test]
    fn sizes() {
        assert_eq!(image_size(&png(640, 480)), Some((640, 480, "image/png")));
        assert_eq!(image_size(&[]), None);
        let mut gif = b"GIF89a".to_vec();
        gif.extend_from_slice(&320u16.to_le_bytes());
        gif.extend_from_slice(&200u16.to_le_bytes());
        gif.extend_from_slice(&[0; 4]);
        assert_eq!(image_size(&gif), Some((320, 200, "image/gif")));
        let mut vp8x = b"RIFF".to_vec();
        vp8x.extend_from_slice(&[0; 4]);
        vp8x.extend_from_slice(b"WEBPVP8X");
        vp8x.extend_from_slice(&[0; 8]);
        vp8x.extend_from_slice(&[9, 0, 0]);
        vp8x.extend_from_slice(&[19, 0, 0]);
        vp8x.extend_from_slice(&[0; 2]);
        assert_eq!(image_size(&vp8x), Some((10, 20, "image/webp")));
        let mut jpeg = vec![0xff, 0xd8];
        jpeg.extend_from_slice(&[0xff, 0xe0, 0x00, 0x04, 0x00, 0x00]);
        jpeg.extend_from_slice(&[0xff, 0xc0, 0x00, 0x11, 0x08]);
        jpeg.extend_from_slice(&480u16.to_be_bytes());
        jpeg.extend_from_slice(&640u16.to_be_bytes());
        jpeg.extend_from_slice(&[0; 8]);
        assert_eq!(image_size(&jpeg), Some((640, 480, "image/jpeg")));
        assert_eq!(image_size(b"not an image at all, really not"), None);
    }

    #[test]
    fn paths_and_names() {
        assert!(image_source_ok("/pics/a.png"));
        assert!(!image_source_ok("https://x/a.png"));
        assert!(!image_source_ok("HTTP://x"));
        assert!(!image_source_ok("data:image/png;base64,xx"));
        assert_eq!(local_path("file:///pics/a%20b.png"), "/pics/a b.png");
        assert_eq!(local_path("/pics/a.png"), "/pics/a.png");
        assert_eq!(percent_decode("a%20b%2Fc"), "a b/c");
        assert_eq!(percent_decode("a%zzb"), "a%zzb");
        assert_eq!(percent_decode("plain"), "plain");
        assert_eq!(stem_of("Report.pdf"), "Report");
        assert_eq!(stem_of("Report.PPTX"), "Report");
        assert_eq!(stem_of("Report"), "Report");
        assert_eq!(document_name(None, "Q4 Report", "pdf"), "Q4 Report.pdf");
        assert_eq!(document_name(Some("Budget.xlsx"), "Q4", "xlsx"), "Budget.xlsx");
        assert_eq!(document_name(Some("a/b.pdf"), "Q4", "pdf"), "b.pdf");
        assert_eq!(sheet_name(Some(" Costs "), 0), "Costs");
        assert_eq!(sheet_name(None, 0), "Sheet 1");
        assert_eq!(sheet_name(None, 4), "Sheet 5");
        assert!(sheet_fits(SHEET_ROWS));
        assert!(!sheet_fits(SHEET_ROWS + 1));
        assert_eq!(format_label("pdf", "Q4", Some(1_500)), "Q4 · pdf · 1.5K");
        assert_eq!(format_label("docx", "Q4", None), "Q4 · docx");
    }

    #[test]
    fn rows() {
        let row = format_row("pptx", 2);
        assert_eq!(row["slides"], true);
        assert_eq!(row["text"], false);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 3, 1).len(), 4);
    }
}
