//! Checks before a bot's enabled skill selection changes: a compare-and-swap after a slow import,
//! and the ownership rule that keeps a personal skill on its author's bots.

use crate::store::BotConfig;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

pub(super) fn check(store: &crate::store::Store, cfg: &BotConfig, patch: &Value) -> Result<()> {
    if let Some(expected) = patch.get("ifSkills") {
        let expected: Vec<String> =
            serde_json::from_value(expected.clone()).context("ifSkills must contain skill ids")?;
        ensure!(cfg.skills == expected, "The enabled skills changed; read the bot again before improving its skill");
    }
    if let Some(asked) = patch.get("skills") {
        let asked: Vec<String> =
            serde_json::from_value(asked.clone()).context("`skills` must be a list of skill ids")?;
        // The person the bot will have once the patch is saved, not the one it has now.
        let person = match patch.get("person") {
            Some(person) => person.as_str().map(str::to_owned),
            None => cfg.person.clone(),
        };
        for skill in crate::market::skills(store).iter().filter(|skill| asked.contains(&skill.id)) {
            crate::market::ensure_usable(store, skill, person.as_deref())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn bot(id: &str, person: Option<&str>) -> BotConfig {
        serde_json::from_value(json!({"id": id, "name": id, "backend": "hermes", "person": person})).unwrap()
    }

    fn store() -> crate::store::Store {
        let store = crate::store::Store::open(std::path::Path::new(":memory:")).unwrap();
        for cfg in [bot("owner-bot", None), bot("ana-bot", Some("ana"))] {
            store.save_bot(&cfg).unwrap();
        }
        store
            .kv_set(
                "skills",
                &json!([
                    {"id": "mine", "name": "Mine", "source": "custom", "writtenBy": "ana-bot"},
                    {"id": "shared", "name": "Shared", "source": "custom"}
                ])
                .to_string(),
            )
            .unwrap();
        store
    }

    #[test]
    fn hermes_skill_replacement_cannot_overwrite_a_new_selection() {
        let mut cfg: BotConfig =
            serde_json::from_value(json!({"id":"a","name":"A","backend":"hermes","skills":["original"]})).unwrap();
        let patch = json!({"ifSkills":["original"],"skills":["improved"]});
        check(&store(), &cfg, &patch).unwrap();
        cfg.skills.push("user-selected".into());
        assert!(check(&store(), &cfg, &patch).is_err());
        cfg.skills.clear();
        assert!(check(&store(), &cfg, &patch).is_err());
    }

    #[test]
    fn a_personal_skill_cannot_attach_to_another_persons_bot() {
        let store = store();
        let owner = bot("owner-bot", None);
        let ana = bot("ana-bot", Some("ana"));
        assert!(check(&store, &owner, &json!({"id": "owner-bot", "skills": ["shared", "mine"]})).is_err());
        check(&store, &ana, &json!({"id": "ana-bot", "skills": ["shared", "mine"]})).unwrap();
        // Moving the bot to another person with the skill on is refused too.
        assert!(check(&store, &ana, &json!({"id": "ana-bot", "person": null, "skills": ["shared", "mine"]})).is_err());
    }
}
