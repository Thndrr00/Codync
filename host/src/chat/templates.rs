//! Prompt templates per project: a saved prompt with named variables, kept with the project it
//! belongs to (a bot's workspace folder), shared by every bot working there. The host fills the
//! variables it knows (`{{bot}}`, `{{computer}}`, `{{date}}`, `{{time}}`, `{{datetime}}`) and the
//! ones the person types; a template that still misses a required variable is refused before
//! anything reaches the composer or the agent.
//!
//! Templates live in this computer's kv store (`prompt.templates.v1`), never in a folder, so
//! they travel with the project on this computer only, like saved replies.

use crate::hub::Hub;
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Templates one project may keep.
pub const LIMIT: usize = 100;
/// A template's longest text, in characters.
const MAX_TEXT: usize = 16 * 1024;
/// Variables one template may declare.
const MAX_VARIABLES: usize = 12;
/// A variable's name, as it is written between braces.
const MAX_NAME: usize = 40;

const KEY: &str = "prompt.templates.v1";

pub const METHODS: &[&str] =
    &["promptTemplates", "savePromptTemplate", "deletePromptTemplate", "previewPromptTemplate"];

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Variable {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "required")]
    pub required: bool,
}

fn required() -> bool {
    true
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Template {
    pub id: String,
    /// The workspace folder the template belongs to; empty for the whole computer.
    pub project: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub text: String,
    #[serde(default)]
    pub variables: Vec<Variable>,
}

fn all_saved(store: &Store) -> Result<Vec<Template>> {
    Ok(store.kv_read(KEY)?.map(|raw| serde_json::from_str(&raw)).transpose()?.unwrap_or_default())
}

fn save_saved(store: &Store, templates: &[Template]) -> Result<()> {
    store.kv_set(KEY, &serde_json::to_string(templates)?)
}

/// The project a bot's templates belong to: its workspace folder; a group has none.
pub fn project_of(cfg: &crate::store::BotConfig) -> String {
    if cfg.is_group() { String::new() } else { cfg.cwd.clone() }
}

fn bot(hub: &Hub, body: &Value) -> Result<crate::store::BotConfig> {
    let id = body["botId"].as_str().context("botId is required")?;
    hub.store.bot(id)?.filter(|row| !row.deleted).map(|row| row.config).context("Bot is no longer available.")
}

/// Every template of `project`, by name.
pub fn all(store: &Store, project: &str) -> Vec<Template> {
    let mut templates: Vec<Template> =
        all_saved(store).unwrap_or_default().into_iter().filter(|template| template.project == project).collect();
    templates.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    templates
}

/// The template of `project` named `name` (case-insensitively).
pub fn named(store: &Store, project: &str, name: &str) -> Result<Option<Template>> {
    let wanted = name.trim().to_lowercase();
    Ok(all(store, project).into_iter().find(|template| template.name.to_lowercase() == wanted))
}

fn checked_name(value: &str) -> Result<String> {
    let value = value.trim();
    ensure!(!value.is_empty(), "Name the template.");
    ensure!(value.chars().count() <= 60, "A template's name is at most 60 characters.");
    ensure!(!value.chars().any(char::is_control), "A template's name can't hold control characters.");
    Ok(value.to_owned())
}

/// The variables a text declares, in the order they first appear, without the ones the host
/// fills on its own.
pub fn declared(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else { break };
        let name = after[..close].trim();
        if valid_variable(name) && !is_builtin(name) && !names.iter().any(|known| known == name) {
            names.push(name.to_owned());
        }
        rest = &after[close + 2..];
    }
    names
}

fn is_builtin(name: &str) -> bool {
    matches!(name, "bot" | "computer" | "date" | "time" | "datetime")
}

fn valid_variable(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= MAX_NAME
        && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-')
}

/// `promptTemplates {botId}` → the project's templates with what each still needs.
pub fn list(hub: &Hub, body: &Value) -> Result<Value> {
    let cfg = bot(hub, body)?;
    let project = project_of(&cfg);
    let templates: Vec<Value> = all(&hub.store, &project)
        .into_iter()
        .map(|template| {
            let mut value = serde_json::to_value(&template).unwrap_or(Value::Null);
            value["missing"] = json!(declared(&template.text));
            value
        })
        .collect();
    Ok(json!({"project": project, "templates": templates}))
}

/// `savePromptTemplate {botId, id?, name, text, description?, variables?}`: creates or updates one
/// template of the bot's project. The variables a text declares become the template's required
/// ones; a declaration may add a description or make one optional.
pub fn save(hub: &Hub, body: &Value) -> Result<Value> {
    let cfg = bot(hub, body)?;
    let project = project_of(&cfg);
    ensure!(!project.is_empty(), "A group chat has no workspace to keep prompt templates in.");
    let name = checked_name(body["name"].as_str().unwrap_or_default())?;
    let text = body["text"].as_str().unwrap_or_default();
    ensure!(!text.trim().is_empty(), "A template needs its prompt text.");
    ensure!(text.chars().count() <= MAX_TEXT, "A template's text is at most 16,000 characters.");
    let declared_names = declared(text);
    ensure!(declared_names.len() <= MAX_VARIABLES, "A template takes at most {MAX_VARIABLES} variables.");
    let described: Vec<Variable> = serde_json::from_value(body["variables"].clone()).unwrap_or_default();
    let variables: Vec<Variable> = declared_names
        .iter()
        .map(|name| {
            let given = described.iter().find(|variable| &variable.name == name);
            Variable {
                name: name.clone(),
                description: given.map(|variable| variable.description.clone()).unwrap_or_default(),
                required: given.map_or(true, |variable| variable.required),
            }
        })
        .collect();
    let description = body["description"].as_str().unwrap_or_default().trim().chars().take(300).collect();
    let id = body["id"].as_str().filter(|id| !id.is_empty());

    let mut templates = all_saved(&hub.store)?;
    ensure!(
        !templates.iter().any(|template| template.project == project
            && template.name.to_lowercase() == name.to_lowercase()
            && Some(template.id.as_str()) != id),
        "A template with this name already exists in this project."
    );
    ensure!(
        id.is_some() || templates.iter().filter(|template| template.project == project).count() < LIMIT,
        "This project already has {LIMIT} templates. Remove one before adding another."
    );
    let template = Template {
        id: id.map_or_else(|| uuid::Uuid::new_v4().to_string(), str::to_owned),
        project: project.clone(),
        name,
        description,
        text: text.to_owned(),
        variables,
    };
    match id {
        Some(id) => {
            let current = templates
                .iter_mut()
                .find(|template| template.id == id && template.project == project)
                .context("Template no longer exists in this project.")?;
            *current = template.clone();
        }
        None => templates.push(template.clone()),
    }
    save_saved(&hub.store, &templates)?;
    Ok(json!({"template": template}))
}

/// `deletePromptTemplate {botId, id}`.
pub fn delete(hub: &Hub, body: &Value) -> Result<Value> {
    let cfg = bot(hub, body)?;
    let project = project_of(&cfg);
    let id = body["id"].as_str().context("`id` is required")?;
    let mut templates = all_saved(&hub.store)?;
    let before = templates.len();
    templates.retain(|template| !(template.id == id && template.project == project));
    ensure!(templates.len() != before, "Template no longer exists in this project.");
    save_saved(&hub.store, &templates)?;
    Ok(json!({"deleted": true}))
}

/// `previewPromptTemplate {botId, id, values}`: the text with the host's variables filled and the
/// person's `values` in place; `missing` names the required variables still empty, and `valid` is
/// whether it may be sent.
pub fn preview(hub: &Hub, body: &Value) -> Result<Value> {
    let cfg = bot(hub, body)?;
    let project = project_of(&cfg);
    let id = body["id"].as_str().context("`id` is required")?;
    let template = all(&hub.store, &project)
        .into_iter()
        .find(|template| template.id == id)
        .with_context(|| format!("No prompt template `{id}` in this project."))?;
    let values: BTreeMap<String, String> = serde_json::from_value(body["values"].clone()).unwrap_or_default();
    for (name, value) in &values {
        ensure!(value.chars().count() <= 8 * 1024, "`{name}` is too long for a template value.");
    }
    // The built-ins fill first; an unknown `{{topic}}` reaches the agent as typed, like a saved reply.
    let expanded = crate::chat::saved_replies::expand(hub, &cfg.id, &template.text)?;
    let mut text = expanded["text"].as_str().unwrap_or_default().to_owned();
    let mut filled: Vec<Value> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    for variable in &template.variables {
        let value = values.get(&variable.name).map(|value| value.trim()).unwrap_or_default();
        if value.is_empty() {
            if variable.required {
                missing.push(variable.name.clone());
            }
            continue;
        }
        text = text.replace(&format!("{{{{{}}}}}", variable.name), value);
        filled.push(json!({"name": variable.name, "value": value}));
    }
    ensure!(text.chars().count() <= 64 * 1024, "The filled prompt is longer than 64 KB.");
    Ok(json!({
        "text": text,
        "filled": filled,
        "missing": missing,
        "valid": missing.is_empty(),
        "variables": template.variables,
    }))
}

/// The methods of this module, dispatched from `api::route`.
pub fn call(hub: &Hub, method: &str, body: &Value) -> Result<Value> {
    match method {
        "promptTemplates" => list(hub, body),
        "savePromptTemplate" => save(hub, body),
        "deletePromptTemplate" => delete(hub, body),
        "previewPromptTemplate" => preview(hub, body),
        other => bail!("unknown prompt template method {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn hub(cwd: &str) -> (Arc<Hub>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-templates-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": "b", "name": "Builder", "cwd": cwd})).expect("a bot");
        store.save_bot(&cfg).expect("saved");
        let hub = Hub::new(
            store,
            "templates-test".into(),
            crate::remote::identity::Identity::load_or_create(&dir).expect("identity"),
            "t".into(),
            0,
        );
        (hub, dir)
    }

    #[test]
    fn a_template_keeps_its_project_and_its_variables() {
        let docs = std::env::temp_dir().join(format!("codync-project-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&docs).expect("project");
        let project = docs.display().to_string();
        let (hub, dir) = hub(&project);
        let saved =
            save(&hub, &json!({"botId": "b", "name": "Review", "text": "Review {{file}} for {{goal}} and {{bot}}"}))
                .expect("saved");
        let template = &saved["template"];
        assert_eq!(template["project"], project.as_str());
        let names: Vec<&str> =
            template["variables"].as_array().unwrap().iter().filter_map(|v| v["name"].as_str()).collect();
        assert_eq!(names, ["file", "goal"], "the host's own variables aren't asked for");
        assert_eq!(list(&hub, &json!({"botId": "b"})).unwrap()["templates"].as_array().unwrap().len(), 1);
        // Another project keeps its own list.
        let (other, other_dir) = hub(&dir.join("elsewhere").display().to_string());
        assert!(list(&other, &json!({"botId": "b"})).unwrap()["templates"].as_array().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
        let _ = std::fs::remove_dir_all(other_dir);
        let _ = std::fs::remove_dir_all(docs);
    }

    #[test]
    fn preview_fills_what_it_has_and_names_what_it_misses() {
        let (hub, dir) = hub(&dir_path());
        let saved = save(&hub, &json!({"botId": "b", "name": "Review", "text": "Review {{file}} for {{goal}}"}))
            .expect("saved");
        let id = saved["template"]["id"].as_str().expect("an id");
        let missing = preview(&hub, &json!({"botId": "b", "id": id, "values": {"file": "main.rs"}})).expect("preview");
        assert_eq!(missing["valid"], false);
        assert_eq!(missing["missing"], json!(["goal"]));
        let ready = preview(&hub, &json!({"botId": "b", "id": id, "values": {"file": "main.rs", "goal": "bugs"}}))
            .expect("preview");
        assert_eq!(ready["valid"], true);
        assert_eq!(ready["text"], "Review main.rs for bugs");
        assert_eq!(ready["filled"].as_array().unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_template_name_stays_unique_in_its_project() {
        let (hub, dir) = hub(&dir_path());
        save(&hub, &json!({"botId": "b", "name": "Review", "text": "one"})).expect("saved");
        assert!(save(&hub, &json!({"botId": "b", "name": " review ", "text": "two"})).is_err());
        let listed = list(&hub, &json!({"botId": "b"})).unwrap();
        let id = listed["templates"][0]["id"].as_str().expect("an id").to_owned();
        save(&hub, &json!({"botId": "b", "id": id, "name": "Review", "text": "three"})).expect("updated");
        delete(&hub, &json!({"botId": "b", "id": id})).expect("deleted");
        assert!(list(&hub, &json!({"botId": "b"})).unwrap()["templates"].as_array().unwrap().is_empty());
        assert!(delete(&hub, &json!({"botId": "b", "id": id})).is_err(), "already gone");
        let _ = std::fs::remove_dir_all(dir);
    }

    fn dir_path() -> String {
        let dir = std::env::temp_dir().join(format!("codync-cwd-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        dir.display().to_string()
    }
}
