#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/quotes.ts` (Apache 2.0): "quote", a passage from a message or a
//! document goes into the draft as Markdown quote lines at the caret.
//!
//! The passage as quoted (newlines normalized, one blank line at most between its lines, cut at the longest); its
//! Markdown lines ("&gt; ", a blank one as "&gt;"); the draft with the passage at the caret and the caret on the line
//! under it (a blank line before it after other words); the blank line that lead takes; where each remembered quote sits
//! in a draft, and the quotes the words still hold, in order and up to the most; a draft's memory of where a passage came
//! from, kept for the app's life and only its last hundred; forgetting it once sent or dropped; and `meta.quotes` as the
//! server takes it (the passage and its source's id, a message still on its way left out).
//!
//! Reuses `bdots_markdown::is_uuid`. Only `botInsights` uses this.

use serde_json::{Value, json};

use crate::bdots_markdown::is_uuid;

/// The most quotes one message carries (the server's limit too).
pub const MAX_QUOTES: usize = 20;

/// The most characters of one quoted passage (the server's limit too).
pub const QUOTE_CHARS: usize = 1000;

/// How many quotes a draft remembers: the last hundred.
pub const REMEMBERED_MAX: usize = 100;

/// Where a passage came from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SourceKind {
    #[default]
    Message,
    File,
}

impl SourceKind {
    /// The word the source's kind is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            SourceKind::Message => "message",
            SourceKind::File => "file",
        }
    }

    /// A kind read from its word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "message" => Some(SourceKind::Message),
            "file" => Some(SourceKind::File),
            _ => None,
        }
    }
}

/// A passage's source: a message's id or a file's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuoteSource {
    pub kind: SourceKind,
    pub id: String,
}

/// A passage quoted into a draft, with where it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftQuote {
    pub text: String,
    pub source: QuoteSource,
}

/// The draft after a quote: its words, and where the caret goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inserted {
    pub text: String,
    pub caret: usize,
}

/// A quote on its way to the server: the passage and its source's id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostedQuote {
    pub text: String,
    pub message_id: Option<String>,
    pub artifact_id: Option<String>,
}

/// What a draft remembers while the app runs: each key's quotes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Quotes {
    pub drafts: Vec<(String, Vec<DraftQuote>)>,
}

impl Quotes {
    /// What the draft `key` remembers, if anything.
    fn draft(&self, key: &str) -> &[DraftQuote] {
        self.drafts.iter().find(|(known, _)| known == key).map(|(_, quotes)| quotes.as_slice()).unwrap_or(&[])
    }
}

/// Newlines normalized: `\r\n` and `\r` become `\n`, and no line keeps trailing spaces or tabs.
pub fn normalize_newlines(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                while out.ends_with(' ') || out.ends_with('\t') {
                    out.pop();
                }
                out.push('\n');
            }
            '\n' => {
                while out.ends_with(' ') || out.ends_with('\t') {
                    out.pop();
                }
                out.push('\n');
            }
            other => out.push(other),
        }
    }
    out
}

/// One blank line at most between lines: three newlines in a row become two.
pub fn one_blank_between(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut newlines = 0;
    let mut flush = |out: &mut String, newlines: &mut usize| {
        for _ in 0..(*newlines).min(2) {
            out.push('\n');
        }
        *newlines = 0;
    };
    for ch in text.chars() {
        if ch == '\n' {
            newlines += 1;
        } else {
            flush(&mut out, &mut newlines);
            out.push(ch);
        }
    }
    flush(&mut out, &mut newlines);
    out
}

/// The passage cut at the longest, the ellipsis taking the last character's place.
pub fn truncate_passage(text: &str) -> String {
    if text.chars().count() <= QUOTE_CHARS {
        return text.to_owned();
    }
    let kept: String = text.chars().take(QUOTE_CHARS - 1).collect();
    format!("{}…", kept.trim_end())
}

/// The passage as quoted: trimmed, one blank line at most between its lines, cut at the longest.
pub fn quote_passage(raw: &str) -> String {
    truncate_passage(one_blank_between(&normalize_newlines(raw)).trim())
}

/// Markdown quote lines: each line after "&gt; ", a blank one as "&gt;".
pub fn quote_lines(passage: &str) -> String {
    passage
        .split('\n')
        .map(|line| if line.trim().is_empty() { ">".to_owned() } else { format!("> {line}") })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The blank line a quote needs before it: none at the start or after a blank one, a line break after a line's, two after
/// other words.
pub fn quote_lead(before: &str) -> &'static str {
    if before.is_empty() || before.ends_with("\n\n") {
        ""
    } else if before.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    }
}

/// The draft with the passage quoted at `caret`, on lines of its own, and the caret at the start of the line under it.
pub fn insert_quote(draft: &str, caret: usize, raw: &str) -> Inserted {
    let passage = quote_passage(raw);
    if passage.is_empty() {
        return Inserted { text: draft.to_owned(), caret };
    }
    let at = caret.min(draft.len());
    let at = (0..=at).rev().find(|index| draft.is_char_boundary(*index)).unwrap_or(0);
    let (before, after) = draft.split_at(at);
    let head = format!("{before}{}{}\n", quote_lead(before), quote_lines(&passage));
    let rest = match after.strip_prefix('\n') {
        Some(rest) if after.len() > 1 => rest,
        _ => after,
    };
    Inserted { text: format!("{head}{rest}"), caret: head.len() }
}

/// Where each remembered quote's lines sit in `body`, first appearance only, in the order they appear.
pub fn quote_positions(body: &str, remembered: &[DraftQuote]) -> Vec<(usize, DraftQuote)> {
    let mut found: Vec<(usize, DraftQuote)> = Vec::new();
    for quote in remembered {
        let Some(at) = body.find(&quote_lines(&quote.text)) else { continue };
        if found.iter().any(|(known, _)| *known == at) {
            continue;
        }
        found.push((at, quote.clone()));
    }
    found.sort_by_key(|(at, _)| *at);
    found
}

/// The remembered quotes whose lines are still in `body`, in the order they appear, at most the most a message carries.
pub fn quotes_in(body: &str, remembered: &[DraftQuote]) -> Vec<DraftQuote> {
    quote_positions(body, remembered).into_iter().take(MAX_QUOTES).map(|(_, quote)| quote).collect()
}

/// The last hundred quotes a draft keeps.
pub fn keep_recent(quotes: &[DraftQuote]) -> Vec<DraftQuote> {
    let from = quotes.len().saturating_sub(REMEMBERED_MAX);
    quotes.get(from..).unwrap_or_default().to_vec()
}

/// Keeps where a passage quoted into the draft `key` came from; a passage quoted again replaces its old place.
pub fn remember(store: &mut Quotes, key: &str, text: &str, source: &QuoteSource) {
    let passage = quote_passage(text);
    if passage.is_empty() {
        return;
    }
    let mut quotes: Vec<DraftQuote> = store.draft(key).iter().filter(|known| known.text != passage).cloned().collect();
    quotes.push(DraftQuote { text: passage, source: source.clone() });
    let quotes = keep_recent(&quotes);
    match store.drafts.iter_mut().find(|(known, _)| known == key) {
        Some((_, known)) => *known = quotes,
        None => store.drafts.push((key.to_owned(), quotes)),
    }
}

/// The quotes the draft `key`'s words still hold, with their sources.
pub fn draft_quotes(store: &Quotes, key: &str, body: &str) -> Vec<DraftQuote> {
    quotes_in(body, store.draft(key))
}

/// The draft was sent or dropped: nothing more to remember.
pub fn forget(store: &mut Quotes, key: &str) {
    store.drafts.retain(|(known, _)| known != key);
}

/// A quote of `meta.quotes`, as the server takes it; none when its text or its source isn't one a server knows.
pub fn posted_quote_of(entry: &Value) -> Option<PostedQuote> {
    let text = entry.get("text")?.as_str()?;
    let source = entry.get("source")?;
    let kind = SourceKind::parse(source.get("kind")?.as_str()?)?;
    let id = match kind {
        SourceKind::Message => source.get("messageId")?.as_str()?,
        SourceKind::File => source.get("artifactId")?.as_str()?,
    };
    if !is_uuid(id) {
        return None;
    }
    let mut posted = PostedQuote { text: text.to_owned(), message_id: None, artifact_id: None };
    match kind {
        SourceKind::Message => posted.message_id = Some(id.to_owned()),
        SourceKind::File => posted.artifact_id = Some(id.to_owned()),
    }
    Some(posted)
}

/// `meta.quotes` of a message being sent, as the server takes it: the passage and its source's id.
pub fn posted_quotes(meta: Option<&Value>) -> Vec<PostedQuote> {
    meta.and_then(|meta| meta.get("quotes"))
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(posted_quote_of).collect())
        .unwrap_or_default()
}

/// A source as the card shows it: `message:<id>` or `file:<id>`.
fn source_label(source: &QuoteSource) -> String {
    format!("{}:{}", source.kind.as_str(), source.id)
}

/// The state the card reads.
pub fn view() -> Value {
    let message = QuoteSource { kind: SourceKind::Message, id: "0192f0c8-0000-7000-8000-000000000001".to_owned() };
    let file = QuoteSource { kind: SourceKind::File, id: "0192f0c8-0000-7000-8000-000000000002".to_owned() };
    let raw = "  Linea uno  \r\n\r\n\r\nLinea dos\t\nFin  ";
    let passage = quote_passage(raw);
    let lines = quote_lines(&passage);
    let inserted = insert_quote("Hola\ncomentario", 4, "Uno\n\nDos");
    let inserted_start = insert_quote("", 0, "Uno");
    let mut store = Quotes::default();
    remember(&mut store, "d1", "Linea uno\n\nLinea dos", &message);
    remember(&mut store, "d1", "Otra cita", &file);
    let body = format!("Antes\n\n{lines}\n\nDespues\n\n> Otra cita\n");
    let found = draft_quotes(&store, "d1", &body);
    let posted = json!({ "quotes": [
        { "text": "Linea uno", "source": { "kind": "message", "messageId": "0192f0c8-0000-7000-8000-000000000001" } },
        { "text": "Un archivo", "source": { "kind": "file", "artifactId": "0192f0c8-0000-7000-8000-000000000002" } },
        { "text": "En camino", "source": { "kind": "message", "messageId": "local-1" } },
        { "text": "Sin fuente" },
    ]});
    let sent = posted_quotes(Some(&posted));
    json!({
        "headline": format!("{} quotes · {} chars", found.len(), passage.chars().count()),
        "tone": "accent",
        "icon": "quote.opening",
        "limits": { "maxQuotes": MAX_QUOTES, "chars": QUOTE_CHARS, "remembered": REMEMBERED_MAX },
        "passage": passage,
        "lines": lines,
        "inserted": { "text": inserted.text, "caret": inserted.caret },
        "insertedStart": { "text": inserted_start.text, "caret": inserted_start.caret },
        "lead": [quote_lead(""), quote_lead("Hola"), quote_lead("Hola\n"), quote_lead("Hola\n\n")],
        "remember": {
            "drafts": store.drafts.len(),
            "count": found.len(),
            "sources": found.iter().map(|quote| source_label(&quote.source)).collect::<Vec<_>>(),
            "texts": found.iter().map(|quote| quote.text.clone()).collect::<Vec<_>>(),
            "ids": quote_positions(&body, store.draft("d1")).iter().map(|(at, _)| *at).collect::<Vec<_>>(),
        },
        "posted": sent.iter().map(|quote| json!({
            "text": quote.text,
            "messageId": quote.message_id,
            "artifactId": quote.artifact_id,
        })).collect::<Vec<_>>(),
        "checks": {
            "empty": quote_passage("   \n\n ").is_empty(),
            "cut": truncate_passage(&"a".repeat(QUOTE_CHARS + 50)).chars().count(),
            "kept": keep_recent(&vec![DraftQuote { text: "x".to_owned(), source: message.clone() }; REMEMBERED_MAX + 5]).len(),
            "kind": {
                "message": SourceKind::Message.as_str(),
                "file": SourceKind::parse("file").is_some(),
                "unknown": SourceKind::parse("nope").is_none(),
            },
        },
        "line": format!("{} · {}", found.len(), sent.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(kind: SourceKind, id: &str) -> QuoteSource {
        QuoteSource { kind, id: id.to_owned() }
    }

    fn quote(text: &str) -> DraftQuote {
        DraftQuote { text: text.to_owned(), source: source(SourceKind::Message, "m1") }
    }

    #[test]
    fn the_passage() {
        // newlines normalized, trailing blanks out, one blank line at most
        assert_eq!(normalize_newlines("a  \r\nb\t\nc"), "a\nb\nc");
        assert_eq!(normalize_newlines("a\rb"), "a\nb");
        assert_eq!(one_blank_between("a\n\n\nb"), "a\n\nb");
        assert_eq!(one_blank_between("a\n\nb\n"), "a\n\nb\n");
        assert_eq!(quote_passage("  Linea uno  \r\n\r\n\r\nLinea dos\t\nFin  "), "Linea uno\n\nLinea dos\nFin");
        assert_eq!(quote_passage("   \n\n "), "");
        // cut at the longest, the ellipsis taking the last place
        let cut = truncate_passage(&"a".repeat(QUOTE_CHARS + 50));
        assert_eq!(cut.chars().count(), QUOTE_CHARS);
        assert!(cut.ends_with('…'));
        assert_eq!(truncate_passage("corta"), "corta");
        // its Markdown lines
        assert_eq!(quote_lines("Uno\n\nDos"), "> Uno\n>\n> Dos");
        assert_eq!(quote_lines(""), ">");
    }

    #[test]
    fn the_draft() {
        // the blank line a quote needs before it
        assert_eq!(quote_lead(""), "");
        assert_eq!(quote_lead("Hola"), "\n\n");
        assert_eq!(quote_lead("Hola\n"), "\n");
        assert_eq!(quote_lead("Hola\n\n"), "");
        // the draft with the passage at the caret, the caret under it
        let inserted = insert_quote("Hola\ncomentario", 4, "Uno\n\nDos");
        assert_eq!(inserted.text, "Hola\n\n> Uno\n>\n> Dos\ncomentario");
        assert_eq!(inserted.caret, "Hola\n\n> Uno\n>\n> Dos\n".len());
        assert_eq!(&inserted.text[inserted.caret..], "comentario");
        let inserted = insert_quote("", 0, "Uno");
        assert_eq!(inserted.text, "> Uno\n");
        assert_eq!(inserted.caret, inserted.text.len());
        let inserted = insert_quote("Hola", 4, "Uno");
        assert_eq!(inserted.text, "Hola\n\n> Uno\n");
        let untouched = insert_quote("Hola", 2, "   ");
        assert_eq!(untouched, Inserted { text: "Hola".to_owned(), caret: 2 });
        let clamped = insert_quote("Hola", 99, "Uno");
        assert!(clamped.text.ends_with("> Uno\n"));
        // what the draft remembers, in the order it appears, and forgetting it
        let mut store = Quotes::default();
        remember(&mut store, "d1", "Primera", &source(SourceKind::Message, "m1"));
        remember(&mut store, "d1", "Segunda", &source(SourceKind::File, "f1"));
        remember(&mut store, "d1", "Primera", &source(SourceKind::Message, "m2"));
        assert_eq!(store.drafts.len(), 1);
        let body = "> Segunda\n\n> Primera\n";
        let found = draft_quotes(&store, "d1", body);
        assert_eq!(found.iter().map(|quote| quote.text.as_str()).collect::<Vec<_>>(), ["Segunda", "Primera"]);
        assert_eq!(found[1].source.id, "m2");
        assert!(draft_quotes(&store, "d1", "sin citas").is_empty());
        assert!(draft_quotes(&store, "d2", body).is_empty());
        forget(&mut store, "d1");
        assert!(store.drafts.is_empty());
        remember(&mut store, "d1", "   ", &source(SourceKind::Message, "m1"));
        assert!(store.drafts.is_empty());
        // only the last hundred stay
        let many: Vec<DraftQuote> = (0..REMEMBERED_MAX + 5).map(|index| quote(&format!("c{index}"))).collect();
        let kept = keep_recent(&many);
        assert_eq!(kept.len(), REMEMBERED_MAX);
        assert_eq!(kept[0].text, "c5");
        // the most a message carries
        let remembered: Vec<DraftQuote> = (0..MAX_QUOTES + 5).map(|index| quote(&format!("c{index}"))).collect();
        let body: String = remembered.iter().map(|quote| format!("\n{}", quote_lines(&quote.text))).collect();
        assert_eq!(quotes_in(&body, &remembered).len(), MAX_QUOTES);
        assert_eq!(quote_positions(&body, &remembered).len(), MAX_QUOTES + 5);
    }

    #[test]
    fn the_posted() {
        // the quote as the server takes it
        let entry = json!({
            "text": "Linea uno",
            "source": { "kind": "message", "messageId": "0192f0c8-0000-7000-8000-000000000001" },
        });
        let posted = posted_quote_of(&entry).unwrap_or_default();
        assert_eq!(posted.text, "Linea uno");
        assert_eq!(posted.message_id.as_deref(), Some("0192f0c8-0000-7000-8000-000000000001"));
        assert_eq!(posted.artifact_id, None);
        let entry = json!({
            "text": "Un archivo",
            "source": { "kind": "file", "artifactId": "0192f0c8-0000-7000-8000-000000000002" },
        });
        assert_eq!(
            posted_quote_of(&entry).and_then(|posted| posted.artifact_id),
            Some("0192f0c8-0000-7000-8000-000000000002".to_owned())
        );
        // a message on its way, a kind the server doesn't know, no text: left out
        let on_its_way = json!({
            "text": "En camino",
            "source": { "kind": "message", "messageId": "local-1" },
        });
        assert_eq!(posted_quote_of(&on_its_way), None);
        let unknown = json!({
            "text": "x",
            "source": { "kind": "nope", "messageId": "0192f0c8-0000-7000-8000-000000000001" },
        });
        assert_eq!(posted_quote_of(&unknown), None);
        assert_eq!(posted_quote_of(&json!({ "source": { "kind": "message", "messageId": "x" } })), None);
        let meta = json!({ "quotes": [
            { "text": "Linea uno", "source": { "kind": "message", "messageId": "0192f0c8-0000-7000-8000-000000000001" } },
            { "text": "Sin fuente" },
            { "text": "En camino", "source": { "kind": "message", "messageId": "local-1" } },
            { "text": "Un archivo", "source": { "kind": "file", "artifactId": "0192f0c8-0000-7000-8000-000000000002" } },
        ]});
        assert_eq!(posted_quotes(Some(&meta)).len(), 2);
        assert_eq!(posted_quotes(Some(&json!({}))), Vec::<PostedQuote>::new());
        assert_eq!(posted_quotes(None), Vec::<PostedQuote>::new());
        assert_eq!(posted_quotes(Some(&json!({ "quotes": "nope" }))), Vec::<PostedQuote>::new());
        // a source's kind, read and written
        assert_eq!(SourceKind::Message.as_str(), "message");
        assert_eq!(SourceKind::parse("file"), Some(SourceKind::File));
        assert_eq!(SourceKind::parse("nope"), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["maxQuotes"], 20);
        assert_eq!(state["limits"]["chars"], 1000);
        assert_eq!(state["limits"]["remembered"], 100);
        assert_eq!(state["passage"], "Linea uno\n\nLinea dos\nFin");
        assert_eq!(state["lines"], "> Linea uno\n>\n> Linea dos\n> Fin");
        assert_eq!(state["inserted"]["text"], "Hola\n\n> Uno\n>\n> Dos\ncomentario");
        assert_eq!(state["insertedStart"]["text"], "> Uno\n");
        assert_eq!(state["lead"], json!(["", "\n\n", "\n", ""]));
        assert_eq!(state["remember"]["drafts"], 1);
        assert_eq!(state["remember"]["count"], 2);
        assert_eq!(
            state["remember"]["sources"],
            json!(["message:0192f0c8-0000-7000-8000-000000000001", "file:0192f0c8-0000-7000-8000-000000000002"])
        );
        assert_eq!(state["posted"].as_array().map(Vec::len), Some(2));
        assert_eq!(state["posted"][0]["messageId"], "0192f0c8-0000-7000-8000-000000000001");
        assert_eq!(state["posted"][1]["artifactId"], "0192f0c8-0000-7000-8000-000000000002");
        assert_eq!(state["checks"]["empty"], true);
        assert_eq!(state["checks"]["cut"], 1000);
        assert_eq!(state["checks"]["kept"], 100);
        assert_eq!(state["checks"]["kind"], json!({ "message": "message", "file": true, "unknown": true }));
        assert_eq!(state["line"], "2 · 2");
    }
}
