//! Forms inside an artifact: a checkout, a sign-up, a short survey. The page posts
//! `{type: "codync:form", values}` to its viewer; the viewer sends those values to the artifact's bot
//! as the user's own message (`send` with `form`), and the bot reads them as a tagged line before the
//! message's text.
//!
//! The host keeps the shape small and flat on purpose: one object of scalar values, no nested
//! documents, no HTML. A form is a message, not a data channel, so it is capped like one.

use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value};

/// The most bytes a form may take on the wire (its JSON, not the whole message).
pub const MAX_BYTES: usize = 16 * 1024;
/// The most fields one form may carry.
pub const MAX_FIELDS: usize = 40;
/// The longest text one field may hold.
pub const MAX_TEXT: usize = 2000;

/// `form` from `send`: one object of scalar values, or `None` when it wasn't sent.
pub fn parse(value: Option<&Value>) -> Result<Option<Value>> {
    let Some(value) = value.filter(|value| !value.is_null()) else { return Ok(None) };
    let object = value.as_object().context("`form` must be an object of field values")?;
    ensure!(!object.is_empty(), "`form` can't be empty");
    ensure!(object.len() <= MAX_FIELDS, "a form can hold at most {MAX_FIELDS} fields");
    let mut clean = Map::with_capacity(object.len());
    for (name, value) in object {
        let name = name.trim();
        ensure!(!name.is_empty(), "a form field needs a name");
        ensure!(name.chars().count() <= 200, "a form field's name is too long");
        ensure!(!name.chars().any(char::is_control), "a form field's name can't hold control characters");
        let value = match value {
            Value::String(text) => {
                ensure!(text.chars().count() <= MAX_TEXT, "a form value is at most {MAX_TEXT} characters");
                Value::String(text.clone())
            }
            Value::Bool(_) | Value::Number(_) | Value::Null => value.clone(),
            _ => bail!("a form value must be text, a number, true or false"),
        };
        clean.insert(name.to_owned(), value);
    }
    let clean = Value::Object(clean);
    let size = serde_json::to_vec(&clean)?.len();
    ensure!(size <= MAX_BYTES, "a form can be at most {} KB", MAX_BYTES / 1024);
    Ok(Some(clean))
}

/// The line the bot reads before the message: `[Codync: form values from "<title>": {…}]`. The title
/// is the artifact the form was filled in, or `an artifact` when the reply names none.
pub fn prompt(store: &Store, me: &str, data: &Value) -> Option<String> {
    let form = data.get("form")?.as_object()?;
    let title = data["replyTo"]["artifact"]
        .as_str()
        .and_then(|id| crate::chat::artifacts::get(store, me, id))
        .map(|artifact| artifact.title)
        .unwrap_or_else(|| "an artifact".to_owned());
    let values = serde_json::to_string(&Value::Object(form.clone())).ok()?;
    Some(format!("[Codync: form values from \"{title}\": {values}]"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_form_is_a_small_flat_object_of_scalars() {
        let form = parse(Some(&json!({"name": " Ana ", "seats": 3, "newsletter": true, "note": null}))).unwrap();
        assert_eq!(form, Some(json!({"name": " Ana ", "seats": 3, "newsletter": true, "note": null})));
        assert_eq!(parse(None).unwrap(), None);
        assert_eq!(parse(Some(&Value::Null)).unwrap(), None);
        for bad in [
            json!({}),
            json!({"a": {"b": 1}}),
            json!({"a": [1, 2]}),
            json!({"": "x"}),
            json!({"a": "x".repeat(MAX_TEXT + 1)}),
        ] {
            assert!(parse(Some(&bad)).is_err(), "{bad}");
        }
        let wide: Map<String, Value> =
            (0..MAX_FIELDS + 1).map(|at| (format!("f{at}"), Value::String("x".into()))).collect();
        assert!(parse(Some(&Value::Object(wide))).is_err());
    }

    #[test]
    fn the_prompt_names_the_artifact_and_carries_the_values() {
        let store = crate::store::tests::temp_store();
        let id = "0f0e6c4e-6b1f-4b6a-9a11-2a3b4c5d6e7f";
        store
            .kv_set(
                &format!("artifact.b1.{id}"),
                &json!({"id": id, "botId": "b1", "title": "Checkout", "size": 1, "sha256": "x",
                        "createdAt": 1, "updatedAt": 1})
                .to_string(),
            )
            .unwrap();
        let data = json!({"text": "", "form": {"email": "a@b.co"}, "replyTo": {"artifact": id}});
        assert_eq!(
            prompt(&store, "b1", &data).unwrap(),
            "[Codync: form values from \"Checkout\": {\"email\":\"a@b.co\"}]"
        );
        assert!(prompt(&store, "b1", &json!({"text": "hi"})).is_none());
        assert!(
            prompt(&store, "b1", &json!({"form": {"a": 1}, "replyTo": {"artifact": "other"}}))
                .unwrap()
                .contains("an artifact")
        );
    }
}
