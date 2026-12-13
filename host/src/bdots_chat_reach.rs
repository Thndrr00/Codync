#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/chat.ts` and `lib/reach.ts` (Apache 2.0): the chat timeline's small
//! decisions and why a message didn't wake an agent it named.
//!
//! The machine numbers behind a reply (its model and tokens, no money); what slides in (a row newer than the window, not
//! in the first load); where a row sits in a run of one author's rows (its bubble squares the corners it shares, the
//! turn's time under its last row), and a run cut where something hangs under a bubble; close enough to the bottom to
//! keep following new messages, when the round "to the latest" button appears, and which keys scroll up. What an agent
//! with a role is likely asked first, and its three first messages as keys.
//!
//! Reach: `meta.reach` read safely, its reason, whether the line opens the hand-off beside it, the hand-offs a reply's
//! pair row leaves out, the line's key (handed, consulted, a routine's message, no AI, kept private, the routine only
//! looks, or who couldn't call it) and the handles a routine's prompt names that its creator can't call.
//!
//! Only `botInsights` uses this. `bdots_markdown` finds a text's mentions, reused here.

use serde_json::{Value, json};

/// Rows newer than this (relative to when the channel opened) may slide in.
pub const ENTER_WINDOW_MS: i64 = 60_000;

/// Close enough to the bottom to keep following new messages.
pub const NEAR_BOTTOM_PX: f64 = 120.0;

/// What an agent with a role is likely asked first, in the order the topics are tried.
pub const SUGGESTION_TOPICS: &[&str] = &["dev", "support", "marketing", "data", "product", "general"];

/// The machine numbers behind a reply: its model and tokens, no money.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageUsage {
    pub model: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
}

/// Where a row sits in a run of one author's rows that read as one turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPosition {
    Solo,
    Start,
    Mid,
    End,
}

impl RunPosition {
    pub fn as_str(self) -> &'static str {
        match self {
            RunPosition::Solo => "solo",
            RunPosition::Start => "start",
            RunPosition::Mid => "mid",
            RunPosition::End => "end",
        }
    }
}

/// Why an agent's message didn't wake an agent it named.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReachEntry {
    pub agent_id: String,
    pub handle: String,
    pub reason: String,
    /// Delivered as a hand-off note: its consultation.
    pub consultation_id: Option<String>,
    pub outside: bool,
    pub private: bool,
    pub no_ai: bool,
    pub routine_post: bool,
    /// Whose reach fell short.
    pub user_id: Option<String>,
    /// The routine's access when its creator's kept the agent out.
    pub routine_access: Option<String>,
}

/// An agent a routine's prompt names, and whether its creator can call it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReachAgent {
    pub id: String,
    pub handle: String,
    pub reaches: bool,
}

/// The numbers of a reply, or none when it carries none.
pub fn message_usage(message: &Value) -> Option<MessageUsage> {
    let usage = message.get("usage")?.as_object()?;
    let model = usage.get("model")?.as_str()?;
    let number = |key: &str| {
        usage.get(key).and_then(Value::as_f64).filter(|value| value.is_finite()).map_or(0, |value| value as i64)
    };
    Some(MessageUsage {
        model: model.to_owned(),
        input_tokens: number("inputTokens"),
        output_tokens: number("outputTokens"),
    })
}

/// "sonnet 5.5 · 1.240 tokens": the model and the tokens it read and wrote.
pub fn usage_parts(usage: &MessageUsage) -> (String, i64) {
    (usage.model.clone(), usage.input_tokens + usage.output_tokens)
}

/// Whether a row slides in: it wasn't in the first load, and it is recent.
pub fn enters_with_motion(key: &str, created_at: i64, initial_keys: &[String], mounted_at: i64) -> bool {
    !initial_keys.iter().any(|known| known == key) && created_at >= mounted_at - ENTER_WINDOW_MS
}

/// Where a row sits: its bubble squares the corners it shares with its neighbours.
pub fn run_position(grouped: bool, next_grouped: bool) -> RunPosition {
    match (grouped, next_grouped) {
        (true, true) => RunPosition::Mid,
        (true, false) => RunPosition::End,
        (false, true) => RunPosition::Start,
        (false, false) => RunPosition::Solo,
    }
}

/// A run cut where something hangs under a bubble: no corner points at it.
pub fn run_around(run: RunPosition, above_hangs: bool, hangs: bool) -> RunPosition {
    run_position(
        matches!(run, RunPosition::Mid | RunPosition::End) && !above_hangs,
        matches!(run, RunPosition::Start | RunPosition::Mid) && !hangs,
    )
}

/// Close enough to the bottom to keep following new messages.
pub fn near_bottom(scroll_height: f64, scroll_top: f64, client_height: f64) -> bool {
    scroll_height - scroll_top - client_height < NEAR_BOTTOM_PX
}

/// More than one screen of conversation below what is shown: the round "to the latest" button appears.
pub fn screen_above_end(distance_from_end: f64, viewport: f64) -> bool {
    distance_from_end > viewport
}

/// A key that scrolls a focused list up (Shift+Space is the browser's page up).
pub fn is_scroll_up_key(key: &str, shift: bool) -> bool {
    matches!(key, "ArrowUp" | "PageUp" | "Home") || (key == " " && shift)
}

fn has_word(text: &str, word: &str) -> bool {
    let mut start = 0;
    while let Some(at) = text[start..].find(word) {
        let begin = start + at;
        let end = begin + word.len();
        let before =
            begin == 0 || !text[..begin].chars().next_back().is_some_and(|ch| ch.is_alphanumeric() || ch == '_');
        let after =
            end >= text.len() || !text[end..].chars().next().is_some_and(|ch| ch.is_alphanumeric() || ch == '_');
        if before && after {
            return true;
        }
        start = end;
    }
    false
}

/// What an agent with this role is likely asked first.
pub fn suggestion_topic(role: Option<&str>) -> &'static str {
    let text = role.unwrap_or("").to_lowercase();
    let dev = [
        "dev",
        "engineer",
        "código",
        "codigo",
        "code",
        "software",
        "backend",
        "frontend",
        "front-end",
        "back-end",
        "sre",
        "devops",
        "infra",
        "qa",
    ];
    if dev.iter().any(|word| has_word(&text, word)) || text.contains("desenvolv") || text.contains("engenh") {
        return "dev";
    }
    let support = ["suporte", "support", "atendimento", "cliente", "customer", "sucesso", "success"];
    if support.iter().any(|word| has_word(&text, word)) || text.contains("helpdesk") || text.contains("help desk") {
        return "support";
    }
    let marketing = [
        "marketing",
        "growth",
        "conteúdo",
        "conteudo",
        "content",
        "seo",
        "ads",
        "anúncio",
        "anuncio",
        "social",
        "copy",
    ];
    if marketing.iter().any(|word| has_word(&text, word)) || text.contains("campanh") || text.contains("campaign") {
        return "marketing";
    }
    let data = ["dados", "data", "analytics", "analista", "analyst", "bi", "report"];
    if data.iter().any(|word| has_word(&text, word))
        || text.contains("analít")
        || text.contains("analit")
        || text.contains("métric")
        || text.contains("metric")
        || text.contains("relatóri")
        || text.contains("relatorio")
    {
        return "data";
    }
    let product = ["produto", "product", "pm", "design", "ux", "ui", "roadmap"];
    if product.iter().any(|word| has_word(&text, word)) {
        return "product";
    }
    "general"
}

/// Three first messages for an agent with this topic, as the app's keys.
pub fn suggestion_keys(topic: &str) -> Vec<String> {
    let topic = if SUGGESTION_TOPICS.contains(&topic) { topic } else { "general" };
    (1..=3).map(|index| format!("chat.suggest.{topic}{index}")).collect()
}

/// `meta.reach`, read safely: the entries that name an agent and its handle.
pub fn reach_of(meta: &Value) -> Vec<ReachEntry> {
    let Some(entries) = meta.get("reach").and_then(Value::as_array) else { return Vec::new() };
    entries
        .iter()
        .filter_map(|entry| {
            let agent_id = entry.get("agentId")?.as_str()?;
            let handle = entry.get("handle")?.as_str()?;
            let text = |key: &str| entry.get(key).and_then(Value::as_str).map(str::to_owned);
            let flag =
                |key: &str| entry.get(key).is_some_and(|value| value.as_bool().unwrap_or(false) || value.is_object());
            Some(ReachEntry {
                agent_id: agent_id.to_owned(),
                handle: handle.to_owned(),
                reason: text("reason").unwrap_or_default(),
                consultation_id: text("consultationId").filter(|id| !id.is_empty()),
                outside: flag("outside"),
                private: flag("private"),
                no_ai: flag("noAi"),
                routine_post: flag("routinePost"),
                user_id: text("userId"),
                routine_access: entry
                    .get("routine")
                    .and_then(|routine| routine.get("access"))
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            })
        })
        .collect()
}

/// Old messages: the routine then only looked and told, so its access kept the agent out.
pub fn reach_by_access(entry: &ReachEntry) -> bool {
    entry.reason == "routine_creator_reach" && entry.routine_access.as_deref() == Some("read")
}

/// Whether the line opens the hand-off beside it.
pub fn reach_opens(entry: &ReachEntry) -> bool {
    entry.consultation_id.is_some() && entry.reason == "not_in_channel"
}

/// The hand-offs by direct message a message's reach lines show as the two agents' pair row.
pub fn reach_handoffs(meta: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for entry in reach_of(meta) {
        let opens = reach_opens(&entry);
        if let Some(id) = entry.consultation_id.filter(|_| opens) {
            if !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}

/// The line's text key.
pub fn reach_key(entry: &ReachEntry) -> &'static str {
    if entry.consultation_id.is_some() {
        if entry.reason == "not_in_channel" { "reach.handed" } else { "reach.consulted" }
    } else if entry.routine_post {
        "reach.routinePost"
    } else if entry.no_ai {
        "reach.noAi"
    } else if entry.private {
        "reach.private"
    } else if reach_by_access(entry) {
        "reach.routineRead"
    } else {
        "reach.blocked"
    }
}

/// The agents a routine's prompt names that it won't be able to call; never the routine's own agent.
pub fn routine_reach_warnings(prompt: &str, agents: &[ReachAgent], agent_id: Option<&str>) -> Vec<String> {
    agents
        .iter()
        .filter(|agent| Some(agent.id.as_str()) != agent_id)
        .filter(|agent| crate::bdots_markdown::mentions_handle(prompt, &agent.handle) && !agent.reaches)
        .map(|agent| agent.id.clone())
        .collect()
}

fn entry_json(entry: &ReachEntry) -> Value {
    json!({
        "agentId": entry.agent_id,
        "handle": entry.handle,
        "reason": entry.reason,
        "consultationId": entry.consultation_id,
        "outside": entry.outside,
        "keptPrivate": entry.private,
        "noAi": entry.no_ai,
        "routinePost": entry.routine_post,
        "userId": entry.user_id,
        "key": reach_key(entry),
        "opens": reach_opens(entry),
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let usage =
        message_usage(&json!({ "usage": { "model": "sonnet 5.5", "inputTokens": 1000, "outputTokens": 240.7 } }));
    let (model, tokens) = usage.as_ref().map(usage_parts).unwrap_or_default();
    let reach = json!({
        "reach": [
            { "agentId": "a1", "handle": "infra", "reason": "not_in_channel", "consultationId": "c1" },
            { "agentId": "a2", "handle": "ada", "reason": "audience", "consultationId": "c2", "userId": "u2" },
            { "agentId": "a3", "handle": "ops", "reason": "routine_creator_reach", "routine": { "access": "read" } },
            { "agentId": "a4", "handle": "sre", "reason": "audience", "noAi": true },
            { "agentId": "a5", "handle": "qa", "reason": "audience", "private": true }
        ]
    });
    let entries = reach_of(&reach);
    let initial = vec!["old".to_owned()];
    let agents = vec![
        ReachAgent { id: "a1".to_owned(), handle: "infra".to_owned(), reaches: true },
        ReachAgent { id: "a2".to_owned(), handle: "ada".to_owned(), reaches: false },
        ReachAgent { id: "a3".to_owned(), handle: "ops".to_owned(), reaches: false },
    ];
    json!({
        "headline": format!("{} reach · {} topic", entries.len(), suggestion_topic(Some("Frontend engineer"))),
        "tone": "accent",
        "icon": "bubble.left.and.text.bubble.right",
        "window": ENTER_WINDOW_MS,
        "bottomPx": NEAR_BOTTOM_PX,
        "topics": SUGGESTION_TOPICS,
        "usage": usage.as_ref().map(|usage| json!({
            "model": usage.model,
            "input": usage.input_tokens,
            "output": usage.output_tokens,
            "line": { "model": model, "tokens": tokens },
        })),
        "noUsage": message_usage(&json!({ "usage": { "inputTokens": 10 } })).map(|usage| json!({ "model": usage.model })),
        "motion": {
            "fresh": enters_with_motion("fresh", 1_000_000, &initial, 1_020_000),
            "old": enters_with_motion("ancient", 900_000, &initial, 1_020_000),
            "loaded": enters_with_motion("old", 1_010_000, &initial, 1_020_000),
        },
        "runs": {
            "solo": run_position(false, false).as_str(),
            "start": run_position(false, true).as_str(),
            "mid": run_position(true, true).as_str(),
            "end": run_position(true, false).as_str(),
            "cut": run_around(RunPosition::Mid, true, false).as_str(),
        },
        "bottom": { "near": near_bottom(1000.0, 800.0, 150.0), "far": near_bottom(1000.0, 100.0, 150.0) },
        "screen": { "above": screen_above_end(900.0, 600.0), "not": screen_above_end(300.0, 600.0) },
        "keys": {
            "up": is_scroll_up_key("ArrowUp", false),
            "page": is_scroll_up_key("PageUp", false),
            "space": is_scroll_up_key(" ", true),
            "plainSpace": is_scroll_up_key(" ", false),
            "down": is_scroll_up_key("ArrowDown", false),
        },
        "topicsOf": {
            "dev": suggestion_topic(Some("Frontend engineer")),
            "support": suggestion_topic(Some("Suporte ao cliente")),
            "marketing": suggestion_topic(Some("Marketing")),
            "data": suggestion_topic(Some("Analista de dados")),
            "product": suggestion_topic(Some("Product manager")),
            "general": suggestion_topic(Some("Chef")),
            "none": suggestion_topic(None),
        },
        "suggestions": suggestion_keys("dev"),
        "reach": entries.iter().map(entry_json).collect::<Vec<_>>(),
        "handoffs": reach_handoffs(&reach),
        "byAccess": entries.iter().map(reach_by_access).collect::<Vec<_>>(),
        "warnings": routine_reach_warnings("Ask @ada and @ops and @infra", &agents, Some("a9")),
        "own": routine_reach_warnings("Ask @ada", &agents, Some("a2")),
        "line": format!("{} · {}", entries.len(), tokens),
        "summary": [
            { "key": "reach", "value": entries.len().to_string() },
            { "key": "tokens", "value": tokens.to_string() },
            { "key": "warnings", "value": routine_reach_warnings("Ask @ada", &agents, None).len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timeline() {
        // the numbers behind a reply
        let usage =
            message_usage(&json!({ "usage": { "model": "sonnet", "inputTokens": 1000, "outputTokens": 240.7 } }))
                .unwrap_or_default();
        assert_eq!(usage.model, "sonnet");
        assert_eq!(usage.input_tokens, 1000);
        assert_eq!(usage.output_tokens, 240);
        assert_eq!(usage_parts(&usage), ("sonnet".to_owned(), 1240));
        assert_eq!(message_usage(&json!({ "usage": { "inputTokens": 10 } })), None);
        assert_eq!(message_usage(&json!({})), None);
        assert_eq!(
            message_usage(&json!({ "usage": { "model": "x", "inputTokens": "many" } }))
                .unwrap_or_default()
                .input_tokens,
            0
        );
        // what slides in
        let initial = vec!["old".to_owned()];
        assert!(enters_with_motion("fresh", 1_000_000, &initial, 1_020_000));
        assert!(!enters_with_motion("ancient", 900_000, &initial, 1_020_000));
        assert!(!enters_with_motion("old", 1_010_000, &initial, 1_020_000));
        // a run's corners
        assert_eq!(run_position(false, false), RunPosition::Solo);
        assert_eq!(run_position(false, true), RunPosition::Start);
        assert_eq!(run_position(true, true), RunPosition::Mid);
        assert_eq!(run_position(true, false), RunPosition::End);
        assert_eq!(RunPosition::End.as_str(), "end");
        // cut where something hangs
        assert_eq!(run_around(RunPosition::Mid, false, false), RunPosition::Mid);
        assert_eq!(run_around(RunPosition::Mid, true, false), RunPosition::Start);
        assert_eq!(run_around(RunPosition::Mid, false, true), RunPosition::End);
        assert_eq!(run_around(RunPosition::End, true, false), RunPosition::Solo);
        // the bottom, the screen and the keys
        assert!(near_bottom(1000.0, 800.0, 150.0));
        assert!(!near_bottom(1000.0, 100.0, 150.0));
        assert!(screen_above_end(900.0, 600.0));
        assert!(!screen_above_end(300.0, 600.0));
        assert!(is_scroll_up_key("ArrowUp", false));
        assert!(is_scroll_up_key(" ", true));
        assert!(!is_scroll_up_key(" ", false));
        assert!(!is_scroll_up_key("ArrowDown", false));
        // what an agent is asked first
        assert_eq!(suggestion_topic(Some("Frontend engineer")), "dev");
        assert_eq!(suggestion_topic(Some("Suporte ao cliente")), "support");
        assert_eq!(suggestion_topic(Some("Marketing")), "marketing");
        assert_eq!(suggestion_topic(Some("Analista de dados")), "data");
        assert_eq!(suggestion_topic(Some("Product manager")), "product");
        assert_eq!(suggestion_topic(Some("Chef")), "general");
        assert_eq!(suggestion_topic(None), "general");
        assert_eq!(suggestion_topic(Some("Desenvolvedor")), "dev");
        assert_eq!(suggestion_topic(Some("Customer success")), "support");
        assert_eq!(suggestion_keys("data"), ["chat.suggest.data1", "chat.suggest.data2", "chat.suggest.data3"]);
        assert_eq!(suggestion_keys("nope").first().map(String::as_str), Some("chat.suggest.general1"));
        assert!(!has_word("frontend", "front"));
        assert!(has_word("front-end and more", "front-end"));
    }

    #[test]
    fn the_reach() {
        let meta = json!({
            "reach": [
                { "agentId": "a1", "handle": "infra", "reason": "not_in_channel", "consultationId": "c1" },
                { "agentId": "a2", "handle": "ada", "reason": "not_in_channel", "consultationId": "c2", "private": true },
                { "agentId": "a3", "handle": "ops", "reason": "routine_creator_reach", "routine": { "access": "read" } },
                { "agentId": "a4", "handle": "sre", "reason": "audience", "noAi": true },
                { "bad": true }
            ]
        });
        let entries = reach_of(&meta);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].consultation_id.as_deref(), Some("c1"));
        assert!(entries[2].routine_access.as_deref() == Some("read"));
        assert!(reach_of(&json!({})).is_empty());
        // handed and consulted open the hand-off; the pair row leaves them out
        assert!(reach_opens(&entries[0]));
        assert!(!reach_opens(&entries[3]));
        assert_eq!(reach_handoffs(&meta), ["c1", "c2"]);
        // its line's key
        assert_eq!(reach_key(&entries[0]), "reach.handed");
        let consulted =
            ReachEntry { reason: "audience".to_owned(), consultation_id: Some("c9".to_owned()), ..entries[0].clone() };
        assert_eq!(reach_key(&consulted), "reach.consulted");
        assert_eq!(reach_key(&entries[2]), "reach.routineRead");
        assert!(reach_by_access(&entries[2]));
        assert!(!reach_by_access(&entries[0]));
        assert_eq!(reach_key(&entries[3]), "reach.noAi");
        assert_eq!(reach_key(&ReachEntry { private: true, ..entries[3].clone() }), "reach.private");
        let post = ReachEntry { routine_post: true, ..entries[3].clone() };
        assert_eq!(reach_key(&post), "reach.routinePost");
        assert_eq!(reach_key(&ReachEntry { reason: "audience".to_owned(), ..entries[3].clone() }), "reach.blocked");
        // the handles a routine can't call, never its own agent
        let agents = vec![
            ReachAgent { id: "a1".to_owned(), handle: "infra".to_owned(), reaches: true },
            ReachAgent { id: "a2".to_owned(), handle: "ada".to_owned(), reaches: false },
            ReachAgent { id: "a3".to_owned(), handle: "ops".to_owned(), reaches: false },
        ];
        assert_eq!(routine_reach_warnings("Ask @ada and @ops", &agents, Some("a9")), ["a2", "a3"]);
        assert_eq!(routine_reach_warnings("Ask @ada", &agents, Some("a2")), Vec::<String>::new());
        assert!(routine_reach_warnings("Ask @nobody", &agents, None).is_empty());
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["window"], 60_000);
        assert_eq!(state["usage"]["line"]["tokens"], 1240);
        assert_eq!(state["noUsage"], null);
        assert_eq!(state["motion"]["fresh"], true);
        assert_eq!(state["motion"]["loaded"], false);
        assert_eq!(state["runs"]["mid"], "mid");
        assert_eq!(state["runs"]["cut"], "start");
        assert_eq!(state["bottom"]["near"], true);
        assert_eq!(state["screen"]["not"], false);
        assert_eq!(state["keys"]["space"], true);
        assert_eq!(state["topicsOf"]["data"], "data");
        assert_eq!(state["topicsOf"]["none"], "general");
        assert_eq!(state["suggestions"].as_array().unwrap().len(), 3);
        assert_eq!(state["reach"].as_array().unwrap().len(), 5);
        assert_eq!(state["reach"][0]["key"], "reach.handed");
        assert_eq!(state["handoffs"], json!(["c1", "c2"]));
        assert_eq!(state["byAccess"], json!([false, false, true, false, false]));
        assert_eq!(state["warnings"], json!(["a2", "a3"]));
        assert_eq!(state["own"], json!([]));
        assert_eq!(state["summary"][1]["key"], "tokens");
    }
}
