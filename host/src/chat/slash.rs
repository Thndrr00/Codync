//! The composer's `/` commands: one catalog for every client (name, what it does and the
//! arguments it takes) and the check a command passes before it is sent or run. A skill's
//! command keeps its own expansion (`market::expand_command`); the built-in ones run in the
//! client from the argument the host validated here.
//!
//! The catalog is the only place arguments are described, so the desktop app, iPhone, Android
//! and the terminal complete the same values and refuse the same input.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

pub const METHODS: &[&str] = &["slashCommands", "resolveSlashCommand"];

/// One argument of a command, and the values a client offers for it.
struct Argument {
    name: &'static str,
    placeholder: &'static str,
    required: bool,
    values: &'static [&'static str],
}

/// A command the host knows by name.
struct Command {
    name: &'static str,
    title: &'static str,
    detail: &'static str,
    args: &'static [Argument],
}

/// The built-in commands. A skill's command is added beside them, with its task as its only argument.
const COMMANDS: &[Command] = &[
    Command {
        name: "replies",
        title: "Saved replies",
        detail: "Insert or save text, prompts and code",
        args: &[Argument { name: "query", placeholder: "part of a reply's name", required: false, values: &[] }],
    },
    Command {
        name: "fast",
        title: "Fast mode",
        detail: "Faster replies for more usage; takes `on` or `off`",
        args: &[Argument { name: "state", placeholder: "on or off", required: false, values: &["on", "off"] }],
    },
    Command {
        name: "template",
        title: "Prompt template",
        detail: "Fill a prompt template of this project and put it in the box",
        args: &[Argument {
            name: "name",
            placeholder: "a prompt template of this project",
            required: true,
            values: &[],
        }],
    },
];

fn bot(hub: &Hub, body: &Value) -> Result<crate::store::BotConfig> {
    let bot = body["botId"].as_str().context("botId is required")?;
    hub.store.bot(bot)?.filter(|row| !row.deleted).map(|row| row.config).context("Bot is no longer available.")
}

/// The skills the bot (or, in a group, any member) has on, as the catalogue lists them.
fn skill_commands(hub: &Hub, cfg: &crate::store::BotConfig) -> Vec<Value> {
    let enabled = enabled_skills(hub, cfg);
    let rows = crate::market::list_skills(&hub.store);
    let items = rows["items"].as_array().cloned().unwrap_or_default();
    items
        .into_iter()
        .filter(|skill| {
            let id = skill["id"].as_str().unwrap_or_default();
            enabled.iter().any(|on| on == id)
        })
        .map(|skill| {
            let id = skill["id"].as_str().unwrap_or_default();
            json!({
                "name": id,
                "title": skill["name"].as_str().unwrap_or(id),
                "detail": skill["description"].as_str().unwrap_or_default(),
                "kind": "skill",
                "args": [{"name": "task", "placeholder": "what to do with this skill", "required": false, "values": []}],
            })
        })
        .collect()
}

/// `slashCommands {botId}`: every command of this chat with its arguments, for a client's list
/// and its argument autocomplete. A group lists its members' skills once each.
pub fn catalog(hub: &Hub, body: &Value) -> Result<Value> {
    let cfg = bot(hub, body)?;
    let project = crate::chat::templates::project_of(&cfg);
    let templates: Vec<Value> =
        crate::chat::templates::all(&hub.store, &project).into_iter().map(|template| json!(template.name)).collect();
    let commands: Vec<Value> = COMMANDS
        .iter()
        .map(|command| {
            let args: Vec<Value> = command
                .args
                .iter()
                .map(|arg| {
                    let values = if command.name == "template" && arg.name == "name" {
                        templates.clone()
                    } else {
                        arg.values.iter().map(|value| json!(value)).collect()
                    };
                    json!({
                        "name": arg.name,
                        "placeholder": arg.placeholder,
                        "required": arg.required,
                        "values": values,
                    })
                })
                .collect();
            json!({"name": command.name, "title": command.title, "detail": command.detail,
                   "kind": "builtin", "args": args})
        })
        .chain(skill_commands(hub, &cfg))
        .collect();
    Ok(json!({"commands": commands}))
}

/// The skills `cfg` has on, a group's being the union of its members'.
fn enabled_skills(hub: &Hub, cfg: &crate::store::BotConfig) -> Vec<String> {
    let owners: Vec<&str> =
        if cfg.is_group() { cfg.members.iter().map(String::as_str).collect() } else { vec![&cfg.id] };
    let mut enabled: Vec<String> = Vec::new();
    for owner in owners {
        if let Some(row) = hub.store.bot(owner).ok().flatten() {
            for skill in row.config.skills {
                if !enabled.contains(&skill) {
                    enabled.push(skill);
                }
            }
        }
    }
    enabled
}

/// Whether `cfg` has the skill `id` on (a group's: any member's).
fn skill_on(hub: &Hub, cfg: &crate::store::BotConfig, id: &str) -> bool {
    enabled_skills(hub, cfg).iter().any(|on| on == id)
}

/// `resolveSlashCommand {botId, text}`: checks a message that starts with `/` and answers
/// `{command, argument, templateId?, expanded?}`. An unknown command, a missing required
/// argument or an argument outside its values is refused here, before anything is sent.
/// `expanded` is what the agent reads for a skill; a built-in command carries none.
pub fn resolve(hub: &Hub, body: &Value) -> Result<Value> {
    let cfg = bot(hub, body)?;
    let text = body["text"].as_str().unwrap_or_default().trim();
    let (name, rest) = crate::market::slash_command(text).context("A command starts with `/`, then its name.")?;
    let rest = rest.unwrap_or_default().trim();
    if let Some(command) = COMMANDS.iter().find(|command| command.name == name) {
        let mut answer = json!({"command": command.name, "argument": rest});
        match command.name {
            "fast" => {
                if !rest.is_empty() && !command.args.iter().any(|arg| arg.values.contains(&rest)) {
                    bail!("Fast mode takes `on` or `off`, not `{rest}`.");
                }
            }
            "replies" => {}
            "template" => {
                ensure!(!rest.is_empty(), "Name the prompt template to use: /template <name>");
                let template =
                    crate::chat::templates::named(&hub.store, &crate::chat::templates::project_of(&cfg), rest)?
                        .with_context(|| {
                            format!("No prompt template named `{rest}` in this project. Type /template to see them.")
                        })?;
                answer["templateId"] = template.id.into();
                answer["argument"] = template.name.into();
            }
            other => bail!("unknown command `/{other}`"),
        }
        return Ok(answer);
    }
    ensure!(skill_on(hub, &cfg, name), "`/{name}` isn't a command of this chat. Try /replies, /fast or /template.");
    let expanded = crate::market::expand_command(&hub.store, &enabled_skills(hub, &cfg), text)
        .context("That skill isn't available right now.")?;
    Ok(json!({"command": name, "argument": rest, "expanded": expanded}))
}

/// The methods of this module, dispatched from `api::route` like the other chat modules.
pub fn call(hub: &Hub, method: &str, body: &Value) -> Result<Value> {
    match method {
        "slashCommands" => catalog(hub, body),
        "resolveSlashCommand" => resolve(hub, body),
        other => bail!("unknown slash command method {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;
    use std::sync::Arc;

    fn hub() -> (Arc<Hub>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-slash-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let cfg: crate::store::BotConfig = serde_json::from_value(json!({
            "id": "b", "name": "Builder", "cwd": dir.display().to_string(), "skills": ["pdf"],
        }))
        .expect("a bot");
        store.save_bot(&cfg).expect("saved");
        let hub = Hub::new(
            store,
            "slash-test".into(),
            crate::remote::identity::Identity::load_or_create(&dir).expect("identity"),
            "t".into(),
            0,
        );
        (hub, dir)
    }

    #[test]
    fn the_catalog_names_each_argument_once() {
        let (hub, dir) = hub();
        let listed = catalog(&hub, &json!({"botId": "b"})).expect("catalog");
        let commands = listed["commands"].as_array().expect("a list");
        let fast = commands.iter().find(|c| c["name"] == "fast").expect("fast");
        assert_eq!(fast["args"][0]["values"], json!(["on", "off"]));
        let template = commands.iter().find(|c| c["name"] == "template").expect("template");
        assert_eq!(template["args"][0]["required"], true);
        assert!(commands.iter().any(|c| c["name"] == "replies"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn resolving_checks_the_argument_and_names_a_template_of_the_project() {
        let (hub, dir) = hub();
        crate::chat::templates::save(
            &hub,
            &json!({"botId": "b", "name": "Review", "text": "Review {{file}} for {{goal}}"}),
        )
        .expect("saved");
        assert_eq!(resolve(&hub, &json!({"botId": "b", "text": "/fast"})).unwrap()["argument"], "");
        assert_eq!(resolve(&hub, &json!({"botId": "b", "text": "/fast off"})).unwrap()["argument"], "off");
        assert!(resolve(&hub, &json!({"botId": "b", "text": "/fast sideways"})).is_err());
        let named = resolve(&hub, &json!({"botId": "b", "text": "/template review"})).expect("a template by name");
        assert_eq!(named["command"], "template");
        assert!(named["templateId"].is_string());
        assert!(resolve(&hub, &json!({"botId": "b", "text": "/template missing"})).is_err());
        assert!(resolve(&hub, &json!({"botId": "b", "text": "/nonsense"})).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_skill_resolves_only_while_the_bot_has_it_on() {
        let (hub, dir) = hub();
        crate::market::add_custom_skill(&hub.store, "pdf", "Reads PDFs", "Read the file.", None).expect("skill");
        let answer = resolve(&hub, &json!({"botId": "b", "text": "/pdf summarize it"})).expect("a skill");
        assert_eq!(answer["argument"], "summarize it");
        assert!(answer["expanded"].as_str().is_some_and(|text| text.contains("summarize it")));
        assert!(resolve(&hub, &json!({"botId": "b", "text": "/docx x"})).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
