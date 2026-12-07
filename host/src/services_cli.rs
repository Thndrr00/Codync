//! `codync-host services`: the user's own web services, the addresses this computer keeps, their
//! last check and whether a newer release is out. Listing goes through the running host, which
//! holds the state; a check asks it to look again. Opening a window is the app's job, so this only
//! prints the address.

use crate::local_api::local_call_for;
use anyhow::Result;
use clap::Subcommand;
use futures::StreamExt as _;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(clap::Args)]
pub struct ServicesArgs {
    /// The running host's port (also after the action).
    #[arg(long, global = true, default_value_t = crate::service::DEFAULT_PORT)]
    port: u16,
    #[command(subcommand)]
    action: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// What this computer knows about each service (the default).
    List {
        /// The host's answer as it is.
        #[arg(long)]
        json: bool,
    },
    /// Ask the instance its version and the project its latest release.
    Check {
        /// The service's id, or `all` for every one with an address.
        service: String,
        /// The host's answer as it is.
        #[arg(long)]
        json: bool,
    },
    /// Save a service's address (a headless computer has no Settings page).
    Set {
        /// The service's id, as `list` shows it.
        service: String,
        /// The full address, such as https://git.example.com.
        url: String,
    },
    /// Forget a service's address and what was known of it.
    Clear {
        /// The service's id.
        service: String,
    },
    /// Run the update line saved for a service on this computer, then check it again.
    Update {
        /// The service's id, or `all` for every one with a newer release and a command.
        service: String,
    },
    /// Choose whether a service checks itself when the app opens.
    Auto {
        /// The service's id.
        service: String,
        /// `on` or `off`.
        state: String,
    },
    /// A one-line verdict per service: reachable, stale, or has a newer release.
    Doctor {
        /// The host's answer as it is.
        #[arg(long)]
        json: bool,
    },
}

pub async fn run(args: ServicesArgs) -> Result<()> {
    let port = args.port;
    match args.action.unwrap_or(Action::List { json: false }) {
        Action::List { json } => {
            let state = local_call_for(port, "servicesStatus", json!({}), Duration::from_secs(30)).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&state)?);
                return Ok(());
            }
            print(&state);
            Ok(())
        }
        Action::Check { service, json } => {
            let ids = if service == "all" {
                let state = local_call_for(port, "servicesStatus", json!({}), Duration::from_secs(30)).await?;
                ids_with_address(&state)
            } else {
                vec![service]
            };
            if ids.is_empty() {
                println!("No service has an address yet. Set one in Settings, Services, in the app.");
                return Ok(());
            }
            // Each check asks the instance and the project, so a batch is worth a few at a time.
            const CHECKING_AT_ONCE: usize = 4;
            let checks = futures::stream::iter(
                ids.into_iter()
                    .map(|id| local_call_for(port, "serviceCheck", json!({ "service": id }), Duration::from_secs(60))),
            )
            .buffer_unordered(CHECKING_AT_ONCE)
            .collect::<Vec<Result<Value>>>()
            .await;
            let mut last = Value::Null;
            let mut failure = None;
            for outcome in checks {
                match outcome {
                    Ok(state) => last = state,
                    Err(error) => {
                        failure.get_or_insert(error);
                    }
                }
            }
            // Every check failed: say why instead of printing an empty answer.
            if !last["services"].is_object()
                && let Some(error) = failure
            {
                return Err(error);
            }
            if json {
                println!("{}", serde_json::to_string_pretty(&last)?);
            } else {
                print(&last);
            }
            Ok(())
        }
        Action::Set { service, url } => {
            let state = local_call_for(
                port,
                "setServiceUrl",
                json!({ "service": service, "url": url }),
                Duration::from_secs(30),
            )
            .await?;
            print(&state);
            Ok(())
        }
        Action::Clear { service } => {
            let state = local_call_for(
                port,
                "setServiceUrl",
                json!({ "service": service, "url": "" }),
                Duration::from_secs(30),
            )
            .await?;
            print(&state);
            Ok(())
        }
        Action::Update { service } => {
            let ids = if service == "all" {
                let state = local_call_for(port, "servicesStatus", json!({}), Duration::from_secs(30)).await?;
                updatable(&state)
            } else {
                vec![service]
            };
            if ids.is_empty() {
                println!("No service has a newer release and an update line yet. Nothing to do.");
                return Ok(());
            }
            let mut failed = None;
            for id in ids {
                println!("{id}:");
                // The line may take minutes (a container pull); the host stops it after ten.
                let answer =
                    local_call_for(port, "serviceUpdate", json!({ "service": id }), Duration::from_mins(11)).await?;
                if let Some(stdout) = answer["stdout"].as_str().filter(|text| !text.trim().is_empty()) {
                    println!("{stdout}");
                }
                if let Some(stderr) = answer["stderr"].as_str().filter(|text| !text.trim().is_empty()) {
                    eprintln!("{stderr}");
                }
                if answer["timedOut"] == true {
                    eprintln!("(stopped after 10 minutes)");
                }
                match answer["code"].as_i64() {
                    Some(0) | None => println!("  updated."),
                    Some(code) => {
                        println!("  exit {code}.");
                        failed.get_or_insert(code);
                    }
                }
            }
            let state = local_call_for(port, "servicesStatus", json!({}), Duration::from_secs(30)).await?;
            print(&state);
            match failed {
                // The line ran and failed: the shell's own code, so a script can tell.
                Some(code) => std::process::exit(i32::try_from(code).unwrap_or(1)),
                None => Ok(()),
            }
        }
        Action::Auto { service, state } => {
            let on = match state.trim().to_ascii_lowercase().as_str() {
                "on" | "true" | "yes" => true,
                "off" | "false" | "no" => false,
                other => anyhow::bail!("`{other}` isn't `on` or `off`"),
            };
            let state = local_call_for(
                port,
                "setServiceOption",
                json!({ "service": service, "autoUpdate": on }),
                Duration::from_secs(30),
            )
            .await?;
            print(&state);
            Ok(())
        }
        Action::Doctor { json } => {
            let state = local_call_for(port, "servicesStatus", json!({}), Duration::from_secs(30)).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&diagnose(&state))?);
                return Ok(());
            }
            let lines = diagnose(&state);
            let Some(rows) = lines.as_array() else {
                println!("This computer didn't answer with its services.");
                return Ok(());
            };
            for row in rows {
                let mark = match row["state"].as_str().unwrap_or_default() {
                    "ok" => "✓",
                    "update" => "↑",
                    "stale" => "·",
                    _ => "!",
                };
                println!(
                    "{mark} {:<16} {}",
                    row["id"].as_str().unwrap_or_default(),
                    row["detail"].as_str().unwrap_or_default()
                );
            }
            let broken = rows.iter().filter(|row| row["state"] == "error").count();
            // A script wants to know: anything unreachable makes the command fail.
            if broken > 0 {
                anyhow::bail!("{broken} of {} services need attention", rows.len());
            }
            Ok(())
        }
    }
}

/// How long a check stops being "recent": past it, doctor says the row is stale.
const STALE: i64 = 7 * 24 * 60 * 60 * 1000;

/// One verdict per configured service: `error`, `update`, `stale` or `ok`, with the reason.
fn diagnose(state: &Value) -> Value {
    let day = crate::store::now_ms();
    let rows: Vec<Value> = state["services"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, entry)| entry["url"].is_string())
        .map(|(id, entry)| {
            let name = entry["name"].as_str().unwrap_or(id);
            let (state, detail) = if let Some(error) = entry["error"].as_str() {
                ("error", format!("{name}: {error}"))
            } else if entry["updateAvailable"] == true {
                let versions = match (entry["version"].as_str(), entry["latest"].as_str()) {
                    (Some(version), Some(latest)) => format!("{version} → {latest}"),
                    (None, Some(latest)) => format!("→ {latest}"),
                    _ => String::new(),
                };
                ("update", format!("{name}: {versions} · update available"))
            } else {
                match entry["checkedAt"].as_i64() {
                    Some(checked) if day - checked <= STALE => {
                        ("ok", format!("{name}: checked {} day(s) ago", (day - checked) / (24 * 60 * 60 * 1000)))
                    }
                    Some(checked) => {
                        ("stale", format!("{name}: not checked in {} days", (day - checked) / (24 * 60 * 60 * 1000)))
                    }
                    None => ("stale", format!("{name}: not checked yet")),
                }
            };
            json!({"id": id, "state": state, "detail": detail})
        })
        .collect();
    json!({"services": rows})
}

/// The services that have an address: the ones a check can reach.
fn ids_with_address(state: &Value) -> Vec<String> {
    state["services"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, entry)| entry["url"].is_string())
        .map(|(id, _)| id.clone())
        .collect()
}

/// The services `update all` covers: one with a newer release and a saved update line.
fn updatable(state: &Value) -> Vec<String> {
    state["services"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, entry)| {
            entry["url"].is_string() && entry["update"].is_string() && entry["updateAvailable"] == true
        })
        .map(|(id, _)| id.clone())
        .collect()
}

/// One line per service: id, name, address, and what the last check found.
fn print(state: &Value) {
    let Some(services) = state["services"].as_object() else {
        println!("This computer didn't answer with its services.");
        return;
    };
    let mut with_address = 0;
    let mut updates = 0;
    for (id, entry) in services {
        let url = entry["url"].as_str().unwrap_or("·");
        if entry["url"].is_string() {
            with_address += 1;
        }
        if entry["updateAvailable"] == true {
            updates += 1;
        }
        println!("  {id:<16} {:<22} {}{}", entry["name"].as_str().unwrap_or(id), url, check_line(entry));
    }
    println!(
        "\n{with_address} of {} services have an address{}. `codync-host services check all` asks every one.",
        services.len(),
        if updates > 0 { format!(" · {updates} with a newer release") } else { String::new() }
    );
}

/// What the last check found for one service, after its address.
fn check_line(entry: &Value) -> String {
    if let Some(error) = entry["error"].as_str() {
        return format!("\n      ! {error}");
    }
    let (Some(version), Some(latest)) = (entry["version"].as_str(), entry["latest"].as_str()) else {
        return match entry["latest"].as_str() {
            Some(latest) => format!("\n      latest {latest}"),
            None => String::new(),
        };
    };
    if entry["updateAvailable"] == true {
        format!("\n      {version} → {latest} · update available")
    } else {
        format!("\n      {version} · up to date")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_service_with_an_address_is_checked_by_all() {
        let state = json!({"services": {
            "gitea": {"url": "https://git.example.com/"},
            "penpot": {"url": null},
            "omniroute": {"url": "http://127.0.0.1:20128/", "defaultUrl": "http://127.0.0.1:20128/"}
        }});
        let mut ids = ids_with_address(&state);
        ids.sort();
        assert_eq!(ids, vec!["gitea".to_owned(), "omniroute".to_owned()]);
        // Nothing at all: no error, just an empty list the caller explains.
        assert!(ids_with_address(&json!({"services": {}})).is_empty());
    }

    #[test]
    fn doctor_names_what_is_wrong_and_what_is_merely_old() {
        let day = 24 * 60 * 60 * 1000;
        let now = crate::store::now_ms();
        let state = json!({"services": {
            "gitea": {"name": "Gitea", "url": "https://git.example.com/", "checkedAt": now, "error": null,
                "updateAvailable": false, "version": "1.22.0", "latest": "1.22.0"},
            "forgejo": {"name": "Forgejo", "url": "https://code.example.com/", "checkedAt": now, "error": null,
                "updateAvailable": true, "version": "1.22.0", "latest": "1.23.0"},
            "penpot": {"name": "Penpot", "url": "https://design.example.com/", "checkedAt": now - 30 * day,
                "error": null, "updateAvailable": false},
            "outline": {"name": "Outline", "url": "https://docs.example.com/", "checkedAt": null, "error": null,
                "updateAvailable": false},
            "adguard-home": {"name": "AdGuard Home", "url": "https://dns.example.com/", "checkedAt": now,
                "error": "nothing answers", "updateAvailable": false},
            // No address: not a row doctor judges.
            "penpot-copy": {"name": "Penpot", "url": null}
        }});
        let rows = diagnose(&state);
        let rows = rows["services"].as_array().unwrap();
        let by_id = |id: &str| rows.iter().find(|row| row["id"] == id).unwrap();
        assert_eq!(by_id("gitea")["state"], "ok");
        assert_eq!(by_id("forgejo")["state"], "update");
        assert!(by_id("forgejo")["detail"].as_str().unwrap().contains("1.22.0 → 1.23.0"));
        assert_eq!(by_id("penpot")["state"], "stale");
        assert!(by_id("penpot")["detail"].as_str().unwrap().contains("30 days"));
        assert_eq!(by_id("outline")["state"], "stale");
        assert!(by_id("outline")["detail"].as_str().unwrap().contains("not checked yet"));
        assert_eq!(by_id("adguard-home")["state"], "error");
        assert!(by_id("adguard-home")["detail"].as_str().unwrap().contains("nothing answers"));
        assert!(rows.iter().all(|row| row["id"] != "penpot-copy"), "an unconfigured service is not judged");
        // Nothing configured is not a failure.
        assert_eq!(diagnose(&json!({"services": {}}))["services"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn update_all_covers_only_what_has_a_release_and_a_line() {
        let state = json!({"services": {
            "gitea": {"url": "https://git.example.com/", "update": "docker compose pull",
                "updateAvailable": true, "latest": "1.23.0", "version": "1.22.0"},
            // A newer release but nothing to run.
            "forgejo": {"url": "https://code.example.com/", "update": null, "updateAvailable": true},
            // A line but nothing newer to install.
            "penpot": {"url": "https://design.example.com/", "update": "make up", "updateAvailable": false},
            // Nothing configured at all.
            "outline": {"url": null}
        }});
        assert_eq!(updatable(&state), vec!["gitea".to_owned()]);
        assert!(updatable(&json!({"services": {}})).is_empty());
    }

    #[test]
    fn a_row_says_what_the_last_check_found_or_why_it_failed() {
        assert_eq!(
            check_line(&json!({"version": "1.22.0", "latest": "1.23.0", "updateAvailable": true})),
            "\n      1.22.0 → 1.23.0 · update available"
        );
        assert_eq!(
            check_line(&json!({"version": "1.22.0", "latest": "1.22.0", "updateAvailable": false})),
            "\n      1.22.0 · up to date"
        );
        // A service that doesn't say its version still shows the release it compares against.
        assert_eq!(check_line(&json!({"latest": "5.3.1"})), "\n      latest 5.3.1");
        assert_eq!(check_line(&json!({"error": "nothing answers"})), "\n      ! nothing answers");
        assert_eq!(check_line(&json!({})), "");
    }
}
