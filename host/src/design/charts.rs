//! Chart presets (`chartPresets`): the shapes a bot starts a chart from, with the sections the
//! artifact should carry and which design tokens color them. Static data only: a preset changes what
//! the bot makes, never what a saved bot means, and no client has to know the list.

use anyhow::{Result, bail};
use serde::Serialize;
use serde_json::{Value, json};

pub const METHODS: &[&str] = &["chartPresets"];

/// The tokens a chart of this preset reads: names, not colors, so it follows the bot's system.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tokens {
    /// The first series, the accent or the one number a KPI shows.
    pub series: &'static str,
    /// A second series or the comparison value.
    pub series_alt: &'static str,
    /// The ground a chart sits on.
    pub surface: &'static str,
    /// Rules and grid lines.
    pub grid: &'static str,
    /// Axis labels, captions and the table's header text.
    pub label: &'static str,
    /// The most series one chart should draw before the rest collapse into "Other".
    pub max_series: u32,
}

const TOKENS: Tokens = Tokens {
    series: "color-accent",
    series_alt: "color-text-secondary",
    surface: "color-surface",
    grid: "color-border",
    label: "color-text-secondary",
    max_series: 5,
};

/// One preset: what it is called, when to reach for it, what the artifact should contain and the tokens
/// it reads.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    /// When this preset fits, in one sentence.
    pub r#use: &'static str,
    /// The sections the chart should contain, in order.
    pub outline: &'static [&'static str],
    pub tokens: Tokens,
}

/// The presets this host ships.
pub const PRESETS: &[Preset] = &[
    Preset {
        id: "bar",
        name: "Bar chart",
        r#use: "Compare a handful of named things at one moment, when the labels matter more than the trend.",
        outline: &[
            "Title: what is compared and the unit",
            "One bar per category, ordered by value unless the order itself means something",
            "Value at the bar's end, and the category under the axis",
            "A single baseline at zero; no grid beyond it",
        ],
        tokens: TOKENS,
    },
    Preset {
        id: "line",
        name: "Line chart",
        r#use: "Show how one measure moved over time, and whether a change stuck.",
        outline: &[
            "Title: the measure, the range and the unit",
            "Time on the x axis with regular ticks, value on the y axis from zero",
            "One line per series, at most the token's max, the primary series first",
            "Mark the latest point and any announced change",
            "Caption: the one sentence the line proves",
        ],
        tokens: TOKENS,
    },
    Preset {
        id: "area",
        name: "Area chart",
        r#use: "Show volume over time when the total matters as much as the direction.",
        outline: &[
            "Title: the volume, the range and the unit",
            "A filled area from zero, one fill per series, the primary series on top",
            "Mark the latest point with its value",
            "Keep the fill quiet: it reads as ground, not as a second chart",
        ],
        tokens: TOKENS,
    },
    Preset {
        id: "donut",
        name: "Donut chart",
        r#use: "Show how a whole splits into a few parts, when the parts are the point and the total is known.",
        outline: &[
            "Title: the whole being split",
            "At most the token's max slices, the rest as Other, ordered largest first",
            "The total in the middle with its unit",
            "A legend with each part's value and share",
        ],
        tokens: TOKENS,
    },
    Preset {
        id: "kpi",
        name: "KPI tile",
        r#use: "Put one number in front of the reader, with just enough context to trust it.",
        outline: &[
            "The number, large, with its unit",
            "A label saying what the number is",
            "A comparison: the change, the period or the target",
            "A footnote naming the source and the moment measured",
        ],
        tokens: TOKENS,
    },
    Preset {
        id: "sparkline",
        name: "Sparkline",
        r#use: "Add a sense of direction inside a sentence, a table row or a tile where a full chart would not fit.",
        outline: &[
            "One line, no axes, no labels",
            "Mark the last point only",
            "Pair it with the current value and the period it covers",
            "Keep it at the row's text height",
        ],
        tokens: TOKENS,
    },
    Preset {
        id: "heatmap",
        name: "Heatmap",
        r#use: "Show where two dimensions meet often or run hot, such as hour by weekday.",
        outline: &[
            "Title: the two dimensions and the measure",
            "A regular grid, one cell per pair, ordered as the reader thinks of them",
            "A single hue stepped from quiet to strong, with a legend and its range",
            "The exact value in a cell on hover, or in the cell when the grid is small",
        ],
        tokens: TOKENS,
    },
    Preset {
        id: "table",
        name: "Table",
        r#use: "Give exact values across several columns, when the reader will scan, sort or copy them.",
        outline: &[
            "Title: what the rows are",
            "A header row with each column's unit",
            "Right-align numbers, left-align text, and keep row rules quiet",
            "A total or summary row when the column adds up",
            "Under 12px text: fewer columns, not smaller type",
        ],
        tokens: TOKENS,
    },
];

/// `chartPresets {}` → the presets, each with its outline and token hint.
pub fn call(method: &str, _b: &Value) -> Result<Value> {
    if method != "chartPresets" {
        bail!("unknown chart preset method {method}");
    }
    Ok(json!({"presets": PRESETS}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_catalog_has_eight_unique_presets_each_with_an_outline_and_token_hint() {
        assert_eq!(PRESETS.len(), 8);
        let mut ids = HashSet::new();
        for preset in PRESETS {
            assert!(ids.insert(preset.id), "duplicate id {}", preset.id);
            assert!(!preset.name.trim().is_empty());
            assert!(!preset.r#use.trim().is_empty());
            assert!(!preset.outline.is_empty(), "{} has no outline", preset.id);
            assert!(preset.outline.iter().all(|line| !line.trim().is_empty()));
            assert!(preset.tokens.series.starts_with("color-"));
            assert!(preset.tokens.max_series >= 2);
        }
        assert!(ids.contains("bar") && ids.contains("table"), "the common shapes ship");
    }

    #[test]
    fn the_api_lists_every_preset() {
        let answer = call("chartPresets", &json!({})).expect("presets");
        let listed = answer["presets"].as_array().expect("presets");
        assert_eq!(listed.len(), PRESETS.len());
        assert_eq!(listed[0]["id"], "bar");
        assert!(listed[0]["tokens"]["series"].as_str().is_some());
        assert!(call("chartPresetsExtra", &json!({})).is_err());
    }
}
