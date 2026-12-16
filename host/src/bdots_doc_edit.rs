#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/live-files/document/text.ts` and `logic.ts` (Apache 2.0): a live
//! document's words edited character by character — the smallest change between two texts and where a caret lands after
//! someone else's, a slice of runs with their marks, and the marks words take — plus a block's style (paragraph,
//! headings, quote, code), its list toggled, the numbers of a numbered list and what "Ask Atlas" quotes.
//!
//! A mark that may overlap itself is stored as `name--<hash>`; its name is the part before. A link goes on only inside
//! it. A quote of many parts is edited on a computer. Only `botInsights` uses this.
//!
//! `bdots_doc_blocks` reads markdown blocks; this edits live document blocks.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// A block's style, as the format bar's first button names it.
pub const BLOCK_STYLES: &[&str] = &["paragraph", "h1", "h2", "h3", "quote", "code"];

/// The most words a quote carries to the conversation.
pub const QUOTE_MAX: usize = 200;

/// The most its label shows.
pub const LABEL_MAX: usize = 60;

/// A stored mark's value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkValue {
    /// A mark that is simply on (`bold`, `italic`, `code`…).
    On,
    Link(String),
    Color(String),
}

/// Marks as the document stores them, by attribute name.
pub type Marks = BTreeMap<String, MarkValue>;

/// A run of words with its marks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
    pub color: Option<String>,
    pub link: Option<String>,
}

impl Run {
    fn plain(text: &str) -> Run {
        Run { text: text.to_owned(), ..Run::default() }
    }
}

/// One change of a field's text: `remove` characters at `at`, then `insert` there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextDiff {
    pub at: usize,
    pub remove: usize,
    pub insert: String,
}

/// A live document's block, as the phone edits it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocBlock {
    Paragraph {
        id: Option<String>,
        list: Option<String>,
        level: Option<u32>,
        runs: Vec<Run>,
    },
    Heading {
        id: Option<String>,
        level: u32,
        runs: Vec<Run>,
    },
    Blockquote {
        id: Option<String>,
        blocks: Vec<DocBlock>,
    },
    Code {
        id: Option<String>,
        text: String,
    },
    /// A picture, a table or a line: edited on a computer.
    Other {
        id: Option<String>,
        kind: String,
    },
}

impl DocBlock {
    fn id(&self) -> Option<&str> {
        match self {
            DocBlock::Paragraph { id, .. }
            | DocBlock::Heading { id, .. }
            | DocBlock::Blockquote { id, .. }
            | DocBlock::Code { id, .. }
            | DocBlock::Other { id, .. } => id.as_deref(),
        }
    }
}

/// What "Ask Atlas" quotes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskSelection {
    pub label: String,
    pub block: String,
    pub text: Option<String>,
}

/// A mark's name, without the hash y-prosemirror gives one that may overlap itself.
pub fn mark_name(attribute: &str) -> String {
    if let Some((base, tail)) = attribute.rsplit_once("--") {
        if tail.len() == 8 && tail.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '=')) {
            return base.to_owned();
        }
    }
    attribute.to_owned()
}

/// A stored insert's attributes as a run's marks.
pub fn run_of(text: &str, marks: &Marks) -> Run {
    let mut run = Run::plain(text);
    for (attribute, value) in marks {
        match mark_name(attribute).as_str() {
            "bold" => run.bold = true,
            "italic" => run.italic = true,
            "underline" => run.underline = true,
            "strike" => run.strike = true,
            "code" => run.code = true,
            "link" => {
                if let MarkValue::Link(href) = value {
                    run.link = Some(href.clone());
                }
            }
            "color" => {
                if let MarkValue::Color(color) = value {
                    run.color = Some(color.clone());
                }
            }
            _ => {}
        }
    }
    run
}

/// The runs between two places of the text, their marks kept.
pub fn runs_slice(runs: &[Run], start: usize, end: usize) -> Vec<Run> {
    let mut out = Vec::new();
    let mut at = 0;
    for run in runs {
        let length = run.text.chars().count();
        let low = start.max(at);
        let high = end.min(at + length);
        if high > low {
            let mut part = run.clone();
            part.text = run.text.chars().skip(low - at).take(high - low).collect();
            out.push(part);
        }
        at += length;
    }
    out
}

/// The runs' words laid end to end.
pub fn runs_text(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

/// The smallest change from one text to the next (what they share at both ends stays); none when they are equal.
pub fn text_diff(before: &str, after: &str) -> Option<TextDiff> {
    if before == after {
        return None;
    }
    let old: Vec<char> = before.chars().collect();
    let new: Vec<char> = after.chars().collect();
    let shortest = old.len().min(new.len());
    let mut prefix = 0;
    while prefix < shortest && old[prefix] == new[prefix] {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < shortest - prefix && old[old.len() - 1 - suffix] == new[new.len() - 1 - suffix] {
        suffix += 1;
    }
    Some(TextDiff {
        at: prefix,
        remove: old.len() - prefix - suffix,
        insert: new[prefix..new.len() - suffix].iter().collect(),
    })
}

/// Where a place of the text is after a change made elsewhere (a caret under someone else's typing).
pub fn map_caret(pos: usize, diff: &TextDiff) -> usize {
    if pos <= diff.at {
        return pos;
    }
    if pos >= diff.at + diff.remove {
        return pos - diff.remove + diff.insert.chars().count();
    }
    diff.at + diff.insert.chars().count()
}

/// A run's marks as the document stores them.
pub fn run_marks(run: &Run) -> Marks {
    let mut marks = Marks::new();
    if run.bold {
        marks.insert("bold".to_owned(), MarkValue::On);
    }
    if run.italic {
        marks.insert("italic".to_owned(), MarkValue::On);
    }
    if run.underline {
        marks.insert("underline".to_owned(), MarkValue::On);
    }
    if run.strike {
        marks.insert("strike".to_owned(), MarkValue::On);
    }
    if run.code {
        marks.insert("code".to_owned(), MarkValue::On);
    }
    if let Some(color) = &run.color {
        marks.insert("color".to_owned(), MarkValue::Color(color.clone()));
    }
    if let Some(link) = &run.link {
        marks.insert("link".to_owned(), MarkValue::Link(link.clone()));
    }
    marks
}

/// Whether marks carry `mark` (the format bar lights its button).
pub fn has_mark(marks: &Marks, mark: &str) -> bool {
    marks.keys().any(|attribute| mark_name(attribute) == mark)
}

/// Marks with `mark` turned on or off (the format bar with nothing chosen: what the next words take).
pub fn with_mark(marks: &Marks, mark: &str, on: bool) -> Marks {
    let mut out: Marks = marks
        .iter()
        .filter(|(attribute, _)| mark_name(attribute) != mark)
        .map(|(attribute, value)| (attribute.clone(), value.clone()))
        .collect();
    if on {
        out.insert(mark.to_owned(), MarkValue::On);
    }
    out
}

/// Whether the phone edits this block's words.
pub fn editable(block: &DocBlock) -> bool {
    match block {
        DocBlock::Paragraph { .. } | DocBlock::Heading { .. } | DocBlock::Code { .. } => true,
        DocBlock::Blockquote { blocks, .. } => {
            blocks.len() == 1 && matches!(blocks.first(), Some(DocBlock::Paragraph { .. }))
        }
        DocBlock::Other { .. } => false,
    }
}

/// The block's style now; a picture, a table or a line has none.
pub fn block_style(block: &DocBlock) -> Option<&'static str> {
    match block {
        DocBlock::Paragraph { .. } => Some("paragraph"),
        DocBlock::Heading { level, .. } => Some(if *level == 1 {
            "h1"
        } else if *level == 2 {
            "h2"
        } else {
            "h3"
        }),
        DocBlock::Blockquote { .. } => Some("quote"),
        DocBlock::Code { .. } => Some("code"),
        DocBlock::Other { .. } => None,
    }
}

/// The block's words as runs, whatever its style (a code block's lines as plain words).
fn runs_of(block: &DocBlock) -> Vec<Run> {
    match block {
        DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => runs.clone(),
        DocBlock::Code { text, .. } => {
            if text.is_empty() {
                Vec::new()
            } else {
                vec![Run::plain(text)]
            }
        }
        DocBlock::Blockquote { blocks, .. } => match blocks.as_slice() {
            [DocBlock::Paragraph { runs, .. }] => runs.clone(),
            _ => vec![Run::plain(&block_text(block))],
        },
        DocBlock::Other { .. } => vec![Run::plain(&block_text(block))],
    }
}

/// The block's words laid end to end.
fn block_text(block: &DocBlock) -> String {
    match block {
        DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => runs_text(runs),
        DocBlock::Code { text, .. } => text.clone(),
        DocBlock::Blockquote { blocks, .. } => match blocks.as_slice() {
            [DocBlock::Paragraph { runs, .. }] => runs_text(runs),
            _ => String::new(),
        },
        DocBlock::Other { .. } => String::new(),
    }
}

/// The block in another style, its words and its id kept (code keeps the words alone).
pub fn restyled(block: &DocBlock, style: &str) -> DocBlock {
    let id = block.id().map(str::to_owned);
    let runs = runs_of(block);
    match style {
        "paragraph" => DocBlock::Paragraph { id, list: None, level: None, runs },
        "h1" | "h2" | "h3" => DocBlock::Heading {
            id,
            level: if style == "h1" {
                1
            } else if style == "h2" {
                2
            } else {
                3
            },
            runs,
        },
        "quote" => {
            DocBlock::Blockquote { id, blocks: vec![DocBlock::Paragraph { id: None, list: None, level: None, runs }] }
        }
        _ => DocBlock::Code { id, text: runs_text(&runs) },
    }
}

/// A list item of `list` (the same again: a paragraph again); any other style becomes a paragraph first.
pub fn toggled_list(block: &DocBlock, list: &str) -> DocBlock {
    let paragraph = match block {
        DocBlock::Paragraph { id, list: existing, level, runs } => {
            if existing.as_deref() == Some(list) {
                return DocBlock::Paragraph { id: id.clone(), list: None, level: None, runs: runs.clone() };
            }
            return DocBlock::Paragraph {
                id: id.clone(),
                list: Some(list.to_owned()),
                level: *level,
                runs: runs.clone(),
            };
        }
        _ => restyled(block, "paragraph"),
    };
    match paragraph {
        DocBlock::Paragraph { id, level, runs, .. } => {
            DocBlock::Paragraph { id, list: Some(list.to_owned()), level, runs }
        }
        other => other,
    }
}

/// The quote toggled: a quote becomes its paragraph again, anything else a quote.
pub fn toggled_quote(block: &DocBlock) -> DocBlock {
    if matches!(block, DocBlock::Blockquote { .. }) { restyled(block, "paragraph") } else { restyled(block, "quote") }
}

/// The number each item of a numbered list shows: counted along consecutive items of its level.
pub fn list_numbers(blocks: &[DocBlock]) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    let mut counts: Vec<u32> = Vec::new();
    for block in blocks {
        let DocBlock::Paragraph { id, list: Some(list), level, .. } = block else {
            counts.clear();
            continue;
        };
        let level = level.unwrap_or(0).min(4) as usize;
        counts.resize(level + 1, 0);
        if list.as_str() == "ordered" {
            counts[level] += 1;
            if let Some(id) = id {
                out.insert(id.clone(), counts[level]);
            }
        } else {
            counts[level] = 0;
        }
    }
    out
}

/// The first `max` characters of a text.
fn first_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// What "Ask Atlas" sends about a block: its id, the words chosen (or the block's) as the quote, and a short label.
pub fn ask_selection(block: &DocBlock, chosen: Option<&str>) -> Option<AskSelection> {
    let id = block.id()?.to_owned();
    let source =
        chosen.map(str::trim).filter(|chosen| !chosen.is_empty()).map_or_else(|| block_text(block), str::to_owned);
    let words: String = source.split_whitespace().collect::<Vec<_>>().join(" ");
    let label = if words.is_empty() {
        let fallback = first_chars(&block_text(block), LABEL_MAX);
        if fallback.is_empty() { "…".to_owned() } else { fallback }
    } else if words.chars().count() > LABEL_MAX {
        format!("“{}…”", first_chars(&words, LABEL_MAX - 1).trim_end())
    } else {
        format!("“{words}”")
    };
    Some(AskSelection {
        label,
        block: id,
        text: if words.is_empty() { None } else { Some(first_chars(&words, QUOTE_MAX)) },
    })
}

/// A block for the card.
fn block_json(block: &DocBlock) -> Value {
    let text = block_text(block);
    json!({
        "id": block.id(),
        "style": block_style(block),
        "editable": editable(block),
        "text": text,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let bold = Run { bold: true, ..Run::plain("Uno") };
    let plain = Run::plain(" dos");
    let runs = vec![bold, plain];
    let diff = text_diff("Hola mundo", "Hola mundo!");
    let changed = text_diff("Hola mundo", "Hola gran mundo");
    let blocks = vec![
        DocBlock::Paragraph {
            id: Some("b1".to_owned()),
            list: Some("ordered".to_owned()),
            level: Some(0),
            runs: vec![Run::plain("Uno")],
        },
        DocBlock::Paragraph {
            id: Some("b2".to_owned()),
            list: Some("ordered".to_owned()),
            level: Some(0),
            runs: vec![Run::plain("Dos")],
        },
        DocBlock::Paragraph {
            id: Some("b3".to_owned()),
            list: Some("ordered".to_owned()),
            level: Some(1),
            runs: vec![Run::plain("Sub")],
        },
        DocBlock::Paragraph { id: Some("b4".to_owned()), list: None, level: None, runs: vec![Run::plain("Texto")] },
    ];
    let picture = DocBlock::Other { id: Some("b5".to_owned()), kind: "image".to_owned() };
    let quote = DocBlock::Blockquote {
        id: Some("b6".to_owned()),
        blocks: vec![DocBlock::Paragraph { id: None, list: None, level: None, runs: vec![Run::plain("Cita")] }],
    };
    let numbers = list_numbers(&blocks);
    let marks = run_marks(&runs[0]);
    let added = with_mark(&marks, "italic", true);
    let removed = with_mark(&added, "bold", false);
    let selection = ask_selection(&blocks[3], Some("  Hola   gran   mundo "));
    json!({
        "headline": format!("{} styles · {} marks", BLOCK_STYLES.len(), marks.len()),
        "tone": "accent",
        "icon": "doc.text",
        "styles": BLOCK_STYLES,
        "runs": {
            "text": runs_text(&runs),
            "slice": runs_text(&runs_slice(&runs, 1, 6)),
            "bold": runs[0].bold,
            "marks": marks.iter().map(|(attribute, value)| json!({ "name": attribute, "kind": mark_kind(value) })).collect::<Vec<_>>(),
            "hasBold": has_mark(&marks, "bold"),
            "hasItalic": has_mark(&marks, "italic"),
            "added": added.iter().map(|(attribute, value)| json!({ "name": attribute, "kind": mark_kind(value) })).collect::<Vec<_>>(),
            "removed": removed.keys().cloned().collect::<Vec<_>>(),
            "hashed": mark_name("bold--abc123+/"),
        },
        "diff": {
            "append": diff.as_ref().map(|diff| json!({ "at": diff.at, "remove": diff.remove, "insert": diff.insert })),
            "middle": changed.as_ref().map(|diff| json!({ "at": diff.at, "remove": diff.remove, "insert": diff.insert })),
            "same": text_diff("igual", "igual").map(|diff| diff.at),
            "caretBefore": changed.as_ref().map(|diff| map_caret(2, diff)),
            "caretInside": changed.as_ref().map(|diff| map_caret(6, diff)),
            "caretAfter": changed.as_ref().map(|diff| map_caret(11, diff)),
        },
        "blocks": {
            "list": blocks.iter().map(block_json).collect::<Vec<_>>(),
            "picture": block_json(&picture),
            "quote": block_json(&quote),
            "heading": block_json(&restyled(&blocks[3], "h2")),
            "code": block_json(&restyled(&blocks[3], "code")),
            "bullet": block_json(&toggled_list(&blocks[3], "bullet")),
            "unquote": block_json(&toggled_quote(&quote)),
            "numbers": numbers.iter().map(|(id, number)| json!({ "id": id, "number": number })).collect::<Vec<_>>(),
        },
        "ask": {
            "selection": selection.as_ref().map(|selection| json!({
                "label": selection.label,
                "block": selection.block,
                "text": selection.text,
            })),
            "whole": ask_selection(&blocks[3], None).map(|selection| selection.text),
            "nobody": ask_selection(&picture, None).map(|selection| selection.text),
        },
        "line": format!("{} · {}", runs_text(&runs), blocks.len()),
        "summary": [
            { "key": "styles", "value": BLOCK_STYLES.len().to_string() },
            { "key": "blocks", "value": blocks.len().to_string() },
            { "key": "numbers", "value": numbers.len().to_string() },
        ],
    })
}

/// A mark's kind for the card.
fn mark_kind(value: &MarkValue) -> &'static str {
    match value {
        MarkValue::On => "on",
        MarkValue::Link(_) => "link",
        MarkValue::Color(_) => "color",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str, bold: bool, link: Option<&str>) -> Run {
        Run { bold, link: link.map(str::to_owned), ..Run::plain(text) }
    }

    fn paragraph(id: &str, list: Option<&str>, level: u32, text: &str) -> DocBlock {
        DocBlock::Paragraph {
            id: Some(id.to_owned()),
            list: list.map(str::to_owned),
            level: Some(level),
            runs: vec![Run::plain(text)],
        }
    }

    #[test]
    fn the_marks() {
        let marks = run_marks(&run("hola", true, Some("https://x")));
        assert!(has_mark(&marks, "bold"));
        assert!(has_mark(&marks, "link"));
        assert!(!has_mark(&marks, "italic"));
        let added = with_mark(&marks, "italic", true);
        assert!(has_mark(&added, "italic") && has_mark(&added, "bold"));
        let removed = with_mark(&added, "bold", false);
        assert!(!has_mark(&removed, "bold") && has_mark(&removed, "italic"));
        // a stored insert's attributes, and the hash a mark may carry
        let mut stored = Marks::new();
        stored.insert("bold--abc123+/".to_owned(), MarkValue::On);
        stored.insert("link".to_owned(), MarkValue::Link("https://x".to_owned()));
        stored.insert("color".to_owned(), MarkValue::Color("#ff0000".to_owned()));
        let from = run_of("hola", &stored);
        assert!(from.bold);
        assert_eq!(from.link.as_deref(), Some("https://x"));
        assert_eq!(from.color.as_deref(), Some("#ff0000"));
        assert_eq!(mark_name("bold--abc123+/"), "bold");
        assert_eq!(mark_name("bold"), "bold");
        assert_eq!(mark_name("odd--toolongtail"), "odd--toolongtail");
        // a slice keeps each run's marks
        let runs = vec![run("hola", true, None), run(" mundo", false, None)];
        let sliced = runs_slice(&runs, 1, 8);
        assert_eq!(runs_text(&sliced), "ola mun");
        assert!(sliced[0].bold);
        assert!(!sliced[1].bold);
        assert!(runs_slice(&runs, 10, 12).is_empty());
    }

    #[test]
    fn the_text_changes() {
        assert!(text_diff("igual", "igual").is_none());
        let append = text_diff("Hola mundo", "Hola mundo!").unwrap();
        assert_eq!(append, TextDiff { at: 10, remove: 0, insert: "!".to_owned() });
        let middle = text_diff("Hola mundo", "Hola gran mundo").unwrap();
        assert_eq!(middle, TextDiff { at: 5, remove: 0, insert: "gran ".to_owned() });
        let removed = text_diff("Hola gran mundo", "Hola mundo").unwrap();
        assert_eq!(removed, TextDiff { at: 5, remove: 5, insert: String::new() });
        // the caret under someone else's typing
        assert_eq!(map_caret(2, &middle), 2);
        assert_eq!(map_caret(11, &middle), 16);
        assert_eq!(map_caret(6, &middle), 11);
        // a replaced middle lands after the new words
        let replaced = TextDiff { at: 3, remove: 2, insert: "xyz".to_owned() };
        assert_eq!(map_caret(3, &replaced), 3);
        assert_eq!(map_caret(4, &replaced), 6);
        assert_eq!(map_caret(5, &replaced), 6);
    }

    #[test]
    fn the_styles() {
        assert_eq!(BLOCK_STYLES.len(), 6);
        let p = paragraph("b1", None, 0, "Texto");
        assert!(editable(&p));
        assert_eq!(block_style(&p), Some("paragraph"));
        assert_eq!(block_style(&restyled(&p, "h1")), Some("h1"));
        assert_eq!(block_style(&restyled(&p, "h2")), Some("h2"));
        assert_eq!(block_style(&restyled(&p, "h3")), Some("h3"));
        assert_eq!(block_style(&restyled(&p, "quote")), Some("quote"));
        assert_eq!(block_style(&restyled(&p, "code")), Some("code"));
        // the words and the id stay
        let heading = restyled(&p, "h2");
        assert_eq!(heading.id(), Some("b1"));
        assert_eq!(runs_text(&runs_of(&heading)), "Texto");
        let code = restyled(&p, "code");
        assert!(matches!(&code, DocBlock::Code { text, .. } if text == "Texto"));
        // a picture has no style and is edited on a computer
        let picture = DocBlock::Other { id: Some("b9".to_owned()), kind: "image".to_owned() };
        assert_eq!(block_style(&picture), None);
        assert!(!editable(&picture));
        // a quote of one part is edited here; of many, not
        let quote = toggled_quote(&p);
        assert_eq!(block_style(&quote), Some("quote"));
        assert!(editable(&quote));
        let many = DocBlock::Blockquote { id: None, blocks: vec![p.clone(), p.clone()] };
        assert!(!editable(&many));
        assert_eq!(block_style(&toggled_quote(&quote)), Some("paragraph"));
    }

    #[test]
    fn the_lists() {
        let blocks = vec![
            paragraph("b1", Some("ordered"), 0, "Uno"),
            paragraph("b2", Some("ordered"), 0, "Dos"),
            paragraph("b3", Some("ordered"), 1, "Sub"),
            paragraph("b4", Some("bullet"), 1, "Punto"),
            paragraph("b5", None, 0, "Texto"),
            paragraph("b6", Some("ordered"), 0, "Tres"),
        ];
        let numbers = list_numbers(&blocks);
        assert_eq!(numbers["b1"], 1);
        assert_eq!(numbers["b2"], 2);
        assert_eq!(numbers["b3"], 1);
        assert_eq!(numbers["b6"], 1);
        assert!(!numbers.contains_key("b4"));
        assert!(!numbers.contains_key("b5"));
        // the same list again: a paragraph; another list: that one
        let ordered = paragraph("b1", Some("ordered"), 0, "Uno");
        assert!(matches!(toggled_list(&ordered, "ordered"), DocBlock::Paragraph { list: None, .. }));
        assert!(
            matches!(toggled_list(&ordered, "bullet"), DocBlock::Paragraph { list: Some(list), .. } if list == "bullet")
        );
        // any other style becomes a paragraph first
        let heading = DocBlock::Heading { id: Some("b7".to_owned()), level: 2, runs: vec![Run::plain("T")] };
        assert!(
            matches!(toggled_list(&heading, "bullet"), DocBlock::Paragraph { list: Some(list), .. } if list == "bullet")
        );
    }

    #[test]
    fn the_quote() {
        let block = paragraph("b1", None, 0, "Hola mundo");
        let chosen = ask_selection(&block, Some("  Hola   gran   mundo ")).unwrap();
        assert_eq!(chosen.block, "b1");
        assert_eq!(chosen.label, "“Hola gran mundo”");
        assert_eq!(chosen.text.as_deref(), Some("Hola gran mundo"));
        // with nothing chosen: the block's own words
        let whole = ask_selection(&block, None).unwrap();
        assert_eq!(whole.text.as_deref(), Some("Hola mundo"));
        assert_eq!(whole.label, "“Hola mundo”");
        // no id: nothing to ask about
        let anonymous = DocBlock::Paragraph { id: None, list: None, level: None, runs: vec![Run::plain("x")] };
        assert!(ask_selection(&anonymous, None).is_none());
        // a long quote is cut, its label too
        let long = paragraph("b2", None, 0, &"palabra ".repeat(40));
        let cut = ask_selection(&long, None).unwrap();
        assert_eq!(cut.text.unwrap().chars().count(), QUOTE_MAX);
        assert_eq!(cut.label.chars().count(), LABEL_MAX + 2);
        assert!(cut.label.starts_with('“') && cut.label.ends_with('”'));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["styles"].as_array().unwrap().len(), 6);
        assert_eq!(state["runs"]["text"], "Uno dos");
        assert_eq!(state["runs"]["slice"], "no do");
        assert_eq!(state["runs"]["bold"], true);
        assert_eq!(state["runs"]["hasItalic"], false);
        assert_eq!(state["runs"]["hashed"], "bold");
        assert_eq!(state["diff"]["append"]["at"], 10);
        assert_eq!(state["diff"]["middle"]["insert"], "gran ");
        assert_eq!(state["diff"]["same"], null);
        assert_eq!(state["diff"]["caretAfter"], 16);
        assert_eq!(state["blocks"]["picture"]["editable"], false);
        assert_eq!(state["blocks"]["unquote"]["style"], "paragraph");
        assert_eq!(state["blocks"]["numbers"][0]["number"], 1);
        assert_eq!(state["ask"]["selection"]["label"], "“Hola gran mundo”");
        assert_eq!(state["ask"]["nobody"], null);
        assert_eq!(state["summary"][0]["key"], "styles");
    }
}
