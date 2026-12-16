#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/table.ts` (Apache 2.0): how a Markdown table lays out in a conversation.
//!
//! Each column by what its cells hold, so a table fits the width it has before it scrolls: a column that only counts the
//! rows stays narrow; numbers, short words and links stay on one line; only a column of longer text wraps. A cell as its
//! column reads it (its words without marks, and whether it is nothing but a link); a number as people write one, with a
//! short unit; a count; the name a link shows (its site, without `https://`, `www.` or the path); how many rows a table
//! shows before "See all"; and the table as a spreadsheet takes it from the clipboard (cells by tabs, rows by line breaks).
//!
//! Reuses `bdots_markdown::plain_inline`, `bdots_auth_return::authority_of`, `bdots_auth_return::host_of`,
//! `bdots_auth_return::is_https` and `bdots_auth_return::is_http`. Only `botInsights` uses this.

use serde_json::{Value, json};

use crate::bdots_auth_return::{authority_of, host_of, is_http, is_https};
use crate::bdots_markdown::plain_inline;

/// The longest cell, in letters, of a column that never wraps.
pub const TABLE_SHORT: usize = 18;

/// Rows a table shows in a conversation.
pub const TABLE_PREVIEW_ROWS: i64 = 8;

/// How a column lays out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnKind {
    /// It only counts the rows.
    Index,
    Number,
    Link,
    #[default]
    Short,
    Text,
}

impl ColumnKind {
    /// The word the kind is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            ColumnKind::Index => "index",
            ColumnKind::Number => "number",
            ColumnKind::Link => "link",
            ColumnKind::Short => "short",
            ColumnKind::Text => "text",
        }
    }

    /// A kind read from its word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "index" => Some(ColumnKind::Index),
            "number" => Some(ColumnKind::Number),
            "link" => Some(ColumnKind::Link),
            "short" => Some(ColumnKind::Short),
            "text" => Some(ColumnKind::Text),
            _ => None,
        }
    }
}

/// A cell as its column's kind reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellRead {
    pub text: String,
    /// Nothing but a link.
    pub link: bool,
}

/// A table that shows its first rows only when the rest are more than a couple.
pub fn table_previewed(rows: i64) -> bool {
    rows > TABLE_PREVIEW_ROWS + 2
}

/// Whether a cell is one Markdown link and nothing else.
pub fn is_markdown_link(cell: &str) -> bool {
    let cell = cell.trim();
    let Some(rest) = cell.strip_prefix('[') else { return false };
    let Some((label, tail)) = rest.split_once("](") else { return false };
    if label.is_empty() || label.contains(']') {
        return false;
    }
    let Some(href) = tail.strip_suffix(')') else { return false };
    !href.is_empty() && !href.contains(')') && !href.chars().any(char::is_whitespace)
}

/// Whether a cell is one bare web address and nothing else.
pub fn is_address(cell: &str) -> bool {
    let cell = cell.trim();
    let cell = cell.strip_prefix('<').unwrap_or(cell);
    let cell = cell.strip_suffix('>').unwrap_or(cell);
    let web = cell.get(..8).is_some_and(|head| head.eq_ignore_ascii_case("https://"))
        || cell.get(..7).is_some_and(|head| head.eq_ignore_ascii_case("http://"));
    web && !cell.chars().any(char::is_whitespace)
}

/// Whether a cell is nothing but a link.
pub fn is_link_only(cell: &str) -> bool {
    is_markdown_link(cell) || is_address(cell)
}

/// A number as people write one, with a short unit: "429", "-17,2%", "R$ 1.200", "$3.5k", "300 m", "21 dias".
pub fn looks_like_number(text: &str) -> bool {
    let mut rest = text.trim();
    if let Some(after) = rest.strip_prefix(['~', '<', '>', '=', '%', '^', '+', '-']) {
        rest = after.trim_start();
    }
    for prefix in ["R$", "US$", "$", "€", "£"] {
        if let Some(after) = rest.strip_prefix(prefix) {
            rest = after.trim_start();
            break;
        }
    }
    if let Some(after) = rest.strip_prefix(['+', '-']) {
        rest = after.trim_start();
    }
    let mut chars = rest.chars().peekable();
    if !chars.next().is_some_and(|ch| ch.is_ascii_digit()) {
        return false;
    }
    while chars.peek().is_some_and(|ch| ch.is_ascii_digit() || *ch == '.' || *ch == ',' || ch.is_whitespace()) {
        chars.next();
    }
    let rest: Vec<char> = chars.collect();
    let start = rest.iter().position(|ch| !ch.is_whitespace()).unwrap_or(rest.len());
    let rest = rest.get(start..).unwrap_or_default();
    let rest = match rest.split_first() {
        Some(('%', tail)) => {
            tail.iter().position(|ch| !ch.is_whitespace()).map_or(&[][..], |at| tail.get(at..).unwrap_or_default())
        }
        _ => rest,
    };
    if rest.is_empty() {
        return true;
    }
    let mut letters = 0;
    while letters < rest.len() && letters < 6 && rest[letters].is_alphabetic() {
        letters += 1;
    }
    if letters == 0 {
        return false;
    }
    let end = usize::from(matches!(rest.get(letters), Some('º') | Some('ª') | Some('.')));
    letters + end == rest.len()
}

/// A count a table's first column may hold: up to four digits, and a final full stop.
pub fn looks_like_count(text: &str) -> bool {
    let text = text.trim();
    let digits = text.strip_suffix('.').unwrap_or(text);
    (1..=4).contains(&digits.chars().count()) && digits.chars().all(|ch| ch.is_ascii_digit())
}

/// Whether a column only counts its rows.
pub fn is_index_column(cells: &[&CellRead]) -> bool {
    !cells.is_empty() && cells.iter().all(|cell| looks_like_count(&cell.text))
}

/// Whether most of a column's cells are links.
pub fn mostly_links(cells: &[&CellRead]) -> bool {
    !cells.is_empty() && cells.iter().filter(|cell| cell.link).count() * 2 >= cells.len()
}

/// Whether a column's cells are all numbers.
pub fn all_numbers(cells: &[&CellRead]) -> bool {
    !cells.is_empty() && cells.iter().all(|cell| looks_like_number(&cell.text))
}

/// Whether a column's cells are all short enough never to wrap.
pub fn all_short(cells: &[&CellRead]) -> bool {
    !cells.is_empty() && cells.iter().all(|cell| cell.text.trim().chars().count() <= TABLE_SHORT)
}

/// The kind of each of a table's columns, read from its rows (the header never counts).
pub fn column_kinds(rows: &[Vec<CellRead>], columns: usize) -> Vec<ColumnKind> {
    (0..columns)
        .map(|column| {
            let cells: Vec<&CellRead> =
                rows.iter().filter_map(|row| row.get(column)).filter(|cell| !cell.text.trim().is_empty()).collect();
            if cells.is_empty() {
                return ColumnKind::Short;
            }
            if column == 0 && is_index_column(&cells) {
                return ColumnKind::Index;
            }
            if mostly_links(&cells) {
                return ColumnKind::Link;
            }
            if all_numbers(&cells) {
                return ColumnKind::Number;
            }
            if all_short(&cells) {
                return ColumnKind::Short;
            }
            ColumnKind::Text
        })
        .collect()
}

/// A cell of a table as written (its Markdown), read for its column's kind.
pub fn table_cell_read(raw: &str) -> CellRead {
    let cell = raw.trim();
    CellRead { text: plain_inline(cell), link: is_link_only(cell) }
}

/// The name a link shows: its site, without `https://`, `www.` or the path; none when it isn't a web address.
pub fn link_site(href: &str) -> Option<String> {
    if !(is_https(href) || is_http(href)) {
        return None;
    }
    let authority = authority_of(href)?;
    Some(site_name(&host_of(authority).to_ascii_lowercase()))
}

/// A site's name: its host without a `www.`, `web.` or `m.` in front.
pub fn site_name(host: &str) -> String {
    for prefix in ["www.", "web.", "m."] {
        if let Some(rest) = host.strip_prefix(prefix) {
            return rest.to_owned();
        }
    }
    host.to_owned()
}

/// A cell as a spreadsheet takes it: tabs and line breaks inside it become spaces, and its edges trimmed.
pub fn clean_cell(cell: &str) -> String {
    let mut out = String::with_capacity(cell.len());
    let mut broken = false;
    for ch in cell.chars() {
        if ch == '\t' || ch == '\r' || ch == '\n' {
            if !broken {
                out.push(' ');
                broken = true;
            }
        } else {
            broken = false;
            out.push(ch);
        }
    }
    out.trim().to_owned()
}

/// A table as a spreadsheet takes it from the clipboard: cells split by tabs, rows by line breaks.
pub fn table_tsv(header: &[String], rows: &[Vec<String>]) -> String {
    let mut lines: Vec<String> = Vec::with_capacity(rows.len() + 1);
    lines.push(header.iter().map(|cell| clean_cell(cell)).collect::<Vec<_>>().join("\t"));
    for row in rows {
        lines.push(
            (0..header.len())
                .map(|index| clean_cell(row.get(index).map(String::as_str).unwrap_or("")))
                .collect::<Vec<_>>()
                .join("\t"),
        );
    }
    lines.join("\n")
}

/// The state the card reads.
pub fn view() -> Value {
    let header = vec!["#".to_owned(), "Valor".to_owned(), "Enlace".to_owned(), "Clave".to_owned(), "Nota".to_owned()];
    let raw = vec![
        vec![
            "1".to_owned(),
            "R$ 1.200".to_owned(),
            "[Doc](https://docs.google.com/x)".to_owned(),
            "hola".to_owned(),
            "Una frase bastante más larga que dieciocho caracteres".to_owned(),
        ],
        vec![
            "2".to_owned(),
            "300 m".to_owned(),
            "https://www.github.com/a/b".to_owned(),
            "mundo".to_owned(),
            "Otra frase igual de larga para que envuelva".to_owned(),
        ],
    ];
    let rows: Vec<Vec<CellRead>> =
        raw.iter().map(|row| row.iter().map(|cell| table_cell_read(cell)).collect()).collect();
    let kinds = column_kinds(&rows, header.len());
    let tsv = table_tsv(&header, &raw);
    let tsv_breaks = table_tsv(&header[..2], &[vec!["a\tb".to_owned(), "c\nd".to_owned()]]);
    let first = table_cell_read("**hola**");
    json!({
        "headline": format!("{} columns · {} rows", kinds.len(), raw.len()),
        "tone": "accent",
        "icon": "tablecells",
        "limits": { "short": TABLE_SHORT, "preview": TABLE_PREVIEW_ROWS, "previewed": table_previewed(TABLE_PREVIEW_ROWS + 3) },
        "kinds": kinds.iter().map(|kind| kind.as_str()).collect::<Vec<_>>(),
        "read": { "text": first.text, "link": first.link },
        "links": [
            is_link_only("[Doc](https://x.dev)"),
            is_link_only("https://x.dev/a"),
            is_link_only("<https://x.dev/a>"),
            is_link_only("ver https://x.dev"),
            is_link_only("hola"),
            is_markdown_link("[a b](https://x.dev)"),
            is_address("HTTP://X.DEV"),
        ],
        "numbers": [
            looks_like_number("429"),
            looks_like_number("-17,2%"),
            looks_like_number("R$ 1.200"),
            looks_like_number("$3.5k"),
            looks_like_number("300 m"),
            looks_like_number("21 dias"),
            looks_like_number("12x"),
            looks_like_number("hola"),
            looks_like_number("R$"),
        ],
        "counts": [looks_like_count("1"), looks_like_count("9999."), looks_like_count("12345"), looks_like_count("1a")],
        "sites": {
            "github": link_site("https://www.github.com/a/b?x=1"),
            "mobile": link_site("http://m.x.dev/a"),
            "web": link_site("https://web.x.dev"),
            "ftp": link_site("ftp://x.dev"),
            "bad": link_site("nope"),
            "name": site_name("www.tecelagem.com.br"),
        },
        "previews": [table_previewed(10), table_previewed(11)],
        "tsv": tsv,
        "breaks": tsv_breaks,
        "checks": {
            "cells": rows.iter().map(|row| row.iter().filter(|cell| cell.link).count() as i64).collect::<Vec<_>>(),
            "kinds": { "link": ColumnKind::parse("link").is_some(), "nope": ColumnKind::parse("nope").is_none(), "text": ColumnKind::Text.as_str() },
            "clean": clean_cell("  a\tb\nc  "),
        },
        "line": format!("{} · {}", kinds.len(), kinds.first().map(|kind| kind.as_str()).unwrap_or("")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(text: &str, link: bool) -> CellRead {
        CellRead { text: text.to_owned(), link }
    }

    #[test]
    fn the_cells() {
        // a cell as its column reads it: its words without marks, and whether it is only a link
        let read = table_cell_read(" **hola** ");
        assert_eq!(read.text, "hola");
        assert!(!read.link);
        assert!(table_cell_read("[Doc](https://x.dev)").link);
        assert!(table_cell_read("https://x.dev/a").link);
        assert!(table_cell_read("<https://x.dev/a>").link);
        assert!(!table_cell_read("ver https://x.dev").link);
        assert!(is_markdown_link("[a](https://x.dev)"));
        assert!(!is_markdown_link("[a](x y)"));
        assert!(!is_markdown_link("[a](x) tail"));
        assert!(!is_markdown_link("[]()"));
        assert!(!is_markdown_link("[a](x"));
        assert!(is_address("HTTP://X.DEV"));
        assert!(is_address("https://x.dev/a?b=1"));
        assert!(!is_address("https://x.dev/a b"));
        assert!(!is_address("mailto:x@y"));
        assert!(is_link_only("[a](b)"));
        assert!(!is_link_only("a [b](c)"));
        assert_eq!(clean_cell("  a\tb\nc  "), "a b c");
        assert_eq!(clean_cell("a \t \n b"), "a b");
    }

    #[test]
    fn the_numbers_and_counts() {
        for number in [
            "429", "-17,2%", "R$ 1.200", "$3.5k", "300 m", "21 dias", "12x", "~10", "<5", "5%", "1 000", "10,5",
            "US$ 3", "€ 4",
        ] {
            assert!(looks_like_number(number), "{number}");
        }
        for other in ["hola", "R$", "", "-", "5 palabras", "1.2.3.4.5.6.7 semanas", "x1"] {
            assert!(!looks_like_number(other), "{other}");
        }
        assert!(looks_like_count("1"));
        assert!(looks_like_count("9999"));
        assert!(looks_like_count("12."));
        assert!(!looks_like_count("12345"));
        assert!(!looks_like_count("1a"));
        assert!(!looks_like_count(""));
    }

    #[test]
    fn the_kinds() {
        // a column that only counts, numbers, mostly links, short words, and longer text
        let rows = vec![
            vec![
                cell("1", false),
                cell("R$ 1.200", false),
                cell("Doc", true),
                cell("hola", false),
                cell("Una frase muy larga de verdad", false),
            ],
            vec![
                cell("2", false),
                cell("300 m", false),
                cell("", false),
                cell("mundo", false),
                cell("Otra frase igual de larga", false),
            ],
        ];
        let kinds = column_kinds(&rows, 5);
        assert_eq!(
            kinds,
            [ColumnKind::Index, ColumnKind::Number, ColumnKind::Link, ColumnKind::Short, ColumnKind::Text]
        );
        // an empty column stays short; links are mostly when half carry one; a count column only at the first
        let rows = vec![
            vec![cell("1", false), cell("", false), cell("[a](b)", true), cell("99", false)],
            vec![cell("x", false), cell("", false), cell("hola", false), cell("99", false)],
        ];
        let kinds = column_kinds(&rows, 4);
        assert_eq!(kinds, [ColumnKind::Short, ColumnKind::Short, ColumnKind::Link, ColumnKind::Number]);
        // the first column with a word in it is not an index
        assert_eq!(column_kinds(&[vec![cell("uno", false)]], 1), [ColumnKind::Short]);
        // a cell of 18 letters still never wraps
        let rows = vec![vec![cell(&"a".repeat(TABLE_SHORT), false)]];
        assert_eq!(column_kinds(&rows, 1), [ColumnKind::Short]);
        let rows = vec![vec![cell(&"a".repeat(TABLE_SHORT + 1), false)]];
        assert_eq!(column_kinds(&rows, 1), [ColumnKind::Text]);
        assert!(!is_index_column(&[]));
        assert!(!mostly_links(&[]));
        assert!(!all_numbers(&[]));
        assert!(!all_short(&[]));
        assert_eq!(ColumnKind::parse("link"), Some(ColumnKind::Link));
        assert_eq!(ColumnKind::parse("nope"), None);
        assert_eq!(ColumnKind::Index.as_str(), "index");
    }

    #[test]
    fn the_links_and_the_tsv() {
        // the name a link shows: its site, without the scheme, www or the path
        assert_eq!(link_site("https://www.github.com/a/b?x=1").as_deref(), Some("github.com"));
        assert_eq!(link_site("http://m.x.dev/a").as_deref(), Some("x.dev"));
        assert_eq!(link_site("https://web.x.dev").as_deref(), Some("x.dev"));
        assert_eq!(link_site("https://x.dev:8080/a").as_deref(), Some("x.dev"));
        assert_eq!(link_site("ftp://x.dev"), None);
        assert_eq!(link_site("nope"), None);
        assert_eq!(site_name("www.tecelagem.com.br"), "tecelagem.com.br");
        assert_eq!(site_name("github.com"), "github.com");
        // a table as a spreadsheet takes it
        let header = vec!["A".to_owned(), "B".to_owned()];
        let rows = vec![vec!["1".to_owned(), "dos".to_owned()], vec!["tres\tx".to_owned(), "cua\ndro".to_owned()]];
        assert_eq!(table_tsv(&header, &rows), "A\tB\n1\tdos\ntres x\tcua dro");
        assert_eq!(table_tsv(&header, &[]), "A\tB");
        assert_eq!(table_tsv(&header, &[vec!["1".to_owned()]]), "A\tB\n1\t");
        // how many rows a table shows
        assert!(!table_previewed(TABLE_PREVIEW_ROWS));
        assert!(!table_previewed(TABLE_PREVIEW_ROWS + 2));
        assert!(table_previewed(TABLE_PREVIEW_ROWS + 3));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["short"], 18);
        assert_eq!(state["limits"]["preview"], 8);
        assert_eq!(state["limits"]["previewed"], true);
        assert_eq!(state["kinds"], json!(["index", "number", "link", "short", "text"]));
        assert_eq!(state["read"], json!({ "text": "hola", "link": false }));
        assert_eq!(state["links"], json!([true, true, true, false, false, true, true]));
        assert_eq!(state["numbers"], json!([true, true, true, true, true, true, true, false, false]));
        assert_eq!(state["counts"], json!([true, true, false, false]));
        assert_eq!(state["sites"]["github"], "github.com");
        assert_eq!(state["sites"]["mobile"], "x.dev");
        assert_eq!(state["sites"]["ftp"], null);
        assert_eq!(state["sites"]["name"], "tecelagem.com.br");
        assert_eq!(state["previews"], json!([false, true]));
        assert_eq!(
            state["tsv"],
            "#\tValor\tEnlace\tClave\tNota\n1\tR$ 1.200\t[Doc](https://docs.google.com/x)\thola\tUna frase bastante más larga que dieciocho caracteres\n2\t300 m\thttps://www.github.com/a/b\tmundo\tOtra frase igual de larga para que envuelva"
        );
        assert_eq!(state["breaks"], "#\tValor\na b\tc d");
        assert_eq!(state["checks"]["cells"], json!([1, 1]));
        assert_eq!(state["checks"]["kinds"], json!({ "link": true, "nope": true, "text": "text" }));
        assert_eq!(state["checks"]["clean"], "a b c");
        assert_eq!(state["line"], "5 · index");
    }
}
