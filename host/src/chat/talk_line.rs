//! One vocabulary for what an agent is saying about its work, and folding repeated rows into one
//! (agentes.chat, HASH 3b4c6f2e55). The host decides the state; clients draw it.

use serde_json::{Value, json};

/// `(key, tone)` for a work row. `mine` means the person asked for it; `for_me` means it waits on them.
pub fn state_of_work(state: &str, mine: bool, for_me: bool) -> Option<(String, String)> {
    let decided = match state {
        "done" => return None,
        "failed" => ("notFinished", "failed"),
        "canceled" => ("stopped", "failed"),
        "queued" => ("queued", "working"),
        "waiting_approval" if mine => ("waitingYourApproval", "waiting"),
        "waiting_approval" => ("waitingApproval", "working"),
        "waiting_input" if for_me => ("waitingYourAnswer", "waiting"),
        "waiting_input" => ("waitingInput", "working"),
        "waiting_computer" => ("waitingComputer", "working"),
        _ => ("working", "working"),
    };
    Some((decided.0.to_owned(), decided.1.to_owned()))
}

pub fn state_of_word(word: &str, tone: &str) -> Option<Value> {
    let tone = match tone {
        "you" => "waiting",
        "bad" => "failed",
        _ => "working",
    };
    if word.is_empty() {
        return None;
    }
    Some(json!({"key": word, "tone": tone}))
}

/// Ids of rows hidden because they fold into an earlier row: a run of talk rows with the same
/// `handed` flag and all sharing an asked id or all sharing an asker id. A different row breaks it.
pub fn folds(rows: &[Value]) -> Vec<String> {
    let mut hidden = Vec::new();
    let mut group: Vec<&Value> = Vec::new();
    let flush = |group: &mut Vec<&Value>, hidden: &mut Vec<String>| {
        if group.len() > 1 {
            for row in group.iter().skip(1) {
                if let Some(id) = row["id"].as_str() {
                    hidden.push(id.to_owned());
                }
            }
        }
        group.clear();
    };
    for row in rows {
        let is_talk = row["kind"] == "talk";
        let shares = if group.is_empty() {
            true
        } else {
            let first = group[0];
            first["handed"] == row["handed"]
                && ((!first["askedId"].is_null()
                    && group.iter().all(|r| r["askedId"] == first["askedId"])
                    && row["askedId"] == first["askedId"])
                    || (!first["askerId"].is_null()
                        && group.iter().all(|r| r["askerId"] == first["askerId"])
                        && row["askerId"] == first["askerId"]))
        };
        if !is_talk || !shares {
            flush(&mut group, &mut hidden);
        }
        if is_talk {
            group.push(row);
        }
    }
    flush(&mut group, &mut hidden);
    hidden
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_on_the_person_is_a_waiting_tone_and_a_done_row_is_gone() {
        assert_eq!(state_of_work("waiting_input", true, true), Some(("waitingYourAnswer".into(), "waiting".into())));
        assert_eq!(state_of_work("waiting_input", true, false).unwrap().1, "working");
        assert_eq!(state_of_work("done", true, true), None);
    }

    #[test]
    fn a_failed_run_has_a_failed_tone() {
        assert_eq!(state_of_work("failed", false, false).unwrap().1, "failed");
    }

    #[test]
    fn repeated_rows_about_one_agent_fold_into_the_first() {
        let rows = [
            json!({"kind": "talk", "id": "a", "askedId": "bot", "handed": false}),
            json!({"kind": "talk", "id": "b", "askedId": "bot", "handed": false}),
            json!({"kind": "notice", "id": "c"}),
            json!({"kind": "talk", "id": "d", "askedId": "bot", "handed": false}),
        ];
        assert_eq!(folds(&rows), ["b"]);
    }
}
