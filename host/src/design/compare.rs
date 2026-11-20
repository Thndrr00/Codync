//! Two design systems side by side (`compareSystems`): one brief, made into a ready prompt for each of
//! two systems so the user can send both to a bot and compare what comes back. Nothing is rendered and
//! nothing is generated here; the prompt is the whole feature.

use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

pub const METHODS: &[&str] = &["compareSystems"];

/// The prompt for one side: the shared brief, then what that system teaches.
pub fn prompt(brief: &str, name: &str, system_brief: &str) -> String {
    format!("{brief}\n\nFollow the {name} design system:\n{system_brief}")
}

/// `compareSystems {brief, a, b}` → `{brief, a: {systemId, name, prompt}, b: {...}}`, where the two prompts
/// carry the same brief and their own system's.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    if method != "compareSystems" {
        bail!("unknown comparison method {method}");
    }
    let brief = b["brief"].as_str().map(str::trim).filter(|brief| !brief.is_empty()).context("`brief` is required")?;
    ensure!(brief.len() <= crate::design::MAX_BRIEF, "the brief is at most {} KB", crate::design::MAX_BRIEF / 1024);
    let side = |key: &str| -> Result<Value> {
        let id = b[key]
            .as_str()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .with_context(|| format!("`{key}` is required"))?;
        let name = crate::design::name_of(store, id).with_context(|| format!("unknown design system {id}"))?;
        let system_brief = crate::design::brief_of(store, id).with_context(|| format!("unknown design system {id}"))?;
        Ok(json!({"systemId": id, "name": name, "prompt": prompt(brief, &name, &system_brief)}))
    };
    Ok(json!({"brief": brief, "a": side("a")?, "b": side("b")?}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prompt_is_the_brief_then_the_system() {
        assert_eq!(
            prompt("A pricing page", "Terminal", "Terminal brief."),
            "A pricing page\n\nFollow the Terminal design system:\nTerminal brief."
        );
        assert!(prompt("x", "A", "one").starts_with("x\n"));
    }

    #[test]
    fn both_sides_share_the_brief_and_each_follows_its_own_system() {
        let store = crate::store::tests::temp_store();
        let answer =
            call(&store, "compareSystems", &json!({"brief": "A landing page", "a": "terminal", "b": "editorial"}))
                .expect("a comparison");
        let terminal = crate::design::brief_of(&store, "terminal").expect("terminal");
        let editorial = crate::design::brief_of(&store, "editorial").expect("editorial");
        let a = answer["a"]["prompt"].as_str().expect("a prompt");
        let other = answer["b"]["prompt"].as_str().expect("b prompt");
        for text in [a, other] {
            assert!(text.starts_with("A landing page\n\nFollow the "), "{text}");
        }
        assert!(a.contains(&terminal) && !a.contains(&editorial), "each prompt carries its own system");
        assert!(other.contains(&editorial) && !other.contains(&terminal));
        assert_eq!(
            (answer["a"]["systemId"].as_str(), answer["b"]["systemId"].as_str()),
            (Some("terminal"), Some("editorial"))
        );
    }

    #[test]
    fn a_brief_and_two_known_systems_are_required() {
        let store = crate::store::tests::temp_store();
        assert!(call(&store, "compareSystems", &json!({"a": "terminal", "b": "editorial"})).is_err());
        assert!(call(&store, "compareSystems", &json!({"brief": "  ", "a": "terminal", "b": "editorial"})).is_err());
        assert!(
            call(&store, "compareSystems", &json!({"brief": "Page", "a": "terminal", "b": "ghost"})).is_err(),
            "an unknown system is refused"
        );
        assert!(call(&store, "compareSystems!", &json!({})).is_err());
    }
}
