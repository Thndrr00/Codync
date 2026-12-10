#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/VoiceQuery.swift` (the answer half): the
//! snapshot a topic's answer is written from, and one or two sentences per topic, in French or English.
//!
//! A service that was never connected says so instead of pretending; a deployment that failed mentions when
//! the previous live one was; a plan says how much of each window is used; the weather speaks in WMO codes.
//! Nothing here fetches anything: the snapshot is filled elsewhere and this only writes the words. Only
//! `botInsights` uses this.
//!
//! `bdots_voice_topics` decides the topic of a question and names it; this answers it.

use serde_json::{Value, json};

/// What each topic is called when spoken.
pub const SERVICE_NAMES: [(&str, &str); 14] = [
    ("stripe", "Stripe"),
    ("github", "GitHub"),
    ("vercel", "Vercel"),
    ("resend", "Resend"),
    ("n8n", "n8n"),
    ("notion", "Notion"),
    ("calcom", "Cal.com"),
    ("agents", "Claude Code"),
    ("claudePlan", "Claude"),
    ("codexPlan", "Codex"),
    ("music", "Music"),
    ("pills", "Coucou"),
    ("weatherToday", "Weather"),
    ("weatherTomorrow", "Weather"),
];

/// The states an agent session may be in.
pub const SESSION_STATES: [&str; 10] =
    ["idle", "sleeping", "working", "thinking", "searching", "approval", "question", "error", "finished", "ratelimit"];

/// From this chance of rain on, the weather mentions it.
pub const RAIN_NOTICE: u32 = 30;

/// The most sessions an answer names.
pub const MAX_SESSIONS: usize = 3;

/// A deployment, as the answer needs it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deploy {
    pub project: String,
    pub state: String,
    pub ago: String,
}

/// The weather, as the answer needs it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Weather {
    pub city: String,
    /// Nothing when the current temperature could not be read.
    pub now_temp: Option<i32>,
    pub code: i32,
    pub min: i32,
    pub max: i32,
    pub rain: Option<u32>,
}

/// What an answer may say.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub configured: bool,
    pub stripe_balance: Option<String>,
    pub stripe_today: Option<String>,
    pub stripe_today_count: usize,
    /// The last payment: its amount, and how long ago.
    pub stripe_last: Option<(String, String)>,
    pub stars: Option<u32>,
    pub repos: Option<u32>,
    pub open_prs: usize,
    pub failing_prs: usize,
    pub to_review: usize,
    pub failing_repo: Option<String>,
    pub deploy: Option<Deploy>,
    /// When the previous live deployment was, for a deployment that failed.
    pub previous_live_ago: Option<String>,
    pub emails_total: Option<u32>,
    /// The last email: who, its subject, and its state.
    pub email: Option<(String, String, String)>,
    /// The last workflow: its name, whether it worked, and how long ago.
    pub run: Option<(String, bool, String)>,
    pub failed_runs: usize,
    /// The last edited page: its title, and how long ago.
    pub page: Option<(String, String)>,
    /// The next booking: its title, when, and with whom.
    pub booking: Option<(String, String, Option<String>)>,
    pub bookings: usize,
    /// A tool waiting for approval.
    pub approval: Option<String>,
    /// The sessions: their name, their state and an optional detail.
    pub sessions: Vec<(String, String, Option<String>)>,
    /// The plan: the 5-hour share, the week's share, and when it resets.
    pub plan: Option<(Option<u32>, Option<u32>, Option<String>)>,
    pub now_playing: Option<(String, Option<String>)>,
    pub main_pill: Option<String>,
    pub active_pills: Vec<String>,
    pub weather: Option<Weather>,
    pub weather_off: bool,
    pub weather_no_city: bool,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            configured: true,
            stripe_balance: None,
            stripe_today: None,
            stripe_today_count: 0,
            stripe_last: None,
            stars: None,
            repos: None,
            open_prs: 0,
            failing_prs: 0,
            to_review: 0,
            failing_repo: None,
            deploy: None,
            previous_live_ago: None,
            emails_total: None,
            email: None,
            run: None,
            failed_runs: 0,
            page: None,
            booking: None,
            bookings: 0,
            approval: None,
            sessions: Vec::new(),
            plan: None,
            now_playing: None,
            main_pill: None,
            active_pills: Vec::new(),
            weather: None,
            weather_off: false,
            weather_no_city: false,
        }
    }
}

/// What a topic is called when spoken.
pub fn service_name(topic: &str) -> &'static str {
    SERVICE_NAMES.iter().find(|(known, _)| *known == topic).map_or("", |(_, name)| *name)
}

/// How a session's state reads.
pub fn session_text(state: &str, french: bool) -> &'static str {
    match (state, french) {
        ("working", true) => "travaille",
        ("working", false) => "is working",
        ("thinking", true) => "reflechit",
        ("thinking", false) => "is thinking",
        ("searching", true) => "cherche",
        ("searching", false) => "is searching",
        ("approval", true) => "attend ton autorisation",
        ("approval", false) => "is waiting for your approval",
        ("question", true) => "te pose une question",
        ("question", false) => "has a question for you",
        ("error", true) => "est en erreur",
        ("error", false) => "hit an error",
        ("finished", true) => "a termine",
        ("finished", false) => "is done",
        ("ratelimit", true) => "a atteint sa limite",
        ("ratelimit", false) => "hit its rate limit",
        (_, true) => "est actif",
        (_, false) => "is active",
    }
}

/// What a WMO weather code says, in words.
pub fn weather_text(code: i32, french: bool) -> &'static str {
    match (code, french) {
        (0, true) => "ciel degage",
        (0, false) => "clear sky",
        (1 | 2, true) => "quelques nuages",
        (1 | 2, false) => "partly cloudy",
        (3, true) => "couvert",
        (3, false) => "overcast",
        (45 | 48, true) => "brouillard",
        (45 | 48, false) => "fog",
        (51 | 53 | 55 | 56 | 57, true) => "bruine",
        (51 | 53 | 55 | 56 | 57, false) => "drizzle",
        (61 | 63 | 66, true) => "pluie",
        (61 | 63 | 66, false) => "rain",
        (65 | 67, true) => "forte pluie",
        (65 | 67, false) => "heavy rain",
        (71 | 73 | 75 | 77, true) => "neige",
        (71 | 73 | 75 | 77, false) => "snow",
        (80 | 81, true) => "averses",
        (80 | 81, false) => "showers",
        (82, true) => "fortes averses",
        (82, false) => "heavy showers",
        (85 | 86, true) => "averses de neige",
        (85 | 86, false) => "snow showers",
        (95 | 96 | 99, true) => "orages",
        (95 | 96 | 99, false) => "thunderstorms",
        (_, true) => "temps variable",
        (_, false) => "mixed weather",
    }
}

/// A count with its word: "1 payment", "2 payments".
pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n > 1 { many } else { one })
}

/// What a service says when it was never connected.
pub fn not_connected(topic: &str, french: bool) -> String {
    if french {
        format!("{} n'est pas connecte dans les reglages de Coucou.", service_name(topic))
    } else {
        format!("{} isn't connected in Coucou's settings.", service_name(topic))
    }
}

/// What Stripe's answer says.
pub fn stripe_answer(snapshot: &Snapshot, french: bool) -> String {
    let Some(balance) = snapshot.stripe_balance.as_deref() else {
        return if french {
            "Je n'ai pas encore les donnees Stripe.".to_owned()
        } else {
            "I don't have Stripe data yet.".to_owned()
        };
    };
    match snapshot.stripe_today.as_deref() {
        Some(today) if snapshot.stripe_today_count == 0 => {
            if french {
                "Aucune vente aujourd'hui pour l'instant.".to_owned()
            } else {
                "No sales yet today.".to_owned()
            }
        }
        Some(today) => {
            if french {
                format!(
                    "Aujourd'hui : {today}, {}. Solde : {balance}.",
                    plural(snapshot.stripe_today_count, "paiement", "paiements")
                )
            } else {
                format!(
                    "Today: {today} from {}. Balance: {balance}.",
                    plural(snapshot.stripe_today_count, "payment", "payments")
                )
            }
        }
        None => {
            let mut out = if french {
                format!("Ton solde Stripe est de {balance}.")
            } else {
                format!("Your Stripe balance is {balance}.")
            };
            if let Some((amount, ago)) = &snapshot.stripe_last {
                out += &if french {
                    format!(" Dernier paiement : {amount}, il y a {ago}.")
                } else {
                    format!(" Last payment: {amount}, {ago} ago.")
                };
            }
            out
        }
    }
}

/// What GitHub's answer says.
pub fn github_answer(snapshot: &Snapshot, french: bool) -> String {
    if snapshot.stars.is_none() && snapshot.repos.is_none() && snapshot.open_prs == 0 {
        return if french {
            "Je n'ai pas encore les donnees GitHub.".to_owned()
        } else {
            "I don't have GitHub data yet.".to_owned()
        };
    }
    let mut parts: Vec<String> = Vec::new();
    if let Some(stars) = snapshot.stars {
        let repos = snapshot
            .repos
            .map(|count| if french { format!(" sur {count} repos") } else { format!(" across {count} repos") })
            .unwrap_or_default();
        parts.push(if french {
            format!("Tu as {} {}{repos}.", stars, if stars > 1 { "etoiles" } else { "etoile" })
        } else {
            format!("You have {} star{}{repos}.", stars, if stars == 1 { "" } else { "s" })
        });
    }
    if snapshot.open_prs > 0 {
        let mut line = if french {
            plural(snapshot.open_prs, "PR ouverte", "PR ouvertes")
        } else {
            plural(snapshot.open_prs, "open PR", "open PRs")
        };
        if snapshot.failing_prs > 0 {
            line += &if french {
                format!(", dont {} avec la CI en echec", snapshot.failing_prs)
            } else {
                format!(", {} with failing CI", snapshot.failing_prs)
            };
        }
        parts.push(format!("{line}."));
    }
    if snapshot.to_review > 0 {
        parts.push(if french {
            format!("{} a relire.", snapshot.to_review)
        } else {
            format!("{} waiting for your review.", snapshot.to_review)
        });
    }
    if let Some(repo) = &snapshot.failing_repo {
        parts.push(if french { format!("La CI de {repo} est rouge.") } else { format!("CI is red on {repo}.") });
    }
    if parts.is_empty() {
        return if french { "Rien de special sur GitHub.".to_owned() } else { "Nothing new on GitHub.".to_owned() };
    }
    parts.join(" ")
}

/// What Vercel's answer says.
pub fn vercel_answer(snapshot: &Snapshot, french: bool) -> String {
    let Some(deploy) = &snapshot.deploy else {
        return if french {
            "Aucun deploiement Vercel recent.".to_owned()
        } else {
            "No recent Vercel deployment.".to_owned()
        };
    };
    let state = match (deploy.state.as_str(), french) {
        ("READY", true) => "est en ligne",
        ("READY", false) => "is live",
        ("ERROR", true) => "a echoue",
        ("ERROR", false) => "failed",
        ("CANCELED", true) => "a ete annule",
        ("CANCELED", false) => "was canceled",
        (_, true) => "est en cours",
        (_, false) => "is in progress",
    };
    let mut out = if french {
        format!("Le dernier deploiement de {} {state}, il y a {}.", deploy.project, deploy.ago)
    } else {
        format!("The last {} deployment {state}, {} ago.", deploy.project, deploy.ago)
    };
    if deploy.state != "READY" {
        if let Some(ago) = &snapshot.previous_live_ago {
            out += &if french {
                format!(" Le precedent en ligne date de {ago}.")
            } else {
                format!(" The previous live one is from {ago} ago.")
            };
        }
    }
    out
}

/// What Resend's answer says.
pub fn resend_answer(snapshot: &Snapshot, french: bool) -> String {
    let Some((to, subject, state)) = &snapshot.email else {
        return if french {
            "Aucun mail envoye recemment avec Resend.".to_owned()
        } else {
            "No recent email sent with Resend.".to_owned()
        };
    };
    let mut out =
        snapshot
            .emails_total
            .map(|total| {
                if french {
                    format!("{total} mails envoyes au total.")
                } else {
                    format!("{total} emails sent in total.")
                }
            })
            .unwrap_or_default();
    out += &if french {
        format!(" Le dernier, « {subject} » a {to} : {state}.")
    } else {
        format!(" Last one, \"{subject}\" to {to}: {state}.")
    };
    out.trim().to_owned()
}

/// What n8n's answer says.
pub fn n8n_answer(snapshot: &Snapshot, french: bool) -> String {
    let Some((workflow, ok, ago)) = &snapshot.run else {
        return if french { "Aucune execution n8n recente.".to_owned() } else { "No recent n8n run.".to_owned() };
    };
    let result = if *ok {
        if french { "reussi" } else { "succeeded" }
    } else if french {
        "en echec"
    } else {
        "failed"
    };
    let mut out = if french {
        format!("Dernier workflow : {workflow}, {result}, il y a {ago}.")
    } else {
        format!("Last workflow: {workflow}, {result}, {ago} ago.")
    };
    if *ok && snapshot.failed_runs > 0 {
        out += &if french {
            format!(" {} recent.", plural(snapshot.failed_runs, "echec", "echecs"))
        } else {
            format!(" {} recent.", plural(snapshot.failed_runs, "failure", "failures"))
        };
    }
    out
}

/// What Notion's answer says.
pub fn notion_answer(snapshot: &Snapshot, french: bool) -> String {
    let Some((title, ago)) = &snapshot.page else {
        return if french { "Aucune page Notion recente.".to_owned() } else { "No recent Notion page.".to_owned() };
    };
    if french {
        format!("Derniere page modifiee : {title}, il y a {ago}.")
    } else {
        format!("Last edited page: {title}, {ago} ago.")
    }
}

/// What Cal.com's answer says.
pub fn calcom_answer(snapshot: &Snapshot, french: bool) -> String {
    let Some((title, when, with)) = &snapshot.booking else {
        return if french { "Aucun rendez-vous a venir.".to_owned() } else { "No upcoming booking.".to_owned() };
    };
    let who = with
        .as_ref()
        .map(|name| if french { format!(" avec {name}") } else { format!(" with {name}") })
        .unwrap_or_default();
    let mut out = if french {
        format!("Prochain rendez-vous : {title}{who}, {when}.")
    } else {
        format!("Next booking: {title}{who}, {when}.")
    };
    if snapshot.bookings > 1 {
        out += &if french {
            format!(" {} au total.", snapshot.bookings)
        } else {
            format!(" {} in total.", snapshot.bookings)
        };
    }
    out
}

/// What the agents' answer says.
pub fn agents_answer(snapshot: &Snapshot, french: bool) -> String {
    if let Some(tool) = &snapshot.approval {
        return if french {
            format!("Une demande d'autorisation attend ton clic : {tool}.")
        } else {
            format!("A permission request is waiting for your click: {tool}.")
        };
    }
    let busy: Vec<&(String, String, Option<String>)> =
        snapshot.sessions.iter().filter(|entry| entry.1 != "idle" && entry.1 != "sleeping").collect();
    if busy.is_empty() {
        return if french {
            "Aucun agent ne travaille en ce moment.".to_owned()
        } else {
            "No agent is working right now.".to_owned()
        };
    }
    busy.iter()
        .take(MAX_SESSIONS)
        .map(|entry| {
            let state = session_text(&entry.1, french);
            match &entry.2 {
                Some(detail) => format!("{} {state} : {detail}.", entry.0),
                None => format!("{} {state}.", entry.0),
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// What a plan's answer says.
pub fn plan_answer(topic: &str, snapshot: &Snapshot, french: bool) -> String {
    let name = if topic == "codexPlan" { "Codex" } else { "Claude" };
    let Some((five_hour, week, resets)) = &snapshot.plan else {
        return if french {
            format!("Je n'ai pas encore l'usage de ton plan {name}.")
        } else {
            format!("I don't have your {name} plan usage yet.")
        };
    };
    if five_hour.is_none() && week.is_none() {
        return if french {
            format!("Je n'ai pas encore l'usage de ton plan {name}.")
        } else {
            format!("I don't have your {name} plan usage yet.")
        };
    }
    let mut parts: Vec<String> = Vec::new();
    if let Some(value) = five_hour {
        parts.push(if french { format!("{value} % sur 5 heures") } else { format!("{value}% of the 5-hour window") });
    }
    if let Some(value) = week {
        parts.push(if french { format!("{value} % sur la semaine") } else { format!("{value}% of the week") });
    }
    let joiner = if french { " et " } else { " and " };
    let mut out = if french { format!("Plan {name} : ") } else { format!("{name} plan: ") } + &parts.join(joiner) + ".";
    if let Some(resets) = resets {
        out += &if french { format!(" Remise a zero dans {resets}.") } else { format!(" Resets in {resets}.") };
    }
    out
}

/// What the music's answer says.
pub fn music_answer(snapshot: &Snapshot, french: bool) -> String {
    let Some((title, artist)) = &snapshot.now_playing else {
        return if french {
            "Rien ne joue en ce moment.".to_owned()
        } else {
            "Nothing is playing right now.".to_owned()
        };
    };
    match artist {
        Some(artist) => {
            if french {
                format!("C'est {title}, de {artist}.")
            } else {
                format!("It's {title} by {artist}.")
            }
        }
        None => title.clone(),
    }
}

/// What the pills' answer says.
pub fn pills_answer(snapshot: &Snapshot, french: bool) -> String {
    let main = snapshot
        .main_pill
        .as_ref()
        .map(|pill| if french { format!("Pilule principale : {pill}.") } else { format!("Main pill: {pill}.") })
        .unwrap_or_default();
    let others = if snapshot.active_pills.is_empty() {
        if french { " Aucune autre pilule.".to_owned() } else { " No other pill.".to_owned() }
    } else if french {
        format!(" Actives : {}.", snapshot.active_pills.join(", "))
    } else {
        format!(" Active: {}.", snapshot.active_pills.join(", "))
    };
    (main + &others).trim().to_owned()
}

/// What the weather's answer says.
pub fn weather_answer(topic: &str, snapshot: &Snapshot, french: bool) -> String {
    if snapshot.weather_off {
        return if french {
            "Active la meteo dans les reglages de Coucou, section Voix.".to_owned()
        } else {
            "Turn on weather in Coucou's settings, Voice section.".to_owned()
        };
    }
    if snapshot.weather_no_city {
        return if french {
            "Indique ta ville dans les reglages de Coucou, section Voix.".to_owned()
        } else {
            "Set your city in Coucou's settings, Voice section.".to_owned()
        };
    }
    let Some(weather) = &snapshot.weather else {
        return if french {
            "Je n'arrive pas a avoir la meteo pour l'instant.".to_owned()
        } else {
            "I can't get the weather right now.".to_owned()
        };
    };
    let sky = weather_text(weather.code, french);
    let mut out = match (topic == "weatherTomorrow", weather.now_temp, french) {
        (true, _, true) => format!("Demain a {} : {sky}, de {} a {} degres.", weather.city, weather.min, weather.max),
        (true, _, false) => format!("Tomorrow in {}: {sky}, {} to {} degrees.", weather.city, weather.min, weather.max),
        (false, Some(now), true) => {
            format!("A {}, {now} degres, {sky}. Entre {} et {} aujourd'hui.", weather.city, weather.min, weather.max)
        }
        (false, Some(now), false) => {
            format!("In {}, {now} degrees, {sky}. Between {} and {} today.", weather.city, weather.min, weather.max)
        }
        (false, None, true) => {
            format!("Aujourd'hui a {} : {sky}, de {} a {} degres.", weather.city, weather.min, weather.max)
        }
        (false, None, false) => {
            format!("Today in {}: {sky}, {} to {} degrees.", weather.city, weather.min, weather.max)
        }
    };
    if let Some(rain) = weather.rain {
        if rain >= RAIN_NOTICE {
            out += &if french { format!(" {rain} % de risque de pluie.") } else { format!(" {rain}% chance of rain.") };
        }
    }
    out
}

/// The answer to a question about a topic.
pub fn answer(topic: &str, snapshot: &Snapshot, french: bool) -> String {
    if !snapshot.configured {
        return not_connected(topic, french);
    }
    match topic {
        "stripe" => stripe_answer(snapshot, french),
        "github" => github_answer(snapshot, french),
        "vercel" => vercel_answer(snapshot, french),
        "resend" => resend_answer(snapshot, french),
        "n8n" => n8n_answer(snapshot, french),
        "notion" => notion_answer(snapshot, french),
        "calcom" => calcom_answer(snapshot, french),
        "agents" => agents_answer(snapshot, french),
        "claudePlan" | "codexPlan" => plan_answer(topic, snapshot, french),
        "music" => music_answer(snapshot, french),
        "pills" => pills_answer(snapshot, french),
        "weatherToday" | "weatherTomorrow" => weather_answer(topic, snapshot, french),
        _ => String::new(),
    }
}

/// Summary rows for the card.
pub fn summary(topic: &str, snapshot: &Snapshot, french: bool) -> Vec<(&'static str, String)> {
    vec![
        ("topic", topic.to_owned()),
        ("service", service_name(topic).to_owned()),
        ("language", if french { "fr".to_owned() } else { "en".to_owned() }),
        ("words", answer(topic, snapshot, french).split_whitespace().count().to_string()),
    ]
}

/// The state the card reads.
pub fn view(topic: &str, snapshot: &Snapshot, french: bool) -> Value {
    json!({
        "topic": topic,
        "service": service_name(topic),
        "configured": snapshot.configured,
        "french": french,
        "sessions": snapshot.sessions.len(),
        "line": answer(topic, snapshot, french),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weather() -> Weather {
        Weather { city: "Annecy".to_owned(), now_temp: Some(12), code: 61, min: 8, max: 15, rain: Some(70) }
    }

    fn ready() -> Snapshot {
        Snapshot { configured: true, ..Snapshot::default() }
    }

    #[test]
    fn constants() {
        assert_eq!(SERVICE_NAMES.len(), 14);
        assert_eq!(SESSION_STATES.len(), 10);
        assert_eq!(RAIN_NOTICE, 30);
        assert_eq!(MAX_SESSIONS, 3);
    }

    #[test]
    fn the_names_and_the_states() {
        assert_eq!(service_name("github"), "GitHub");
        assert_eq!(service_name("agents"), "Claude Code");
        assert_eq!(service_name("weatherTomorrow"), "Weather");
        assert_eq!(service_name("nope"), "");
        assert_eq!(session_text("working", false), "is working");
        assert_eq!(session_text("working", true), "travaille");
        assert_eq!(session_text("ratelimit", true), "a atteint sa limite");
        // an unknown state reads as active
        assert_eq!(session_text("dancing", false), "is active");
        assert_eq!(session_text("dancing", true), "est actif");
    }

    #[test]
    fn the_weather_codes() {
        assert_eq!(weather_text(0, false), "clear sky");
        assert_eq!(weather_text(2, false), "partly cloudy");
        assert_eq!(weather_text(3, true), "couvert");
        assert_eq!(weather_text(61, false), "rain");
        assert_eq!(weather_text(75, true), "neige");
        assert_eq!(weather_text(95, false), "thunderstorms");
        assert_eq!(weather_text(999, false), "mixed weather");
    }

    #[test]
    fn a_count_with_its_word() {
        assert_eq!(plural(1, "payment", "payments"), "1 payment");
        assert_eq!(plural(2, "payment", "payments"), "2 payments");
        assert_eq!(plural(0, "payment", "payments"), "0 payment");
    }

    #[test]
    fn a_service_that_was_never_connected() {
        let mut snapshot = ready();
        snapshot.configured = false;
        assert_eq!(answer("github", &snapshot, false), "GitHub isn't connected in Coucou's settings.");
        assert_eq!(answer("github", &snapshot, true), "GitHub n'est pas connecte dans les reglages de Coucou.");
    }

    #[test]
    fn stripe_answers() {
        let mut snapshot = ready();
        assert_eq!(stripe_answer(&snapshot, false), "I don't have Stripe data yet.");
        snapshot.stripe_balance = Some("1 240,00 €".to_owned());
        snapshot.stripe_last = Some(("49,00 €".to_owned(), "2 heures".to_owned()));
        assert_eq!(
            stripe_answer(&snapshot, false),
            "Your Stripe balance is 1 240,00 €. Last payment: 49,00 €, 2 heures ago."
        );
        // a day with no sale says so
        snapshot.stripe_today = Some("0,00 €".to_owned());
        assert_eq!(stripe_answer(&snapshot, false), "No sales yet today.");
        // a day with sales counts them, in both languages
        snapshot.stripe_today = Some("98,00 €".to_owned());
        snapshot.stripe_today_count = 2;
        assert_eq!(stripe_answer(&snapshot, false), "Today: 98,00 € from 2 payments. Balance: 1 240,00 €.");
        assert_eq!(stripe_answer(&snapshot, true), "Aujourd'hui : 98,00 €, 2 paiements. Solde : 1 240,00 €.");
    }

    #[test]
    fn github_answers() {
        let mut snapshot = ready();
        assert_eq!(github_answer(&snapshot, false), "I don't have GitHub data yet.");
        snapshot.stars = Some(12);
        snapshot.repos = Some(4);
        snapshot.open_prs = 2;
        snapshot.failing_prs = 1;
        snapshot.to_review = 1;
        snapshot.failing_repo = Some("coucou".to_owned());
        assert_eq!(
            github_answer(&snapshot, false),
            "You have 12 stars across 4 repos. 2 open PRs, 1 with failing CI. 1 waiting for your review. CI is red on coucou."
        );
        // a single star, and nothing else to say
        let mut quiet = ready();
        quiet.stars = Some(1);
        assert_eq!(github_answer(&quiet, false), "You have 1 star.");
        assert_eq!(github_answer(&quiet, true), "Tu as 1 etoile.");
    }

    #[test]
    fn vercel_answers() {
        let mut snapshot = ready();
        assert_eq!(vercel_answer(&snapshot, false), "No recent Vercel deployment.");
        snapshot.deploy =
            Some(Deploy { project: "coucou".to_owned(), state: "READY".to_owned(), ago: "3 min".to_owned() });
        assert_eq!(vercel_answer(&snapshot, false), "The last coucou deployment is live, 3 min ago.");
        // a failure mentions when the previous live one was
        snapshot.deploy =
            Some(Deploy { project: "coucou".to_owned(), state: "ERROR".to_owned(), ago: "3 min".to_owned() });
        snapshot.previous_live_ago = Some("2 heures".to_owned());
        assert_eq!(
            vercel_answer(&snapshot, true),
            "Le dernier deploiement de coucou a echoue, il y a 3 min. Le precedent en ligne date de 2 heures."
        );
    }

    #[test]
    fn resend_and_n8n_answers() {
        let mut snapshot = ready();
        assert_eq!(resend_answer(&snapshot, false), "No recent email sent with Resend.");
        snapshot.emails_total = Some(42);
        snapshot.email = Some(("tana@gmail.com".to_owned(), "Facture".to_owned(), "delivered".to_owned()));
        assert_eq!(
            resend_answer(&snapshot, false),
            "42 emails sent in total. Last one, \"Facture\" to tana@gmail.com: delivered."
        );

        assert_eq!(n8n_answer(&snapshot, true), "Aucune execution n8n recente.");
        snapshot.run = Some(("Rapport".to_owned(), true, "1 h".to_owned()));
        snapshot.failed_runs = 2;
        assert_eq!(n8n_answer(&snapshot, false), "Last workflow: Rapport, succeeded, 1 h ago. 2 failures recent.");
        // a failed run does not add the count
        snapshot.run = Some(("Rapport".to_owned(), false, "1 h".to_owned()));
        assert_eq!(n8n_answer(&snapshot, false), "Last workflow: Rapport, failed, 1 h ago.");
    }

    #[test]
    fn notion_and_calcom_answers() {
        let mut snapshot = ready();
        assert_eq!(notion_answer(&snapshot, true), "Aucune page Notion recente.");
        snapshot.page = Some(("Notes".to_owned(), "5 min".to_owned()));
        assert_eq!(notion_answer(&snapshot, true), "Derniere page modifiee : Notes, il y a 5 min.");

        assert_eq!(calcom_answer(&snapshot, false), "No upcoming booking.");
        snapshot.booking = Some(("Point".to_owned(), "demain a 10 h".to_owned(), Some("Tana".to_owned())));
        snapshot.bookings = 2;
        assert_eq!(calcom_answer(&snapshot, false), "Next booking: Point with Tana, demain a 10 h. 2 in total.");
    }

    #[test]
    fn the_agents_answer() {
        let mut snapshot = ready();
        assert_eq!(agents_answer(&snapshot, false), "No agent is working right now.");
        // an approval comes first
        snapshot.approval = Some("Bash".to_owned());
        assert_eq!(agents_answer(&snapshot, true), "Une demande d'autorisation attend ton clic : Bash.");
        snapshot.approval = None;
        snapshot.sessions = vec![
            ("alpha".to_owned(), "working".to_owned(), Some("running the tests".to_owned())),
            ("beta".to_owned(), "idle".to_owned(), None),
            ("gamma".to_owned(), "thinking".to_owned(), None),
            ("delta".to_owned(), "searching".to_owned(), None),
            ("epsilon".to_owned(), "working".to_owned(), None),
        ];
        // idle is not busy, and only three are named
        assert_eq!(
            agents_answer(&snapshot, false),
            "alpha is working : running the tests. gamma is thinking. delta is searching."
        );
    }

    #[test]
    fn the_plan_answer() {
        let mut snapshot = ready();
        assert_eq!(plan_answer("claudePlan", &snapshot, false), "I don't have your Claude plan usage yet.");
        snapshot.plan = Some((Some(20), Some(45), Some("2 h".to_owned())));
        assert_eq!(
            plan_answer("claudePlan", &snapshot, false),
            "Claude plan: 20% of the 5-hour window and 45% of the week. Resets in 2 h."
        );
        assert_eq!(
            plan_answer("codexPlan", &snapshot, true),
            "Plan Codex : 20 % sur 5 heures et 45 % sur la semaine. Remise a zero dans 2 h."
        );
        // a plan with no window is as good as none
        snapshot.plan = Some((None, None, None));
        assert!(plan_answer("codexPlan", &snapshot, false).contains("Codex"));
    }

    #[test]
    fn music_and_pills_answers() {
        let mut snapshot = ready();
        assert_eq!(music_answer(&snapshot, false), "Nothing is playing right now.");
        snapshot.now_playing = Some(("Clair de lune".to_owned(), Some("Debussy".to_owned())));
        assert_eq!(music_answer(&snapshot, true), "C'est Clair de lune, de Debussy.");
        snapshot.now_playing = Some(("Clair de lune".to_owned(), None));
        assert_eq!(music_answer(&snapshot, false), "Clair de lune");

        assert_eq!(pills_answer(&snapshot, false), "No other pill.");
        snapshot.main_pill = Some("Claude".to_owned());
        snapshot.active_pills = vec!["GitHub".to_owned(), "Stripe".to_owned()];
        assert_eq!(pills_answer(&snapshot, true), "Pilule principale : Claude. Actives : GitHub, Stripe.");
    }

    #[test]
    fn the_weather_answer() {
        let mut snapshot = ready();
        assert_eq!(weather_answer("weatherToday", &snapshot, false), "I can't get the weather right now.");
        // settings first
        snapshot.weather_off = true;
        assert!(weather_answer("weatherToday", &snapshot, true).starts_with("Active la meteo"));
        snapshot.weather_off = false;
        snapshot.weather_no_city = true;
        assert!(weather_answer("weatherToday", &snapshot, false).starts_with("Set your city"));
        snapshot.weather_no_city = false;
        snapshot.weather = Some(weather());
        assert_eq!(
            weather_answer("weatherToday", &snapshot, false),
            "In Annecy, 12 degrees, rain. Between 8 and 15 today. 70% chance of rain."
        );
        assert_eq!(
            weather_answer("weatherTomorrow", &snapshot, true),
            "Demain a Annecy : pluie, de 8 a 15 degres. 70 % de risque de pluie."
        );
        // a light chance of rain is not worth saying
        snapshot.weather = Some(Weather { rain: Some(10), ..weather() });
        assert!(!weather_answer("weatherToday", &snapshot, false).contains("chance of rain"));
    }

    #[test]
    fn the_dispatch_and_the_state() {
        let mut snapshot = ready();
        snapshot.now_playing = Some(("Clair de lune".to_owned(), None));
        assert_eq!(answer("music", &snapshot, true), "Clair de lune");
        // a topic we do not answer gives nothing
        assert_eq!(answer("nope", &snapshot, false), "");
        assert_eq!(service_name("pills"), "Coucou");
        assert_eq!(summary("music", &snapshot, true).len(), 4);
        assert_eq!(summary("music", &snapshot, true)[2].1, "fr");
        let view = view("music", &snapshot, false);
        assert_eq!(view["service"], "Music");
        assert_eq!(view["line"], "Clair de lune");
        assert_eq!(view["configured"], true);
    }
}
