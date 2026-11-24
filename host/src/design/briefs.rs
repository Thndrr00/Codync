//! Design briefs and the weekly digest: `createBriefRoutine` turns a brief into a routine that asks a
//! bot to produce its deliverable on a schedule, and `weeklyDigest` hands a bot this computer's design
//! numbers as a compact JSON summary to publish as an artifact.
//!
//! Both reuse what the host already has: the routine store (`routines::Routines::save`), the design
//! insights (`designInsights`) and the same prompt path a handoff uses (`Cmd::Prompt`). Nothing is
//! generated here and nothing leaves the computer.

use crate::agent::bot::Cmd;
use crate::chat::artifacts;
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

pub const METHODS: &[&str] = &["createBriefRoutine", "weeklyDigest"];

/// Monday at 09:00 in this computer's zone: the routine a brief gets when no `cron` says otherwise.
const WEEKLY_CRON: &str = "0 9 * * 1";

/// The artifact the digest publishes; the same title every week so a later call finds it.
const DIGEST_TITLE: &str = "Design digest";

pub fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "createBriefRoutine" => create_brief_routine(hub, b),
        "weeklyDigest" => weekly_digest(hub, b),
        other => bail!("unknown design brief method {other}"),
    }
}

/// `createBriefRoutine {botId, brief, cron?}` → `{routineId, routine, cron}`: one routine, running
/// weekly unless `cron` says otherwise, whose instruction asks the bot to produce and publish the
/// brief's deliverable.
fn create_brief_routine(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    hub.store.bot(bot)?.filter(|row| !row.deleted && !row.config.is_group()).context("unknown bot")?;
    let brief = b["brief"].as_str().map(str::trim).filter(|brief| !brief.is_empty()).context("`brief` is required")?;
    ensure!(brief.len() <= crate::design::MAX_BRIEF, "the brief is at most {} KB", crate::design::MAX_BRIEF / 1024);
    let cron = b["cron"].as_str().map(str::trim).filter(|cron| !cron.is_empty()).unwrap_or(WEEKLY_CRON);
    let instruction = format!(
        "Produce the deliverable this brief describes, then publish it as a self-contained HTML \
         artifact with publish_artifact so the user can open it from their Library. Follow the design \
         system in your profile; use the brief's own facts and invent no numbers. If the brief names a \
         change since the last run, say what changed at the top.\n\nBrief:\n{brief}"
    );
    let body = json!({
        "name": brief_name(brief),
        "instruction": instruction,
        "triggers": [{"type": "cron", "expression": cron, "timeZone": crate::routines::local_zone()}],
        "enabled": true,
    });
    let saved = hub.routines.save(hub, bot, &body)?;
    let routine = saved["routine"].clone();
    let routine_id = routine["id"].as_str().context("the saved routine has no id")?.to_owned();
    Ok(json!({"routineId": routine_id, "routine": routine, "cron": cron}))
}

/// `weeklyDigest {botId}` → `{prompt, summary, asked, artifactId}`: this computer's design numbers as
/// compact JSON, the prompt that asks `bot` to publish them as the `Design digest` artifact, whether
/// that turn started, and the artifact's id when it is already published.
fn weekly_digest(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let summary = crate::design::insights::call(&hub.store, "designInsights", &json!({"botId": bot}))?;
    let compact = serde_json::to_string(&summary)?;
    let prompt = digest_prompt(&compact);
    let asked = hub.send_cmd(bot, Cmd::Prompt { text: prompt.clone(), call: None }).is_ok();
    Ok(json!({
        "prompt": prompt,
        "summary": summary,
        "asked": asked,
        "artifactId": published_digest(&hub.store, bot),
    }))
}

/// The one prompt the digest sends: the numbers, then the artifact it asks for and its rules.
fn digest_prompt(summary: &str) -> String {
    format!(
        "Publish this computer's design digest as an artifact titled \"{DIGEST_TITLE}\".\n\n\
         Write one self-contained HTML page from the summary below, following the design system in \
         your profile: a heading, the few numbers that matter with their units, the most-used systems \
         and templates, and one sentence on what to do next. Use only the numbers given; say \"no data \
         yet\" where one is missing instead of inventing one. If an artifact titled \"{DIGEST_TITLE}\" \
         already exists, publish a new version of it instead of making a second one.\n\n\
         Summary JSON:\n{summary}"
    )
}

/// The id of the bot's published `Design digest`, when an earlier run already published one.
fn published_digest(store: &crate::store::Store, bot: &str) -> Option<String> {
    artifacts::list(store, bot)
        .into_iter()
        .find(|artifact| artifact.is_public() && artifact.title.starts_with(DIGEST_TITLE))
        .map(|artifact| artifact.id)
}

/// A routine name from the brief's first line: short enough to read in the routines list.
fn brief_name(brief: &str) -> String {
    let line = brief.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("deliverable");
    let mut name = String::new();
    for character in line.chars() {
        if character.is_control() {
            continue;
        }
        if name.chars().count() >= 80 {
            break;
        }
        name.push(character);
    }
    let name = name.trim();
    let name = if name.is_empty() { "deliverable" } else { name };
    format!("Brief: {name}")
}

fn bot_id(b: &Value) -> Result<&str> {
    b["botId"].as_str().map(str::trim).filter(|bot| !bot.is_empty()).context("`botId` is required")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::identity::Identity;
    use crate::store::{BotConfig, Store};
    use std::path::{Path, PathBuf};

    fn hub() -> (Arc<Hub>, PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-briefs-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let store = Store::open(Path::new(":memory:")).expect("store");
        let hub = Hub::new(
            store,
            "briefs-test".into(),
            Identity::load_or_create(&dir).expect("identity"),
            "token".into(),
            19224,
        );
        let cfg: BotConfig = serde_json::from_value(json!({"id": "b1", "name": "Mika", "cwd": "/tmp"})).expect("a bot");
        hub.store.save_bot(&cfg).expect("saved bot");
        (hub, dir)
    }

    fn digest_artifact(hub: &Hub, id: &str) {
        let artifact = json!({
            "id": id,
            "botId": "b1",
            "title": "Design digest",
            "size": 1,
            "sha256": "0".repeat(64),
            "createdAt": 1,
            "updatedAt": 2,
            "approval": "draft",
        });
        hub.store.kv_set(&format!("artifact.b1.{id}"), &artifact.to_string()).expect("artifact");
    }

    #[test]
    fn a_brief_names_its_routine_from_its_first_line_without_control_characters() {
        assert_eq!(brief_name("  Weekly\u{7} pricing review\nmore detail"), "Brief: Weekly pricing review");
        assert_eq!(brief_name("\n\n"), "Brief: deliverable");
        assert!(brief_name(&"x".repeat(200)).chars().count() <= "Brief: ".len() + 80);
    }

    #[test]
    fn the_digest_prompt_names_the_artifact_and_carries_the_summary() {
        let prompt = digest_prompt(r#"{"artifacts":2,"decks":1}"#);
        assert!(prompt.contains("Design digest"));
        assert!(prompt.contains(r#""artifacts":2"#));
        assert!(prompt.contains("new version"), "a later run updates the same artifact");
    }

    #[test]
    fn a_brief_saves_one_weekly_routine_and_reports_its_id() {
        let (hub, dir) = hub();
        let answer = call(&hub, "createBriefRoutine", &json!({"botId": "b1", "brief": "Weekly pricing page"}))
            .expect("a routine");
        let id = answer["routineId"].as_str().expect("an id");
        assert_eq!(answer["cron"], WEEKLY_CRON);
        let listed = hub.routines.list("b1", |_| false);
        let routine = &listed["routines"][0];
        assert_eq!(routine["id"], id);
        assert_eq!(routine["name"], "Brief: Weekly pricing page");
        assert_eq!(routine["triggers"][0]["type"], "cron");
        assert!(call(&hub, "createBriefRoutine", &json!({"botId": "b1", "brief": "  "})).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_weekly_digest_carries_the_summary_and_the_published_id() {
        let (hub, dir) = hub();
        let id = uuid::Uuid::new_v4().to_string();
        digest_artifact(&hub, &id);
        let answer = call(&hub, "weeklyDigest", &json!({"botId": "b1"})).expect("a digest");
        let prompt = answer["prompt"].as_str().expect("a prompt");
        assert!(prompt.contains(r#""artifacts":1"#), "{prompt}");
        assert_eq!(answer["summary"]["artifacts"], 1);
        assert_eq!(answer["artifactId"], id.as_str());
        let _ = std::fs::remove_dir_all(dir);
    }
}
