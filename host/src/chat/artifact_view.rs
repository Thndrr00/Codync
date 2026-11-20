//! The artifact viewers' settings (`viewerPreferences`, `setViewerPreferences`), kept on this computer so
//! every app that shows an artifact follows the same choice. Today there is one: whether the viewer stills
//! the artifact's own animation and transitions (`*{animation:none!important;transition:none!important}`).
//!
//! The host only remembers the setting; each viewer injects it into its own frame, because the artifact is
//! another origin the app can't reach from outside. It is additive: an older host answers an unknown
//! method and an app keeps its built-in behavior.

use crate::store::Store;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

pub const METHODS: &[&str] = &["viewerPreferences", "setViewerPreferences"];

/// Where the choice lives, as one JSON object so later viewer settings share it.
const KEY: &str = "viewer.preferences";

/// Whether the viewers still motion, off unless the user turned it on.
pub fn reduced_motion(store: &Store) -> bool {
    preferences(store)["reducedMotion"].as_bool().unwrap_or(false)
}

fn preferences(store: &Store) -> Value {
    store.kv_get(KEY).and_then(|raw| serde_json::from_str(&raw).ok()).unwrap_or_else(|| json!({}))
}

/// `viewerPreferences {}` → `{reducedMotion}`; `setViewerPreferences {reducedMotion}` stores it and answers
/// the same shape.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    match method {
        "viewerPreferences" => Ok(json!({"reducedMotion": reduced_motion(store)})),
        "setViewerPreferences" => {
            let reduced_motion = b["reducedMotion"].as_bool().context("`reducedMotion` is required")?;
            let mut prefs = preferences(store);
            prefs["reducedMotion"] = json!(reduced_motion);
            store.kv_set(KEY, &serde_json::to_string(&prefs)?)?;
            Ok(json!({"reducedMotion": reduced_motion}))
        }
        other => bail!("unknown viewer preference method {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_is_stilled_only_when_the_computer_says_so() {
        let store = crate::store::tests::temp_store();
        assert_eq!(call(&store, "viewerPreferences", &json!({})).unwrap()["reducedMotion"], false);
        assert_eq!(
            call(&store, "setViewerPreferences", &json!({"reducedMotion": true})).unwrap()["reducedMotion"],
            true
        );
        assert!(reduced_motion(&store));
        assert_eq!(
            call(&store, "viewerPreferences", &json!({})).unwrap()["reducedMotion"],
            true,
            "the choice is remembered"
        );
        call(&store, "setViewerPreferences", &json!({"reducedMotion": false})).unwrap();
        assert!(!reduced_motion(&store));
    }

    #[test]
    fn a_missing_choice_and_an_unknown_method_are_handled() {
        let store = crate::store::tests::temp_store();
        store.kv_set(KEY, "not json").unwrap();
        assert!(!reduced_motion(&store), "a damaged value reads as the default");
        assert!(call(&store, "setViewerPreferences", &json!({})).is_err());
        assert!(call(&store, "viewerPreference", &json!({})).is_err());
    }
}
