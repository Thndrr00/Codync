#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/chart.ts` (Apache 2.0): charts in messages, an agent's ```chart block.
//!
//! The block's small JSON read and checked (data only, never code: anything off and the block shows as plain code); its
//! chart type (with `kpi` read as a number), its title, labels and series, each series' values matching the labels; a pie
//! or a number's own rules; a bar's orientation and stacking (a negative part has no place in a stack); a bar chart's
//! segments per label, side by side or stacked on one scale; what a bar or line chart says of one label; a number as a
//! chart writes it (15 → "15%", 1200 → "R$ 1.200", 6,7 → "6,7%", 120 → "120 ms"); a pie's shares; and the same data as a
//! table (the labels, one column per series, and the share for a pie).
//!
//! Reuses `bdots_localfmt::format_int` and `bdots_localfmt::decimal_sign`. Only `botInsights` uses this.

use serde_json::{Value, json};

use crate::bdots_localfmt::{decimal_sign, format_int};

/// Points per chart: past this, the data belongs in a Drive table.
pub const MAX_POINTS: usize = 24;

/// Series per chart at most.
pub const MAX_SERIES: usize = 3;

/// The most a title holds.
pub const TITLE_CHARS: usize = 120;

/// The most a label holds.
pub const LABEL_CHARS: usize = 60;

/// The most a unit holds.
pub const UNIT_CHARS: usize = 8;

/// The most a series' name holds.
const NAME_CHARS: usize = 40;

/// The most a subtitle holds.
const SUBTITLE_CHARS: usize = 160;

/// The most a delta line holds.
const DELTA_CHARS: usize = 60;

/// How a chart draws its data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartType {
    #[default]
    Bar,
    Line,
    Pie,
    Number,
}

impl ChartType {
    /// The word the type is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            ChartType::Bar => "bar",
            ChartType::Line => "line",
            ChartType::Pie => "pie",
            ChartType::Number => "number",
        }
    }

    /// A type read from its word; `kpi` reads as a number.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "bar" => Some(ChartType::Bar),
            "line" => Some(ChartType::Line),
            "pie" => Some(ChartType::Pie),
            "number" | "kpi" => Some(ChartType::Number),
            _ => None,
        }
    }
}

/// One series of a chart: its name and one value per label.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Series {
    pub name: String,
    pub values: Vec<f64>,
}

/// A chart, as the block writes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spec {
    pub kind: ChartType,
    pub title: String,
    pub subtitle: Option<String>,
    /// "%", "R$", "$", "€" or a short suffix ("ms", "h").
    pub unit: Option<String>,
    pub labels: Vec<String>,
    pub series: Vec<Series>,
    /// `number`: the big value and a line under it.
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
    pub series: usize,
    pub value: f64,
    pub from: f64,
    pub to: f64,
    /// The bar's free end: the top of its stack, or every bar side by side.
    pub end: bool,
}

/// A chart's data as a table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// A title, label or name as the block writes it: text trimmed and cut, or a number as text.
pub fn text_of(value: Option<&Value>, max: usize) -> Option<String> {
    match value? {
        Value::String(text) if !text.trim().is_empty() => {
            let trimmed = text.trim();
            Some(trimmed.chars().take(max).collect())
        }
        Value::Number(number) => Some(match number.as_i64() {
            Some(whole) => whole.to_string(),
            None => number.to_string(),
        }),
        _ => None,
    }
}

/// A chart's type as the block writes it, `kpi` included; none for a word it doesn't know.
pub fn kind_of(value: Option<&Value>) -> Option<ChartType> {
    ChartType::parse(value?.as_str()?)
}

/// A chart's labels, each as text; none when one isn't, or when there are too many.
pub fn labels_of(value: Option<&Value>) -> Option<Vec<String>> {
    let Some(list) = value.and_then(Value::as_array) else {
        return Some(Vec::new());
    };
    if list.len() > MAX_POINTS {
        return None;
    }
    list.iter().map(|label| text_of(Some(label), LABEL_CHARS)).collect()
}

/// A chart's series, each with one value per label; none when one doesn't fit, or when there are too many.
pub fn series_of(value: Option<&Value>, count: usize) -> Option<Vec<Series>> {
    let Some(list) = value.and_then(Value::as_array) else {
        return Some(Vec::new());
    };
    let mut series: Vec<Series> = Vec::new();
    for entry in list {
        if !entry.is_object() {
            return None;
        }
        let values = entry.get("values")?.as_array()?;
        if values.len() != count {
            return None;
        }
        let mut numbers: Vec<f64> = Vec::with_capacity(values.len());
        for value in values {
            numbers.push(value.as_f64().filter(|number| number.is_finite())?);
        }
        series.push(Series { name: text_of(entry.get("name"), NAME_CHARS).unwrap_or_default(), values: numbers });
    }
    if series.len() > MAX_SERIES {
        return None;
    }
    Some(series)
}

/// Whether a pie can be drawn honestly: one series, none of it negative, and something to share.
pub fn is_pie_ok(spec: &Spec) -> bool {
    let Some(first) = spec.series.first() else { return false };
    spec.series.len() == 1 && first.values.iter().all(|value| *value >= 0.0) && first.values.iter().sum::<f64>() > 0.0
}

/// Whether a bar chart stacks: several series, none of them negative.
pub fn stacked_ok(spec: &Spec) -> bool {
    spec.series.len() > 1 && spec.series.iter().all(|series| series.values.iter().all(|value| *value >= 0.0))
}

/// The block's JSON as a chart, or none when it isn't one we can draw honestly.
pub fn parse_chart(source: &str) -> Option<Spec> {
    let raw: Value = serde_json::from_str(source).ok()?;
    if !raw.is_object() {
        return None;
    }
    let kind = kind_of(raw.get("type"))?;
    let title = text_of(raw.get("title"), TITLE_CHARS)?;
    let labels = labels_of(raw.get("labels"))?;
    let series = series_of(raw.get("series"), labels.len())?;
    let mut spec = Spec {
        kind,
        title,
        subtitle: text_of(raw.get("subtitle"), SUBTITLE_CHARS),
        unit: text_of(raw.get("unit"), UNIT_CHARS),
        labels,
        series,
        ..Spec::default()
    };
    if kind == ChartType::Number {
        spec.value = Some(raw.get("value")?.as_f64().filter(|value| value.is_finite())?);
        spec.delta = text_of(raw.get("delta"), DELTA_CHARS);
        return Some(spec);
    }
    if spec.labels.len() < 2 || spec.series.is_empty() {
        return None;
    }
    if kind == ChartType::Pie && !is_pie_ok(&spec) {
        return None;
    }
    if kind == ChartType::Bar {
        spec.vertical = raw.get("vertical").and_then(Value::as_bool) == Some(true)
            || raw.get("orientation").and_then(Value::as_str) == Some("vertical");
        let asked = raw.get("stacked").and_then(Value::as_bool) == Some(true)
            || raw.get("layout").and_then(Value::as_str) == Some("stacked");
        spec.stacked = asked && stacked_ok(&spec);
    }
    Some(spec)
}

/// A part of a bar: a negative value draws as nothing.
pub fn part(value: f64) -> f64 {
    value.max(0.0)
}

/// A bar chart's bars per label: one per series, side by side (each from zero) or stacked (each where the last ended), on
/// one scale, the tallest stack or bar filling it. Negative values draw as nothing.
pub fn bar_segments(spec: &Spec) -> Vec<Vec<BarSegment>> {
    let ends: Vec<f64> = spec
        .labels
        .iter()
        .enumerate()
        .map(|(index, _)| {
            if spec.stacked {
                spec.series.iter().map(|series| part(series.values.get(index).copied().unwrap_or(0.0))).sum()
            } else {
                spec.series
                    .iter()
                    .map(|series| part(series.values.get(index).copied().unwrap_or(0.0)))
                    .fold(0.0, f64::max)
            }
        })
        .collect();
    let max = ends.iter().copied().fold(0.0, f64::max).max(0.0);
    let max = if max > 0.0 { max } else { 1.0 };
    spec.labels
        .iter()
        .enumerate()
        .map(|(index, _)| {
            let top = spec
                .series
                .iter()
                .enumerate()
                .filter(|(_, series)| part(series.values.get(index).copied().unwrap_or(0.0)) > 0.0)
                .map(|(at, _)| at)
                .next_back();
            let mut at = 0.0;
            spec.series
                .iter()
                .enumerate()
                .map(|(series_index, series)| {
                    let value = part(series.values.get(index).copied().unwrap_or(0.0));
                    let from = if spec.stacked { at } else { 0.0 };
                    at += value;
                    BarSegment {
                        series: series_index,
                        value: series.values.get(index).copied().unwrap_or(0.0),
                        from: from / max,
                        to: (from + value) / max,
                        end: !spec.stacked || Some(series_index) == top,
                    }
                })
                .collect()
        })
        .collect()
}

/// What a bar or line chart says of one label: its value, or each series' ("Mon · Online 3 · In store 1").
pub fn bar_point_text(spec: &Spec, index: usize, locale: &str) -> String {
    let one = spec.series.len() == 1;
    let mut parts: Vec<String> = Vec::new();
    for series in &spec.series {
        let value = format_chart_value(series.values.get(index).copied().unwrap_or(0.0), spec.unit.as_deref(), locale);
        parts.push(if one || series.name.is_empty() { value } else { format!("{} {value}", series.name) });
    }
    let mut all = vec![spec.labels.get(index).cloned().unwrap_or_default()];
    all.extend(parts);
    all.join(" · ")
}

/// How many fraction digits a value shows: two under ten, one from there up.
pub fn fraction_digits(value: f64) -> usize {
    if value.abs() < 10.0 { 2 } else { 1 }
}

/// A number with the locale's separators, at most `digits` fraction digits and no trailing zeros.
pub fn format_number(locale: &str, value: f64, digits: usize) -> String {
    let factor = 10_i64.pow(digits as u32);
    let scaled = (value.abs() * factor as f64).round() as i64;
    let whole = crate::bdots_localfmt::format_int(locale, (scaled / factor) as f64);
    let sign = if value < 0.0 { "-" } else { "" };
    let fraction = scaled % factor;
    if fraction == 0 || digits == 0 {
        return format!("{sign}{whole}");
    }
    let mut text = format!("{fraction:0width$}", width = digits);
    while text.ends_with('0') {
        text.pop();
    }
    text.insert(0, decimal_sign(locale));
    format!("{sign}{whole}{text}")
}

/// Whether a unit goes before its number.
pub fn is_prefix_unit(unit: &str) -> bool {
    ["R$", "US$", "$", "€", "£"].contains(&unit)
}

/// A value as a chart writes it: 15 → "15%", 1200 → "R$ 1.200", 6.7 → "6,7%" (pt-BR), 120 with "ms" → "120 ms".
pub fn format_chart_value(value: f64, unit: Option<&str>, locale: &str) -> String {
    let number = format_number(locale, value, fraction_digits(value));
    match unit {
        None | Some("") => number,
        Some("%") => format!("{number}%"),
        Some(unit) if is_prefix_unit(unit) => format!("{unit} {number}"),
        Some(unit) => format!("{number} {unit}"),
    }
}

/// A pie's shares, 0..1, in order.
pub fn chart_shares(spec: &Spec) -> Vec<f64> {
    let values = spec.series.first().map(|series| series.values.as_slice()).unwrap_or(&[]);
    let total: f64 = values.iter().sum();
    values.iter().map(|value| if total > 0.0 { value / total } else { 0.0 }).collect()
}

/// The same data as a table: the labels, then one column per series (and the share, for a pie).
pub fn chart_table(spec: &Spec, locale: &str, item: &str, share: &str) -> Table {
    let mut header: Vec<String> = vec![item.to_owned()]
        .into_iter()
        .chain(
            spec.series.iter().map(|series| if series.name.is_empty() { item.to_owned() } else { series.name.clone() }),
        )
        .collect();
    let shares = if spec.kind == ChartType::Pie { Some(chart_shares(spec)) } else { None };
    if shares.is_some() {
        header.push(share.to_owned());
    }
    let rows: Vec<Vec<String>> = spec
        .labels
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let mut row: Vec<String> = vec![label.clone()];
            row.extend(spec.series.iter().map(|series| {
                format_chart_value(series.values.get(index).copied().unwrap_or(0.0), spec.unit.as_deref(), locale)
            }));
            if let Some(shares) = &shares {
                let percent = (shares.get(index).copied().unwrap_or(0.0) * 1_000.0).round() / 10.0;
                row.push(format_chart_value(percent, Some("%"), locale));
            }
            row
        })
        .collect();
    Table { header, rows }
}

/// The state the card reads.
pub fn view() -> Value {
    let source = json!({
        "type": "bar",
        "title": "Ventas",
        "unit": "%",
        "labels": ["Lun", "Mar", "Mie"],
        "series": [
            { "name": "Online", "values": [1, 2, 3] },
            { "name": "Tienda", "values": [1, 1, 1] },
        ],
        "orientation": "vertical",
        "layout": "stacked",
    })
    .to_string();
    let spec = parse_chart(&source).unwrap_or_default();
    let segments = bar_segments(&spec);
    let pie_source = json!({
        "type": "pie",
        "title": "Reparto",
        "labels": ["A", "B"],
        "series": [{ "name": "", "values": [1, 3] }],
    })
    .to_string();
    let pie = parse_chart(&pie_source).unwrap_or_default();
    let number_source =
        json!({ "type": "kpi", "title": "MRR", "value": 1234.5, "unit": "R$", "delta": "+2%" }).to_string();
    let number = parse_chart(&number_source).unwrap_or_default();
    let table = chart_table(&pie, "es", "Item", "Parte");
    let bad = parse_chart("{").is_none();
    json!({
        "headline": format!("{} points · {} series", MAX_POINTS, MAX_SERIES),
        "tone": "accent",
        "icon": "chart.bar",
        "limits": { "points": MAX_POINTS, "series": MAX_SERIES, "title": TITLE_CHARS, "label": LABEL_CHARS, "unit": UNIT_CHARS },
        "spec": {
            "kind": spec.kind.as_str(),
            "title": spec.title,
            "unit": spec.unit,
            "vertical": spec.vertical,
            "stacked": spec.stacked,
            "labels": spec.labels,
            "series": spec.series.iter().map(|series| json!({ "name": series.name, "values": series.values })).collect::<Vec<_>>(),
        },
        "segments": segments.iter().map(|bars| bars.iter().map(|bar| json!({
            "series": bar.series,
            "value": bar.value,
            "from": bar.from,
            "to": bar.to,
            "end": bar.end,
        })).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "point": bar_point_text(&spec, 2, "es"),
        "values": [
            format_chart_value(15.0, Some("%"), "es"),
            format_chart_value(1200.0, Some("R$"), "es"),
            format_chart_value(6.7, Some("%"), "pt-BR"),
            format_chart_value(120.0, Some("ms"), "es"),
            format_chart_value(-3.5, None, "es"),
        ],
        "shares": chart_shares(&pie),
        "table": { "header": table.header, "rows": table.rows },
        "number": { "kind": number.kind.as_str(), "value": number.value, "unit": number.unit, "delta": number.delta },
        "checks": {
            "bad": bad,
            "pie": is_pie_ok(&pie),
            "stacked": stacked_ok(&spec),
            "digits": [fraction_digits(9.5), fraction_digits(10.0)],
            "prefix": [is_prefix_unit("$"), is_prefix_unit("ms")],
        },
        "line": format!("{} · {}", spec.title, spec.labels.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(kind: ChartType, labels: &[&str], series: &[(&str, &[f64])]) -> Spec {
        Spec {
            kind,
            title: "T".to_owned(),
            labels: labels.iter().map(|label| (*label).to_owned()).collect(),
            series: series
                .iter()
                .map(|(name, values)| Series { name: (*name).to_owned(), values: values.to_vec() })
                .collect(),
            ..Spec::default()
        }
    }

    #[test]
    fn the_spec() {
        // a chart's JSON read, with kpi as a number
        let source = json!({
            "type": "line",
            "title": " Ventas ",
            "subtitle": "Mes",
            "unit": "%",
            "labels": ["Lun", "Mar"],
            "series": [{ "name": "Online", "values": [1, 2] }],
        })
        .to_string();
        let read = parse_chart(&source).unwrap_or_default();
        assert_eq!(read.kind, ChartType::Line);
        assert_eq!(read.title, "Ventas");
        assert_eq!(read.subtitle.as_deref(), Some("Mes"));
        assert_eq!(read.unit.as_deref(), Some("%"));
        assert_eq!(read.labels, ["Lun", "Mar"]);
        assert_eq!(read.series[0].name, "Online");
        assert_eq!(read.series[0].values, [1.0, 2.0]);
        let kpi = json!({ "type": "kpi", "title": "MRR", "value": 12.5, "delta": "+1" }).to_string();
        let read = parse_chart(&kpi).unwrap_or_default();
        assert_eq!(read.kind, ChartType::Number);
        assert_eq!(read.value, Some(12.5));
        assert_eq!(read.delta.as_deref(), Some("+1"));
        // anything off stays plain code
        assert_eq!(parse_chart("{"), None);
        assert_eq!(parse_chart("[]"), None);
        assert_eq!(parse_chart(&json!({ "type": "nope", "title": "T" }).to_string()), None);
        assert_eq!(parse_chart(&json!({ "type": "bar", "title": "" }).to_string()), None);
        assert_eq!(parse_chart(&json!({ "type": "bar", "title": "T", "labels": [null] }).to_string()), None);
        assert_eq!(parse_chart(&json!({ "type": "number", "title": "T" }).to_string()), None);
        assert_eq!(
            parse_chart(
                &json!({ "type": "line", "title": "T", "labels": ["a", "b"], "series": [{ "values": [1] }] })
                    .to_string()
            ),
            None
        );
        assert_eq!(
            parse_chart(
                &json!({ "type": "line", "title": "T", "labels": ["a", "b"], "series": [{ "values": [1, "x"] }] })
                    .to_string()
            ),
            None
        );
        assert_eq!(
            parse_chart(&json!({ "type": "line", "title": "T", "labels": ["a", "b"], "series": [] }).to_string()),
            None
        );
        let one_label =
            json!({ "type": "line", "title": "T", "labels": ["a"], "series": [{ "values": [1] }] }).to_string();
        assert_eq!(parse_chart(&one_label), None);
        // a chart's type, labels and series
        assert_eq!(ChartType::parse("kpi"), Some(ChartType::Number));
        assert_eq!(ChartType::parse("nope"), None);
        assert_eq!(ChartType::Pie.as_str(), "pie");
        assert_eq!(labels_of(Some(&json!([1, "b"]))), Some(vec!["1".to_owned(), "b".to_owned()]));
        assert_eq!(labels_of(None), Some(Vec::new()));
        assert_eq!(labels_of(Some(&json!(vec!["a"; MAX_POINTS + 1]))), None);
        assert_eq!(series_of(Some(&json!([{ "name": 2, "values": [1.5, -2] }])), 2).unwrap_or_default()[0].name, "2");
        assert_eq!(
            series_of(
                Some(&json!([{ "values": [1, 2] }, { "values": [3, 4] }, { "values": [5, 6] }, { "values": [7, 8] }])),
                2
            ),
            None
        );
        assert_eq!(series_of(Some(&json!("nope")), 2), Some(Vec::new()));
        // a pie's rules
        assert!(is_pie_ok(&spec(ChartType::Pie, &["a", "b"], &[("", &[1.0, 3.0])])));
        assert!(!is_pie_ok(&spec(ChartType::Pie, &["a", "b"], &[("", &[-1.0, 3.0])])));
        assert!(!is_pie_ok(&spec(ChartType::Pie, &["a", "b"], &[("", &[0.0, 0.0])])));
        assert!(!is_pie_ok(&spec(ChartType::Pie, &["a", "b"], &[("a", &[1.0, 2.0]), ("b", &[1.0, 2.0])])));
        assert!(!is_pie_ok(&spec(ChartType::Pie, &[], &[])));
        // a bar's orientation and stacking, and a negative part keeping it side by side
        let source = json!({
            "type": "bar",
            "title": "T",
            "labels": ["a", "b"],
            "series": [{ "values": [1, 2] }, { "values": [3, 4] }],
            "vertical": true,
            "stacked": true,
        })
        .to_string();
        let read = parse_chart(&source).unwrap_or_default();
        assert!(read.vertical);
        assert!(read.stacked);
        let negative = json!({
            "type": "bar",
            "title": "T",
            "labels": ["a", "b"],
            "series": [{ "values": [1, 2] }, { "values": [-3, 4] }],
            "stacked": true,
        })
        .to_string();
        assert!(!parse_chart(&negative).unwrap_or_default().stacked);
    }

    #[test]
    fn the_bars() {
        // stacked: each part where the last ended, the tallest stack filling the scale
        let stacked = Spec {
            stacked: true,
            ..spec(ChartType::Bar, &["a", "b", "c"], &[("", &[1.0, 2.0, 3.0]), ("", &[1.0, 1.0, 1.0])])
        };
        let bars = bar_segments(&stacked);
        assert_eq!(bars.len(), 3);
        assert_eq!((bars[0][0].from, bars[0][0].to), (0.0, 0.25));
        assert_eq!((bars[0][1].from, bars[0][1].to), (0.25, 0.5));
        assert!(!bars[0][0].end);
        assert!(bars[0][1].end);
        assert_eq!(bars[2][1].to, 1.0);
        assert_eq!(bars[2][1].value, 1.0);
        // side by side: each from zero, the tallest bar filling the scale
        let side = spec(ChartType::Bar, &["a"], &[("", &[1.0]), ("", &[3.0])]);
        let bars = bar_segments(&side);
        assert_eq!(bars[0][0].from, 0.0);
        assert_eq!((bars[0][1].to * 1_000.0).round() / 1_000.0, 1.0);
        assert!((bars[0][0].to - 0.333).abs() < 0.001);
        assert!(bars[0][0].end && bars[0][1].end);
        // a negative value draws as nothing, and an empty chart still scales
        let negative = spec(ChartType::Bar, &["a"], &[("", &[-5.0])]);
        let bars = bar_segments(&negative);
        assert_eq!((bars[0][0].from, bars[0][0].to), (0.0, 0.0));
        assert_eq!(bars[0][0].value, -5.0);
        assert!(bar_segments(&spec(ChartType::Bar, &[], &[])).is_empty());
        assert_eq!(part(-2.0), 0.0);
        assert_eq!(part(2.0), 2.0);
        // what a bar or line chart says of one label
        let two = spec(ChartType::Bar, &["Lun", "Mar"], &[("Online", &[3.0, 5.0]), ("Tienda", &[1.0, 2.0])]);
        assert_eq!(bar_point_text(&two, 1, "es"), "Mar · Online 5 · Tienda 2");
        let one = spec(ChartType::Bar, &["Lun"], &[("", &[3.0])]);
        assert_eq!(bar_point_text(&one, 0, "es"), "Lun · 3");
        assert_eq!(bar_point_text(&two, 9, "es"), " · Online 0 · Tienda 0");
    }

    #[test]
    fn the_values() {
        // a number as a chart writes it
        assert_eq!(format_chart_value(15.0, Some("%"), "es"), "15%");
        assert_eq!(format_chart_value(1200.0, Some("R$"), "es"), "R$ 1.200");
        assert_eq!(format_chart_value(6.7, Some("%"), "pt-BR"), "6,7%");
        assert_eq!(format_chart_value(6.7, Some("%"), "en-US"), "6.7%");
        assert_eq!(format_chart_value(120.0, Some("ms"), "es"), "120 ms");
        assert_eq!(format_chart_value(-3.5, None, "es"), "-3,5");
        assert_eq!(format_chart_value(10.0, None, "es"), "10");
        assert_eq!(format_chart_value(0.0, Some("$"), "en-US"), "$ 0");
        assert_eq!(format_number("en-US", 1234.56, 1), "1,234.6");
        assert_eq!(format_number("es", 9.999, 2), "10");
        assert_eq!(format_number("es", 0.25, 2), "0,25");
        assert_eq!(fraction_digits(9.5), 2);
        assert_eq!(fraction_digits(10.0), 1);
        assert!(is_prefix_unit("€"));
        assert!(!is_prefix_unit("ms"));
        // a pie's shares and the same data as a table
        let pie = spec(ChartType::Pie, &["A", "B"], &[("", &[1.0, 3.0])]);
        assert_eq!(chart_shares(&pie), [0.25, 0.75]);
        assert_eq!(chart_shares(&spec(ChartType::Pie, &["A"], &[("", &[0.0])])), [0.0]);
        let table = chart_table(&pie, "es", "Item", "Parte");
        assert_eq!(table.header, ["Item", "Parte"]);
        assert_eq!(table.rows[0], ["A", "1", "25%"]);
        assert_eq!(table.rows[1], ["B", "3", "75%"]);
        let bar = spec(ChartType::Bar, &["A"], &[("Online", &[1.0]), ("", &[2.0])]);
        let table = chart_table(&bar, "es", "Item", "Parte");
        assert_eq!(table.header, ["Item", "Online", "Item"]);
        assert_eq!(table.rows[0], ["A", "1", "2"]);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["points"], 24);
        assert_eq!(state["limits"]["series"], 3);
        assert_eq!(state["spec"]["kind"], "bar");
        assert_eq!(state["spec"]["title"], "Ventas");
        assert_eq!(state["spec"]["vertical"], true);
        assert_eq!(state["spec"]["stacked"], true);
        assert_eq!(
            state["segments"][0][0],
            json!({ "series": 0, "value": 1.0, "from": 0.0, "to": 0.25, "end": false })
        );
        assert_eq!(state["segments"][0][1], json!({ "series": 1, "value": 1.0, "from": 0.25, "to": 0.5, "end": true }));
        assert_eq!(state["segments"][2][1]["to"], 1.0);
        assert_eq!(state["point"], "Mie · Online 3% · Tienda 1%");
        assert_eq!(state["values"], json!(["15%", "R$ 1.200", "6,7%", "120 ms", "-3,5"]));
        assert_eq!(state["shares"], json!([0.25, 0.75]));
        assert_eq!(state["table"]["header"], json!(["Item", "Parte"]));
        assert_eq!(state["table"]["rows"][0], json!(["A", "1", "25%"]));
        assert_eq!(state["number"]["kind"], "number");
        assert_eq!(state["number"]["value"], 1234.5);
        assert_eq!(state["number"]["delta"], "+2%");
        assert_eq!(state["checks"]["bad"], true);
        assert_eq!(state["checks"]["pie"], true);
        assert_eq!(state["checks"]["stacked"], true);
        assert_eq!(state["checks"]["digits"], json!([2, 1]));
        assert_eq!(state["checks"]["prefix"], json!([true, false]));
        assert_eq!(state["line"], "Ventas · 3");
    }
}
