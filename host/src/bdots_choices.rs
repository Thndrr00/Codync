#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/choices.ts` (Apache 2.0): the choice cards (ADR 0124), the same on the web
//! and the phone.
//!
//! Options lettered A, B, C…, then "another answer" (a written one, picked as the index past the last option), one
//! question at a time with Back and Next, and the answer sent once every question has its pick. A letter key's option; a
//! card's draft (the step, each question's pick and what was written); a pick on the current question (it moves to the
//! next open one, and `send` holds every pick once none is left); Back and Next, the second only past an answered
//! question; what was picked, or written instead, question by question; the person's reply without the agent's handle;
//! and the reply's questions and answers apart while its words still say them.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// The letter an option's index starts from.
pub const LETTER_A: u32 = 65;

/// The error code that says someone answered first: not a failure to retry.
pub const ANSWERED_CODE: &str = "choices.answered";

/// One option of a question.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Alternative {
    pub label: String,
}

/// One question of a card, with its options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    pub question: String,
    pub options: Vec<Alternative>,
}

/// A card's draft: the step, each question's pick, and what was written for a written answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub step: usize,
    pub picks: Vec<Option<usize>>,
    pub others: Vec<Option<String>>,
}

/// What a card sends: the pick of each question, and what was written where one was answered in words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    pub picks: Vec<usize>,
    pub others: Option<Vec<Option<String>>>,
}

/// A pick on the current question: the draft after it, and the answer once every question has its pick.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picked {
    pub draft: Draft,
    pub send: Option<Answer>,
}

/// What was picked, or written instead, for one question.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SummaryRow {
    pub question: String,
    pub letter: String,
    pub label: String,
    pub written: bool,
}

/// A reply's question and answer, apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReplyRow {
    pub question: String,
    pub answer: String,
}

/// An option's letter: A, B, C…
pub fn choice_letter(index: usize) -> String {
    char::from_u32(LETTER_A + index as u32).map(|letter| letter.to_string()).unwrap_or_default()
}

/// The option a letter key names, from zero; none when the key is no letter.
pub fn letter_of_key(key: &str) -> Option<usize> {
    let mut chars = key.chars();
    let (Some(ch), None) = (chars.next(), chars.next()) else { return None };
    if !ch.is_ascii_alphabetic() {
        return None;
    }
    Some((ch.to_ascii_uppercase() as u32 - LETTER_A) as usize)
}

/// The option a letter key picks ("b" → 1), none when the key names none of `count` options.
pub fn choice_of_key(key: &str, count: usize) -> Option<usize> {
    letter_of_key(key).filter(|index| *index < count)
}

/// The pick that is "another answer" on a question: the one past its last option.
pub fn other_choice(question: &Question) -> usize {
    question.options.len()
}

/// A card's draft, with nothing picked.
pub fn empty_draft(questions: &[Question]) -> Draft {
    Draft { step: 0, picks: vec![None; questions.len()], others: vec![None; questions.len()] }
}

/// The first question after `step` without a pick.
pub fn open_after(draft: &Draft, step: usize) -> Option<usize> {
    draft.picks.iter().enumerate().position(|(index, pick)| pick.is_none() && index > step)
}

/// The first question without a pick.
pub fn any_open(draft: &Draft) -> Option<usize> {
    draft.picks.iter().position(|pick| pick.is_none())
}

/// A pick on the current question (`written`: what was written for "another answer"): it goes to the next question still
/// open, and `send` holds every pick once none is left.
pub fn pick_choice(draft: &Draft, option: usize, written: Option<&str>) -> Picked {
    let mut picks = draft.picks.clone();
    let mut others = draft.others.clone();
    if draft.step < picks.len() {
        picks[draft.step] = Some(option);
    }
    if draft.step < others.len() {
        others[draft.step] = written.map(str::to_owned);
    }
    let open = open_after(draft, draft.step);
    let any = any_open(&Draft { picks: picks.clone(), ..draft.clone() });
    let Some(any) = any else {
        let all: Vec<usize> = picks.iter().flatten().copied().collect();
        let written_any = others.iter().any(Option::is_some);
        return Picked {
            draft: Draft { picks, others: others.clone(), ..draft.clone() },
            send: Some(Answer { picks: all, others: written_any.then_some(others) }),
        };
    };
    Picked { draft: Draft { step: open.unwrap_or(any), picks, others }, send: None }
}

/// Back and Next: Next only past a question already answered.
pub fn move_step(draft: &Draft, by: i64) -> Draft {
    let step = draft.step as i64 + by;
    if step < 0 || step >= draft.picks.len() as i64 {
        return draft.clone();
    }
    if by == 1 && draft.picks.get(draft.step).copied().flatten().is_none() {
        return draft.clone();
    }
    Draft { step: step as usize, ..draft.clone() }
}

/// What was picked, or written instead, question by question, as the answered card shows it.
pub fn choice_summary(questions: &[Question], picks: &[Option<usize>], others: &[Option<String>]) -> Vec<SummaryRow> {
    questions
        .iter()
        .enumerate()
        .map(|(index, question)| {
            let pick = picks.get(index).copied().flatten().map(|pick| pick as i64).unwrap_or(-1);
            let written = if pick >= 0 && pick as usize == other_choice(question) {
                others.get(index).cloned().flatten()
            } else {
                None
            };
            let label = written
                .clone()
                .or_else(|| question.options.get(pick.max(0) as usize).map(|option| option.label.clone()))
                .unwrap_or_default();
            SummaryRow {
                question: question.question.clone(),
                letter: if pick >= 0 { choice_letter(pick as usize) } else { String::new() },
                label,
                written: written.is_some(),
            }
        })
        .collect()
}

/// The person's reply as its compact line shows it: without the agent's @handle the server put in front.
pub fn choice_reply_line(body: &str) -> String {
    let Some(rest) = body.strip_prefix('@') else { return body.to_owned() };
    let handle =
        rest.find(|ch: char| !(ch.is_alphanumeric() || ch == '.' || ch == '_' || ch == '-')).unwrap_or(rest.len());
    if handle == 0 {
        return body.to_owned();
    }
    let after = rest.get(handle..).unwrap_or("");
    if !after.starts_with(char::is_whitespace) {
        return body.to_owned();
    }
    after.trim_start().to_owned()
}

/// Whether an entry of a reply's answers is a question and an answer, both text.
pub fn is_answer_entry(entry: &Value) -> bool {
    entry.get("question").and_then(Value::as_str).is_some() && entry.get("answer").and_then(Value::as_str).is_some()
}

/// The reply's questions and answers apart (`meta.choiceReply.answers`), so the question reads quiet and the answer
/// stands out; none when the message doesn't carry them or its words no longer say them.
pub fn reply_rows(body: &str, meta: Option<&Value>) -> Option<Vec<ReplyRow>> {
    let answers = meta?.get("choiceReply")?.get("answers")?.as_array()?;
    if answers.is_empty() || !answers.iter().all(is_answer_entry) {
        return None;
    }
    let rows: Vec<ReplyRow> = answers
        .iter()
        .map(|entry| ReplyRow {
            question: entry.get("question").and_then(Value::as_str).unwrap_or("").to_owned(),
            answer: entry.get("answer").and_then(Value::as_str).unwrap_or("").to_owned(),
        })
        .collect();
    let said = rows.iter().map(|row| format!("{} {}", row.question, row.answer)).collect::<Vec<_>>().join("\n");
    (said == choice_reply_line(body)).then_some(rows)
}

/// Someone answered first (the server's 409): not a failure to retry, the card just shows their pick.
pub fn answered_first(code: Option<&str>) -> bool {
    code == Some(ANSWERED_CODE)
}

/// The state the card reads.
pub fn view() -> Value {
    let questions = vec![
        Question {
            question: "¿Color?".to_owned(),
            options: vec![Alternative { label: "Rojo".to_owned() }, Alternative { label: "Azul".to_owned() }],
        },
        Question {
            question: "¿Talla?".to_owned(),
            options: vec![
                Alternative { label: "S".to_owned() },
                Alternative { label: "M".to_owned() },
                Alternative { label: "L".to_owned() },
            ],
        },
    ];
    let empty = empty_draft(&questions);
    let first = pick_choice(&empty, 0, None);
    let second = pick_choice(&first.draft, other_choice(&questions[1]), Some("XL"));
    let back = move_step(&first.draft, -1);
    let blocked = move_step(&empty, 1);
    let summary = choice_summary(&questions, &[Some(0), Some(3)], &[None, Some("XL".to_owned())]);
    let body = "@ada ¿Color? Rojo\n¿Talla? XL";
    let meta = json!({ "choiceReply": { "answers": [
        { "question": "¿Color?", "answer": "Rojo" },
        { "question": "¿Talla?", "answer": "XL" },
    ]}});
    let rows = reply_rows(body, Some(&meta));
    json!({
        "headline": format!("{} questions · {} options", questions.len(), other_choice(&questions[1])),
        "tone": "accent",
        "icon": "list.bullet.rectangle",
        "limits": { "letterA": LETTER_A, "answeredCode": ANSWERED_CODE },
        "letters": (0..4).map(choice_letter).collect::<Vec<_>>(),
        "keys": {
            "b": choice_of_key("b", 3),
            "B": choice_of_key("B", 3),
            "d": choice_of_key("d", 3),
            "one": choice_of_key("1", 3),
            "two": choice_of_key("ab", 3),
            "letter": letter_of_key("z"),
        },
        "questions": questions.iter().map(|question| json!({
            "question": question.question,
            "options": question.options.iter().map(|option| option.label.clone()).collect::<Vec<_>>(),
            "other": other_choice(question),
        })).collect::<Vec<_>>(),
        "empty": { "step": empty.step, "picks": empty.picks, "others": empty.others },
        "first": {
            "step": first.draft.step,
            "picks": first.draft.picks,
            "send": first.send,
        },
        "second": {
            "step": second.draft.step,
            "picks": second.draft.picks,
            "others": second.draft.others,
            "send": second.send.as_ref().map(|answer| json!({ "picks": answer.picks, "others": answer.others })),
        },
        "moved": { "back": back.step, "blocked": blocked.step },
        "summary": summary.iter().map(|row| json!({
            "question": row.question,
            "letter": row.letter,
            "label": row.label,
            "written": row.written,
        })).collect::<Vec<_>>(),
        "reply": {
            "line": choice_reply_line(body),
            "rows": rows.as_ref().map(|rows| rows.iter().map(|row| json!({ "question": row.question, "answer": row.answer })).collect::<Vec<_>>()),
            "broken": reply_rows("@ada otras palabras", Some(&meta)).is_none(),
            "none": reply_rows(body, None).is_none(),
        },
        "checks": {
            "answered": [answered_first(Some(ANSWERED_CODE)), answered_first(Some("choices.failed")), answered_first(None)],
            "other": [other_choice(&questions[0]), other_choice(&questions[1])],
            "open": [any_open(&empty), open_after(&empty, 0)],
        },
        "line": format!("{} · {}", questions.len(), choice_reply_line(body)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn questions() -> Vec<Question> {
        vec![
            Question {
                question: "¿Color?".to_owned(),
                options: vec![Alternative { label: "Rojo".to_owned() }, Alternative { label: "Azul".to_owned() }],
            },
            Question {
                question: "¿Talla?".to_owned(),
                options: vec![
                    Alternative { label: "S".to_owned() },
                    Alternative { label: "M".to_owned() },
                    Alternative { label: "L".to_owned() },
                ],
            },
        ]
    }

    #[test]
    fn the_letters_and_the_keys() {
        assert_eq!(choice_letter(0), "A");
        assert_eq!(choice_letter(1), "B");
        assert_eq!(choice_letter(25), "Z");
        assert_eq!(letter_of_key("b"), Some(1));
        assert_eq!(letter_of_key("B"), Some(1));
        assert_eq!(letter_of_key("z"), Some(25));
        assert_eq!(letter_of_key("1"), None);
        assert_eq!(letter_of_key("ab"), None);
        assert_eq!(letter_of_key(""), None);
        assert_eq!(letter_of_key("á"), None);
        assert_eq!(choice_of_key("b", 3), Some(1));
        assert_eq!(choice_of_key("d", 3), None);
        assert_eq!(choice_of_key("c", 3), Some(2));
        assert_eq!(choice_of_key("A", 1), Some(0));
        assert_eq!(other_choice(&questions()[0]), 2);
        assert_eq!(other_choice(&questions()[1]), 3);
    }

    #[test]
    fn the_draft() {
        let questions = questions();
        let empty = empty_draft(&questions);
        assert_eq!(empty.step, 0);
        assert_eq!(empty.picks, [None, None]);
        assert_eq!(empty.others, [None, None]);
        assert_eq!(any_open(&empty), Some(0));
        assert_eq!(open_after(&empty, 0), Some(1));
        assert_eq!(open_after(&empty, 1), None);
        // a pick on the current question moves to the next open one
        let first = pick_choice(&empty, 0, None);
        assert_eq!(first.draft.step, 1);
        assert_eq!(first.draft.picks, [Some(0), None]);
        assert_eq!(first.send, None);
        // the last one sends every pick, and what was written
        let second = pick_choice(&first.draft, 3, Some("XL"));
        assert_eq!(second.draft.step, 1);
        assert_eq!(second.draft.others, [None, Some("XL".to_owned())]);
        assert_eq!(second.send, Some(Answer { picks: vec![0, 3], others: Some(vec![None, Some("XL".to_owned())]) }));
        // a one-question card answers on the first click
        let one = vec![Question { question: "¿?".to_owned(), options: vec![Alternative { label: "Sí".to_owned() }] }];
        let picked = pick_choice(&empty_draft(&one), 0, None);
        assert_eq!(picked.send, Some(Answer { picks: vec![0], others: None }));
        // a written answer that is cleared
        let cleared = pick_choice(&first.draft, 1, None);
        assert_eq!(cleared.draft.others, [None, None]);
        // Back and Next, the second only past an answered question
        assert_eq!(move_step(&first.draft, -1).step, 0);
        assert_eq!(move_step(&empty, 1).step, 0);
        assert_eq!(move_step(&empty, -1).step, 0);
        assert_eq!(move_step(&first.draft, 1).step, 1);
        assert_eq!(move_step(&Draft::default(), 1).step, 0);
    }

    #[test]
    fn the_summary() {
        let questions = questions();
        let rows = choice_summary(&questions, &[Some(0), Some(3)], &[None, Some("XL".to_owned())]);
        assert_eq!(
            rows[0],
            SummaryRow {
                question: "¿Color?".to_owned(),
                letter: "A".to_owned(),
                label: "Rojo".to_owned(),
                written: false
            }
        );
        assert_eq!(rows[1].letter, "D");
        assert_eq!(rows[1].label, "XL");
        assert!(rows[1].written);
        let empty = choice_summary(&questions, &[None, None], &[]);
        assert_eq!(empty[0].letter, "");
        assert_eq!(empty[0].label, "Rojo");
        assert!(!empty[0].written);
        let beyond = choice_summary(&questions, &[Some(9)], &[]);
        assert_eq!(beyond[0].letter, "J");
        assert_eq!(beyond[0].label, "");
    }

    #[test]
    fn the_reply() {
        assert_eq!(choice_reply_line("@ada ¡Rojo y XL!"), "¡Rojo y XL!");
        assert_eq!(choice_reply_line("@ada.o-1   Hola"), "Hola");
        assert_eq!(choice_reply_line("Hola"), "Hola");
        assert_eq!(choice_reply_line("@ Hola"), "@ Hola");
        assert_eq!(choice_reply_line("@ada"), "@ada");
        // the reply's questions and answers apart, while its words still say them
        let body = "@ada ¿Color? Rojo\n¿Talla? XL";
        let meta = json!({ "choiceReply": { "answers": [
            { "question": "¿Color?", "answer": "Rojo" },
            { "question": "¿Talla?", "answer": "XL" },
        ]}});
        let rows = reply_rows(body, Some(&meta)).unwrap_or_default();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], ReplyRow { question: "¿Color?".to_owned(), answer: "Rojo".to_owned() });
        assert_eq!(reply_rows("@ada otras palabras", Some(&meta)), None);
        assert_eq!(reply_rows(body, None), None);
        assert_eq!(reply_rows(body, Some(&json!({ "choiceReply": { "answers": [] } }))), None);
        assert_eq!(reply_rows(body, Some(&json!({ "choiceReply": { "answers": [{ "question": "x" }] } }))), None);
        assert_eq!(reply_rows(body, Some(&json!({ "choiceReply": {} }))), None);
        assert!(is_answer_entry(&json!({ "question": "q", "answer": "a" })));
        assert!(!is_answer_entry(&json!({ "question": "q" })));
        assert!(!is_answer_entry(&json!("nope")));
        // someone answered first
        assert!(answered_first(Some("choices.answered")));
        assert!(!answered_first(Some("choices.failed")));
        assert!(!answered_first(None));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["letterA"], 65);
        assert_eq!(state["limits"]["answeredCode"], "choices.answered");
        assert_eq!(state["letters"], json!(["A", "B", "C", "D"]));
        assert_eq!(state["keys"]["b"], 1);
        assert_eq!(state["keys"]["B"], 1);
        assert_eq!(state["keys"]["d"], null);
        assert_eq!(state["keys"]["one"], null);
        assert_eq!(state["keys"]["two"], null);
        assert_eq!(state["keys"]["letter"], 25);
        assert_eq!(state["questions"][1]["other"], 3);
        assert_eq!(state["empty"]["picks"], json!([null, null]));
        assert_eq!(state["first"]["step"], 1);
        assert_eq!(state["first"]["picks"], json!([0, null]));
        assert_eq!(state["first"]["send"], null);
        assert_eq!(state["second"]["picks"], json!([0, 3]));
        assert_eq!(state["second"]["others"], json!([null, "XL"]));
        assert_eq!(state["second"]["send"], json!({ "picks": [0, 3], "others": [null, "XL"] }));
        assert_eq!(state["moved"], json!({ "back": 0, "blocked": 0 }));
        assert_eq!(state["summary"][0]["letter"], "A");
        assert_eq!(state["summary"][1]["label"], "XL");
        assert_eq!(state["summary"][1]["written"], true);
        assert_eq!(state["reply"]["line"], "¿Color? Rojo\n¿Talla? XL");
        assert_eq!(state["reply"]["rows"].as_array().map(Vec::len), Some(2));
        assert_eq!(state["reply"]["broken"], true);
        assert_eq!(state["reply"]["none"], true);
        assert_eq!(state["checks"]["answered"], json!([true, false, false]));
        assert_eq!(state["checks"]["other"], json!([2, 3]));
        assert_eq!(state["checks"]["open"], json!([0, 1]));
        assert_eq!(state["line"], "2 · ¿Color? Rojo\n¿Talla? XL");
    }
}
