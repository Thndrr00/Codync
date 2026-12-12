#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/files/logic.ts` (Apache 2.0): files on a message
//! — which ones show as pictures, the card's tile and line ("MD", "PDF"), how a viewer shows each, the name a shared
//! copy gets, and a PDF's first page.
//!
//! A file's type says what it is; one stored as plain bytes goes by its name. A video takes a 16:9 box before it loads,
//! a lone picture its own proportions (no taller than 400). A tile asks the server for a 480 or 960 copy of a picture.
//! A long text is cut into pieces the phone can draw; a name for a copy loses folders and what file systems refuse.
//! Only `botInsights` uses this.
//!
//! `bdots_picture_zoom` moves a picture; `bdots_live_talk` comments on one.

use serde_json::{Value, json};

/// Names that already say "video" while the file's details load.
pub const VIDEO_EXT: &[&str] = &["mp4", "mov", "m4v", "webm"];

/// Names that say "picture": while the details load, and when the stored type doesn't.
pub const IMAGE_EXT: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "heic", "heif"];

/// The tallest a lone picture of known shape gets (a portrait one narrows to fit).
pub const MAX_PICTURE_HEIGHT: f64 = 400.0;

/// The most a PDF may weigh for a card to draw its first page.
pub const PDF_PREVIEW_MAX_BYTES: u64 = 15 * 1024 * 1024;

/// An artifact as the file card reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Artifact {
    /// `file`, or a live kind (`document`, `table`, `html`, `spreadsheet`, `slides`, `canvas`…).
    pub kind: String,
    pub title: String,
    /// An upload's own name, when it has one.
    pub name: String,
    pub content_type: Option<String>,
    pub size: Option<u64>,
    /// A document's Markdown, which has no stored size.
    pub markdown: Option<String>,
}

/// What a viewer and a card need to know about an artifact.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileInfo {
    /// The name shown, with its extension.
    pub name: String,
    /// `image`, `video`, `audio`, `markdown`, `text`, `pdf`, `html`, `live`, `sheet`, `deck`, `word` or `other`.
    pub view: &'static str,
    /// The word under the name: `image`, `video`, `pdf`, `document`, `table`, `code`…
    pub type_key: &'static str,
    /// The tile's label: the extension in capitals, at most four letters.
    pub ext: String,
    pub size: Option<u64>,
    pub mime: String,
}

/// A download URL the server returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedUrl {
    pub uri: String,
    pub needs_session: bool,
}

/// The names that say nothing of a picture or a video.
const TEXT_EXT: &[&str] = &["txt", "log", "csv", "tsv", "json", "yml", "yaml", "toml", "xml", "ini", "env"];

/// The tile's label: "MD", "PDF", "JPEG" (four letters at most).
pub fn ext_label(ext: &str) -> String {
    ext.chars().take(4).collect::<String>().to_uppercase()
}

/// UTF-8 bytes of a text (the size of a document artifact, which has no stored size here).
pub fn utf8_bytes(text: &str) -> usize {
    text.len()
}

/// The extension of a name, lowercased: "Resumo.MD" → "md"; "" when it has none.
fn extension_of(name: &str) -> String {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() => ext.to_ascii_lowercase(),
        _ => String::new(),
    }
}

/// Adds `.ext` unless the name already ends with it.
pub fn with_extension(name: &str, ext: &str) -> String {
    if ext.is_empty() {
        return name.to_owned();
    }
    if extension_of(name) == ext.to_ascii_lowercase() { name.to_owned() } else { format!("{name}.{ext}") }
}

/// A content type without its parameters, lowercased; "" when unknown.
fn preview_type(raw: &str) -> String {
    raw.split(';').next().unwrap_or("").trim().to_ascii_lowercase()
}

/// Whether a name and its type are Markdown.
fn is_markdown(name: &str, mime: &str) -> bool {
    mime == "text/markdown" || matches!(extension_of(name).as_str(), "md" | "markdown" | "mdx")
}

/// The kind of preview a type and a name get, when they get one.
fn preview_kind(mime: &str, name: &str) -> Option<&'static str> {
    if mime.starts_with("audio/") || (!mime.is_empty() && mime == "application/ogg") {
        return Some("audio");
    }
    if mime.starts_with("video/") {
        return Some("video");
    }
    let ext = extension_of(name);
    if matches!(
        mime,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            | "application/vnd.ms-excel"
            | "application/vnd.oasis.opendocument.spreadsheet"
            | "text/csv"
    ) || matches!(ext.as_str(), "xls" | "xlsx" | "ods" | "csv")
    {
        return Some("office-sheet");
    }
    if mime == "application/vnd.openxmlformats-officedocument.presentationml.presentation"
        || matches!(ext.as_str(), "ppt" | "pptx" | "odp")
    {
        return Some("office-slides");
    }
    if mime == "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        || matches!(ext.as_str(), "doc" | "docx" | "odt")
    {
        return Some("office-doc");
    }
    None
}

/// The view an Office preview gets.
fn office_view(kind: Option<&str>) -> Option<&'static str> {
    match kind {
        Some("office-sheet") => Some("sheet"),
        Some("office-slides") => Some("deck"),
        Some("office-doc") => Some("word"),
        _ => None,
    }
}

/// Whether a type is one of the pictures the app draws.
fn is_image_type(mime: &str) -> bool {
    matches!(mime, "image/png" | "image/jpeg" | "image/gif" | "image/webp" | "image/heic" | "image/heif")
}

/// Whether a type is one of the videos the phones play.
fn is_video_type(mime: &str) -> bool {
    matches!(mime, "video/mp4" | "video/quicktime" | "video/x-m4v" | "video/webm")
}

/// The extension a non-file artifact's download gets.
fn kind_ext(kind: &str) -> Option<&'static str> {
    match kind {
        "document" => Some("md"),
        "table" => Some("csv"),
        "diff" => Some("patch"),
        "diagram" => Some("mmd"),
        "html" | "block" => Some("html"),
        "poll" | "choices" => Some("json"),
        "spreadsheet" => Some("xlsx"),
        "slides" => Some("pptx"),
        "canvas" => Some("json"),
        _ => None,
    }
}

/// The word under a non-file artifact's name.
fn kind_type(kind: &str) -> Option<&'static str> {
    match kind {
        "document" => Some("document"),
        "table" => Some("table"),
        "diff" => Some("diff"),
        "diagram" => Some("diagram"),
        "html" | "block" => Some("page"),
        "spreadsheet" => Some("spreadsheet"),
        "slides" => Some("slides"),
        "canvas" => Some("canvas"),
        "poll" | "choices" => Some("file"),
        _ => None,
    }
}

/// Whether a live kind opens on its own screen.
fn opens_live(kind: &str) -> bool {
    matches!(kind, "document" | "spreadsheet" | "slides" | "canvas")
}

/// Whether a name looks like code.
fn is_code_name(name: &str) -> bool {
    matches!(
        extension_of(name).as_str(),
        "js" | "ts" | "tsx" | "jsx" | "py" | "rb" | "go" | "rs" | "java" | "swift" | "sql" | "sh" | "json" | "yml"
    )
}

/// Whether a name looks like an archive.
fn is_archive(name: &str) -> bool {
    matches!(extension_of(name).as_str(), "zip" | "tar" | "gz" | "tgz" | "rar" | "7z")
}

/// The word under the name, for a file.
fn file_type(name: &str, mime: &str, view: &str) -> &'static str {
    match view {
        "image" => return "image",
        "video" => return "video",
        "pdf" => return "pdf",
        "markdown" => return "document",
        "html" => return "page",
        _ => {}
    }
    if is_archive(name) {
        "archive"
    } else if is_code_name(name) {
        "code"
    } else if mime.starts_with("text/") || view == "text" {
        "text"
    } else {
        "file"
    }
}

/// What a viewer and a card need to know about an artifact.
pub fn file_info(a: &Artifact) -> FileInfo {
    if a.kind == "file" {
        let name = if a.name.is_empty() { a.title.as_str() } else { a.name.as_str() };
        let ext = extension_of(name);
        let mime = preview_type(a.content_type.as_deref().unwrap_or(""));
        // The type says what it is; a file stored as plain bytes goes by its name.
        let untyped = mime.is_empty() || mime == "application/octet-stream";
        let office = office_view(preview_kind(&mime, name));
        let mut view = "other";
        if is_image_type(&mime) || (untyped && IMAGE_EXT.contains(&ext.as_str())) {
            view = "image";
        } else if is_video_type(&mime) || (untyped && VIDEO_EXT.contains(&ext.as_str())) {
            view = "video";
        } else if mime == "application/pdf" || ext == "pdf" {
            view = "pdf";
        } else if preview_kind(&mime, name) == Some("audio") || (untyped && preview_kind("", name) == Some("audio")) {
            view = "audio";
        } else if let Some(office) = office {
            view = office;
        } else if mime == "text/html" || ext == "html" || ext == "htm" {
            view = "html";
        } else if is_markdown(name, &mime) {
            view = "markdown";
        } else if TEXT_EXT.contains(&ext.as_str()) || mime.starts_with("text/") {
            view = "text";
        }
        FileInfo {
            name: name.to_owned(),
            view,
            type_key: file_type(name, &mime, view),
            ext: ext_label(&ext),
            size: a.size,
            mime,
        }
    } else {
        let ext = kind_ext(&a.kind).unwrap_or("bin");
        let name = with_extension(&a.title, ext);
        let view = if opens_live(&a.kind) {
            "live"
        } else if a.kind == "html" {
            "html"
        } else if a.kind == "table" {
            "sheet"
        } else {
            "other"
        };
        let size = if a.kind == "document" { a.markdown.as_deref().map(|text| utf8_bytes(text) as u64) } else { None };
        FileInfo {
            name,
            view,
            type_key: kind_type(&a.kind).unwrap_or("file"),
            ext: ext_label(ext),
            size,
            mime: String::new(),
        }
    }
}

/// A video's height for `width` in a message: one 16:9 box, the video whole inside it.
pub fn video_height(width: f64) -> f64 {
    (width * 9.0 / 16.0).round()
}

/// "0:07", "12:05", "1:02:09": a video's time.
pub fn video_clock(seconds: f64) -> String {
    let s = if seconds.is_finite() { seconds.max(0.0).floor() as u64 } else { 0 };
    let (h, m, ss) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{ss:02}") } else { format!("{m}:{ss:02}") }
}

/// A lone picture's height for `width`: one 4:3 box, the picture whole inside it.
pub fn single_image_height(width: f64) -> f64 {
    (width * 0.75).round()
}

/// A lone picture's box at most `width` wide: in its own proportions when known, no taller than the most.
pub fn single_image_box(width: f64, ratio: Option<f64>) -> (f64, f64) {
    let Some(ratio) = ratio.filter(|ratio| *ratio > 0.0) else {
        return (width, single_image_height(width));
    };
    let height = (width / ratio).round();
    if height <= MAX_PICTURE_HEIGHT {
        (width, height)
    } else {
        ((MAX_PICTURE_HEIGHT * ratio).round(), MAX_PICTURE_HEIGHT)
    }
}

/// A video's box for `width` in a message, set before it loads.
pub fn video_box(width: f64, ratio: Option<f64>) -> (f64, f64) {
    match ratio.filter(|ratio| *ratio > 0.0) {
        Some(ratio) => single_image_box(width, Some(ratio)),
        None => (width, video_height(width)),
    }
}

/// The small copy a tile loads: 480 while it covers the tile's pixels, else 960.
pub fn tile_width_for(points: f64, scale: f64) -> u16 {
    if points * scale <= 480.0 { 480 } else { 960 }
}

/// A tile's small copy in the image cache: its file, version and width.
pub fn tile_key(id: &str, version: u32, width: u16) -> String {
    format!("{id}@{version}@{width}")
}

/// A safe file name for a copy in the cache: no folders, no refused characters, not empty, not too long.
pub fn safe_file_name(name: &str, fallback: &str) -> String {
    let mut cleaned = String::new();
    let mut last_space = false;
    for ch in name.chars() {
        if matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
            cleaned.push('-');
            last_space = false;
        } else if ch.is_control() {
            continue;
        } else if ch.is_whitespace() {
            if !last_space {
                cleaned.push(' ');
            }
            last_space = true;
        } else {
            cleaned.push(ch);
            last_space = false;
        }
    }
    let trimmed = cleaned.trim().trim_start_matches(['.', ' ']).trim_end_matches(['.', ' ']).to_owned();
    let base = if trimmed.is_empty() { fallback.to_owned() } else { trimmed };
    let max = 120;
    if base.chars().count() <= max {
        return base;
    }
    let ext = extension_of(&base);
    if ext.is_empty() {
        return base.chars().take(max).collect::<String>().trim().to_owned();
    }
    let stem: String = base.chars().take(base.chars().count() - ext.chars().count() - 1).collect();
    let keep = max.saturating_sub(ext.chars().count() + 1);
    format!("{}.{}", stem.chars().take(keep).collect::<String>().trim(), ext)
}

/// A download URL the server returned: signed (absolute) or ours (relative, needs the session).
pub fn resolve_download_url(api_url: &str, url: &str) -> ResolvedUrl {
    let absolute = url.starts_with("http://") || url.starts_with("https://");
    if absolute {
        // A signed storage URL can share the API URL's text prefix without sharing its origin.
        let same = crate::bdots_human_check::origin_of(url)
            .zip(crate::bdots_human_check::origin_of(api_url))
            .is_some_and(|(url, api)| url == api);
        return ResolvedUrl { uri: url.to_owned(), needs_session: same };
    }
    let base = api_url.trim_end_matches('/');
    let uri = if url.starts_with('/') { format!("{base}{url}") } else { format!("{base}/{url}") };
    ResolvedUrl { uri, needs_session: true }
}

/// The files a viewer pages through, in its link: `id@version`, with `~i` or `~v` when the place knew.
pub fn encode_file_list(files: &[(String, Option<u32>, Option<&str>)]) -> String {
    files
        .iter()
        .map(|(id, version, view)| {
            let mut part = match version {
                Some(version) => format!("{id}@{version}"),
                None => id.clone(),
            };
            if let Some(view) = view {
                part.push('~');
                part.push(if *view == "video" { 'v' } else { 'i' });
            }
            part
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The files a viewer's link names, from `?files=a@2,b@1`.
pub fn decode_file_list(raw: &str) -> Vec<(String, Option<u32>, Option<&'static str>)> {
    let mut out = Vec::new();
    for part in raw.split(',') {
        let part = part.trim();
        let (head, mark) = match part.split_once('~') {
            Some((head, mark)) => (head, Some(mark)),
            None => (part, None),
        };
        let (id, version) = match head.split_once('@') {
            Some((id, version)) => (id, Some(version)),
            None => (head, None),
        };
        let valid = !id.is_empty()
            && id.len() <= 64
            && id.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-');
        if !valid {
            continue;
        }
        let version = version.and_then(|version| version.parse::<u32>().ok()).filter(|version| *version > 0);
        let view = match mark {
            Some("v") => Some("video"),
            Some("i") => Some("image"),
            _ => None,
        };
        out.push((id.to_owned(), version, view));
    }
    out
}

/// A file's picture or video, by its details or else its name.
pub fn media_view(title: &str, detail_view: Option<&str>) -> Option<&'static str> {
    if let Some(view) = detail_view {
        if view == "image" || view == "video" {
            return Some(if view == "image" { "image" } else { "video" });
        }
    }
    let ext = extension_of(title);
    if IMAGE_EXT.contains(&ext.as_str()) {
        Some("image")
    } else if VIDEO_EXT.contains(&ext.as_str()) {
        Some("video")
    } else {
        None
    }
}

/// A long text in pieces of at most `lines` lines and `chars` characters each.
pub fn text_chunks(text: &str, lines: usize, chars: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut piece: Vec<String> = Vec::new();
    let mut size = 0usize;
    for whole in text.split('\n') {
        for line in line_parts(whole, chars.max(1)) {
            let length = line.chars().count();
            if !piece.is_empty() && (piece.len() >= lines || size + length > chars) {
                out.push(piece.join("\n"));
                piece.clear();
                size = 0;
            }
            piece.push(line);
            size += length + 1;
        }
    }
    if !piece.is_empty() || out.is_empty() {
        out.push(piece.join("\n"));
    }
    out
}

/// A line in parts of at most `size` characters, never inside one character.
fn line_parts(line: &str, size: usize) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut parts = Vec::new();
    let mut at = 0;
    while chars.len() - at > size {
        parts.push(chars[at..at + size].iter().collect());
        at += size;
    }
    parts.push(chars[at..].iter().collect());
    parts
}

/// A PDF whose first page a card draws: a file read as a PDF, of a known size up to the most.
pub fn pdf_previewable(artifact: &Artifact) -> bool {
    if artifact.kind != "file" {
        return false;
    }
    let info = file_info(artifact);
    info.view == "pdf" && info.size.is_some_and(|size| size > 0 && size <= PDF_PREVIEW_MAX_BYTES)
}

/// A file picked on the phone that is a PDF (by its type, else by its name).
pub fn is_local_pdf(kind: &str, name: &str) -> bool {
    kind == "application/pdf" || extension_of(name) == "pdf"
}

/// The path the renderer reads for a file on the phone: no `file://`, no escaped characters.
pub fn local_pdf_path(uri: &str) -> String {
    let path = uri.strip_prefix("file://").unwrap_or(uri);
    crate::bdots_auth_return::percent_decode(path)
}

/// The picture `by` away in the viewer, which doesn't wrap round: its index, or none past an end.
pub fn page_step(index: i64, by: i64, count: i64) -> Option<i64> {
    let to = index + by;
    if to >= 0 && to < count { Some(to) } else { None }
}

/// Where a video's cover is taken (seconds): a moment into it, never its first frame.
pub fn still_at(duration: f64) -> f64 {
    if duration > 0.0 { (duration * 0.2).min(2.0) } else { 0.0 }
}

/// The state the card reads.
pub fn view() -> Value {
    let markdown = Artifact {
        kind: "document".to_owned(),
        title: "Plan".to_owned(),
        markdown: Some("# Plan\n\nShip it".to_owned()),
        ..Artifact::default()
    };
    let picture = Artifact {
        kind: "file".to_owned(),
        title: "print.png".to_owned(),
        name: "print.png".to_owned(),
        content_type: Some("image/png".to_owned()),
        size: Some(48_000),
        ..Artifact::default()
    };
    let pdf = Artifact {
        kind: "file".to_owned(),
        title: "manual.pdf".to_owned(),
        name: "manual.pdf".to_owned(),
        content_type: Some("application/pdf".to_owned()),
        size: Some(2_000_000),
        ..Artifact::default()
    };
    let doc = file_info(&markdown);
    let shot = file_info(&picture);
    let manual = file_info(&pdf);
    let list = encode_file_list(&[("a".to_owned(), Some(2), Some("image")), ("b".to_owned(), None, Some("video"))]);
    let decoded = decode_file_list("a@2~i,b~v,bad id@1");
    let box16 = video_box(320.0, None);
    let box4 = single_image_box(320.0, Some(1.5));
    json!({
        "headline": format!("{} · {}", doc.name, doc.ext),
        "tone": if shot.view == "image" { "accent" } else { "secondary" },
        "icon": "doc",
        "document": { "name": doc.name, "view": doc.view, "type": doc.type_key, "ext": doc.ext, "size": doc.size },
        "picture": { "name": shot.name, "view": shot.view, "type": shot.type_key, "ext": shot.ext, "mime": shot.mime },
        "pdf": { "name": manual.name, "view": manual.view, "type": manual.type_key, "previewable": pdf_previewable(&pdf) },
        "clock": video_clock(3729.0),
        "still": still_at(60.0),
        "video": { "w": box16.0, "h": box16.1 },
        "image": { "w": box4.0, "h": box4.1 },
        "maxPicture": MAX_PICTURE_HEIGHT,
        "tile": { "width": tile_width_for(390.0, 3.0), "key": tile_key("a", 2, 960) },
        "safe": safe_file_name("../My: report?.md", "file"),        "download": resolve_download_url("https://box.example", "/api/files/1"),
        "outside": resolve_download_url("https://box.example", "https://cdn.example/x").needs_session,
        "list": list.clone(),
        "decoded": decoded.iter().map(|(id, version, view)| json!({ "id": id, "version": version, "view": view })).collect::<Vec<_>>(),
        "media": media_view("clip.mov", None),
        "chunks": text_chunks(&"line\n".repeat(300), 120, 1_000).len(),
        "pdfMax": PDF_PREVIEW_MAX_BYTES,
        "localPdf": is_local_pdf("application/pdf", "a.bin"),
        "path": local_pdf_path("file:///tmp/a%20b.pdf"),
        "step": page_step(1, -1, 3),
        "line": format!("{} · {} · {:.0}×{:.0}", doc.name, shot.view, box16.0, box16.1),
        "summary": [
            { "key": "type", "value": shot.type_key },
            { "key": "ext", "value": shot.ext },
            { "key": "tile", "value": tile_width_for(390.0, 3.0).to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn artifact(kind: &str, title: &str, name: &str, content_type: Option<&str>, size: Option<u64>) -> Artifact {
        Artifact {
            kind: kind.to_owned(),
            title: title.to_owned(),
            name: name.to_owned(),
            content_type: content_type.map(str::to_owned),
            size,
            markdown: None,
        }
    }

    #[test]
    fn constants() {
        assert_eq!(VIDEO_EXT.len(), 4);
        assert_eq!(IMAGE_EXT.len(), 7);
        assert_eq!(MAX_PICTURE_HEIGHT, 400.0);
        assert_eq!(PDF_PREVIEW_MAX_BYTES, 15 * 1024 * 1024);
    }

    #[test]
    fn the_extension_and_the_label() {
        assert_eq!(ext_label("markdown"), "MARK");
        assert_eq!(ext_label(""), "");
        assert_eq!(with_extension("Plan", "md"), "Plan.md");
        // already there, whatever its case
        assert_eq!(with_extension("Plan.MD", "md"), "Plan.MD");
        // nothing to add
        assert_eq!(with_extension("Plan", ""), "Plan");
        assert_eq!(utf8_bytes("aç"), 3);
        assert_eq!(utf8_bytes("😀"), 4);
        assert_eq!(utf8_bytes(""), 0);
    }

    #[test]
    fn a_files_card() {
        // a picture by its type
        let shot = file_info(&artifact("file", "print.png", "print.png", Some("image/png"), Some(900)));
        assert_eq!((shot.view, shot.type_key, shot.ext.as_str()), ("image", "image", "PNG"));
        assert_eq!(shot.size, Some(900));
        assert_eq!(shot.mime, "image/png");
        // stored as plain bytes: by its name
        let odd = file_info(&artifact("file", "x", "x.webp", Some("application/octet-stream"), None));
        assert_eq!(odd.view, "image");
        // a PDF by its type
        let pdf = file_info(&artifact("file", "x", "manual.pdf", Some("application/pdf; q=1"), Some(10)));
        assert_eq!((pdf.view, pdf.mime.as_str()), ("pdf", "application/pdf"));
        // Markdown is a document
        let md = file_info(&artifact("file", "x", "notes.md", Some("text/markdown"), None));
        assert_eq!((md.view, md.type_key), ("markdown", "document"));
        // plain text and code
        let text = file_info(&artifact("file", "x", "a.txt", Some("text/plain"), None));
        assert_eq!(text.view, "text");
        let code = file_info(&artifact("file", "x", "a.rs", Some("text/plain"), None));
        assert_eq!(code.type_key, "code");
        // an Office sheet is drawn as a grid
        let sheet = file_info(&artifact("file", "x", "costs.xlsx", None, None));
        assert_eq!(sheet.view, "sheet");
        // unknown stays a card
        let other = file_info(&artifact("file", "x", "a.bin", None, None));
        assert_eq!(other.view, "other");
        assert_eq!(other.type_key, "file");
    }

    #[test]
    fn a_live_files_card() {
        let mut doc = artifact("document", "Plan", "", None, None);
        doc.markdown = Some("# Plan".to_owned());
        let info = file_info(&doc);
        assert_eq!((info.name.as_str(), info.view, info.type_key), ("Plan.md", "live", "document"));
        // a document's size is its Markdown's bytes
        assert_eq!(info.size, Some(6));
        let table = file_info(&artifact("table", "Costs", "", None, None));
        assert_eq!((table.name.as_str(), table.view, table.type_key), ("Costs.csv", "sheet", "table"));
        let canvas = file_info(&artifact("canvas", "Board", "", None, None));
        assert_eq!((canvas.name.as_str(), canvas.view), ("Board.json", "live"));
    }

    #[test]
    fn the_boxes() {
        assert_eq!(video_height(320.0), 180.0);
        assert_eq!(video_clock(7.0), "0:07");
        assert_eq!(video_clock(725.0), "12:05");
        assert_eq!(video_clock(3729.0), "1:02:09");
        assert_eq!(video_clock(-5.0), "0:00");
        assert_eq!(video_clock(f64::NAN), "0:00");
        // a lone picture with no shape is 4:3
        assert_eq!(single_image_box(320.0, None), (320.0, 240.0));
        // its own, no taller than the most
        assert_eq!(single_image_box(320.0, Some(1.5)), (320.0, 213.0));
        assert_eq!(single_image_box(320.0, Some(0.5)), (200.0, 400.0));
        // a video's box is its own shape when known, else 16:9
        assert_eq!(video_box(320.0, None), (320.0, 180.0));
        assert_eq!(video_box(320.0, Some(1.5)), (320.0, 213.0));
        assert_eq!(single_image_height(320.0), 240.0);
    }

    #[test]
    fn the_tile() {
        assert_eq!(tile_width_for(100.0, 3.0), 480);
        assert_eq!(tile_width_for(390.0, 3.0), 960);
        assert_eq!(tile_key("a", 2, 960), "a@2@960");
    }

    #[test]
    fn a_safe_name() {
        assert_eq!(safe_file_name("../My: report?.md", "file"), "-My- report-.md");
        assert_eq!(safe_file_name("  .hidden.  ", "file"), "hidden");
        assert_eq!(safe_file_name("", "file"), "file");
        assert_eq!(safe_file_name("a/b\\c", "file"), "a-b-c");
        // too long: the extension stays
        let long = format!("{}.md", "x".repeat(200));
        let kept = safe_file_name(&long, "file");
        assert!(kept.ends_with(".md"));
        assert!(kept.chars().count() <= 120);
    }

    #[test]
    fn a_download_url() {
        let ours = resolve_download_url("https://box.example/", "/api/files/1");
        assert_eq!(ours.uri, "https://box.example/api/files/1");
        assert!(ours.needs_session);
        let bare = resolve_download_url("https://box.example", "api/files/1");
        assert_eq!(bare.uri, "https://box.example/api/files/1");
        // a signed URL on the same origin may carry the session
        let same = resolve_download_url("https://box.example", "https://box.example/signed");
        assert!(same.needs_session);
        // another host never gets it
        let outside = resolve_download_url("https://box.example", "https://cdn.example/x");
        assert_eq!((outside.uri.as_str(), outside.needs_session), ("https://cdn.example/x", false));
    }

    #[test]
    fn the_viewers_list() {
        let list = encode_file_list(&[
            ("a".to_owned(), Some(2), Some("image")),
            ("b".to_owned(), None, Some("video")),
            ("c".to_owned(), None, None),
        ]);
        assert_eq!(list, "a@2~i,b~v,c");
        let decoded = decode_file_list(&list);
        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0], ("a".to_owned(), Some(2), Some("image")));
        assert_eq!(decoded[1], ("b".to_owned(), None, Some("video")));
        assert_eq!(decoded[2], ("c".to_owned(), None, None));
        // junk is dropped, a version of nothing goes
        let decoded = decode_file_list("bad id@1,a@x,b@0,c@3");
        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0], ("a".to_owned(), None, None));
        assert_eq!(decoded[1], ("b".to_owned(), None, None));
        assert_eq!(decoded[2], ("c".to_owned(), Some(3), None));
        assert!(decode_file_list("").is_empty());
    }

    #[test]
    fn a_picture_or_a_video() {
        assert_eq!(media_view("a.png", None), Some("image"));
        assert_eq!(media_view("a.mov", None), Some("video"));
        assert_eq!(media_view("a.bin", Some("image")), Some("image"));
        assert_eq!(media_view("a.bin", Some("image")), Some("image"));
        // its details' view wins over its name
        assert_eq!(media_view("a.png", Some("other")), Some("image"));
        assert_eq!(media_view("a.pdf", None), None);
    }

    #[test]
    fn a_long_text_in_pieces() {
        assert_eq!(text_chunks("", 120, 1_000), [""]);
        // short: one piece as it is
        assert_eq!(text_chunks("a\nb", 120, 1_000), ["a\nb"]);
        // by lines
        let pieces = text_chunks("a\nb\nc", 2, 1_000);
        assert_eq!(pieces, ["a\nb", "c"]);
        // a line longer than a piece is cut into pieces of its own
        let pieces = text_chunks(&"x".repeat(25), 120, 10);
        assert_eq!(pieces.len(), 3);
        assert!(pieces.iter().all(|piece| piece.chars().count() <= 10));
        // many lines fit in one piece's characters
        let pieces = text_chunks(&"abcd\n".repeat(10), 120, 9);
        assert_eq!(pieces.len(), 6);
        assert_eq!(pieces[0], "abcd\nabcd");
        // the text's own final newline leaves an empty piece
        assert_eq!(pieces[5], "");
    }

    #[test]
    fn a_pdf() {
        let small = artifact("file", "x", "a.pdf", Some("application/pdf"), Some(1_000));
        assert!(pdf_previewable(&small));
        // too heavy for a card
        let heavy = artifact("file", "x", "a.pdf", Some("application/pdf"), Some(PDF_PREVIEW_MAX_BYTES + 1));
        assert!(!pdf_previewable(&heavy));
        // a size of nothing, or not a PDF
        let empty = artifact("file", "x", "a.pdf", Some("application/pdf"), None);
        assert!(!pdf_previewable(&empty));
        let picture = artifact("file", "x", "a.png", Some("image/png"), Some(10));
        assert!(!pdf_previewable(&picture));
        assert!(is_local_pdf("application/pdf", "a.bin"));
        assert!(is_local_pdf("application/octet-stream", "a.PDF"));
        assert!(!is_local_pdf("text/plain", "a.txt"));
        assert_eq!(local_pdf_path("file:///tmp/a%20b.pdf"), "/tmp/a b.pdf");
        assert_eq!(local_pdf_path("/tmp/a.pdf"), "/tmp/a.pdf");
    }

    #[test]
    fn the_viewer_and_the_cover() {
        assert_eq!(page_step(1, -1, 3), Some(0));
        assert_eq!(page_step(0, -1, 3), None);
        assert_eq!(page_step(2, 1, 3), None);
        assert_eq!(page_step(1, 1, 3), Some(2));
        // a cover a fifth in, never past two seconds
        assert_eq!(still_at(0.0), 0.0);
        assert_eq!(still_at(5.0), 1.0);
        assert_eq!(still_at(60.0), 2.0);
        assert_eq!(still_at(-1.0), 0.0);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["document"]["name"], "Plan.md");
        assert_eq!(state["document"]["view"], "live");
        assert_eq!(state["picture"]["view"], "image");
        assert_eq!(state["pdf"]["view"], "pdf");
        assert_eq!(state["pdf"]["previewable"], true);
        assert_eq!(state["clock"], "1:02:09");
        assert_eq!(state["still"], 2.0);
        assert_eq!(state["video"]["h"], 180.0);
        assert_eq!(state["image"]["h"], 213.0);
        assert_eq!(state["tile"]["width"], 960);
        assert_eq!(state["safe"], "-My- report-.md");
        assert_eq!(state["outside"], false);
        assert_eq!(state["decoded"].as_array().unwrap().len(), 2);
        assert_eq!(state["media"], "video");
        assert_eq!(state["step"], 0);
        assert_eq!(state["summary"][0]["key"], "type");
    }
}
