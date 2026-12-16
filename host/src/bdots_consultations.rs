#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/consultations.ts` and `ui/src/agent-talk.ts` (Apache 2.0): the questions
//! two agents ask each other before answering.
//!
//! The bracketed line the server opens a relayed mention with, and an agent's message as people read it (without that
//! line); a question's subject as one line of a row (its first sentence of prose, without the line or Markdown, cut at the
//! longest, an ellipsis taking the last place); what a consultation is (the agent, its id, whether it was answered,
//! expired or failed, the question and the answer); an answer that came back empty told as "couldn't answer"; the
//! consultations of an agent's reply, bad entries left out; the two agents' conversation as people read it, without the
//! relay line; one line of an answer for the folded card; and a pair row's time, the clock while it's out and "took" after.
//!
//! Reuses `bdots_markdown::plain_lines` and `bdots_markdown::plain_line`. Only `botInsights` uses this.

use serde_json::{Value, json};

use crate::bdots_markdown::{plain_line, plain_lines};

/// How long an agent waits for another one's answer.
pub const CONSULTATION_MINUTES: i64 = 15;

/// The most a question's subject holds: one line of a row.
pub const SUBJECT_CHARS: usize = 120;

/// How a consultation ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    Answered,
    Expired,
    #[default]
    Failed,
}

impl Status {
    /// The word the status is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Answered => "answered",
            Status::Expired => "expired",
            Status::Failed => "failed",
        }
    }

    /// A status read from its word; a word the server doesn't know reads as failed.
    pub fn parse(text: &str) -> Status {
        match text {
            "answered" => Status::Answered,
            "expired" => Status::Expired,
            _ => Status::Failed,
        }
    }
}

/// One agent's question to another, from `meta.consulted`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Consultation {
    pub agent_id: String,
    pub consultation_id: String,
    pub status: Status,
    pub question: String,
    pub answer: Option<String>,
}

/// Two agents' conversation as people read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Talk {
    pub question: String,
    pub messages: Vec<String>,
}

/// The bracketed line the server opens a relayed mention with, when the text starts with one.
pub fn relay_line_of(text: &str) -> Option<&str> {
    let start = text.len() - text.trim_start().len();
    let rest = text.get(start..)?;
    if !rest.starts_with("[@") {
        return None;
    }
    let end = rest.find(']')?;
    let inner = rest.get(..end)?;
    if !inner.contains(" mentioned you in ") || !inner.contains("so it reaches you here") {
        return None;
    }
    rest.get(..=end)
}

/// An agent's message as people read it: without the relay line the server wrote for the agent.
pub fn without_relay_line(text: &str) -> String {
    match relay_line_of(text) {
        Some(line) => {
            let start = text.len() - text.trim_start().len();
            text.get(start + line.len()..).unwrap_or("").trim_start().to_owned()
        }
        None => text.to_owned(),
    }
}

/// A line's first sentence: up to its first full stop, exclamation, question or ellipsis followed by a space or its end.
pub fn first_sentence(line: &str) -> &str {
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    for (index, (byte, ch)) in chars.iter().enumerate() {
        if !matches!(ch, '.' | '!' | '?' | '…') {
            continue;
        }
        let next = chars.get(index + 1).map(|(_, ch)| *ch);
        if next.is_none_or(char::is_whitespace) {
            return line.get(..byte + ch.len_utf8()).unwrap_or(line);
        }
    }
    line
}

/// A text cut at `max` characters, at a word when one is past its middle, an ellipsis taking the last place.
pub fn clip_text(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        return text.to_owned();
    }
    let cut: Vec<char> = chars.get(..max.saturating_sub(1)).unwrap_or_default().to_vec();
    let kept: Vec<char> = match cut.iter().rposition(|ch| *ch == ' ') {
        Some(space) if space >= max / 2 => cut.get(..space).unwrap_or_default().to_vec(),
        _ => cut,
    };
    let mut out: String = kept.into_iter().collect();
    while out.ends_with(|ch: char| ch.is_whitespace() || ",;:–—-".contains(ch)) {
        out.pop();
    }
    format!("{out}…")
}

/// What a question between two agents is about, as one line of a row: the first sentence of its first line of prose,
/// without the relay line or Markdown, cut at the longest. Empty when there is no question to take it from.
pub fn consult_subject(question: &str) -> String {
    let text = without_relay_line(question);
    let line = plain_lines(&text).first().cloned().unwrap_or_default();
    clip_text(first_sentence(&line), SUBJECT_CHARS)
}

/// A status as the server sends it; a word it doesn't know reads as failed.
pub fn status_of(value: Option<&Value>) -> Status {
    value.and_then(Value::as_str).map(Status::parse).unwrap_or_default()
}

/// Whether an answer came back.
pub fn is_answered(status: Status) -> bool {
    status == Status::Answered
}

/// One entry of `meta.consulted` as a consultation; none when it names no agent.
pub fn consultation_of(entry: &Value) -> Option<Consultation> {
    let agent_id = entry.get("agentId")?.as_str().filter(|id| !id.is_empty())?.to_owned();
    let status = status_of(entry.get("status"));
    let answer =
        entry.get("answer").and_then(Value::as_str).filter(|answer| !answer.trim().is_empty()).map(str::to_owned);
    Some(Consultation {
        consultation_id: entry
            .get("consultationId")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{agent_id}:{}", status.as_str())),
        // Answered with nothing to show is told as "couldn't answer".
        status: if is_answered(status) && answer.is_none() { Status::Failed } else { status },
        question: entry.get("question").and_then(Value::as_str).unwrap_or("").to_owned(),
        answer: if is_answered(status) { answer } else { None },
        agent_id,
    })
}

/// `meta.consulted` of an agent's reply: the agents it asked before answering, bad entries left out.
pub fn consultations_of(meta: Option<&Value>) -> Vec<Consultation> {
    meta.and_then(|meta| meta.get("consulted"))
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(consultation_of).collect())
        .unwrap_or_default()
}

/// Two agents' conversation as people read it: the question and each message without the relay line.
pub fn for_people(consultation: &Consultation, messages: &[String]) -> Talk {
    Talk {
        question: without_relay_line(&consultation.question),
        messages: messages.iter().map(|message| without_relay_line(message)).collect(),
    }
}

/// One line of an answer for the folded card: no Markdown marks, spaces collapsed.
pub fn preview_of(text: &str) -> String {
    plain_line(&without_relay_line(text), 160)
}

/// A wait as a line's clock says it: "45 s", "12 min", "6 h".
pub fn duration_text(seconds: i64) -> String {
    let seconds = seconds.max(0);
    if seconds < 60 {
        format!("{seconds} s")
    } else if seconds < 3_600 {
        format!("{} min", seconds / 60)
    } else {
        format!("{} h", seconds / 3_600)
    }
}

/// A pair row's time: the clock while it's out, then "took", with the time either way.
pub fn consult_time_text(live: bool, seconds: i64) -> (&'static str, String) {
    let key = if live { "chat.consultPair.live" } else { "chat.consultPair.took" };
    (key, duration_text(seconds))
}

/// A consultation's question as one line of a row.
pub fn subject_of(consultation: &Consultation) -> String {
    consult_subject(&consultation.question)
}

/// Its answer as one line for the folded card; none when it gave none.
pub fn answer_preview(consultation: &Consultation) -> Option<String> {
    consultation.answer.as_deref().map(preview_of)
}

/// The state the card reads.
pub fn view() -> Value {
    let meta = json!({ "consulted": [
        { "agentId": "a1", "status": "answered", "question": "**Contexto**: mira esto. Y más", "answer": "[@x mentioned you in #general, so it reaches you here] Todo bien." },
        { "agentId": "a2", "status": "answered", "question": "¿Y esto?" },
        { "agentId": "a3", "status": "expired", "question": "Vieja", "consultationId": "c3" },
        { "status": "answered", "question": "Sin agente" },
    ]});
    let consultations = consultations_of(Some(&meta));
    let talk = consultations
        .first()
        .map(|first| for_people(first, &["[@ada mentioned you in #dm, so it reaches you here] Vale".to_owned()]));
    let question = "[@ada mentioned you in #dm, where you aren't a member, so it reaches you here] Contexto **importante**: mira esto. Y más alla.";
    let subject = consult_subject(question);
    let long = clip_text(&"palabra ".repeat(40), SUBJECT_CHARS);
    json!({
        "headline": format!("{} consultations · {} min", consultations.len(), CONSULTATION_MINUTES),
        "tone": "accent",
        "icon": "bubble.left.and.exclamationmark.bubble.right",
        "limits": { "minutes": CONSULTATION_MINUTES, "subjectChars": SUBJECT_CHARS },
        "relay": {
            "line": relay_line_of(question),
            "text": without_relay_line(question),
            "plain": without_relay_line("hola"),
        },
        "subject": subject,
        "cut": long,
        "first": first_sentence("Una frase. Otra."),
        "consultations": consultations.iter().map(|consultation| json!({
            "agent": consultation.agent_id,
            "id": consultation.consultation_id,
            "status": consultation.status.as_str(),
            "answered": is_answered(consultation.status),
            "question": subject_of(consultation),
            "answer": answer_preview(consultation),
        })).collect::<Vec<_>>(),
        "talk": talk.as_ref().map(|talk| json!({ "question": talk.question, "messages": talk.messages })),
        "preview": preview_of("**Hola**   mundo"),
        "times": {
            "live": { "key": consult_time_text(true, 45).0, "time": consult_time_text(true, 45).1 },
            "took": { "key": consult_time_text(false, 6 * 3_600).0, "time": consult_time_text(false, 6 * 3_600).1 },
            "minutes": duration_text(12 * 60),
        },
        "checks": {
            "parse": [Status::parse("expired").as_str(), Status::parse("nope").as_str()],
            "answered": [Status::Answered.as_str(), Status::Expired.as_str(), Status::Failed.as_str()],
        },
        "line": format!("{} · {}", consultations.len(), subject),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn consultation(agent: &str, status: Status, question: &str, answer: Option<&str>) -> Consultation {
        Consultation {
            agent_id: agent.to_owned(),
            consultation_id: format!("{agent}:{}", status.as_str()),
            status,
            question: question.to_owned(),
            answer: answer.map(str::to_owned),
        }
    }

    #[test]
    fn the_relay_line() {
        // the line the server opens a relayed mention with
        let relay = "[@ada mentioned you in #general, where you aren't a member, so it reaches you here]";
        assert_eq!(relay_line_of(&format!("{relay} Hola")), Some(relay));
        assert_eq!(
            relay_line_of("  [@ada mentioned you in #dm, so it reaches you here] x"),
            Some("[@ada mentioned you in #dm, so it reaches you here]")
        );
        assert_eq!(relay_line_of("Hola"), None);
        assert_eq!(relay_line_of("[@ada mencionó algo]"), None);
        assert_eq!(relay_line_of("[@ada mentioned you in #x]"), None);
        assert_eq!(without_relay_line(&format!("{relay} Hola")), "Hola");
        assert_eq!(without_relay_line(&format!("  {relay}   Hola  ")), "Hola  ");
        assert_eq!(without_relay_line("Hola"), "Hola");
        // a line's first sentence
        assert_eq!(first_sentence("Una frase. Otra."), "Una frase.");
        assert_eq!(first_sentence("¿Qué? Nada"), "¿Qué?");
        assert_eq!(first_sentence("Sin punto"), "Sin punto");
        assert_eq!(first_sentence("Casi. Y ya"), "Casi.");
        assert_eq!(first_sentence("Punto.medio luego"), "Punto.medio luego");
        // a text cut at a word, an ellipsis taking the last place
        assert_eq!(clip_text("corto", SUBJECT_CHARS), "corto");
        let cut = clip_text(&"palabra ".repeat(40), SUBJECT_CHARS);
        assert_eq!(cut.chars().count(), 112);
        assert!(cut.ends_with('…'));
        assert!(!cut.trim_end_matches('…').ends_with(' '));
        assert_eq!(clip_text("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", 10), "aaaaaaaaa…");
        // a question's subject: its first line of prose, without the relay line or Markdown, cut short
        assert_eq!(
            consult_subject(&format!("{relay} Contexto **importante**: mira esto. Y más")),
            "Contexto importante: mira esto."
        );
        assert_eq!(consult_subject(""), "");
        assert_eq!(consult_subject("**Hola**"), "Hola");
    }

    #[test]
    fn the_consultations() {
        // what a consultation is, and an answer that came back empty told as failed
        let entry = json!({
            "agentId": "a1",
            "consultationId": "c1",
            "status": "answered",
            "question": "¿Y esto?",
            "answer": "Todo bien.",
        });
        let read = consultation_of(&entry).unwrap_or_default();
        assert_eq!(read.agent_id, "a1");
        assert_eq!(read.consultation_id, "c1");
        assert_eq!(read.status, Status::Answered);
        assert_eq!(read.question, "¿Y esto?");
        assert_eq!(read.answer.as_deref(), Some("Todo bien."));
        let empty = json!({ "agentId": "a2", "status": "answered", "answer": "   " });
        let read = consultation_of(&empty).unwrap_or_default();
        assert_eq!(read.status, Status::Failed);
        assert_eq!(read.answer, None);
        assert_eq!(read.consultation_id, "a2:answered");
        assert_eq!(read.question, "");
        let expired = json!({ "agentId": "a3", "status": "expired", "answer": "nada" });
        let read = consultation_of(&expired).unwrap_or_default();
        assert_eq!(read.status, Status::Expired);
        assert_eq!(read.answer, None);
        let unknown = json!({ "agentId": "a4", "status": "nope" });
        assert_eq!(consultation_of(&unknown).unwrap_or_default().status, Status::Failed);
        assert_eq!(consultation_of(&json!({ "status": "answered" })), None);
        assert_eq!(consultation_of(&json!({ "agentId": "" })), None);
        assert_eq!(consultation_of(&json!({ "agentId": "a5" })).unwrap_or_default().status, Status::Failed);
        // the consultations of a reply, bad entries left out
        let meta = json!({ "consulted": [
            { "agentId": "a1", "status": "answered", "answer": "Sí" },
            { "status": "answered" },
            "nope",
            { "agentId": "a3", "status": "expired" },
        ]});
        let found = consultations_of(Some(&meta));
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].agent_id, "a1");
        assert_eq!(found[1].status, Status::Expired);
        assert!(consultations_of(Some(&json!({}))).is_empty());
        assert!(consultations_of(None).is_empty());
        assert!(consultations_of(Some(&json!({ "consulted": "nope" }))).is_empty());
        // the conversation as people read it, and a preview of an answer
        let first = consultation("a1", Status::Answered, "¿Qué?", Some("Una respuesta muy **larga**"));
        let talk = for_people(
            &first,
            &["[@x mentioned you in #y, so it reaches you here] Vale".to_owned(), "Sigo".to_owned()],
        );
        assert_eq!(talk.question, "¿Qué?");
        assert_eq!(talk.messages, ["Vale", "Sigo"]);
        assert_eq!(preview_of("**Hola**   mundo"), "Hola mundo");
        // how a consultation ended
        assert_eq!(Status::parse("answered"), Status::Answered);
        assert_eq!(Status::parse("expired"), Status::Expired);
        assert_eq!(Status::parse("nope"), Status::Failed);
        assert_eq!(Status::Failed.as_str(), "failed");
        assert!(is_answered(Status::Answered));
        assert!(!is_answered(Status::Expired));
        assert_eq!(status_of(Some(&json!("expired"))), Status::Expired);
        assert_eq!(status_of(Some(&json!(1))), Status::Failed);
        assert_eq!(status_of(None), Status::Failed);
    }

    #[test]
    fn the_times() {
        assert_eq!(duration_text(0), "0 s");
        assert_eq!(duration_text(45), "45 s");
        assert_eq!(duration_text(59), "59 s");
        assert_eq!(duration_text(60), "1 min");
        assert_eq!(duration_text(12 * 60), "12 min");
        assert_eq!(duration_text(3_599), "59 min");
        assert_eq!(duration_text(3_600), "1 h");
        assert_eq!(duration_text(6 * 3_600), "6 h");
        assert_eq!(duration_text(-5), "0 s");
        assert_eq!(consult_time_text(true, 45), ("chat.consultPair.live", "45 s".to_owned()));
        assert_eq!(consult_time_text(false, 6 * 3_600), ("chat.consultPair.took", "6 h".to_owned()));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["minutes"], 15);
        assert_eq!(state["limits"]["subjectChars"], 120);
        assert_eq!(state["relay"]["text"], "Contexto **importante**: mira esto. Y más alla.");
        assert_eq!(state["relay"]["plain"], "hola");
        assert_eq!(state["subject"], "Contexto importante: mira esto.");
        assert_eq!(state["cut"].as_str().map(|cut| cut.chars().count()), Some(112));
        assert_eq!(state["first"], "Una frase.");
        assert_eq!(state["consultations"].as_array().map(Vec::len), Some(3));
        assert_eq!(state["consultations"][0]["agent"], "a1");
        assert_eq!(state["consultations"][0]["status"], "answered");
        assert_eq!(state["consultations"][0]["answer"], "Todo bien.");
        assert_eq!(state["consultations"][0]["question"], "Contexto: mira esto.");
        assert_eq!(state["consultations"][1]["status"], "failed");
        assert_eq!(state["consultations"][1]["answer"], null);
        assert_eq!(state["consultations"][2]["status"], "expired");
        assert_eq!(state["talk"]["messages"], json!(["Vale"]));
        assert_eq!(state["preview"], "Hola mundo");
        assert_eq!(state["times"]["live"], json!({ "key": "chat.consultPair.live", "time": "45 s" }));
        assert_eq!(state["times"]["took"], json!({ "key": "chat.consultPair.took", "time": "6 h" }));
        assert_eq!(state["times"]["minutes"], "12 min");
        assert_eq!(state["checks"]["parse"], json!(["expired", "failed"]));
        assert_eq!(state["checks"]["answered"], json!(["answered", "expired", "failed"]));
        assert_eq!(state["line"], "3 · Contexto importante: mira esto.");
    }
}
