#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/agentInput.ts`
//! (Apache 2.0): an agent's elicitation form as a chat card, and how the answer goes back
//! under the agent's own field ids. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Longest option title shown.
pub const CLIP_OPTION: usize = 200;

/// Longest form label.
pub const CLIP_LABEL: usize = 120;

/// Longest form hint.
pub const CLIP_HINT: usize = 300;

/// Longest placeholder.
pub const CLIP_PLACEHOLDER: usize = 200;

/// Longest stored value.
pub const CLIP_VALUE: usize = 4_000;

/// Most fields shown in one form.
pub const FORM_MAX: usize = 20;

/// Answer for a yes toggle.
pub const YES: &str = "Yes";

/// Answer for a no toggle.
pub const NO: &str = "No";

/// What a bland message turns into.
pub const A_QUESTION: &str = "A question";

/// What several bland questions turn into.
pub const FEW_QUESTIONS: &str = "A few questions";

/// Cut text to a length, with an ellipsis, on character boundaries (clip).
pub fn clip(text: &str, max: usize) -> String {
    if text.chars().count() > max {
        let kept: String = text.chars().take(max.saturating_sub(1)).collect();
        format!("{}…", kept.trim_end())
    } else {
        text.to_owned()
    }
}

/// Whether a form message says nothing of its own (BLAND).
pub fn is_bland(message: &str) -> bool {
    matches!(message.to_lowercase().as_str(), "question" | "questions" | "input" | "form")
}

/// The id of a choice's "type your own" twin.
pub fn twin_id(id: &str) -> String {
    format!("{id}_custom")
}

/// Whether a field has a "type your own" text twin among the fields.
pub fn has_twin(fields: &[Value], id: &str) -> bool {
    let twin = twin_id(id);
    fields.iter().any(|field| field["id"].as_str() == Some(twin.as_str()) && field["kind"].as_str() == Some("text"))
}

/// The fields a person answers, without the twins.
pub fn main_fields(fields: &[Value]) -> Vec<Value> {
    fields
        .iter()
        .filter(|field| {
            let id = field["id"].as_str().unwrap_or("");
            !(field["kind"].as_str() == Some("text")
                && id.ends_with("_custom")
                && has_twin(fields, id.trim_end_matches("_custom")))
        })
        .cloned()
        .collect()
}

/// The option a typed answer names: its words, or its number in the list (named).
pub fn named_value(field: &Value, answer: &str) -> Option<String> {
    let said = answer.trim().to_lowercase();
    if said.is_empty() {
        return None;
    }
    let options = field["options"].as_array()?;
    if let Some(hit) = options.iter().find(|option| {
        let title = option["title"].as_str().unwrap_or("").trim().to_lowercase();
        let value = option["value"].as_str().unwrap_or("").trim().to_lowercase();
        title == said || value == said
    }) {
        return hit["value"].as_str().map(str::to_owned);
    }
    said.parse::<usize>()
        .ok()
        .and_then(|number| options.get(number.saturating_sub(1)))
        .and_then(|option| option["value"].as_str().map(str::to_owned))
}

/// The question a one-field ask shows (inputCard's own words).
pub fn question_text(ask: &Value) -> String {
    let fields = main_fields(ask["fields"].as_array().map_or(&[][..], Vec::as_slice));
    let message = ask["message"].as_str().unwrap_or("").trim().to_owned();
    if fields.len() == 1 {
        let field = &fields[0];
        return field["description"]
            .as_str()
            .or_else(|| field["title"].as_str())
            .map(str::to_owned)
            .or_else(|| (!message.is_empty()).then_some(message))
            .unwrap_or_else(|| A_QUESTION.to_owned());
    }
    if message.is_empty() || is_bland(&message) { FEW_QUESTIONS.to_owned() } else { message }
}

/// Form field type from the agent's kind and format.
pub fn field_type(kind: &str, format: Option<&str>) -> &'static str {
    match kind {
        "text" => match format {
            Some("email") => "email",
            Some("uri") => "url",
            Some("date") => "date",
            _ => "text",
        },
        "choice" => "choice",
        "multichoice" => "multichoice",
        "toggle" => "toggle",
        _ => "text",
    }
}

/// Default value of a field, as the card shows it.
pub fn default_value(field: &Value) -> Option<String> {
    let default = field.get("default")?;
    if default.is_null() {
        return None;
    }
    match field["kind"].as_str().unwrap_or("") {
        "choice" => {
            let wanted = default.as_str().unwrap_or("");
            field["options"]
                .as_array()?
                .iter()
                .find(|option| option["value"].as_str() == Some(wanted))
                .and_then(|option| option["title"].as_str())
                .map(str::to_owned)
        }
        "multichoice" => {
            let wanted = default.as_array()?;
            let titles: Vec<String> = field["options"]
                .as_array()?
                .iter()
                .filter(|option| wanted.iter().any(|value| Some(value) == option.get("value")))
                .filter_map(|option| option["title"].as_str())
                .map(str::to_owned)
                .collect();
            (!titles.is_empty()).then(|| titles.join(","))
        }
        "toggle" => default.as_bool().map(|value| (if value { YES } else { NO }).to_owned()),
        _ => default.as_str().map(str::to_owned),
    }
}

/// A field of the card, keyed `f{index}` (the agent's ids may not fit ours).
pub fn form_field(field: &Value, index: usize, is_twin: bool) -> Value {
    let label = clip(
        field["title"]
            .as_str()
            .or_else(|| field["description"].as_str())
            .unwrap_or_else(|| field["id"].as_str().unwrap_or("")),
        CLIP_LABEL,
    );
    let options: Vec<String> = field["options"].as_array().map_or_else(Vec::new, |options| {
        options.iter().filter_map(|option| option["title"].as_str()).map(|title| clip(title, CLIP_OPTION)).collect()
    });
    let mut out = json!({
        "id": format!("f{index}"),
        "label": label,
        "type": field_type(field["kind"].as_str().unwrap_or(""), field["format"].as_str()),
        "required": field["required"].as_bool().unwrap_or(false),
        "options": options,
    });
    if is_twin {
        if let Some(description) = field["description"].as_str() {
            out["placeholder"] = Value::String(clip(description, CLIP_PLACEHOLDER));
        }
    } else if field["title"].as_str().is_some() {
        if let Some(description) = field["description"].as_str() {
            out["hint"] = Value::String(clip(description, CLIP_HINT));
        }
    }
    if let Some(value) = default_value(field) {
        if !value.is_empty() {
            out["value"] = Value::String(clip(&value, CLIP_VALUE));
        }
    }
    out
}

/// Every card field of an ask, capped at 20.
pub fn form_fields(ask: &Value) -> Vec<Value> {
    let fields = ask["fields"].as_array().map_or(&[][..], Vec::as_slice);
    fields
        .iter()
        .take(FORM_MAX)
        .enumerate()
        .map(|(index, field)| {
            let id = field["id"].as_str().unwrap_or("");
            let is_twin = id.ends_with("_custom") && has_twin(fields, id.trim_end_matches("_custom"));
            form_field(field, index, is_twin)
        })
        .collect()
}

/// The agent's values for a typed answer to a one-field ask (read).
pub fn read_question(field: &Value, has_twin: bool, answer: &str) -> Value {
    let said = answer.trim();
    let id = field["id"].as_str().unwrap_or("");
    if let Some(value) = named_value(field, said) {
        return json!({ (id): value });
    }
    if said.is_empty() {
        return json!({});
    }
    if has_twin { json!({ (twin_id(id)): said }) } else { json!({ (id): said }) }
}

/// The agent's values for a yes/no answer.
pub fn read_toggle(field: &Value, answer: &str) -> Value {
    let id = field["id"].as_str().unwrap_or("");
    match answer.trim().to_lowercase().as_str() {
        "yes" | "1" => json!({ (id): true }),
        "no" | "2" => json!({ (id): false }),
        _ => json!({}),
    }
}

/// The agent's values for typed text.
pub fn read_text(field: &Value, answer: &str) -> Value {
    let said = answer.trim();
    if said.is_empty() {
        json!({})
    } else {
        let id = field["id"].as_str().unwrap_or("");
        json!({ (id): said })
    }
}

/// A card value back in the agent's own terms: titles become values.
pub fn back_value(field: &Value, value: &Value) -> Value {
    let options = field["options"].as_array().map_or(&[][..], Vec::as_slice);
    let one = |item: &Value| -> Value {
        let Some(text) = item.as_str() else {
            return item.clone();
        };
        options
            .iter()
            .find(|option| option["title"].as_str() == Some(text))
            .and_then(|option| option.get("value"))
            .cloned()
            .unwrap_or_else(|| item.clone())
    };
    match value {
        Value::Array(items) => Value::Array(items.iter().map(one).collect()),
        other => one(other),
    }
}

/// The agent's values for a filled form (read).
pub fn read_form(ask: &Value, values: &Value) -> Value {
    let fields = ask["fields"].as_array().map_or(&[][..], Vec::as_slice);
    let mut out = serde_json::Map::new();
    for (index, field) in fields.iter().take(FORM_MAX).enumerate() {
        let key = format!("f{index}");
        let Some(value) = values.get(&key) else { continue };
        if value.is_null() {
            continue;
        }
        let id = field["id"].as_str().unwrap_or("");
        out.insert(id.to_owned(), back_value(field, value));
    }
    Value::Object(out)
}

/// The agent's values for an answer typed instead of a form (words).
pub fn words_answer(ask: &Value, answer: &str) -> Value {
    let said = answer.trim();
    if said.is_empty() {
        return json!({});
    }
    let fields = main_fields(ask["fields"].as_array().map_or(&[][..], Vec::as_slice));
    for field in &fields {
        if field["options"].as_array().is_some_and(|options| !options.is_empty()) {
            if let Some(value) = named_value(field, said) {
                let id = field["id"].as_str().unwrap_or("");
                return if field["kind"].as_str() == Some("multichoice") {
                    json!({ (id): [value] })
                } else {
                    json!({ (id): value })
                };
            }
        }
    }
    let shown = ask["fields"].as_array().map_or(&[][..], Vec::as_slice);
    if let Some(text) = shown.iter().take(FORM_MAX).find(|field| field["kind"].as_str() == Some("text")) {
        let id = text["id"].as_str().unwrap_or("");
        return json!({ (id): said });
    }
    json!({})
}

/// The card an ask shows: a question for one field, a form otherwise (inputCard).
pub fn input_card(ask: &Value) -> Value {
    let fields = ask["fields"].as_array().map_or(&[][..], Vec::as_slice);
    if fields.is_empty() {
        return Value::Null;
    }
    let main = main_fields(fields);
    if main.len() == 1 {
        let field = &main[0];
        let id = field["id"].as_str().unwrap_or("");
        let kind = field["kind"].as_str().unwrap_or("");
        match kind {
            "choice" | "multichoice" => {
                let options: Vec<String> = field["options"].as_array().map_or_else(Vec::new, |options| {
                    options
                        .iter()
                        .filter_map(|option| option["title"].as_str())
                        .map(|title| clip(title, CLIP_OPTION))
                        .collect()
                });
                if has_twin(fields, id) {
                    return json!({
                        "kind": "question",
                        "question": question_text(ask),
                        "options": options,
                    });
                }
            }
            "text" => {
                return json!({"kind": "question", "question": question_text(ask), "options": []});
            }
            "toggle" => {
                return json!({"kind": "question", "question": question_text(ask), "options": [YES, NO]});
            }
            _ => {}
        }
    }
    json!({
        "kind": "form",
        "question": question_text(ask),
        "fields": form_fields(ask),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(card: &Value) -> Vec<(&'static str, String)> {
    let kind = card["kind"].as_str().unwrap_or("none");
    let fields = card["fields"].as_array().map_or(0, Vec::len);
    let options = card["options"].as_array().map_or(0, Vec::len);
    vec![
        ("kind", kind.to_owned()),
        ("fields", count_label(fields)),
        ("options", count_label(options)),
        ("max", count_label(FORM_MAX)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask() -> Value {
        json!({
            "message": "Questions",
            "fields": [
                {"id":"q0","kind":"choice","title":"Pick a colour","description":"Which one?","options":[{"title":"Red","value":"r"},{"title":"Blue","value":"b"}]},
                {"id":"q0_custom","kind":"text","description":"Type another"},
                {"id":"name","kind":"text","title":"Name","format":"email","required":true,"default":"me@example.com"},
                {"id":"count","kind":"choice","title":"Count","options":[{"title":"One","value":"1"},{"title":"Two","value":"2"}],"default":"2"},
                {"id":"on","kind":"toggle","title":"On","default":true}
            ]
        })
    }

    #[test]
    fn clip_and_bland() {
        assert_eq!(CLIP_OPTION, 200);
        assert_eq!(CLIP_LABEL, 120);
        assert_eq!(CLIP_HINT, 300);
        assert_eq!(CLIP_PLACEHOLDER, 200);
        assert_eq!(CLIP_VALUE, 4_000);
        assert_eq!(FORM_MAX, 20);
        assert_eq!(clip("short", 10), "short");
        assert_eq!(clip("abcdef", 4), "abc…");
        assert_eq!(clip("abcd  ", 6), "abcd  ");
        assert!(is_bland("Questions"));
        assert!(is_bland(" form "));
        assert!(!is_bland("Choose"));
        assert_eq!(twin_id("q0"), "q0_custom");
        assert_eq!(field_type("text", Some("uri")), "url");
        assert_eq!(field_type("text", Some("email")), "email");
        assert_eq!(field_type("text", Some("date")), "date");
        assert_eq!(field_type("text", None), "text");
        assert_eq!(field_type("choice", None), "choice");
        assert_eq!(field_type("toggle", None), "toggle");
    }

    #[test]
    fn fields_and_defaults() {
        let ask = ask();
        let fields = ask["fields"].as_array().unwrap();
        assert!(has_twin(fields, "q0"));
        assert!(!has_twin(fields, "name"));
        let main = main_fields(fields);
        assert_eq!(main.len(), 4);
        assert_eq!(main[0]["id"], "q0");
        let shown = form_fields(&ask);
        assert_eq!(shown.len(), 5);
        assert_eq!(shown[0]["type"], "choice");
        assert_eq!(shown[0]["hint"], "Which one?");
        assert_eq!(shown[1]["placeholder"], "Type another");
        assert_eq!(shown[2]["type"], "email");
        assert_eq!(shown[2]["required"], true);
        assert_eq!(shown[2]["value"], "me@example.com");
        assert_eq!(shown[3]["value"], "Two");
        assert_eq!(shown[4]["value"], "Yes");
        assert_eq!(default_value(&json!({"kind":"multichoice","default":["a"],"options":[{"title":"A","value":"a"},{"title":"B","value":"b"}]})).as_deref(), Some("A"));
        assert!(default_value(&json!({"kind":"text"})).is_none());
    }

    #[test]
    fn answers() {
        let ask = ask();
        let fields = ask["fields"].as_array().unwrap();
        let colour = &fields[0];
        assert_eq!(named_value(colour, "blue").as_deref(), Some("b"));
        assert_eq!(named_value(colour, "2").as_deref(), Some("b"));
        assert_eq!(named_value(colour, "9"), None);
        assert_eq!(read_question(colour, true, "pink")["q0_custom"], "pink");
        assert_eq!(read_question(colour, false, "pink")["q0"], "pink");
        assert_eq!(read_question(colour, false, "blue")["q0"], "b");
        assert_eq!(read_question(colour, false, "  "), json!({}));
        let toggle = &fields[4];
        assert_eq!(read_toggle(toggle, "YES")["on"], true);
        assert_eq!(read_toggle(toggle, "2")["on"], false);
        assert_eq!(read_toggle(toggle, "maybe"), json!({}));
        assert_eq!(read_text(&fields[2], " hi ")["name"], "hi");
        assert_eq!(read_text(&fields[2], ""), json!({}));
        assert_eq!(back_value(colour, &json!("Blue")), "b");
        assert_eq!(back_value(colour, &json!(["Red", "b"])), json!(["r", "b"]));
        assert_eq!(read_form(&ask, &json!({"f0":"Blue","f2":"x","f3":null}))["q0"], "b");
        assert_eq!(read_form(&ask, &json!({"f0":"Blue","f2":"x"}))["name"], "x");
        assert_eq!(words_answer(&ask, "blue")["q0"], "b");
        assert_eq!(words_answer(&ask, "other")["q0_custom"], "other");
        assert_eq!(words_answer(&ask, ""), json!({}));
    }

    #[test]
    fn cards() {
        let ask = ask();
        let one = json!({
            "message": "Questions",
            "fields": [
                ask["fields"][0].clone(),
                ask["fields"][1].clone()
            ]
        });
        assert_eq!(question_text(&one), "Which one?");
        let card = input_card(&one);
        assert_eq!(card["kind"], "question");
        assert_eq!(card["options"][1], "Blue");
        assert_eq!(summary(&card).len(), 4);
        let form = input_card(&ask);
        assert_eq!(form["kind"], "form");
        assert_eq!(form["fields"].as_array().unwrap().len(), 5);
        assert_eq!(question_text(&ask), FEW_QUESTIONS);
        assert!(input_card(&json!({"fields":[]})).is_null());
        assert_eq!(count_label(1500), "1.5K");
    }
}
