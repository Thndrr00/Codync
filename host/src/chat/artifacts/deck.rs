//! Decks: what makes an artifact a page or a deck, and the slides a publish carries. A deck is the same self-contained
//! HTML as a page; its manifest only tells the apps' viewers which slides exist and how to page through them, so an
//! artifact published before decks stays a page.

use anyhow::{Context as _, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The most slides one deck may have.
pub const MAX_SLIDES: usize = 200;
/// The longest slide title, in bytes.
const MAX_SLIDE_TITLE: usize = 200;

/// What an artifact is: one page the viewer scrolls, or a deck it pages through slide by slide.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ArtifactKind {
    #[default]
    Page,
    Deck,
}

/// One slide of a deck: the title its viewers list, and the speaker notes shown under it.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Slide {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// The kind a publish names (`kind`): none keeps `current`, and a new artifact with slides is a deck, else a page.
pub fn kind(value: Option<&Value>, current: Option<ArtifactKind>, has_slides: bool) -> Result<ArtifactKind> {
    match value.and_then(Value::as_str).map(str::trim).filter(|kind| !kind.is_empty()) {
        Some("page") => Ok(ArtifactKind::Page),
        Some("deck") => Ok(ArtifactKind::Deck),
        Some(other) => bail!("kind must be \"page\" or \"deck\", not \"{other}\""),
        None => Ok(current.unwrap_or(if has_slides { ArtifactKind::Deck } else { ArtifactKind::Page })),
    }
}

/// The slides a publish carries (`slides`): none keeps `current` for a deck. A page has none, and a deck needs at least
/// one.
pub fn slides(value: Option<&Value>, kind: ArtifactKind, current: Option<&[Slide]>) -> Result<Vec<Slide>> {
    if kind == ArtifactKind::Page {
        return Ok(Vec::new());
    }
    let slides = match value {
        None | Some(Value::Null) => current.unwrap_or_default().to_vec(),
        Some(Value::Array(items)) => parse(items)?,
        Some(_) => bail!("slides must be a list of slides, each with a title"),
    };
    ensure!(!slides.is_empty(), "a deck needs at least one slide");
    Ok(slides)
}

fn parse(items: &[Value]) -> Result<Vec<Slide>> {
    ensure!(items.len() <= MAX_SLIDES, "a deck can have at most {MAX_SLIDES} slides");
    items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let title = slide_title(item.get("title").and_then(Value::as_str).unwrap_or_default())
                .with_context(|| format!("slide {}", index + 1))?;
            let notes = item
                .get("notes")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|notes| !notes.is_empty())
                .map(str::to_owned);
            Ok(Slide { title, notes })
        })
        .collect()
}

fn slide_title(value: &str) -> Result<String> {
    let value = value.trim();
    ensure!(!value.is_empty() && value.len() <= MAX_SLIDE_TITLE, "a title of 1–{MAX_SLIDE_TITLE} bytes is required");
    ensure!(!value.chars().any(char::is_control), "a title can't hold control characters");
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_new_artifact_is_a_page_and_an_unknown_kind_is_refused() {
        assert_eq!(kind(None, None, false).unwrap(), ArtifactKind::Page);
        assert_eq!(kind(None, None, true).unwrap(), ArtifactKind::Deck, "a new artifact with slides is a deck");
        assert_eq!(kind(None, Some(ArtifactKind::Deck), false).unwrap(), ArtifactKind::Deck);
        assert_eq!(kind(Some(&json!("deck")), None, false).unwrap(), ArtifactKind::Deck);
        assert_eq!(kind(Some(&json!(" page ")), Some(ArtifactKind::Deck), true).unwrap(), ArtifactKind::Page);
        assert!(kind(Some(&json!("slideshow")), None, false).is_err());
    }

    #[test]
    fn a_deck_needs_a_title_for_every_slide() {
        let manifest = json!([
            {"title": "  Intro ", "notes": " Say hello "},
            {"title": "Numbers"},
        ]);
        assert_eq!(
            slides(Some(&manifest), ArtifactKind::Deck, None).unwrap(),
            [
                Slide { title: "Intro".into(), notes: Some("Say hello".into()) },
                Slide { title: "Numbers".into(), notes: None },
            ]
        );
        let blank = json!([{"title": "Intro"}, {"title": "  "}]);
        let error = slides(Some(&blank), ArtifactKind::Deck, None).unwrap_err();
        assert!(format!("{error:#}").contains("slide 2"), "the error names the slide");
        let long = json!([{"title": "x".repeat(MAX_SLIDE_TITLE + 1)}]);
        assert!(slides(Some(&long), ArtifactKind::Deck, None).is_err());
        assert!(slides(Some(&json!([])), ArtifactKind::Deck, None).is_err(), "a deck with no slides");
        assert!(slides(None, ArtifactKind::Deck, None).is_err(), "no manifest at all");
        assert!(slides(Some(&json!("one")), ArtifactKind::Deck, None).is_err());
    }

    #[test]
    fn a_publish_without_a_manifest_keeps_the_deck_and_a_page_has_none() {
        let current = [Slide { title: "Intro".into(), notes: None }];
        assert_eq!(slides(None, ArtifactKind::Deck, Some(&current)).unwrap(), current);
        assert!(slides(Some(&json!([{"title": "Intro"}])), ArtifactKind::Page, None).unwrap().is_empty());
        let many: Vec<Value> = (0..=MAX_SLIDES).map(|i| json!({"title": format!("Slide {i}")})).collect();
        assert!(slides(Some(&json!(many)), ArtifactKind::Deck, None).is_err());
    }
}
