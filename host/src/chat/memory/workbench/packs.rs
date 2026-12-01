//! Knowledge packs in the memory tools: attach a folder or document, see what was indexed or left out, refresh,
//! change the refresh policy, search the way the bot does (with its citations), and remove.

use super::{action, arg, choice, field, item};
use crate::chat::memory::dates::ymd;
use crate::chat::memory::knowledge::{self, Refresh};
use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::fmt::Write as _;

pub(super) const ACTIONS: &[&str] = &["packAdd", "packRefresh", "packPolicy", "packRemove", "packSearch"];
/// Files listed per pack in its contents.
const LISTED: usize = 60;

fn policies(current: Refresh) -> (String, Vec<Value>) {
    (current.id(), Refresh::ALL.iter().map(|r| choice(&(*r).id(), (*r).label())).collect())
}

fn search_key(cfg: &BotConfig) -> String {
    format!("memory.packs.search.{}", cfg.id)
}

/// The section; a list that can't be read shows its error in place of the packs.
pub(super) fn section(hub: &Hub, cfg: &BotConfig) -> Value {
    let (packs, problem) = match knowledge::packs(&hub.store, &cfg.id) {
        Ok(packs) => (packs, None),
        Err(error) => (Vec::new(), Some(format!("{error:#}"))),
    };
    let mut items = Vec::new();
    if let Some(problem) = problem {
        items.push(item("error", "Packs unreadable", &problem, &problem, vec![], vec![]));
    }
    if let Ok(Some(last)) = hub.store.kv_read(&search_key(cfg))
        && let Ok(last) = serde_json::from_str::<Value>(&last)
    {
        let mut text = String::new();
        for hit in last["results"].as_array().into_iter().flatten() {
            let _ = writeln!(
                text,
                "{} {}",
                hit["citation"].as_str().unwrap_or_default(),
                hit["text"].as_str().unwrap_or_default()
            );
        }
        if text.is_empty() {
            text.push_str("Nothing matched.");
        }
        items.push(item("search", "Last search", last["query"].as_str().unwrap_or_default(), &text, vec![], vec![]));
    }
    for pack in &packs {
        let args = json!({"pack": pack.id});
        let (current, options) = policies(pack.refresh);
        let mut text = format!("Source: {}\n", pack.path);
        if let Some(error) = &pack.error {
            let _ = writeln!(text, "Last refresh failed: {error}. The previous index is still used.");
        }
        let _ = writeln!(text, "\nIndexed files ({}):", pack.files);
        if let Ok(listing) = knowledge::files(&hub.store, cfg, &pack.id) {
            for path in listing.iter().take(LISTED) {
                let _ = writeln!(text, "- {path}");
            }
            if listing.len() > LISTED {
                let _ = writeln!(text, "… and {} more", listing.len() - LISTED);
            }
        }
        if !pack.skipped.is_empty() {
            let _ = write!(text, "\nLeft out:\n- {}", pack.skipped.join("\n- "));
        }
        items.push(item(
            &format!("pack:{}", pack.id),
            &pack.name,
            &format!(
                "{} files · {} lines · refreshed {} · {}{}",
                pack.files,
                pack.lines,
                ymd(pack.indexed_at),
                pack.refresh.label(),
                if pack.error.is_some() { " · refresh failed" } else { "" }
            ),
            &text,
            vec![],
            vec![
                action("packRefresh", "Refresh now", args.clone(), vec![], ""),
                action(
                    "packPolicy",
                    "Refresh policy",
                    args.clone(),
                    vec![field("refresh", "Refresh", &current, false, options)],
                    "",
                ),
                action(
                    "packRemove",
                    "Remove",
                    args,
                    vec![],
                    "Remove this pack? Its index is deleted; the original files are never touched.",
                ),
            ],
        ));
    }
    let (current, options) = policies(Refresh::Manual);
    let mut actions = vec![action(
        "packAdd",
        "Attach folder or document",
        json!({}),
        vec![
            field("name", "Pack name", "", false, vec![]),
            field("path", "Full path of the folder or document", "", false, vec![]),
            field("refresh", "Refresh", &current, false, options),
        ],
        "",
    )];
    if !packs.is_empty() {
        actions.push(action(
            "packSearch",
            "Search packs",
            json!({}),
            vec![field("query", "Words to find", "", false, vec![])],
            "",
        ));
    }
    super::section(
        "packs",
        "Knowledge packs",
        "Folders or documents the bot reads as read-only knowledge and cites as [pack/path:line]. Codync indexes their text and never writes the source; the bot is told not to copy them into memory or edit their files.",
        items,
        actions,
    )
}

pub(super) fn act(hub: &Hub, cfg: &BotConfig, name: &str, args: &Value, confirmed: bool) -> Result<()> {
    let refresh = || -> Result<Refresh> { Refresh::parse(arg(args, "refresh")?).context("Choose a refresh policy.") };
    match name {
        "packAdd" => {
            knowledge::add(&hub.store, cfg, arg(args, "name")?, arg(args, "path")?, refresh()?)?;
        }
        "packRefresh" => knowledge::refresh(&hub.store, cfg, arg(args, "pack")?)?,
        "packPolicy" => knowledge::set_policy(&hub.store, cfg, arg(args, "pack")?, refresh()?)?,
        "packRemove" => {
            if !confirmed {
                bail!("Confirm removing this pack first.");
            }
            knowledge::remove(&hub.store, cfg, arg(args, "pack")?)?;
        }
        "packSearch" => {
            let query = arg(args, "query")?;
            let results = knowledge::search(&hub.store, cfg, query, None)?;
            hub.store.kv_set(&search_key(cfg), &json!({"query": query, "results": results}).to_string())?;
        }
        _ => bail!("Unknown knowledge pack action."),
    }
    if name != "packSearch" {
        // The instructions carry each pack's name, size and policy: make every screen reload them.
        crate::chat::memory::screen_changed(hub, &cfg.id);
    }
    Ok(())
}
