#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/VoiceQuery.swift` (the question half):
//! which topic a spoken question is about — the weather, Stripe, GitHub, a deployment, a plan, the music —
//! so the answer can be looked up, and what each topic is called.
//!
//! A phrase that starts with an action verb stays a command ("add GitHub"), never a question. The weather is
//! clear enough on its own ("il pleut ?"), while the other topics need a question word or a question mark.
//! Questions about a plan are split into Claude's and Codex's, and mail numbers mean Resend only when asking
//! how many were sent. Only `botInsights` uses this.
//!
//! `bdots_flow_text::contains_phrase` does the whole-word matching and `bdots_voice_mail` reads the mail
//! requests this deliberately leaves alone.

use serde_json::{Value, json};

/// The topics a question may be about.
pub const TOPICS: [&str; 14] = [
    "stripe",
    "github",
    "vercel",
    "resend",
    "n8n",
    "notion",
    "calcom",
    "agents",
    "claudePlan",
    "codexPlan",
    "music",
    "pills",
    "weatherToday",
    "weatherTomorrow",
];

/// Words that make a phrase a question.
pub const QUESTION_MARKERS: &[&str] = &[
    "combien",
    "quel",
    "quelle",
    "quels",
    "quelles",
    "est ce",
    "c est quoi",
    "qu est ce",
    "ou en",
    "comment",
    "dis moi",
    "donne moi",
    "montre moi",
    "y a t il",
    "il y a",
    "how",
    "what",
    "whats",
    "did",
    "is",
    "are",
    "any",
    "tell me",
    "show me",
    "statut",
    "status",
    "etat",
    "est il",
    "est elle",
    "a t il",
    "a t elle",
];

/// Verbs that keep a phrase a command, whatever else it says.
pub const ACTION_VERBS: &[&str] = &[
    "ajoute",
    "ajouter",
    "ajoutes",
    "rajoute",
    "enleve",
    "enlever",
    "enleves",
    "retire",
    "retirer",
    "supprime",
    "supprimer",
    "mets",
    "mettre",
    "met",
    "lance",
    "lancer",
    "joue",
    "jouer",
    "remplace",
    "remplacer",
    "active",
    "activer",
    "desactive",
    "vire",
    "virer",
    "envoie",
    "envoyer",
    "envoies",
    "ecris",
    "ecrire",
    "redige",
    "rediger",
    "ouvre",
    "ouvrir",
    "add",
    "remove",
    "play",
    "open",
    "send",
    "write",
    "compose",
    "draft",
];

/// Weather words are clear enough without a question word.
pub const WEATHER: &[&str] = &[
    "meteo",
    "weather",
    "quel temps",
    "il pleut",
    "va pleuvoir",
    "pleuvoir",
    "temperature",
    "il fait chaud",
    "il fait froid",
    "fait il beau",
    "il fait beau",
    "forecast",
    "rain",
    "parapluie",
    "umbrella",
];

/// Tomorrow, for the weather.
pub const TOMORROW: &[&str] = &["demain", "tomorrow"];

/// The services a question may name.
pub const NAMED: &[(&str, &[&str])] = &[
    ("stripe", &["stripe"]),
    ("github", &["github", "git hub", "gt"]),
    ("vercel", &["vercel"]),
    ("resend", &["resend"]),
    ("n8n", &["n8n", "n 8 n", "workflow", "workflows", "automatisation", "automatisations"]),
    ("notion", &["notion"]),
    (
        "calcom",
        &[
            "cal com",
            "calcom",
            "rendez vous",
            "rdv",
            "agenda",
            "reunion",
            "reunions",
            "meeting",
            "meetings",
            "booking",
            "bookings",
            "reservation",
            "reservations",
        ],
    ),
];

/// The plan words, which decide between Claude's and Codex's.
pub const PLAN: &[&str] = &["quota", "limite", "limites", "forfait", "usage", "plan"];

/// The ask words that mean sent mail when the phrase also says mail.
pub const MAIL_ASK: &[&str] =
    &["combien", "how many", "derniers", "dernier", "last", "envoyes", "envoye", "sent", "delivres", "delivered"];

/// The words that name the agents, the music and the pills.
pub const GENERIC: &[(&str, &[&str])] = &[
    (
        "agents",
        &[
            "claude",
            "codex",
            "cursor",
            "gemini",
            "copilot",
            "vs code",
            "vscode",
            "visual studio",
            "agent",
            "agents",
            "session",
            "sessions",
            "qu est ce qui se passe",
            "ou en est",
            "il fait quoi",
            "what s happening",
            "whats happening",
        ],
    ),
    ("music", &["chanson", "musique", "titre", "morceau", "song", "track", "playing", "ecoute"]),
    ("pills", &["pilule", "pilules", "pill", "pills"]),
    (
        "stripe",
        &[
            "argent",
            "vendu",
            "vente",
            "ventes",
            "chiffre",
            "revenu",
            "revenus",
            "gagne",
            "encaisse",
            "paiement",
            "paiements",
            "solde",
            "money",
            "sales",
            "revenue",
            "earned",
            "payments",
            "balance",
        ],
    ),
    (
        "github",
        &["etoile", "etoiles", "star", "stars", "pull request", "pull requests", "pr", "prs", "repo", "repos", "ci"],
    ),
    ("vercel", &["deploiement", "deploiements", "deploy", "deploye", "deployment", "push", "pousse"]),
];

/// What each topic is called on a card.
pub const TOPIC_LABELS: [(&str, &str); 14] = [
    ("stripe", "Stripe"),
    ("github", "GitHub"),
    ("vercel", "Vercel"),
    ("resend", "Resend"),
    ("n8n", "n8n"),
    ("notion", "Notion"),
    ("calcom", "Cal.com"),
    ("agents", "Agents"),
    ("claudePlan", "Claude plan"),
    ("codexPlan", "Codex plan"),
    ("music", "Music"),
    ("pills", "Pills"),
    ("weatherToday", "Weather today"),
    ("weatherTomorrow", "Weather tomorrow"),
];

/// Whether a name is one of ours.
pub fn is_topic(topic: &str) -> bool {
    TOPICS.contains(&topic)
}

/// Whether a phrase says one of the words.
fn has_any(text: &str, words: &[&str]) -> bool {
    let text = crate::bdots_entity_resolve::normalise(text);
    words.iter().any(|word| crate::bdots_flow_text::contains_phrase(&text, word))
}

/// The words of a phrase, lowercased and without accents.
fn words_of(text: &str) -> Vec<String> {
    crate::bdots_flow_text::tokens(&crate::bdots_entity_resolve::normalise(text))
}

/// Whether a phrase asks something.
pub fn is_question(raw: &str) -> bool {
    raw.trim_end().ends_with('?') || has_any(raw, QUESTION_MARKERS)
}

/// Whether a phrase starts a command, whatever else it says.
pub fn is_action(raw: &str) -> bool {
    words_of(raw).iter().any(|word| ACTION_VERBS.contains(&word.as_str()))
}

/// The weather, when the phrase talks about it.
pub fn weather_topic(raw: &str) -> Option<&'static str> {
    if !has_any(raw, WEATHER) {
        return None;
    }
    Some(if has_any(raw, TOMORROW) { "weatherTomorrow" } else { "weatherToday" })
}

/// The service a phrase names, in the order the services are checked.
pub fn named_topic(raw: &str) -> Option<&'static str> {
    NAMED.iter().find(|(_, words)| has_any(raw, words)).map(|(topic, _)| *topic)
}

/// The plan a phrase asks about: Codex's when it says so, Claude's otherwise.
pub fn plan_topic(raw: &str) -> Option<&'static str> {
    if !has_any(raw, PLAN) {
        return None;
    }
    Some(if has_any(raw, &["codex"]) { "codexPlan" } else { "claudePlan" })
}

/// The agents, the music or the pills, from the words that name them.
pub fn generic_topic(raw: &str) -> Option<&'static str> {
    GENERIC.iter().find(|(_, words)| has_any(raw, words)).map(|(topic, _)| *topic)
}

/// The topic of a question, and nothing when it is a command or no question at all.
pub fn topic_of(raw: &str) -> Option<&'static str> {
    if is_action(raw) {
        return None;
    }
    if let Some(weather) = weather_topic(raw) {
        return Some(weather);
    }
    if !is_question(raw) {
        return None;
    }
    if let Some(named) = named_topic(raw) {
        return Some(named);
    }
    if let Some(plan) = plan_topic(raw) {
        return Some(plan);
    }
    // Mail numbers mean Resend only when asking about sent mail.
    let says_mail = words_of(raw).iter().any(|word| matches!(word.as_str(), "mail" | "mails" | "email" | "emails"));
    if says_mail && has_any(raw, MAIL_ASK) {
        return Some("resend");
    }
    generic_topic(raw)
}

/// What a topic is called on a card.
pub fn topic_label(topic: &str) -> &'static str {
    TOPIC_LABELS.iter().find(|(known, _)| *known == topic).map_or("", |(_, label)| *label)
}

/// Whether a topic is the weather.
pub fn is_weather(topic: &str) -> bool {
    matches!(topic, "weatherToday" | "weatherTomorrow")
}

/// Which weather a topic asks about: "today", "tomorrow", or nothing.
pub fn when(topic: &str) -> &'static str {
    match topic {
        "weatherToday" => "today",
        "weatherTomorrow" => "tomorrow",
        _ => "",
    }
}

/// Whether a topic is one of the services a question may name.
pub fn is_named(topic: &str) -> bool {
    NAMED.iter().any(|(known, _)| *known == topic)
}

/// Whether a topic is a service that keeps a liveliness of its own (not the agents, music or the weather).
pub fn is_service(topic: &str) -> bool {
    matches!(topic, "stripe" | "github" | "vercel" | "resend" | "n8n" | "notion" | "calcom")
}

/// Whether a topic asks about a plan.
pub fn about_plan(topic: &str) -> bool {
    matches!(topic, "claudePlan" | "codexPlan")
}

/// Whose plan a topic asks about: "claude", "codex", or nothing.
pub fn plan_kind(topic: &str) -> &'static str {
    match topic {
        "claudePlan" => "claude",
        "codexPlan" => "codex",
        _ => "",
    }
}

/// How a question reads: its topic, or "Not a question".
pub fn topic_line(topic: Option<&str>) -> String {
    match topic {
        Some(topic) if !topic_label(topic).is_empty() => {
            if is_weather(topic) {
                format!("{} ({})", topic_label(topic), when(topic))
            } else {
                topic_label(topic).to_owned()
            }
        }
        Some(topic) => topic.to_owned(),
        None => "Not a question".to_owned(),
    }
}

/// Summary rows for the card.
pub fn summary(topic: Option<&str>) -> Vec<(&'static str, String)> {
    vec![
        ("topic", topic.unwrap_or("").to_owned()),
        ("label", topic_line(topic)),
        ("weather", topic.is_some_and(is_weather).to_string()),
        ("plan", topic.is_some_and(about_plan).to_string()),
    ]
}

/// The state the card reads.
pub fn view(raw: &str) -> Value {
    let topic = topic_of(raw);
    json!({
        "question": is_question(raw),
        "action": is_action(raw),
        "topic": topic,
        "label": topic_line(topic),
        "known": topic.is_some_and(is_topic),
        "weather": topic.is_some_and(is_weather),
        "when": topic.map_or("", when),
        "plan": topic.is_some_and(about_plan),
        "planKind": topic.map_or("", plan_kind),
        "service": topic.is_some_and(is_service),
        "line": topic_line(topic),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(TOPICS.len(), 14);
        assert_eq!(TOPIC_LABELS.len(), 14);
        assert_eq!(NAMED.len(), 7);
        assert_eq!(GENERIC.len(), 6);
        assert!(QUESTION_MARKERS.contains(&"combien"));
        assert!(ACTION_VERBS.contains(&"ajoute"));
        assert!(WEATHER.contains(&"meteo"));
        assert!(PLAN.contains(&"quota"));
    }

    #[test]
    fn a_question_and_a_command() {
        assert!(is_question("combien d etoiles ?"));
        assert!(is_question("dis moi l heure"));
        assert!(is_question("show me the stars"));
        assert!(!is_question("ouvre le navigateur"));
        assert!(is_action("ajoute GitHub"));
        assert!(is_action("mets de la musique"));
        assert!(!is_action("combien d etoiles"));
        // an action keeps a phrase a command even with a question word
        assert_eq!(topic_of("est ce que tu peux ajouter GitHub"), None);
    }

    #[test]
    fn the_weather_needs_no_question_word() {
        assert_eq!(topic_of("quel temps il fait ?"), Some("weatherToday"));
        assert_eq!(topic_of("meteo demain ?"), Some("weatherTomorrow"));
        assert_eq!(topic_of("il pleut demain"), Some("weatherTomorrow"));
        assert_eq!(topic_of("il fait beau"), Some("weatherToday"));
        assert_eq!(weather_topic("bonjour"), None);
        assert_eq!(when("weatherTomorrow"), "tomorrow");
        assert_eq!(when("weatherToday"), "today");
        assert_eq!(when("github"), "");
    }

    #[test]
    fn the_services_a_question_names() {
        assert_eq!(topic_of("combien d etoiles sur GitHub ?"), Some("github"));
        assert_eq!(topic_of("mon deploiement Vercel est passe ?"), Some("vercel"));
        assert_eq!(topic_of("quel est mon solde Stripe ?"), Some("stripe"));
        assert_eq!(topic_of("statut de n8n ?"), Some("n8n"));
        assert_eq!(topic_of("mes rendez vous de la semaine ?"), Some("calcom"));
        assert_eq!(topic_of("combien dans mon agenda ?"), Some("calcom"));
        assert_eq!(topic_of("c est quoi mon statut Notion ?"), Some("notion"));
        // a named service wins over the generic words
        assert_eq!(topic_of("combien de ventes sur GitHub ?"), Some("github"));
    }

    #[test]
    fn the_plan_and_the_mail() {
        assert_eq!(topic_of("quel est mon quota ?"), Some("claudePlan"));
        assert_eq!(topic_of("combien me reste t il de quota Codex ?"), Some("codexPlan"));
        assert_eq!(topic_of("combien de mails envoyes ?"), Some("resend"));
        // mail without asking about what was sent is not Resend
        assert_eq!(topic_of("combien de mails dans Notion ?"), Some("notion"));
        assert_eq!(topic_of("mes mails ?"), None);
    }

    #[test]
    fn the_agents_the_music_and_the_pills() {
        assert_eq!(topic_of("que fait Claude ?"), Some("agents"));
        assert_eq!(topic_of("ou en est la session ?"), Some("agents"));
        assert_eq!(topic_of("quelle chanson passe ?"), Some("music"));
        assert_eq!(topic_of("combien de pilules ?"), Some("pills"));
    }

    #[test]
    fn the_generic_words() {
        assert_eq!(topic_of("combien j ai gagne ?"), Some("stripe"));
        assert_eq!(topic_of("combien de ventes ?"), Some("stripe"));
        assert_eq!(topic_of("combien de pull requests ?"), Some("github"));
        assert_eq!(topic_of("mon deploiement est pret ?"), Some("vercel"));
    }

    #[test]
    fn not_a_question() {
        assert_eq!(topic_of("bonjour"), None);
        assert_eq!(topic_of(""), None);
        assert_eq!(topic_of("il fait beau et je mange"), Some("weatherToday"));
        assert_eq!(topic_of("combien de pommes"), None);
    }

    #[test]
    fn the_labels_and_the_lines() {
        assert!(is_topic("codexPlan"));
        assert!(!is_topic("nope"));
        assert_eq!(topic_label("github"), "GitHub");
        assert_eq!(topic_label("nope"), "");
        assert!(is_named("stripe"));
        assert!(!is_named("agents"));
        assert!(is_service("vercel"));
        assert!(!is_service("music"));
        assert!(about_plan("claudePlan"));
        assert_eq!(plan_kind("codexPlan"), "codex");
        assert_eq!(plan_kind("github"), "");
        assert_eq!(topic_line(Some("github")), "GitHub");
        assert_eq!(topic_line(Some("weatherTomorrow")), "Weather tomorrow (tomorrow)");
        assert_eq!(topic_line(None), "Not a question");
    }

    #[test]
    fn the_state() {
        let view = view("combien d etoiles sur GitHub ?");
        assert_eq!(view["question"], true);
        assert_eq!(view["action"], false);
        assert_eq!(view["topic"], "github");
        assert_eq!(view["known"], true);
        assert_eq!(view["service"], true);
        assert_eq!(view["line"], "GitHub");
        let weather = view("meteo demain ?");
        assert_eq!(weather["weather"], true);
        assert_eq!(weather["when"], "tomorrow");
        assert_eq!(weather["service"], false);
        let command = view("ajoute GitHub");
        assert_eq!(command["action"], true);
        assert!(command["topic"].is_null());
        assert_eq!(command["line"], "Not a question");
        assert_eq!(summary(Some("codexPlan")).len(), 4);
        assert_eq!(summary(Some("codexPlan"))[3].1, "true");
    }
}
