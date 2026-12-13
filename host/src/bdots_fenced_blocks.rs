#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/chart.ts` and `lib/code.ts` (Apache 2.0): the two fences a message draws
//! as data, never code.
//!
//! A `chart` block's small JSON, checked honestly: one of four types, a title, up to 24 labels, one series per label and
//! at most three series; a pie needs one non-negative series that adds up; a stack only when every part is non-negative.
//! Its bars per label as shares of one scale (side by side or stacked, the tallest filling it), a label's text with each
//! series' value, a value with its unit ("15%", "R$ 1.200", "120 ms") and the same data as a table (the labels, one column
//! per series, the share for a pie). A `number` block is its big value and a line under it.
//!
//! A code block's language name and a small highlighter (keywords, strings, numbers, comments, calls, diff lines, JSON
//! keys), one pass per line with block comments carried across lines; no language stays plain, an unknown one gets the
//! common keywords. A JSON object read as people read it (one value a line, every number exactly as written), and the
//! highlighter's language for a file by its extension.
//!
//! Only `botInsights` uses this. A locale names its separators: "pt", "es", "fr" and "de" group with "." and take ",".

use serde_json::{Value, json};

/// Points per chart: past this, the data belongs in a Drive table.
pub const CHART_MAX_POINTS: usize = 24;

/// Series per chart.
pub const CHART_MAX_SERIES: usize = 3;

/// The languages the highlighter names, as a block writes them.
pub const CODE_LABELS: &[(&str, &str)] = &[
    ("bash", "Bash"),
    ("c", "C"),
    ("c++", "C++"),
    ("console", "Terminal"),
    ("cpp", "C++"),
    ("cs", "C#"),
    ("csharp", "C#"),
    ("css", "CSS"),
    ("diff", "Diff"),
    ("dockerfile", "Dockerfile"),
    ("go", "Go"),
    ("graphql", "GraphQL"),
    ("html", "HTML"),
    ("java", "Java"),
    ("javascript", "JavaScript"),
    ("js", "JavaScript"),
    ("json", "JSON"),
    ("jsx", "JSX"),
    ("kotlin", "Kotlin"),
    ("kt", "Kotlin"),
    ("markdown", "Markdown"),
    ("md", "Markdown"),
    ("mermaid", "Mermaid"),
    ("php", "PHP"),
    ("py", "Python"),
    ("python", "Python"),
    ("rb", "Ruby"),
    ("rs", "Rust"),
    ("ruby", "Ruby"),
    ("rust", "Rust"),
    ("sh", "Shell"),
    ("shell", "Shell"),
    ("sql", "SQL"),
    ("swift", "Swift"),
    ("toml", "TOML"),
    ("ts", "TypeScript"),
    ("tsx", "TSX"),
    ("typescript", "TypeScript"),
    ("xml", "XML"),
    ("yaml", "YAML"),
    ("yml", "YAML"),
    ("zsh", "Shell"),
];

/// One series of a chart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartSeries {
    pub name: String,
    pub values: Vec<f64>,
}

/// A chart a message may draw.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartSpec {
    pub kind: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub unit: Option<String>,
    pub labels: Vec<String>,
    pub series: Vec<ChartSeries>,
    /// `number`: the big value.
    pub value: Option<f64>,
    pub delta: Option<String>,
    /// `bar`: columns going up, instead of rows going right.
    pub vertical: bool,
    /// `bar` of several series: one on top of another.
    pub stacked: bool,
}

/// One series' bar at one label, as shares of the chart's scale (0..1): it runs from `from` to `to`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarSegment {
    pub series: i64,
    pub value: f64,
    pub from: f64,
    pub to: f64,
    /// The bar's free end: the top of its stack, or every bar side by side.
    pub end: bool,
}

/// A chart's data as a table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChartTable {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// A highlighted piece of a line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeToken {
    pub kind: String,
    pub text: String,
}

const JS: &[&str] = &[
    "as",
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "from",
    "function",
    "if",
    "implements",
    "import",
    "in",
    "instanceof",
    "interface",
    "let",
    "new",
    "null",
    "of",
    "private",
    "protected",
    "public",
    "readonly",
    "return",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "type",
    "typeof",
    "undefined",
    "var",
    "void",
    "while",
    "yield",
];

const PY: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except",
    "False", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "None", "nonlocal", "not", "or",
    "pass", "raise", "return", "True", "try", "while", "with", "yield",
];

const SH: &[&str] = &[
    "case", "cd", "do", "done", "echo", "elif", "else", "esac", "exit", "export", "fi", "for", "function", "if", "in",
    "local", "return", "set", "source", "sudo", "then", "unset", "until", "while",
];

const SQL: &[&str] = &[
    "add",
    "all",
    "alter",
    "and",
    "as",
    "asc",
    "between",
    "by",
    "case",
    "cast",
    "create",
    "delete",
    "desc",
    "distinct",
    "drop",
    "else",
    "end",
    "exists",
    "false",
    "from",
    "full",
    "group",
    "having",
    "if",
    "in",
    "index",
    "inner",
    "insert",
    "interval",
    "into",
    "is",
    "join",
    "key",
    "left",
    "like",
    "limit",
    "not",
    "null",
    "offset",
    "on",
    "or",
    "order",
    "outer",
    "primary",
    "references",
    "returning",
    "right",
    "select",
    "set",
    "table",
    "then",
    "true",
    "union",
    "unique",
    "update",
    "using",
    "values",
    "view",
    "when",
    "where",
    "with",
];

const EXTRA: &[&str] = &[
    "fn", "func", "impl", "let", "match", "mod", "mut", "pub", "struct", "trait", "use", "where", "package", "defer",
    "go", "chan", "map", "range", "select", "end", "begin", "module", "require", "nil", "self", "elsif", "unless",
];

const JSON_WORDS: &[&str] = &["true", "false", "null"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Syntax {
    Js,
    Py,
    Sh,
    Sql,
    Json,
    Yaml,
    Css,
    Rb,
    CLike,
}

impl Syntax {
    fn block(self) -> bool {
        matches!(self, Syntax::Js | Syntax::Sql | Syntax::Css | Syntax::CLike)
    }

    fn line_markers(self) -> &'static [&'static str] {
        match self {
            Syntax::Js | Syntax::CLike => &["//"],
            Syntax::Py | Syntax::Rb | Syntax::Yaml => &["#"],
            Syntax::Sh => &["#"],
            Syntax::Sql => &["--"],
            Syntax::Json | Syntax::Css => &[],
        }
    }

    fn caseless(self) -> bool {
        self == Syntax::Sql
    }

    fn keys(self) -> bool {
        self == Syntax::Json
    }

    /// Only a shell's "#" starts a comment after a space, never inside a word.
    fn hash_after_space(self) -> bool {
        self == Syntax::Sh
    }

    fn keyword(self, word: &str) -> bool {
        match self {
            Syntax::Js => JS.contains(&word),
            Syntax::Py => PY.contains(&word),
            Syntax::Sh => SH.contains(&word),
            Syntax::Sql => SQL.contains(&word),
            Syntax::Json | Syntax::Yaml => JSON_WORDS.contains(&word),
            Syntax::Css => false,
            Syntax::Rb | Syntax::CLike => JS.contains(&word) || PY.contains(&word) || EXTRA.contains(&word),
        }
    }
}

fn syntax_of(key: &str) -> Syntax {
    match key {
        "js" | "ts" => Syntax::Js,
        "py" => Syntax::Py,
        "sh" => Syntax::Sh,
        "sql" => Syntax::Sql,
        "json" => Syntax::Json,
        "yaml" => Syntax::Yaml,
        "css" => Syntax::Css,
        "rb" => Syntax::Rb,
        _ => Syntax::CLike,
    }
}

fn alias(key: &str) -> &str {
    match key {
        "javascript" | "jsx" | "mjs" => "js",
        "typescript" | "tsx" => "ts",
        "python" => "py",
        "bash" | "zsh" | "shell" | "console" | "dockerfile" => "sh",
        "yml" | "toml" => "yaml",
        "ruby" => "rb",
        "scss" => "css",
        other => other,
    }
}

/// A chart block's words: a trimmed string cut to that many characters, or a number as written.
fn chart_text(value: Option<&Value>, max: usize) -> Option<String> {
    match value {
        Some(Value::String(text)) => {
            let text = text.trim();
            if text.is_empty() { None } else { Some(text.chars().take(max).collect()) }
        }
        Some(Value::Number(number)) => Some(number.to_string()),
        _ => None,
    }
}

/// The block's JSON as a chart, or none when it isn't one we can draw honestly.
pub fn parse_chart(source: &str) -> Option<ChartSpec> {
    let value: Value = serde_json::from_str(source).ok()?;
    let object = value.as_object()?;
    let kind = match object.get("type")?.as_str()? {
        "kpi" => "number".to_owned(),
        other => other.to_owned(),
    };
    if !["bar", "line", "pie", "number"].contains(&kind.as_str()) {
        return None;
    }
    let title = chart_text(object.get("title"), 120)?;
    let labels: Vec<String> = match object.get("labels") {
        Some(Value::Array(items)) => {
            if items.len() > CHART_MAX_POINTS {
                return None;
            }
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(chart_text(Some(item), 60)?);
            }
            out
        }
        _ => Vec::new(),
    };
    let mut series = Vec::new();
    if let Some(Value::Array(items)) = object.get("series") {
        for item in items {
            let entry = item.as_object()?;
            let values = entry.get("values")?.as_array()?;
            if values.len() != labels.len() {
                return None;
            }
            let mut numbers = Vec::with_capacity(values.len());
            for value in values {
                numbers.push(value.as_f64().filter(|number| number.is_finite())?);
            }
            series.push(ChartSeries { name: chart_text(entry.get("name"), 40).unwrap_or_default(), values: numbers });
        }
    }
    if series.len() > CHART_MAX_SERIES {
        return None;
    }
    let mut spec = ChartSpec {
        kind,
        title,
        subtitle: chart_text(object.get("subtitle"), 160),
        unit: chart_text(object.get("unit"), 8),
        labels,
        series,
        value: None,
        delta: None,
        vertical: false,
        stacked: false,
    };
    if spec.kind == "number" {
        spec.value = Some(object.get("value")?.as_f64().filter(|number| number.is_finite())?);
        spec.delta = chart_text(object.get("delta"), 60);
        return Some(spec);
    }
    if spec.labels.len() < 2 || spec.series.is_empty() {
        return None;
    }
    if spec.kind == "pie" {
        let values = &spec.series[0].values;
        let total: f64 = values.iter().sum();
        if spec.series.len() != 1 || values.iter().any(|value| *value < 0.0) || total <= 0.0 {
            return None;
        }
    }
    if spec.kind == "bar" {
        spec.vertical = object.get("vertical") == Some(&Value::Bool(true))
            || object.get("orientation").and_then(Value::as_str) == Some("vertical");
        let stacked = object.get("stacked") == Some(&Value::Bool(true))
            || object.get("layout").and_then(Value::as_str) == Some("stacked");
        // A negative part has no place in a stack: those series sit side by side instead.
        if stacked
            && spec.series.len() > 1
            && spec.series.iter().all(|series| series.values.iter().all(|value| *value >= 0.0))
        {
            spec.stacked = true;
        }
    }
    Some(spec)
}

/// A bar chart's bars per label: one per series, side by side or stacked, on one scale, the tallest filling it.
pub fn bar_segments(spec: &ChartSpec) -> Vec<Vec<BarSegment>> {
    let part = |value: Option<&f64>| value.map_or(0.0, |value| value.max(0.0));
    let ends: Vec<f64> = (0..spec.labels.len())
        .map(|index| {
            if spec.stacked {
                spec.series.iter().map(|series| part(series.values.get(index))).sum()
            } else {
                spec.series.iter().map(|series| part(series.values.get(index))).fold(0.0, f64::max)
            }
        })
        .collect();
    let max = ends.iter().copied().fold(0.0, f64::max);
    let max = if max > 0.0 { max } else { 1.0 };
    (0..spec.labels.len())
        .map(|index| {
            let mut at = 0.0;
            let top = spec.series.iter().rposition(|series| part(series.values.get(index)) > 0.0);
            spec.series
                .iter()
                .enumerate()
                .map(|(position, series)| {
                    let value = series.values.get(index).copied().unwrap_or(0.0);
                    let length = value.max(0.0);
                    let from = if spec.stacked { at } else { 0.0 };
                    at += length;
                    BarSegment {
                        series: position as i64,
                        value,
                        from: from / max,
                        to: (from + length) / max,
                        end: !spec.stacked || top == Some(position),
                    }
                })
                .collect()
        })
        .collect()
}

/// A number with its separators, its decimals cut where the value asks: two under ten, one from there on.
fn group_number(value: f64, locale: &str) -> String {
    let decimals = if value.abs() < 10.0 { 2 } else { 1 };
    let (thousands, decimal) =
        if ["pt", "es", "fr", "de"].iter().any(|prefix| locale.starts_with(*prefix)) { ('.', ',') } else { (',', '.') };
    let rounded = format!("{:.*}", decimals, value.abs());
    let (unsigned, fraction) = match rounded.split_once('.') {
        Some((whole, fraction)) => (whole.to_owned(), fraction.to_owned()),
        None => (rounded, String::new()),
    };
    let mut grouped = String::with_capacity(unsigned.len() + unsigned.len() / 3);
    for (index, ch) in unsigned.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(thousands);
        }
        grouped.push(ch);
    }
    let grouped: String = grouped.chars().rev().collect();
    let fraction = fraction.trim_end_matches('0');
    let mut out = String::new();
    if value < 0.0 && (grouped != "0" || !fraction.is_empty()) {
        out.push('-');
    }
    out.push_str(&grouped);
    if !fraction.is_empty() {
        out.push(decimal);
        out.push_str(fraction);
    }
    out
}

/// 15 → "15%", 1200 → "R$ 1.200", 6.7 → "6,7%" (pt-BR), 120 with "ms" → "120 ms".
pub fn format_chart_value(value: f64, unit: Option<&str>, locale: &str) -> String {
    let number = group_number(value, locale);
    match unit {
        None => number,
        Some("%") => format!("{number}%"),
        Some(prefix) if ["R$", "US$", "$", "€", "£"].contains(&prefix) => format!("{prefix} {number}"),
        Some(suffix) => format!("{number} {suffix}"),
    }
}

/// What a bar or line chart says of one label: its value, or each series' ("Mon · Online 3 · In store 1").
pub fn bar_point_text(spec: &ChartSpec, index: usize, locale: &str) -> String {
    let one = spec.series.len() == 1;
    let mut parts = vec![spec.labels.get(index).cloned().unwrap_or_default()];
    for series in &spec.series {
        let value = format_chart_value(series.values.get(index).copied().unwrap_or(0.0), spec.unit.as_deref(), locale);
        parts.push(if one || series.name.is_empty() { value } else { format!("{} {value}", series.name) });
    }
    parts.join(" · ")
}

/// The pie's shares, 0..1, in order.
pub fn chart_shares(spec: &ChartSpec) -> Vec<f64> {
    let values = spec.series.first().map(|series| series.values.as_slice()).unwrap_or(&[]);
    let total: f64 = values.iter().sum();
    values.iter().map(|value| if total > 0.0 { value / total } else { 0.0 }).collect()
}

/// The same data as a table: the labels, then one column per series (and the share, for a pie).
pub fn chart_table(spec: &ChartSpec, locale: &str, item: &str, share: &str) -> ChartTable {
    let mut header = vec![item.to_owned()];
    for series in &spec.series {
        header.push(if series.name.is_empty() { item.to_owned() } else { series.name.clone() });
    }
    let shares = if spec.kind == "pie" { Some(chart_shares(spec)) } else { None };
    if shares.is_some() {
        header.push(share.to_owned());
    }
    let rows = spec
        .labels
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let mut row = vec![label.clone()];
            for series in &spec.series {
                row.push(format_chart_value(
                    series.values.get(index).copied().unwrap_or(0.0),
                    spec.unit.as_deref(),
                    locale,
                ));
            }
            if let Some(shares) = &shares {
                let percent = (shares.get(index).copied().unwrap_or(0.0) * 1000.0).round() / 10.0;
                row.push(format_chart_value(percent, Some("%"), locale));
            }
            row
        })
        .collect();
    ChartTable { header, rows }
}

/// "ts" → "TypeScript", "sql" → "SQL"; an unknown name as written; "" when the block has none.
pub fn code_label(lang: &str) -> String {
    let key = lang.trim().to_lowercase();
    CODE_LABELS
        .iter()
        .find(|(known, _)| *known == key.as_str())
        .map(|(_, label)| (*label).to_owned())
        .unwrap_or_else(|| lang.trim().to_owned())
}

/// Whether a block is JSON.
pub fn is_json_lang(lang: &str) -> bool {
    lang.trim().to_lowercase() == "json"
}

/// A JSON object or array as people read it: one value a line, indented two spaces, every number exactly as written.
pub fn format_json(text: &str) -> Option<String> {
    let raw = text.trim();
    if !(raw.starts_with('{') || raw.starts_with('[')) {
        return None;
    }
    serde_json::from_str::<Value>(raw).ok()?;
    let chars: Vec<char> = raw.chars().collect();
    let pad = |depth: usize| format!("\n{}", "  ".repeat(depth));
    let mut out = String::with_capacity(raw.len() + raw.len() / 4);
    let mut depth = 0usize;
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '"' {
            let mut end = index + 1;
            while end < chars.len() && chars[end] != '"' {
                end += if chars[end] == '\\' { 2 } else { 1 };
            }
            let stop = end.min(chars.len() - 1);
            out.extend(&chars[index..=stop]);
            index = stop;
        } else if ch == '{' || ch == '[' {
            let mut next = index + 1;
            while next < chars.len() && chars[next].is_whitespace() {
                next += 1;
            }
            let closer = if ch == '{' { '}' } else { ']' };
            if chars.get(next) == Some(&closer) {
                out.push(ch);
                out.push(closer);
                index = next;
            } else {
                depth += 1;
                out.push(ch);
                out.push_str(&pad(depth));
            }
        } else if ch == '}' || ch == ']' {
            depth = depth.saturating_sub(1);
            out.push_str(&pad(depth));
            out.push(ch);
        } else if ch == ',' {
            out.push(',');
            out.push_str(&pad(depth));
        } else if ch == ':' {
            out.push_str(": ");
        } else if !ch.is_whitespace() {
            out.push(ch);
        }
        index += 1;
    }
    Some(out)
}

/// The highlighter's language for a file: its extension, or the few names that are a language of their own.
pub fn code_lang_of_path(path: &str) -> String {
    let name = match path.rsplit('/').next().filter(|name| !name.is_empty()) {
        Some(name) => name,
        None => path,
    }
    .to_lowercase();
    if name == "dockerfile" || name.ends_with(".dockerfile") {
        return "dockerfile".to_owned();
    }
    if name == "makefile" || name == ".bashrc" || name == ".zshrc" {
        return "sh".to_owned();
    }
    match name.rfind('.') {
        Some(dot) if dot > 0 => name[dot + 1..].to_owned(),
        _ => String::new(),
    }
}

/// A diff's lines: an added one, a removed one, a hunk's header, or plain.
pub fn diff_tokens(line: &str) -> Vec<CodeToken> {
    let token = |kind: &str| vec![CodeToken { kind: kind.to_owned(), text: line.to_owned() }];
    if line.starts_with('+') && !line.starts_with("+++") {
        token("inserted")
    } else if line.starts_with('-') && !line.starts_with("---") {
        token("deleted")
    } else if line.starts_with("@@") {
        token("comment")
    } else {
        token("plain")
    }
}

fn scan_number(text: &str) -> Option<(usize, String)> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() >= 2 && chars[0] == '0' && (chars[1] == 'x' || chars[1] == 'X') {
        let mut end = 2;
        while end < chars.len() && chars[end].is_ascii_hexdigit() {
            end += 1;
        }
        if end > 2 {
            return Some((end, chars[..end].iter().collect()));
        }
    }
    let mut end = 0;
    while end < chars.len() && (chars[end].is_ascii_digit() || chars[end] == '_') {
        end += 1;
    }
    if end == 0 {
        return None;
    }
    if chars.get(end) == Some(&'.') && chars.get(end + 1).is_some_and(|ch| ch.is_ascii_digit()) {
        end += 1;
        while end < chars.len() && chars[end].is_ascii_digit() {
            end += 1;
        }
    }
    if matches!(chars.get(end), Some('e') | Some('E')) {
        let mut at = end + 1;
        if matches!(chars.get(at), Some('+') | Some('-')) {
            at += 1;
        }
        let digits = at;
        while at < chars.len() && chars[at].is_ascii_digit() {
            at += 1;
        }
        if at > digits {
            end = at;
        }
    }
    Some((end, chars[..end].iter().collect()))
}

fn scan_ident(text: &str) -> Option<(usize, String)> {
    let mut chars = text.chars();
    let first = chars.next()?;
    if !(first.is_ascii_alphabetic() || first == '_' || first == '$') {
        return None;
    }
    let mut length = first.len_utf8();
    for ch in chars {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '$' {
            length += ch.len_utf8();
        } else {
            break;
        }
    }
    Some((length, text[..length].to_owned()))
}

fn push_token(out: &mut Vec<CodeToken>, kind: &str, text: String) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = out.last_mut() {
        if last.kind == kind {
            last.text.push_str(&text);
            return;
        }
    }
    out.push(CodeToken { kind: kind.to_owned(), text });
}

fn tokenize_line(line: &str, syntax: Syntax, in_block: &mut bool) -> Vec<CodeToken> {
    let chars: Vec<char> = line.chars().collect();
    let mut out: Vec<CodeToken> = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let rest: String = chars[index..].iter().collect();
        if *in_block {
            match rest.find("*/") {
                Some(end) => {
                    let consumed: String = rest[..end + 2].to_owned();
                    index += consumed.chars().count();
                    push_token(&mut out, "comment", consumed);
                    *in_block = false;
                    continue;
                }
                None => {
                    push_token(&mut out, "comment", rest);
                    break;
                }
            }
        }
        if syntax.block() && rest.starts_with("/*") {
            *in_block = true;
            continue;
        }
        if syntax.line_markers().iter().any(|marker| rest.starts_with(*marker)) {
            let preceded = index == 0 || chars[index - 1].is_whitespace();
            if !syntax.hash_after_space() || preceded {
                push_token(&mut out, "comment", rest);
                break;
            }
        }
        let ch = chars[index];
        if ch == '"' || ch == '\'' || ch == '`' {
            let mut end = index + 1;
            while end < chars.len() && chars[end] != ch {
                end += if chars[end] == '\\' { 2 } else { 1 };
            }
            let after: String = chars.iter().skip(end + 1).collect();
            let kind = if syntax.keys() && after.trim_start().starts_with(':') { "property" } else { "string" };
            let stop = (end + 1).min(chars.len());
            push_token(&mut out, kind, chars[index..stop].iter().collect());
            index = end + 1;
            continue;
        }
        let previous = if index > 0 { chars[index - 1] } else { ' ' };
        let word_adjacent = previous.is_ascii_alphanumeric() || previous == '_' || previous == '$';
        if !word_adjacent {
            if let Some((length, text)) = scan_number(&rest) {
                push_token(&mut out, "number", text);
                index += length;
                continue;
            }
        }
        if let Some((length, word)) = scan_ident(&rest) {
            let lookup = if syntax.caseless() { word.to_lowercase() } else { word.clone() };
            let keyword = syntax.keyword(&lookup);
            let call = !keyword && rest.get(length..).map(str::trim_start).is_some_and(|after| after.starts_with('('));
            push_token(
                &mut out,
                if keyword {
                    "keyword"
                } else if call {
                    "function"
                } else {
                    "plain"
                },
                word,
            );
            index += length;
            continue;
        }
        push_token(&mut out, "plain", ch.to_string());
        index += 1;
    }
    out
}

/// The code's lines as tokens: plain text (no language) comes back as one plain token per line.
pub fn highlight_code(text: &str, lang: &str) -> Vec<Vec<CodeToken>> {
    let key = lang.trim().to_lowercase();
    if key.is_empty() {
        return text
            .split('\n')
            .map(|line| vec![CodeToken { kind: "plain".to_owned(), text: line.to_owned() }])
            .collect();
    }
    if key == "diff" || key == "patch" {
        return text.split('\n').map(diff_tokens).collect();
    }
    let syntax = syntax_of(alias(&key));
    let mut in_block = false;
    text.split('\n').map(|line| tokenize_line(line, syntax, &mut in_block)).collect()
}

fn token_json(token: &CodeToken) -> Value {
    json!({ "kind": token.kind, "text": token.text })
}

fn segment_json(segment: &BarSegment) -> Value {
    json!({ "series": segment.series, "value": segment.value, "from": segment.from, "to": segment.to, "end": segment.end })
}

/// The state the card reads.
pub fn view() -> Value {
    let source = r#"{"type":"bar","title":"Sales","labels":["Mon","Tue"],"series":[{"name":"Online","values":[3,1]},{"name":"Store","values":[1,2]}],"stacked":true,"unit":"%"}"#;
    let spec = parse_chart(source).unwrap_or_default();
    let bars = bar_segments(&spec);
    let table = chart_table(&spec, "pt-BR", "Item", "Share");
    let pie = parse_chart(r#"{"type":"pie","title":"Where","labels":["A","B"],"series":[{"name":"","values":[3,1]}]}"#)
        .unwrap_or_default();
    let number =
        parse_chart(r#"{"type":"kpi","title":"Revenue","value":1234.5,"delta":"+8%","unit":"R$"}"#).unwrap_or_default();
    let json = format_json(r#"{"a":1,"b":[1,2]}"#).unwrap_or_default();
    let lines = highlight_code("const total = 3; // sum", "ts");
    json!({
        "headline": format!("{} labels · {} tokens", spec.labels.len(), lines.iter().map(Vec::len).sum::<usize>()),
        "tone": "accent",
        "icon": "chart.bar",
        "maxPoints": CHART_MAX_POINTS,
        "maxSeries": CHART_MAX_SERIES,
        "chart": {
            "kind": spec.kind,
            "title": spec.title,
            "labels": spec.labels,
            "series": spec.series.iter().map(|series| json!({ "name": series.name, "values": series.values })).collect::<Vec<_>>(),
            "unit": spec.unit,
            "stacked": spec.stacked,
            "vertical": spec.vertical,
        },
        "bars": bars.iter().map(|bars| bars.iter().map(segment_json).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "point": bar_point_text(&spec, 0, "pt-BR"),
        "shares": chart_shares(&pie),
        "table": { "header": table.header, "rows": table.rows },
        "value": {
            "percent": format_chart_value(15.0, Some("%"), "pt-BR"),
            "money": format_chart_value(1200.0, Some("R$"), "pt-BR"),
            "ms": format_chart_value(120.0, Some("ms"), "en-US"),
            "plain": format_chart_value(1234.5, None, "en-US"),
        },
        "number": { "value": number.value, "delta": number.delta, "unit": number.unit },
        "code": {
            "label": code_label("ts"),
            "unknown": code_label("brainfuck"),
            "path": code_lang_of_path("src/app.ts"),
            "noPath": code_lang_of_path("LICENSE"),
            "json": json,
            "isJson": is_json_lang(" JSON "),
            "lines": lines.iter().map(|line| line.iter().map(token_json).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "diff": diff_tokens("+added").iter().map(token_json).collect::<Vec<_>>(),
            "removed": diff_tokens("-old").iter().map(token_json).collect::<Vec<_>>(),
            "plain": highlight_code("hi", "").iter().map(|line| line.iter().map(token_json).collect::<Vec<_>>()).collect::<Vec<_>>(),
        },
        "line": format!("{} · {}", spec.labels.len(), lines.len()),
        "summary": [
            { "key": "labels", "value": spec.labels.len().to_string() },
            { "key": "series", "value": spec.series.len().to_string() },
            { "key": "tokens", "value": lines.iter().map(Vec::len).sum::<usize>().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_charts() {
        let bar = parse_chart(
            r#"{"type":"bar","title":"Sales","labels":["Mon","Tue"],"series":[{"name":"Online","values":[3,1]},{"name":"Store","values":[1,2]}],"stacked":true}"#,
        )
        .unwrap_or_default();
        assert_eq!(bar.kind, "bar");
        assert_eq!(bar.title, "Sales");
        assert_eq!(bar.labels, ["Mon", "Tue"]);
        assert_eq!(bar.series.len(), 2);
        assert!(bar.stacked);
        assert!(!bar.vertical);
        // its bars: side by side or stacked, on one scale
        let bars = bar_segments(&bar);
        assert_eq!(bars.len(), 2);
        assert_eq!(bars[0].len(), 2);
        assert_eq!(bars[0][0].value, 3.0);
        assert!((bars[0][0].from - 0.0).abs() < f64::EPSILON);
        assert!((bars[0][0].to - 0.75).abs() < f64::EPSILON);
        assert!(!bars[0][0].end);
        assert!((bars[0][1].from - 0.75).abs() < f64::EPSILON);
        assert!((bars[0][1].to - 1.0).abs() < f64::EPSILON);
        assert!(bars[0][1].end);
        assert!((bars[1][0].to - 0.25).abs() < f64::EPSILON);
        // a label's text and the table
        assert_eq!(bar_point_text(&bar, 0, "pt-BR"), "Mon · Online 3 · Store 1");
        let table = chart_table(&bar, "pt-BR", "Item", "Share");
        assert_eq!(table.header, ["Item", "Online", "Store"]);
        assert_eq!(table.rows[1], ["Tue", "1", "2"]);
        // a pie: one non-negative series that adds up, with its shares
        let pie = parse_chart(r#"{"type":"pie","title":"Where","labels":["A","B"],"series":[{"values":[3,1]}]}"#)
            .unwrap_or_default();
        assert_eq!(chart_shares(&pie), [0.75, 0.25]);
        let pie_table = chart_table(&pie, "pt-BR", "Item", "Share");
        assert_eq!(pie_table.header, ["Item", "Item", "Share"]);
        assert_eq!(pie_table.rows[0], ["A", "3", "75%"]);
        assert_eq!(parse_chart(r#"{"type":"pie","title":"x","labels":["A","B"],"series":[{"values":[-1,2]}]}"#), None);
        // a number block is its big value and its line
        let number =
            parse_chart(r#"{"type":"kpi","title":"Revenue","value":1234.5,"delta":"+8%"}"#).unwrap_or_default();
        assert_eq!(number.kind, "number");
        assert_eq!(number.value, Some(1234.5));
        assert_eq!(number.delta.as_deref(), Some("+8%"));
        // what can't be drawn honestly
        assert_eq!(parse_chart("nope"), None);
        assert_eq!(parse_chart(r#"{"type":"bar","title":""}"#), None);
        assert_eq!(parse_chart(r#"{"type":"bar","title":"x","labels":["a"]}"#), None);
        assert_eq!(parse_chart(r#"{"type":"bar","title":"x","labels":["a","b"],"series":[{"values":[1]}]}"#), None);
        assert_eq!(parse_chart(r#"{"type":"bar","title":"x","labels":["a","b"],"series":[{"values":[1,"2"]}]}"#), None);
        let many: Vec<String> = (0..25).map(|index| format!("\"l{index}\"")).collect();
        let over = format!(
            r#"{{"type":"bar","title":"x","labels":[{}],"series":[{{"values":[{}]}}]}}"#,
            many.join(","),
            vec!["1"; 25].join(",")
        );
        assert_eq!(parse_chart(&over), None);
        // values with their units and the locale's separators
        assert_eq!(format_chart_value(15.0, Some("%"), "pt-BR"), "15%");
        assert_eq!(format_chart_value(1200.0, Some("R$"), "pt-BR"), "R$ 1.200");
        assert_eq!(format_chart_value(1234.5, None, "en-US"), "1,234.5");
        assert_eq!(format_chart_value(6.7, Some("%"), "pt-BR"), "6,7%");
        assert_eq!(format_chart_value(120.0, Some("ms"), "en-US"), "120 ms");
        assert_eq!(format_chart_value(-3.25, None, "en-US"), "-3.25");
        // a stack with a negative part sits side by side instead
        let mixed = parse_chart(
            r#"{"type":"bar","title":"x","labels":["a","b"],"series":[{"values":[1,-1]},{"values":[1,2]}],"stacked":true}"#,
        )
        .unwrap_or_default();
        assert!(!mixed.stacked);
        let vertical = parse_chart(
            r#"{"type":"bar","title":"x","labels":["a","b"],"series":[{"values":[1,2]}],"orientation":"vertical"}"#,
        )
        .unwrap_or_default();
        assert!(vertical.vertical);
    }

    #[test]
    fn the_code() {
        // the language's name
        assert_eq!(code_label("ts"), "TypeScript");
        assert_eq!(code_label(" JSON "), "JSON");
        assert_eq!(code_label("brainfuck"), "brainfuck");
        assert_eq!(code_label(""), "");
        assert!(is_json_lang(" JSON "));
        assert!(!is_json_lang("json5"));
        // a file's language
        assert_eq!(code_lang_of_path("src/app.ts"), "ts");
        assert_eq!(code_lang_of_path("Dockerfile"), "dockerfile");
        assert_eq!(code_lang_of_path("db/Dockerfile.prod"), "prod");
        assert_eq!(code_lang_of_path("Makefile"), "sh");
        assert_eq!(code_lang_of_path(".bashrc"), "sh");
        assert_eq!(code_lang_of_path("LICENSE"), "");
        // plain text: one plain token per line
        let plain = highlight_code("hi\nthere", "");
        assert_eq!(plain.len(), 2);
        assert_eq!(plain[0][0].kind, "plain");
        // a TypeScript line: a keyword, a number, a comment
        let lines = highlight_code("const total = 3; // sum", "ts");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0][0].kind, "keyword");
        assert_eq!(lines[0][0].text, "const");
        assert!(lines[0].iter().any(|token| token.kind == "number" && token.text == "3"));
        assert_eq!(lines[0].last().map(|token| token.kind.as_str()), Some("comment"));
        // a call is a function, a string is a string
        let call = highlight_code("run(1)", "js");
        assert!(call[0].iter().any(|token| token.kind == "function" && token.text == "run"));
        let quoted = highlight_code("x = \"a\\\"b\"", "js");
        assert!(quoted[0].iter().any(|token| token.kind == "string" && token.text == "\"a\\\"b\""));
        // a block comment runs across lines
        let block = highlight_code("/* one\ntwo */ x", "js");
        assert_eq!(block[0][0].kind, "comment");
        assert_eq!(block[1][0].kind, "comment");
        assert_eq!(block[1][0].text, "two */");
        // a JSON object's keys are properties
        let json = highlight_code("{\"a\": 1}", "json");
        assert!(json[0].iter().any(|token| token.kind == "property" && token.text == "\"a\""));
        // a shell's "#" only after a space
        let shell = highlight_code("echo a#b # note", "sh");
        assert_eq!(shell[0].last().map(|token| token.text.as_str()), Some("# note"));
        // diff lines
        assert_eq!(diff_tokens("+added")[0].kind, "inserted");
        assert_eq!(diff_tokens("-old")[0].kind, "deleted");
        assert_eq!(diff_tokens("@@ -1 +1 @@")[0].kind, "comment");
        assert_eq!(diff_tokens("--- a/x")[0].kind, "plain");
        assert_eq!(highlight_code("+a\n-b", "diff")[0][0].kind, "inserted");
        // a JSON object as people read it
        let formatted = format_json(r#"{"a":1,"b":[1,2]}"#).unwrap_or_default();
        assert_eq!(formatted, "{\n  \"a\": 1,\n  \"b\": [\n    1,\n    2\n  ]\n}");
        assert_eq!(format_json("nope"), None);
        assert_eq!(format_json("[1,]"), None);
        assert_eq!(
            format_json("{\"a\": 12345678901234567890}").unwrap_or_default(),
            "{\n  \"a\": 12345678901234567890\n}"
        );
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["maxPoints"], 24);
        assert_eq!(state["chart"]["kind"], "bar");
        assert_eq!(state["chart"]["stacked"], true);
        assert_eq!(state["bars"][0][1]["end"], true);
        assert_eq!(state["point"], "Mon · Online 3 · Store 1");
        assert_eq!(state["shares"], json!([0.75, 0.25]));
        assert_eq!(state["table"]["header"][1], "Online");
        assert_eq!(state["value"]["money"], "R$ 1.200");
        assert_eq!(state["value"]["ms"], "120 ms");
        assert_eq!(state["number"]["value"], 1234.5);
        assert_eq!(state["code"]["label"], "TypeScript");
        assert_eq!(state["code"]["path"], "ts");
        assert_eq!(state["code"]["noPath"], "");
        assert_eq!(state["code"]["isJson"], true);
        assert_eq!(state["code"]["diff"][0]["kind"], "inserted");
        assert_eq!(state["code"]["plain"][0][0]["text"], "hi");
        assert_eq!(state["summary"][1]["key"], "series");
    }
}
