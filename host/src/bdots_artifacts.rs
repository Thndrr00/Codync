#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/artifacts.ts` (Apache 2.0): what the Drive holds and how an artifact is
//! read — its kinds and their icons, what lives in its conversation as a card, the whole text a viewer's "Copy text"
//! takes, how many files a message shows before "+ N files", and a message's files each once at its newest version. A
//! unified patch as hunks and lines with old/new numbers, its counts, and the side-by-side rows that pair removed and
//! added lines. Tables: to CSV (quoted where needed), number-aware sorting, and the first rows of a CSV or TSV with
//! quotes understood. Files: the name a download gets, the start of a document cut at a line, and the first lines of a
//! document without Markdown marks or code.
//!
//! A live file's content is only its card's preview, never its whole text; a card kind keeps its height. Only
//! `botInsights` uses this.
//!
//! `bdots_live_talk::talk_kind` tells a live file's kind, reused here for a reference without a version.

use std::cmp::Ordering;

use serde_json::{Value, json};

/// What the Drive filters by, in its order: a block or a poll lives in its conversation.
pub const ARTIFACT_KINDS: &[&str] =
    &["document", "spreadsheet", "slides", "canvas", "table", "diff", "diagram", "html", "file"];

/// What lives in its conversation as a card, never a file's tile.
pub const CARD_KINDS: &[&str] = &["block", "poll", "choices"];

/// Each kind's design system icon.
pub const KIND_ICONS: &[(&str, &str)] = &[
    ("document", "document"),
    ("table", "table"),
    ("diff", "code"),
    ("diagram", "diagram"),
    ("html", "page"),
    ("file", "file"),
    ("block", "page"),
    ("poll", "check"),
    ("choices", "check"),
    ("spreadsheet", "spreadsheet"),
    ("slides", "slides"),
    ("canvas", "canvas"),
];

/// Files a message shows before "+ N files".
pub const MESSAGE_FILES_SHOWN: i64 = 5;

/// On the phone videos run the message's full width: past three, two show.
pub const MESSAGE_VIDEOS_SHOWN: i64 = 2;

/// A file a message carries, by its newest version.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArtifactRef {
    pub id: String,
    pub kind: String,
    pub version: Option<i64>,
    pub deleted: bool,
}

/// An artifact's content, as the server sends it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Content {
    pub kind: String,
    pub markdown: Option<String>,
    pub html: Option<String>,
    pub mermaid: Option<String>,
    pub text: Option<String>,
    pub name: Option<String>,
}

/// A line of a unified patch: kept, added, removed, or a hunk's header.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PatchLine {
    pub kind: String,
    pub text: String,
    pub old: Option<i64>,
    pub new: Option<i64>,
}

/// One side of a side-by-side row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SideCell {
    pub n: i64,
    pub text: String,
    pub kind: String,
}

/// A side-by-side row: a hunk's header, or a pair of lines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SideRow {
    pub hunk: Option<String>,
    pub left: Option<SideCell>,
    pub right: Option<SideCell>,
}

/// Whether a kind is an artifact's.
pub fn is_artifact_kind(kind: &str) -> bool {
    ARTIFACT_KINDS.contains(&kind)
}

/// Whether a kind lives in its conversation as a card.
pub fn is_card_kind(kind: &str) -> bool {
    CARD_KINDS.contains(&kind)
}

/// A kind's icon; none for a kind the app doesn't know.
pub fn kind_icon(kind: &str) -> Option<&'static str> {
    KIND_ICONS.iter().find(|(known, _)| *known == kind).map(|(_, icon)| *icon)
}

/// The whole text a viewer's "Copy text" takes; none for anything else (a live file keeps its card's preview).
pub fn artifact_text(content: &Content) -> Option<String> {
    match content.kind.as_str() {
        "document" => content.markdown.clone(),
        "html" => content.html.clone(),
        "diagram" => content.mermaid.clone(),
        "file" => content.text.clone(),
        _ => None,
    }
}

/// How many of that many files show: all of them up to one past the most ("+ 1" would only take the last one's place).
pub fn files_shown(count: i64, max: i64) -> i64 {
    if count > max + 1 { max } else { count }
}

/// A message's files, each once at its newest version, where it first came.
pub fn artifact_refs(references: &[ArtifactRef]) -> Vec<ArtifactRef> {
    let mut out: Vec<ArtifactRef> = Vec::new();
    for reference in references {
        let live = crate::bdots_live_talk::talk_kind(&reference.kind, None).is_some();
        if reference.version.is_none() && !reference.deleted && !live {
            continue;
        }
        match out.iter().position(|seen| seen.id == reference.id) {
            Some(index) => {
                let seen = out[index].version.unwrap_or(0);
                if reference.version.is_some_and(|version| version >= seen) {
                    out[index] = reference.clone();
                }
            }
            None => out.push(reference.clone()),
        }
    }
    out
}

/// A hunk header's old and new starting lines (`@@ -12,3 +14,5 @@`).
fn hunk_starts(raw: &str) -> Option<(i64, i64)> {
    let rest = raw.strip_prefix("@@ -")?;
    let (old, rest) = rest.split_once(" +")?;
    let old = old.split(',').next()?.parse().ok()?;
    let new = rest.split(|ch| ch == ' ' || ch == ',').next()?.parse().ok()?;
    Some((old, new))
}

/// A unified patch's hunks as lines with old and new line numbers.
pub fn parse_patch(patch: &str) -> Vec<PatchLine> {
    let mut out: Vec<PatchLine> = Vec::new();
    let mut old_n: i64 = 0;
    let mut new_n: i64 = 0;
    for raw in patch.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        if raw.starts_with("--- ") || raw.starts_with("+++ ") || raw.starts_with("diff ") || raw.starts_with("index ") {
            continue;
        }
        if let Some((old, new)) = hunk_starts(raw) {
            old_n = old;
            new_n = new;
            out.push(PatchLine { kind: "hunk".to_owned(), text: raw.to_owned(), old: None, new: None });
            continue;
        }
        if raw.starts_with('\\') {
            continue;
        }
        if let Some(text) = raw.strip_prefix('+') {
            out.push(PatchLine { kind: "add".to_owned(), text: text.to_owned(), old: None, new: Some(new_n) });
            new_n += 1;
        } else if let Some(text) = raw.strip_prefix('-') {
            out.push(PatchLine { kind: "del".to_owned(), text: text.to_owned(), old: Some(old_n), new: None });
            old_n += 1;
        } else if let Some(text) = raw.strip_prefix(' ') {
            out.push(PatchLine { kind: "same".to_owned(), text: text.to_owned(), old: Some(old_n), new: Some(new_n) });
            old_n += 1;
            new_n += 1;
        } else if raw.is_empty() && !out.is_empty() {
            out.push(PatchLine { kind: "same".to_owned(), text: String::new(), old: Some(old_n), new: Some(new_n) });
            old_n += 1;
            new_n += 1;
        }
    }
    // A trailing newline in the patch is not a context line.
    while out.last().is_some_and(|line| line.kind == "same" && line.text.is_empty()) {
        out.pop();
    }
    out
}

/// How many lines a patch adds and removes.
pub fn patch_counts(patch: &str) -> (i64, i64) {
    let mut added = 0;
    let mut removed = 0;
    for line in parse_patch(patch) {
        match line.kind.as_str() {
            "add" => added += 1,
            "del" => removed += 1,
            _ => {}
        }
    }
    (added, removed)
}

/// Pairs removed and added lines of each change block for the side-by-side view.
pub fn side_by_side(lines: &[PatchLine]) -> Vec<SideRow> {
    let mut rows: Vec<SideRow> = Vec::new();
    let mut dels: Vec<&PatchLine> = Vec::new();
    let mut adds: Vec<&PatchLine> = Vec::new();
    fn flush(rows: &mut Vec<SideRow>, dels: &mut Vec<&PatchLine>, adds: &mut Vec<&PatchLine>) {
        let pairs = dels.len().max(adds.len());
        for index in 0..pairs {
            let left = dels.get(index).map(|line| SideCell {
                n: line.old.unwrap_or(0),
                text: line.text.clone(),
                kind: "del".to_owned(),
            });
            let right = adds.get(index).map(|line| SideCell {
                n: line.new.unwrap_or(0),
                text: line.text.clone(),
                kind: "add".to_owned(),
            });
            rows.push(SideRow { hunk: None, left, right });
        }
        dels.clear();
        adds.clear();
    }
    for line in lines {
        match line.kind.as_str() {
            "del" => dels.push(line),
            "add" => adds.push(line),
            "hunk" => {
                flush(&mut rows, &mut dels, &mut adds);
                rows.push(SideRow { hunk: Some(line.text.clone()), left: None, right: None });
            }
            _ => {
                flush(&mut rows, &mut dels, &mut adds);
                rows.push(SideRow {
                    hunk: None,
                    left: Some(SideCell { n: line.old.unwrap_or(0), text: line.text.clone(), kind: "same".to_owned() }),
                    right: Some(SideCell {
                        n: line.new.unwrap_or(0),
                        text: line.text.clone(),
                        kind: "same".to_owned(),
                    }),
                });
            }
        }
    }
    flush(&mut rows, &mut dels, &mut adds);
    rows
}

/// A cell quoted where it needs it.
fn csv_cell(value: &str) -> String {
    if value.contains('"') || value.contains(',') || value.contains('\n') || value.contains(';') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

/// A table as CSV, its first row the columns.
pub fn to_csv(columns: &[String], rows: &[Vec<String>]) -> String {
    let mut all: Vec<Vec<String>> = vec![columns.to_vec()];
    all.extend(rows.iter().cloned());
    all.iter()
        .map(|row| row.iter().map(|cell| csv_cell(cell)).collect::<Vec<_>>().join(","))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A cell's number ("1.234,5", "31", "2,6"): none when it is no number.
fn number_of(value: &str) -> Option<f64> {
    let compact: String = value.trim().chars().filter(|ch| !ch.is_whitespace()).collect();
    let body = compact.strip_suffix('%').unwrap_or(&compact);
    if body.is_empty() || !body.chars().all(|ch| ch.is_ascii_digit() || matches!(ch, '-' | '+' | '.' | ',')) {
        return None;
    }
    let normalised = if body.contains(',') { body.replace('.', "").replace(',', ".") } else { body.to_owned() };
    normalised.parse::<f64>().ok()
}

/// A table's rows sorted by a column: numbers by value first, else text without case.
pub fn sort_rows(rows: &[Vec<String>], col: usize, descending: bool) -> Vec<Vec<String>> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|left, right| {
        let x = left.get(col).map(String::as_str).unwrap_or("");
        let y = right.get(col).map(String::as_str).unwrap_or("");
        let order = match (number_of(x), number_of(y)) {
            (Some(nx), Some(ny)) => nx.total_cmp(&ny),
            _ => x.to_lowercase().cmp(&y.to_lowercase()),
        };
        if descending { order.reverse() } else { order }
    });
    sorted
}

/// A letter without its accents, so a download's name reads as other apps' do.
fn fold_char(ch: char) -> Option<char> {
    let lowered = ch.to_ascii_lowercase();
    if lowered.is_ascii_alphanumeric() {
        return Some(lowered);
    }
    let folded = match ch {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ç' | 'Ç' => 'c',
        'ñ' | 'Ñ' => 'n',
        _ => return None,
    };
    Some(folded)
}

/// The name a download gets: the title as a slug, the extension of what it holds. Uploaded files keep their own name.
pub fn download_name(title: &str, content: &Content, table: &str) -> String {
    if content.kind == "file" {
        return content.name.clone().unwrap_or_else(|| title.to_owned());
    }
    let mut slug = String::new();
    for ch in title.chars() {
        match fold_char(ch) {
            Some(ch) => slug.push(ch),
            None => slug.push('-'),
        }
    }
    let slug = slug.split('-').filter(|part| !part.is_empty()).collect::<Vec<_>>().join("-");
    let slug = if slug.is_empty() { "arquivo".to_owned() } else { slug };
    let extension = match content.kind.as_str() {
        "document" => "docx",
        "table" => table,
        "diff" => "patch",
        "diagram" => "mmd",
        "html" | "block" => "html",
        "poll" | "choices" => "json",
        "spreadsheet" => "xlsx",
        "slides" => "pptx",
        "canvas" => "json",
        _ => "txt",
    };
    format!("{slug}.{extension}")
}

/// The start of a document for a tile's cover: at most that many characters, cut at a line.
pub fn document_start(markdown: &str, max: usize) -> String {
    if markdown.chars().count() <= max {
        return markdown.to_owned();
    }
    let cut: String = markdown.chars().take(max).collect();
    match cut.rfind('\n') {
        Some(line) if line > max / 2 => cut[..line].to_owned(),
        _ => cut,
    }
}

/// The first rows of a CSV or TSV, quotes understood ("a, b" in quotes is one cell).
pub fn parse_delimited(text: &str, separator: char, limit: usize) -> Vec<Vec<String>> {
    let chars: Vec<char> = text.chars().collect();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut index = 0;
    while index < chars.len() && rows.len() < limit {
        let ch = chars[index];
        if quoted {
            if ch == '"' && chars.get(index + 1) == Some(&'"') {
                cell.push('"');
                index += 1;
            } else if ch == '"' {
                quoted = false;
            } else {
                cell.push(ch);
            }
        } else if ch == '"' && cell.is_empty() {
            quoted = true;
        } else if ch == separator {
            row.push(std::mem::take(&mut cell));
        } else if ch == '\n' || ch == '\r' {
            if ch == '\r' && chars.get(index + 1) == Some(&'\n') {
                index += 1;
            }
            row.push(std::mem::take(&mut cell));
            rows.push(std::mem::take(&mut row));
        } else {
            cell.push(ch);
        }
        index += 1;
    }
    if rows.len() < limit && (!cell.is_empty() || !row.is_empty()) {
        row.push(cell);
        rows.push(row);
    }
    rows
}

/// A line without its heading's hashes and space.
fn strip_heading(line: &str) -> &str {
    let hashes = line.chars().take_while(|ch| *ch == '#').count();
    if (1..=6).contains(&hashes) {
        if let Some(rest) = line[hashes..].strip_prefix(' ') {
            return rest;
        }
    }
    line
}

/// A line without its list's marker and space.
fn strip_list(line: &str) -> &str {
    let trimmed = line.trim_start();
    let marker = match trimmed.chars().next() {
        Some('-') | Some('*') | Some('+') | Some('>') => 1,
        Some(first) if first.is_ascii_digit() => {
            let digits = trimmed.chars().take_while(|ch| ch.is_ascii_digit()).count();
            match trimmed[digits..].chars().next() {
                Some('.') | Some(')') => digits + 1,
                _ => return line,
            }
        }
        _ => return line,
    };
    match trimmed[marker..].strip_prefix(' ') {
        Some(rest) => rest,
        None => line,
    }
}

/// The first lines of a document, without Markdown marks or code.
pub fn document_preview(markdown: &str, lines: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut fenced = false;
    for raw in markdown.split('\n') {
        if raw.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let line = strip_list(strip_heading(raw));
        let line: String = line.chars().filter(|ch| !matches!(ch, '*' | '_' | '`')).collect();
        let line = line.trim();
        if !line.is_empty() {
            out.push(line.to_owned());
        }
        if out.len() == lines {
            break;
        }
    }
    out
}

fn ref_json(reference: &ArtifactRef) -> Value {
    json!({ "id": reference.id, "kind": reference.kind, "version": reference.version, "deleted": reference.deleted })
}

fn line_json(line: &PatchLine) -> Value {
    json!({ "kind": line.kind, "text": line.text, "old": line.old, "new": line.new })
}

fn side_json(row: &SideRow) -> Value {
    let cell = |cell: &Option<SideCell>| {
        cell.as_ref().map(|cell| json!({ "n": cell.n, "text": cell.text, "kind": cell.kind }))
    };
    json!({ "hunk": row.hunk, "left": cell(&row.left), "right": cell(&row.right) })
}

/// The state the card reads.
pub fn view() -> Value {
    let refs = vec![
        ArtifactRef { id: "f1".to_owned(), kind: "document".to_owned(), version: Some(1), deleted: false },
        ArtifactRef { id: "f1".to_owned(), kind: "document".to_owned(), version: Some(3), deleted: false },
        ArtifactRef { id: "f2".to_owned(), kind: "spreadsheet".to_owned(), version: None, deleted: false },
        ArtifactRef { id: "f3".to_owned(), kind: "table".to_owned(), version: None, deleted: false },
        ArtifactRef { id: "f4".to_owned(), kind: "canvas".to_owned(), version: None, deleted: false },
    ];
    let newest = artifact_refs(&refs);
    let patch = "@@ -1,2 +1,2 @@\n same\n-old\n+new\n";
    let lines = parse_patch(patch);
    let (added, removed) = patch_counts(patch);
    let side = side_by_side(&lines);
    let columns = vec!["Nome".to_owned(), "Total".to_owned()];
    let rows = vec![
        vec!["Ana".to_owned(), "1.234,5".to_owned()],
        vec!["Bia".to_owned(), "31".to_owned()],
        vec!["Caio".to_owned(), "2,6".to_owned()],
    ];
    let document = Content {
        kind: "document".to_owned(),
        markdown: Some("## Plano\n\n- **Enviar** o relatório\n\n```\ncode\n```\nDepois revisar".to_owned()),
        ..Content::default()
    };
    let file = Content { kind: "file".to_owned(), name: Some("vendas-novembro.csv".to_owned()), ..Content::default() };
    let table = Content { kind: "table".to_owned(), ..Content::default() };
    let preview = document_preview(document.markdown.as_deref().unwrap_or(""), 3);
    let delimited = parse_delimited("Nome,Total\n\"Silva, Ana\",31\nBia,2", ',', 10);
    json!({
        "headline": format!("{} kinds · {} files", ARTIFACT_KINDS.len(), newest.len()),
        "tone": "accent",
        "icon": "doc.on.doc",
        "kinds": ARTIFACT_KINDS,
        "cards": CARD_KINDS,
        "icons": KIND_ICONS.iter().map(|(kind, icon)| json!({ "kind": kind, "icon": icon })).collect::<Vec<_>>(),
        "shown": { "files": MESSAGE_FILES_SHOWN, "videos": MESSAGE_VIDEOS_SHOWN },
        "text": {
            "document": artifact_text(&document),
            "file": artifact_text(&file),
            "table": artifact_text(&table),
        },
        "shownFiles": {
            "five": files_shown(5, MESSAGE_FILES_SHOWN),
            "six": files_shown(6, MESSAGE_FILES_SHOWN),
            "seven": files_shown(7, MESSAGE_FILES_SHOWN),
        },
        "refs": newest.iter().map(ref_json).collect::<Vec<_>>(),
        "patch": {
            "counts": { "added": added, "removed": removed },
            "lines": lines.iter().map(line_json).collect::<Vec<_>>(),
            "side": side.iter().map(side_json).collect::<Vec<_>>(),
        },
        "csv": to_csv(&columns, &rows),
        "sorted": sort_rows(&rows, 1, false).iter().map(|row| row[0].clone()).collect::<Vec<_>>(),
        "descending": sort_rows(&rows, 1, true).iter().map(|row| row[0].clone()).collect::<Vec<_>>(),
        "names": {
            "document": download_name("Relatório de novembro", &document, "csv"),
            "table": download_name("Vendas 2026", &table, "csv"),
            "file": download_name("vendas", &file, "csv"),
            "empty": download_name("🙂", &table, "csv"),
        },
        "start": document_start("Primeira linha\nSegunda linha\nTerceira", 20),
        "preview": preview,
        "delimited": delimited,
        "line": format!("{} · {}", lines.len(), side.len()),
        "summary": [
            { "key": "kinds", "value": ARTIFACT_KINDS.len().to_string() },
            { "key": "added", "value": added.to_string() },
            { "key": "rows", "value": rows.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patch_line(kind: &str, text: &str, old: Option<i64>, new: Option<i64>) -> PatchLine {
        PatchLine { kind: kind.to_owned(), text: text.to_owned(), old, new }
    }

    #[test]
    fn the_kinds() {
        assert!(is_artifact_kind("document"));
        assert!(is_artifact_kind("canvas"));
        assert!(!is_artifact_kind("block"));
        assert!(!is_artifact_kind("nope"));
        assert!(is_card_kind("poll"));
        assert!(is_card_kind("choices"));
        assert!(!is_card_kind("table"));
        assert_eq!(kind_icon("diff"), Some("code"));
        assert_eq!(kind_icon("spreadsheet"), Some("spreadsheet"));
        assert_eq!(kind_icon("nope"), None);
        // the whole text a viewer copies
        let document = Content { kind: "document".to_owned(), markdown: Some("# Hi".to_owned()), ..Content::default() };
        assert_eq!(artifact_text(&document).as_deref(), Some("# Hi"));
        let html = Content { kind: "html".to_owned(), html: Some("<p>".to_owned()), ..Content::default() };
        assert_eq!(artifact_text(&html).as_deref(), Some("<p>"));
        let diagram = Content { kind: "diagram".to_owned(), mermaid: Some("graph".to_owned()), ..Content::default() };
        assert_eq!(artifact_text(&diagram).as_deref(), Some("graph"));
        let file = Content { kind: "file".to_owned(), text: Some("a,b".to_owned()), ..Content::default() };
        assert_eq!(artifact_text(&file).as_deref(), Some("a,b"));
        let table = Content { kind: "table".to_owned(), text: Some("a".to_owned()), ..Content::default() };
        assert_eq!(artifact_text(&table), None);
        // how many files show
        assert_eq!(files_shown(5, 5), 5);
        assert_eq!(files_shown(6, 5), 6);
        assert_eq!(files_shown(7, 5), 5);
        assert_eq!(files_shown(3, 2), 3);
        assert_eq!(files_shown(4, 2), 2);
    }

    #[test]
    fn the_refs() {
        let references = vec![
            ArtifactRef { id: "f1".to_owned(), kind: "document".to_owned(), version: Some(1), deleted: false },
            ArtifactRef { id: "f1".to_owned(), kind: "document".to_owned(), version: Some(3), deleted: false },
            ArtifactRef { id: "f2".to_owned(), kind: "spreadsheet".to_owned(), version: None, deleted: false },
            ArtifactRef { id: "f3".to_owned(), kind: "table".to_owned(), version: None, deleted: false },
            ArtifactRef { id: "f4".to_owned(), kind: "html".to_owned(), version: None, deleted: true },
        ];
        let out = artifact_refs(&references);
        assert_eq!(out.iter().map(|reference| reference.id.as_str()).collect::<Vec<_>>(), ["f1", "f2", "f4"]);
        assert_eq!(out[0].version, Some(3));
        // an older one doesn't win
        let older = artifact_refs(&[
            ArtifactRef { id: "f1".to_owned(), kind: "document".to_owned(), version: Some(4), deleted: false },
            ArtifactRef { id: "f1".to_owned(), kind: "document".to_owned(), version: Some(2), deleted: false },
        ]);
        assert_eq!(older[0].version, Some(4));
    }

    #[test]
    fn the_patch() {
        let patch = "@@ -1,2 +1,2 @@\n same\n-old\n+new\n";
        let lines = parse_patch(patch);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0].kind, "hunk");
        assert_eq!(lines[0].old, None);
        assert_eq!(lines[1].kind, "same");
        assert_eq!(lines[1].text, "same");
        assert_eq!(lines[1].old, Some(1));
        assert_eq!(lines[1].new, Some(1));
        assert_eq!(lines[2].kind, "del");
        assert_eq!(lines[2].old, Some(2));
        assert_eq!(lines[3].kind, "add");
        assert_eq!(lines[3].new, Some(2));
        // the file headers and the no-newline note are skipped; counts
        let full =
            "diff --git a/x b/x\nindex 1..2\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+b\n\\ No newline at end of file\n";
        assert_eq!(patch_counts(full), (1, 1));
        assert_eq!(parse_patch(full).iter().map(|line| line.kind.as_str()).collect::<Vec<_>>(), ["hunk", "del", "add"]);
        assert_eq!(patch_counts(""), (0, 0));
        // side by side pairs a change block
        let side = side_by_side(&lines);
        assert_eq!(side.len(), 3);
        assert_eq!(side[0].hunk.as_deref(), Some("@@ -1,2 +1,2 @@"));
        assert_eq!(side[1].left.as_ref().map(|cell| cell.kind.as_str()), Some("same"));
        assert_eq!(side[2].left.as_ref().map(|cell| cell.text.as_str()), Some("old"));
        assert_eq!(side[2].right.as_ref().map(|cell| cell.n), Some(2));
    }

    #[test]
    fn the_tables() {
        let columns = vec!["Nome".to_owned(), "Total".to_owned()];
        let rows = vec![
            vec!["Ana".to_owned(), "1.234,5".to_owned()],
            vec!["Bia".to_owned(), "31".to_owned()],
            vec!["Caio".to_owned(), "2,6".to_owned()],
        ];
        let csv = to_csv(&columns, &rows);
        assert_eq!(csv.lines().count(), 4);
        assert!(csv.starts_with("Nome,Total"));
        // a cell quoted where it needs it
        let quoted = to_csv(&["A".to_owned()], &[vec!["a,b".to_owned()], vec!["say \"hi\"".to_owned()]]);
        assert!(quoted.contains("\"a,b\""));
        assert!(quoted.contains("\"say \"\"hi\"\"\""));
        // numbers by value, then text
        assert_eq!(
            sort_rows(&rows, 1, false).iter().map(|row| row[0].as_str()).collect::<Vec<_>>(),
            ["Caio", "Bia", "Ana"]
        );
        assert_eq!(
            sort_rows(&rows, 1, true).iter().map(|row| row[0].as_str()).collect::<Vec<_>>(),
            ["Ana", "Bia", "Caio"]
        );
        let words = vec![vec!["b".to_owned()], vec!["A".to_owned()], vec!["c".to_owned()]];
        assert_eq!(sort_rows(&words, 0, false).iter().map(|row| row[0].as_str()).collect::<Vec<_>>(), ["A", "b", "c"]);
        assert_eq!(number_of("1.234,5"), Some(1234.5));
        assert_eq!(number_of("12%"), Some(12.0));
        assert_eq!(number_of("abc"), None);
        // the first rows, quotes understood
        let delimited = parse_delimited("Nome,Total\n\"Silva, Ana\",31\nBia,2", ',', 10);
        assert_eq!(delimited.len(), 3);
        assert_eq!(delimited[1], ["Silva, Ana", "31"]);
        assert_eq!(parse_delimited("a,b\nc,d\ne,f", ',', 2).len(), 2);
        // a CRLF ends a row once
        assert_eq!(parse_delimited("a,b\r\nc,d", ',', 10).len(), 2);
    }

    #[test]
    fn the_names_and_the_documents() {
        let table = Content { kind: "table".to_owned(), ..Content::default() };
        assert_eq!(download_name("Relatório de novembro", &table, "csv"), "relatorio-de-novembro.csv");
        assert_eq!(download_name("Vendas 2026!", &table, "csv"), "vendas-2026.csv");
        assert_eq!(download_name("🙂", &table, "csv"), "arquivo.csv");
        let file = Content { kind: "file".to_owned(), name: Some("vendas.csv".to_owned()), ..Content::default() };
        assert_eq!(download_name("x", &file, "csv"), "vendas.csv");
        let no_name = Content { kind: "file".to_owned(), ..Content::default() };
        assert_eq!(download_name("x", &no_name, "csv"), "x");
        let document = Content { kind: "document".to_owned(), ..Content::default() };
        assert_eq!(download_name("Plano", &document, "csv"), "plano.docx");
        let spreadsheet = Content { kind: "spreadsheet".to_owned(), ..Content::default() };
        assert_eq!(download_name("Custos", &spreadsheet, "csv"), "custos.xlsx");
        // a document's start, cut at a line
        assert_eq!(document_start("Curto", 20), "Curto");
        assert_eq!(document_start("Primeira linha\nSegunda linha\nTerceira", 20), "Primeira linha");
        assert_eq!(document_start("abcdefghij\nklm", 5), "abcde");
        // its first lines, without marks or code
        let markdown = "## Plano\n\n- **Enviar** [o relatório](https://x)\n\n```\ncode\n```\n1. Depois revisar\n";
        assert_eq!(document_preview(markdown, 3), ["Plano", "Enviar [o relatório](https://x)", "Depois revisar"]);
        assert_eq!(document_preview(markdown, 1), ["Plano"]);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["kinds"].as_array().unwrap().len(), 9);
        assert_eq!(state["icons"].as_array().unwrap().len(), 12);
        assert_eq!(state["shown"]["files"], 5);
        assert_eq!(state["text"]["document"], "## Plano\n\n- **Enviar** o relatório\n\n```\ncode\n```\nDepois revisar");
        assert_eq!(state["text"]["table"], null);
        assert_eq!(state["shownFiles"]["six"], 6);
        assert_eq!(state["shownFiles"]["seven"], 5);
        assert_eq!(state["refs"].as_array().unwrap().len(), 3);
        assert_eq!(state["refs"][0]["version"], 3);
        assert_eq!(state["patch"]["counts"]["added"], 1);
        assert_eq!(state["patch"]["lines"].as_array().unwrap().len(), 4);
        assert_eq!(state["patch"]["side"][2]["left"]["text"], "old");
        assert_eq!(state["csv"].as_str().unwrap().lines().count(), 4);
        assert_eq!(state["sorted"], json!(["Caio", "Bia", "Ana"]));
        assert_eq!(state["descending"], json!(["Ana", "Bia", "Caio"]));
        assert_eq!(state["names"]["document"], "relatorio-de-novembro.docx");
        assert_eq!(state["names"]["file"], "vendas-novembro.csv");
        assert_eq!(state["start"], "Primeira linha");
        assert_eq!(state["preview"], json!(["Plano", "Enviar [o relatório](https://x)", "Depois revisar"]));
        assert_eq!(state["delimited"][1][0], "Silva, Ana");
        assert_eq!(state["summary"][1]["key"], "added");
    }
}
