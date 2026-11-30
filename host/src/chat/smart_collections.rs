//! Live artifact collections. Rules run on the host over the requesting Library's visible artifacts.
use super::{artifacts::Artifact, collections::Collection};
use anyhow::{Context, Result, bail, ensure};

#[derive(Debug)]
pub(super) enum Rule {
    Bot(String),
    Tag(String),
    State(super::artifacts::Approval),
    Kind(String),
    After(i64),
    Before(i64),
}

pub(super) fn parse(text: &str) -> Result<Vec<Rule>> {
    ensure!(!text.trim().is_empty() && text.len() <= 1000, "A smart collection needs 1–1000 bytes of rules.");
    text.split_whitespace()
        .map(|token| {
            let (key, value) =
                token.split_once(':').context("Use bot:, tag:, state:, kind:, after: or before: rules.")?;
            ensure!(!value.is_empty(), "Every collection rule needs a value.");
            Ok(match key {
                "bot" => Rule::Bot(value.into()),
                "tag" => Rule::Tag(value.replace('_', " ")),
                "state" => Rule::State(
                    serde_json::from_value(serde_json::json!(value)).context("Unknown artifact approval state.")?,
                ),
                "kind" => {
                    ensure!(matches!(value, "page" | "deck"), "Artifact kind must be page or deck.");
                    Rule::Kind(value.into())
                }
                "after" | "before" => {
                    let date = chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")
                        .context("Collection dates must be YYYY-MM-DD.")?;
                    let at =
                        date.and_hms_opt(0, 0, 0).context("Invalid collection date.")?.and_utc().timestamp_millis();
                    if key == "after" { Rule::After(at) } else { Rule::Before(at) }
                }
                _ => bail!("Use bot:, tag:, state:, kind:, after: or before: rules."),
            })
        })
        .collect()
}

pub(super) fn matches(rules: &[Rule], artifact: &Artifact, collections: &[Collection]) -> bool {
    rules.iter().all(|rule| match rule {
        Rule::Bot(bot) => artifact.bot_id == *bot,
        // Existing manual collection names are labels; live collections cannot recursively label each other.
        Rule::Tag(tag) => {
            collections.iter().any(|c| c.rules.is_none() && c.name == *tag && c.artifact_ids.contains(&artifact.id))
        }
        Rule::State(state) => artifact.approval == *state,
        Rule::Kind(kind) => {
            serde_json::to_value(artifact.kind).ok().as_ref().and_then(serde_json::Value::as_str) == Some(kind.as_str())
        }
        Rule::After(at) => artifact.updated_at >= *at,
        Rule::Before(at) => artifact.updated_at < *at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rules_validate_states_dates_and_kinds_instead_of_ignoring_mistakes() {
        assert!(
            parse("bot:alice tag:Brand_assets state:changes_requested kind:page after:2026-01-01 before:2027-01-01")
                .is_ok()
        );
        for bad in ["", "state:done", "kind:pdf", "after:yesterday", "after:2026-02-30", "unknown:value", "bot:"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
