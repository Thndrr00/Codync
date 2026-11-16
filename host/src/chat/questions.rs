//! Questions a bot puts to the user as a card in its chat (`ask_questions`), and the answer that
//! comes back as the user's next message (`answerQuestions`).
//!
//! A turn shouldn't hold a tool open for a person: the tool posts the card and returns, the user
//! answers whenever they like, and the answer is posted like a typed message so the bot carries
//! on in a turn of its own.

use crate::hub::Hub;
use crate::store::{EntryKind, Lane};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

pub const TOOLS: [&str; 1] = ["ask_questions"];

/// A card shows at most this many questions; more needs a conversation, not a card.
pub const MAX_QUESTIONS: usize = 5;
const MAX_PROMPT: usize = 500;
const MAX_OPTIONS: usize = 8;
const MAX_OPTION: usize = 120;
const MAX_ANSWER: usize = 1000;

pub fn tools() -> [Value; 1] {
    [json!({
        "name": "ask_questions",
        "description": "Ask the user a few questions with answers to pick from (at most 5), as a card in this chat. Use it when a choice decides what you make next and the options are short; the card posts now and the user's answer arrives as their next message, so end your turn after calling it. Don't repeat the questions in your reply.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "questions": {
                    "type": "array",
                    "minItems": 1,
                    "maxItems": MAX_QUESTIONS,
                    "items": {
                        "type": "object",
                        "properties": {
                            "id": {"type": "string", "description": "A short id you use to tell the answers apart."},
                            "prompt": {"type": "string", "description": "The question, one sentence."},
                            "options": {"type": "array", "items": {"type": "string"}, "minItems": 2, "maxItems": MAX_OPTIONS,
                                "description": "2 to 8 short answers to pick from."},
                            "allowOther": {"type": "boolean", "description": "Also let the user type an answer of their own."}
                        },
                        "required": ["id", "prompt", "options"]
                    }
                }
            },
            "required": ["questions"]
        },
        "annotations": {"readOnlyHint": false, "idempotentHint": false}
    })]
}

/// Posts the card; the user's answer comes later through [`answer`].
pub fn call(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("unknown bot")?;
    let questions = checked(args)?;
    let lane = hub.runtime(bot).lane.unwrap_or_else(|| Lane::main(bot));
    let data = json!({
        "text": if questions.len() == 1 { "Asked you a question.".to_owned() } else { format!("Asked you {} questions.", questions.len()) },
        "questions": questions,
        "status": "waiting",
    });
    let entry = hub
        .add_entry(&lane, EntryKind::Notice, hub.store.max_turn(&row.config.id), &data)
        .context("couldn't post the questions")?;
    Ok(json!({
        "entryId": entry.id,
        "questions": questions.len(),
        "status": "waiting",
        "hint": "The card is in the chat. End your turn; the user's answer arrives as their next message.",
    }))
}

/// The card's questions, checked.
fn checked(args: &Value) -> Result<Vec<Value>> {
    let list = args["questions"].as_array().context("questions is required")?;
    ensure!(!list.is_empty(), "ask at least one question");
    ensure!(list.len() <= MAX_QUESTIONS, "a card holds at most {MAX_QUESTIONS} questions");
    let mut ids = std::collections::HashSet::new();
    list.iter()
        .map(|q| {
            let id =
                q["id"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("each question needs an id")?;
            ensure!(id.len() <= 64, "a question id is at most 64 characters");
            ensure!(ids.insert(id.to_owned()), "question ids must be different");
            let prompt = q["prompt"]
                .as_str()
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .context("each question needs a prompt")?;
            ensure!(prompt.chars().count() <= MAX_PROMPT, "a question is at most {MAX_PROMPT} characters");
            let options: Vec<&str> = q["options"]
                .as_array()
                .context("each question needs options")?
                .iter()
                .filter_map(Value::as_str)
                .collect();
            ensure!((2..=MAX_OPTIONS).contains(&options.len()), "each question has 2 to {MAX_OPTIONS} options");
            for option in &options {
                let option = option.trim();
                ensure!(
                    !option.is_empty() && option.chars().count() <= MAX_OPTION,
                    "an option is 1 to {MAX_OPTION} characters"
                );
            }
            Ok(json!({
                "id": id,
                "prompt": prompt,
                "options": options.iter().map(|o| o.trim()).collect::<Vec<_>>(),
                "allowOther": q["allowOther"].as_bool().unwrap_or(false),
            }))
        })
        .collect()
}

/// `answerQuestions {botId, entryId, answers: [{id, answer}]}`: records the answers as the user's
/// next message to the bot and marks the card answered.
pub fn answer(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = b["botId"].as_str().filter(|id| !id.is_empty()).context("botId is required")?;
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("unknown bot")?;
    let id = b["entryId"].as_str().filter(|id| !id.is_empty()).context("entryId is required")?;
    let entry = hub.store.entry(id).filter(|e| e.bot_id == bot).context("unknown card")?;
    ensure!(entry.kind == EntryKind::Notice.as_str(), "that isn't a questions card");
    let questions = entry.data["questions"].as_array().cloned().unwrap_or_default();
    ensure!(!questions.is_empty(), "that isn't a questions card");
    if entry.data["status"] == "answered" {
        bail!("These questions were already answered");
    }
    let answers = answers(&questions, &b["answers"])?;
    let mut lines = vec!["Answers to your questions:".to_owned()];
    for question in &questions {
        let qid = question["id"].as_str().unwrap_or_default();
        let prompt = question["prompt"].as_str().unwrap_or_default();
        let answer = answers.iter().find(|(id, _)| id.as_str() == qid).map(|(_, a)| a.as_str()).unwrap_or_default();
        lines.push(format!("- {prompt} → {answer}"));
    }
    let lane = entry.thread_id.as_deref().map_or_else(|| Lane::main(bot), |root| Lane::in_thread(bot, root));
    let mut data = entry.data.clone();
    data["status"] = "answered".into();
    data["answers"] = answers.iter().map(|(id, answer)| json!({"id": id, "answer": answer})).collect::<Vec<_>>().into();
    hub.set_entry(id, &data);
    let posted = crate::chat::messages::post_in_lane(
        hub,
        &row.config,
        lane,
        json!({"text": lines.join("\n"), "answersTo": id}),
    )?;
    Ok(json!({"answered": true, "entry": posted}))
}

/// The answers the card asked for, in the card's order.
fn answers(questions: &[Value], given: &Value) -> Result<Vec<(String, String)>> {
    let list = given.as_array().context("answers is required")?;
    let mut out = Vec::new();
    for question in questions {
        let id = question["id"].as_str().unwrap_or_default();
        let answer = list
            .iter()
            .find(|a| a["id"].as_str() == Some(id))
            .and_then(|a| a["answer"].as_str())
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .with_context(|| format!("missing an answer for {id}"))?;
        ensure!(answer.chars().count() <= MAX_ANSWER, "an answer is at most {MAX_ANSWER} characters");
        let listed =
            question["options"].as_array().is_some_and(|options| options.iter().any(|o| o.as_str() == Some(answer)));
        ensure!(
            listed || question["allowOther"].as_bool().unwrap_or(false),
            "the answer to {id} must be one of its options"
        );
        out.push((id.to_owned(), answer.to_owned()));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn questions() -> Value {
        json!({"questions": [
            {"id": "look", "prompt": "Which look?", "options": ["Editorial", "Bold"]},
            {"id": "tone", "prompt": "How formal?", "options": ["Plain", "Playful"], "allowOther": true},
        ]})
    }

    #[test]
    fn a_card_holds_one_to_five_checked_questions() {
        let checked = checked(&questions()).expect("valid");
        assert_eq!(checked.len(), 2);
        assert_eq!(checked[0]["options"], json!(["Editorial", "Bold"]));
        assert_eq!(checked[1]["allowOther"], true);
        assert!(checked(&json!({"questions": []})).is_err());
        let six: Vec<Value> =
            (0..6).map(|i| json!({"id": format!("q{i}"), "prompt": "p", "options": ["a", "b"]})).collect();
        assert!(checked(&json!({"questions": six})).is_err());
        let one_option = json!({"questions": [{"id": "a", "prompt": "p", "options": ["only"]}]});
        assert!(checked(&one_option).is_err());
        let repeated = json!({"questions": [
            {"id": "a", "prompt": "p", "options": ["a", "b"]},
            {"id": "a", "prompt": "q", "options": ["a", "b"]},
        ]});
        assert!(checked(&repeated).is_err(), "ids tell the answers apart");
    }

    #[test]
    fn every_question_needs_an_answer() {
        let questions = checked(&questions()).expect("valid");
        let given = json!([{"id": "look", "answer": "Bold"}, {"id": "tone", "answer": "Plain"}]);
        assert_eq!(answers(&questions, &given).expect("answers").len(), 2);
        assert!(answers(&questions, &json!([{"id": "look", "answer": "Bold"}])).is_err());
        assert!(answers(&questions, &json!([{"id": "look", "answer": "  "}, {"id": "tone", "answer": "x"}])).is_err());
    }
}
