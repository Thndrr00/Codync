//! `codync-host tools`: the open catalog's programs on this computer. Listing goes through the
//! running host (it holds what was found); a run is a plain tool call to the same place.

use crate::local_api::{local_call, local_call_for};
use anyhow::Result;
use clap::Subcommand;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(clap::Args)]
pub struct ToolsArgs {
    /// The running host's port (also after the action).
    #[arg(long, global = true, default_value_t = crate::service::DEFAULT_PORT)]
    port: u16,
    #[command(subcommand)]
    action: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// What is installed on this computer (the default).
    List {
        /// The whole catalog, not only what is installed.
        #[arg(long)]
        all: bool,
        /// Only the engines that are running now, with the address each answers on.
        #[arg(long, conflicts_with = "all")]
        running: bool,
        /// One area, by id (media, search, security…).
        #[arg(long)]
        area: Option<String>,
        /// Words to match in a name, note, license, verdict or area.
        #[arg(long)]
        query: Option<String>,
        /// The host's answer as it is.
        #[arg(long)]
        json: bool,
    },
    /// Look for every program again (after installing one).
    Scan {
        #[arg(long)]
        json: bool,
    },
    /// Start an installed engine (a Motor with a port) and wait until it answers.
    Start {
        /// The engine's id, as `list` shows it.
        tool: String,
    },
    /// Stop an engine this host started.
    Stop {
        /// The engine's id.
        tool: String,
    },
    /// Run an installed program and print what it prints.
    Run {
        /// The tool's id, as `list` shows it.
        tool: String,
        /// Where to run it (default: your home folder).
        #[arg(long)]
        folder: Option<String>,
        /// Seconds before it is killed (default 120, at most 900).
        #[arg(long, default_value_t = 120)]
        timeout: u64,
        /// Its arguments. Anything after `--` is passed as it is written.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

pub async fn run(args: ToolsArgs) -> Result<()> {
    let port = args.port;
    match args.action.unwrap_or(Action::List { all: false, running: false, area: None, query: None, json: false }) {
        Action::List { all, running, area, query, json } => {
            let snapshot = refresh(port).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&snapshot)?);
                return Ok(());
            }
            if running {
                print_running(&snapshot);
                return Ok(());
            }
            print(&snapshot, all, area.as_deref(), query.as_deref());
            Ok(())
        }
        Action::Scan { json } => {
            let snapshot = local_call(port, "toolboxScan", json!({})).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&snapshot)?);
            } else {
                println!(
                    "{} of {} catalog programs are on this computer.",
                    snapshot["installed"].as_u64().unwrap_or(0),
                    snapshot["runnable"].as_u64().unwrap_or(0)
                );
                print(&snapshot, true, None, None);
            }
            Ok(())
        }
        Action::Start { tool } => {
            let answer = local_call_for(port, "toolboxStart", json!({ "tool": tool }), Duration::from_mins(2)).await?;
            match answer["url"].as_str() {
                Some(url) => println!("{} is running at {url}", answer["tool"].as_str().unwrap_or(&tool)),
                None => println!("{} is running.", answer["tool"].as_str().unwrap_or(&tool)),
            }
            Ok(())
        }
        Action::Stop { tool } => {
            let answer = local_call(port, "toolboxStop", json!({ "tool": tool })).await?;
            println!("{} is stopped.", answer["tool"].as_str().unwrap_or(&tool));
            Ok(())
        }
        Action::Run { tool, folder, timeout, args } => {
            let body = json!({"tool": tool, "args": args, "folder": folder, "timeoutSeconds": timeout});
            let answer =
                local_call_for(port, "toolboxRun", body, Duration::from_secs(timeout.clamp(1, 900) + 30)).await?;
            let stdout = answer["stdout"].as_str().unwrap_or_default();
            let stderr = answer["stderr"].as_str().unwrap_or_default();
            if !stdout.is_empty() {
                println!("{stdout}");
            }
            if !stderr.is_empty() {
                eprintln!("{stderr}");
            }
            if answer["timedOut"] == true {
                eprintln!("(killed after {timeout} s)");
            }
            if answer["truncated"] == true {
                eprintln!("(output capped)");
            }
            std::process::exit(answer["code"].as_i64().and_then(|code| i32::try_from(code).ok()).unwrap_or(1));
        }
    }
}

/// The catalog after looking once (the host keeps what it found, so this is cheap after the first), with the
/// version of everything installed.
async fn refresh(port: u16) -> Result<Value> {
    let snapshot = local_call(port, "toolboxList", json!({})).await?;
    if snapshot["probed"] == true && snapshot["versions"] == true {
        return Ok(snapshot);
    }
    // Reading every folder once can take longer than the 20-second default on a full machine.
    local_call_for(port, "toolboxScan", json!({"versions": true}), Duration::from_mins(2)).await
}

/// The engines that are up now, with the address each answers on, so a dashboard is one copy away.
fn print_running(snapshot: &Value) {
    let mut shown = 0;
    for block in snapshot["areas"].as_array().into_iter().flatten() {
        for tool in block["tools"].as_array().into_iter().flatten() {
            if tool["running"] != true {
                continue;
            }
            shown += 1;
            println!(
                "{}  {}{}",
                tool["id"].as_str().unwrap_or_default(),
                tool["url"].as_str().unwrap_or("(no address)"),
                if tool["starting"] == true { "  (starting)" } else { "" }
            );
        }
    }
    if shown == 0 {
        println!("No engine is running on this computer.");
    }
}

/// One area per block, in the document's order, its own verdict beside each tool.
fn print(snapshot: &Value, all: bool, area: Option<&str>, query: Option<&str>) {
    let query = query.map(str::to_lowercase);
    let mut shown = 0;
    for block in snapshot["areas"].as_array().into_iter().flatten() {
        if area.is_some_and(|id| block["id"].as_str() != Some(id)) {
            continue;
        }
        // An area's own name keeps its tools, as on the phone and in Settings → Tools.
        let area_match = query.as_ref().is_none_or(|query| {
            ["title", "note"].iter().any(|key| block[*key].as_str().unwrap_or_default().to_lowercase().contains(query))
        });
        let tools: Vec<&Value> = block["tools"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|tool| all || tool["installed"] == true)
            .filter(|tool| {
                query.as_ref().is_none_or(|query| {
                    area_match || {
                        ["name", "note", "license", "id", "stance"]
                            .iter()
                            .any(|key| tool[*key].as_str().unwrap_or_default().to_lowercase().contains(query))
                    }
                })
            })
            .collect();
        if tools.is_empty() {
            continue;
        }
        println!("\n{}. {}", block["number"], block["title"].as_str().unwrap_or_default());
        for tool in tools {
            shown += 1;
            let version = tool["version"].as_str().filter(|version| !version.is_empty());
            let mark = if tool["installed"] == true { "✓" } else { "·" };
            let state = match (tool["running"].as_bool(), tool["url"].as_str()) {
                (Some(true), Some(url)) => format!("  running at {url}"),
                (Some(true), None) => "  running".to_owned(),
                (Some(false), _) if tool["starting"] == true => "  starting".to_owned(),
                _ => version.map(|version| format!("  {version}")).unwrap_or_default(),
            };
            println!(
                "  {mark} {:<22} {:<12} {}{}",
                tool["id"].as_str().unwrap_or_default(),
                tool["mode"].as_str().unwrap_or_default(),
                tool["stance"].as_str().unwrap_or_default(),
                state
            );
        }
    }
    if shown == 0 {
        println!("Nothing {}on this computer.", if all { "in the catalog " } else { "installed " });
    } else {
        println!("\n{shown} shown · `codync-host tools run <id> -- <args>` runs one.");
    }
}
