//! `codync-host design`: the design catalog and a bot's artifacts from the command line,
//! over the running host's loopback API and its token file.

use super::api::Api;
use super::events::BotFeed;
use super::send::Failure;
use base64::Engine as _;
use clap::{Args as ClapArgs, Subcommand, ValueEnum};
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(ClapArgs)]
#[command(
    after_long_help = "Exit codes:\n  0  Done\n  1  A file couldn't be read or written\n  2  Invalid arguments, unknown bot, or ambiguous name\n  3  Host unavailable or API request refused\n\nPaths given to publish are absolute, or relative to the bot's workspace."
)]
pub struct Args {
    #[command(subcommand)]
    action: Action,
    /// Local host port (development builds use their own default).
    #[arg(long, default_value_t = crate::service::DEFAULT_PORT, global = true)]
    port: u16,
    /// Print one JSON object instead of plain text.
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Subcommand)]
enum Action {
    /// The design systems this host offers.
    Systems,
    /// The page, deck, email and video templates a bot can start from.
    Templates,
    /// The image prompt catalog, by category.
    Prompts,
    /// A bot's published artifacts, newest first.
    Artifacts {
        /// Bot ID, or an exact name (case-insensitive; duplicate names require an ID).
        #[arg(value_name = "BOT")]
        bot: String,
    },
    /// Publish (or replace) an artifact from an HTML file.
    Publish {
        /// Bot ID, or an exact name (case-insensitive; duplicate names require an ID).
        #[arg(value_name = "BOT")]
        bot: String,
        /// The HTML file: absolute, or relative to the bot's workspace.
        #[arg(value_name = "PATH")]
        path: PathBuf,
        /// The title the user sees.
        #[arg(long, value_name = "TITLE")]
        title: String,
    },
    /// Write an artifact's HTML, SVG or Penpot export to a file.
    Export {
        /// Bot ID, or an exact name (case-insensitive; duplicate names require an ID).
        #[arg(value_name = "BOT")]
        bot: String,
        /// The artifact's id, from `design artifacts`.
        #[arg(value_name = "ARTIFACT")]
        artifact: String,
        /// What to write.
        #[arg(value_enum, value_name = "FORMAT")]
        format: Format,
        /// Where to write it (default: the artifact id with the format's extension, in this folder).
        #[arg(long, value_name = "PATH")]
        out: Option<PathBuf>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Html,
    Svg,
    Penpot,
}

impl Format {
    fn extension(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Svg => "svg",
            Self::Penpot => "penpot.json",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Svg => "svg",
            Self::Penpot => "penpot",
        }
    }
}

pub async fn run(args: Args) -> i32 {
    match execute(&args).await {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{}", e.message);
            e.code
        }
    }
}

async fn execute(args: &Args) -> Result<(), Failure> {
    let api = Api::new(args.port)?;
    match &args.action {
        Action::Systems => {
            let answer = api.call("designSystems", json!({})).await?;
            if args.json {
                return print_json(&answer, &api);
            }
            for system in answer["systems"].as_array().into_iter().flatten() {
                println!(
                    "{}\t{}\t{}\t{}",
                    text(system, "id"),
                    text(system, "name"),
                    text(system, "theme"),
                    text(system, "description")
                );
            }
            Ok(())
        }
        Action::Templates => {
            let answer = api.call("designTemplates", json!({})).await?;
            if args.json {
                return print_json(&answer, &api);
            }
            for template in answer["templates"].as_array().into_iter().flatten() {
                println!(
                    "{}\t{}\t{}\t{}",
                    text(template, "id"),
                    text(template, "mode"),
                    text(template, "scenario"),
                    text(template, "name")
                );
            }
            Ok(())
        }
        Action::Prompts => {
            let answer = api.call("designPrompts", json!({})).await?;
            if args.json {
                return print_json(&answer, &api);
            }
            for prompt in answer["prompts"].as_array().into_iter().flatten() {
                println!(
                    "{}\t{}\t{}\t{}",
                    text(prompt, "id"),
                    text(prompt, "category"),
                    text(prompt, "aspect"),
                    text(prompt, "name")
                );
            }
            Ok(())
        }
        Action::Artifacts { bot } => {
            let bot = resolve_bot(&api, bot).await?;
            let answer = api.call("library", json!({"botId": bot})).await?;
            if args.json {
                return print_json(&answer, &api);
            }
            let mut listed = 0;
            for item in answer["items"].as_array().into_iter().flatten() {
                if item["kind"] != "artifact" {
                    continue;
                }
                let artifact = &item["artifact"];
                println!(
                    "{}\t{}\t{}\t{}",
                    text(artifact, "id"),
                    text(artifact, "kind"),
                    stamp(artifact["updatedAt"].as_i64()),
                    text(artifact, "title")
                );
                listed += 1;
            }
            if listed == 0 {
                println!("No artifacts yet.");
            }
            Ok(())
        }
        Action::Publish { bot, path, title } => {
            let bot = resolve_bot(&api, bot).await?;
            let answer = api
                .call(
                    "chatCall",
                    json!({
                        "botId": bot,
                        "name": "publish_artifact",
                        "arguments": {"path": path.to_string_lossy(), "title": title},
                    }),
                )
                .await?;
            if args.json {
                return print_json(&answer, &api);
            }
            let artifact = &answer["artifact"];
            let id = artifact["id"].as_str().ok_or_else(|| Failure::api("the host returned no artifact"))?;
            println!("Published {id}: {}", artifact["title"].as_str().unwrap_or(title));
            for issue in answer["lint"]["issues"].as_array().into_iter().flatten() {
                eprintln!(
                    "{}: {} ({})",
                    issue["level"].as_str().unwrap_or("warning"),
                    issue["message"].as_str().unwrap_or_default(),
                    issue["rule"].as_str().unwrap_or_default()
                );
            }
            Ok(())
        }
        Action::Export { bot, artifact, format, out } => {
            let bot = resolve_bot(&api, bot).await?;
            let bytes = match format {
                Format::Html => {
                    let answer = api.call("exportArtifact", json!({"botId": bot, "artifactId": artifact})).await?;
                    let data =
                        answer["data"].as_str().ok_or_else(|| Failure::api("the host returned no artifact data"))?;
                    base64::engine::general_purpose::STANDARD
                        .decode(data)
                        .map_err(|_| Failure::api("the host returned invalid artifact data"))?
                }
                Format::Svg | Format::Penpot => {
                    let answer = api
                        .call_for(
                            "exportDesign",
                            json!({"botId": bot, "artifactId": artifact, "format": format.name()}),
                            std::time::Duration::from_secs(120),
                        )
                        .await?;
                    let path =
                        answer["path"].as_str().ok_or_else(|| Failure::api("the host returned no export path"))?;
                    std::fs::read(path)
                        .map_err(|_| Failure { code: 1, message: format!("couldn't read the export at {path}") })?
                }
            };
            let out = out.clone().unwrap_or_else(|| PathBuf::from(format!("{artifact}.{}", format.extension())));
            std::fs::write(&out, &bytes)
                .map_err(|_| Failure { code: 1, message: format!("couldn't write {}", out.display()) })?;
            if args.json {
                return print_json(&json!({"path": out.to_string_lossy(), "bytes": bytes.len()}), &api);
            }
            println!("{}", out.display());
            Ok(())
        }
    }
}

/// The bot `query` names: by ID, or by its exact name ignoring case when no other bot has that name.
/// Clients receive bots over the event stream; there is no separate bot-list method.
async fn resolve_bot(api: &Api, query: &str) -> Result<String, Failure> {
    let feed = BotFeed::connect(api).await?;
    let bots = feed.bots();
    if bots.iter().any(|bot| bot["id"].as_str() == Some(query)) {
        return Ok(query.to_owned());
    }
    let name = query.to_lowercase();
    let ids: Vec<&str> = bots
        .iter()
        .filter(|bot| bot["name"].as_str().is_some_and(|held| held.to_lowercase() == name))
        .filter_map(|bot| bot["id"].as_str())
        .collect();
    match ids.as_slice() {
        [] => Err(Failure::argument("no bot matches that ID or name")),
        [id] => Ok((*id).to_owned()),
        _ => Err(Failure::argument(format!("ambiguous bot name; use an ID: {}", ids.join(", ")))),
    }
}

fn print_json(value: &Value, api: &Api) -> Result<(), Failure> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|_| Failure { code: 1, message: "couldn't encode the host's answer".into() })?;
    println!("{}", api.redact(&text));
    Ok(())
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// An epoch-ms timestamp in this computer's own time; a missing one is a dash.
fn stamp(ms: Option<i64>) -> String {
    ms.and_then(chrono::DateTime::from_timestamp_millis)
        .map(|at| at.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "-".to_owned())
}
