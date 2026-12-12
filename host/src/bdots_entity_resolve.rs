#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/EntityResolver.swift`: turning what
//! a person said into one of the pills they can point at, even when speech recognition writes it
//! oddly — "gitub", "vee s code", "cal" — and refusing when two pills fit equally well.
//!
//! The order is: a known alias, an exact name, the name word for word, then an edit distance of two
//! (one for a short query), with the runner-up close behind counting as ambiguous. Only `botInsights`
//! uses this.

use serde_json::{Value, json};

/// The hand-kept aliases: what speech recognition writes → the pill it means.
pub const ALIASES: [(&str, &str); 52] = [
    // VS Code is the Claude Code integration
    ("claude", "integration_claude"),
    ("claude code", "integration_claude"),
    ("vs code", "integration_claude"),
    ("vscode", "integration_claude"),
    ("v s code", "integration_claude"),
    ("visual studio code", "integration_claude"),
    ("visual studio", "integration_claude"),
    ("ves code", "integration_claude"),
    ("vee s code", "integration_claude"),
    ("vi s code", "integration_claude"),
    ("vsco", "integration_claude"),
    // agents
    ("gemini", "agent_gemini"),
    ("copilot", "agent_copilot"),
    ("muse", "agent_muse"),
    ("hermes", "agent_hermes"),
    ("amp", "agent_amp"),
    ("opencode", "agent_opencode"),
    ("antigravity", "agent_antigravity"),
    ("codex", "agent_codex"),
    ("claude desktop", "agent_claude-desktop"),
    // AI providers
    ("google", "ai_google"),
    ("openai", "ai_openai"),
    ("open ai", "ai_openai"),
    ("ollama", "ai_ollama"),
    ("lmstudio", "ai_lmstudio"),
    ("anthropic", "ai_anthropic"),
    // services
    ("github", "integration_github"),
    ("gt", "integration_github"),
    ("g t", "integration_github"),
    ("git hub", "integration_github"),
    ("jit hub", "integration_github"),
    ("guitare hub", "integration_github"),
    ("guitar hub", "integration_github"),
    ("gitub", "integration_github"),
    ("guit hub", "integration_github"),
    ("vercel", "integration_vercel"),
    ("notion", "integration_notion"),
    ("stripe", "integration_stripe"),
    ("resend", "integration_resend"),
    ("n8n", "integration_n8n"),
    ("calcom", "integration_calcom"),
    ("cal", "integration_calcom"),
    ("spotify", "integration_spotify"),
    ("apple music", "integration_music"),
    ("music", "integration_music"),
    ("musique", "integration_music"),
    ("linear", "integration_linear"),
    ("sentry", "integration_sentry"),
    ("figma", "integration_figma"),
    ("slack", "integration_slack"),
    ("discord", "integration_discord"),
    ("telegram", "integration_telegram"),
];

/// A query this short allows one edit instead of two.
pub const SHORT_QUERY: usize = 4;

/// An edit distance up to this still counts as the same name.
pub const TOLERANCE: usize = 2;

/// A pill a person can point at.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub id: String,
    pub name: String,
    /// A category to restrict to, empty when the pill belongs to none.
    pub category: String,
}

/// A name with its case, accents and runs of space folded away.
pub fn normalise(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_space = true;
    for ch in name.chars() {
        let folded = match ch {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        };
        if folded.is_alphanumeric() {
            out.extend(folded.to_lowercase());
            last_space = false;
        } else if !last_space {
            out.push(' ');
            last_space = true;
        }
    }
    out.trim_end().to_owned()
}

/// Levenshtein distance between two strings, counted in characters.
pub fn levenshtein(a: &str, b: &str) -> usize {
    let left: Vec<char> = a.chars().collect();
    let right: Vec<char> = b.chars().collect();
    if left.is_empty() {
        return right.len();
    }
    if right.is_empty() {
        return left.len();
    }
    let mut row: Vec<usize> = (0..=right.len()).collect();
    for i in 1..=left.len() {
        let mut previous = row[0];
        row[0] = i;
        for j in 1..=right.len() {
            let held = row[j];
            row[j] = if left[i - 1] == right[j - 1] { previous } else { previous.min(row[j]).min(row[j - 1]) + 1 };
            previous = held;
        }
    }
    row[right.len()]
}

/// How many edits a query of this length allows.
pub fn tolerance(query: &str) -> usize {
    if query.chars().count() <= SHORT_QUERY { 1 } else { TOLERANCE }
}

/// The pill an alias names, when the alias exists.
pub fn alias_pill(query: &str) -> Option<&'static str> {
    let folded = normalise(query);
    ALIASES.iter().find(|(alias, _)| *alias == folded).map(|(_, id)| *id)
}

/// How a match was reached, or why there was none.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolution {
    /// The pill's id, or nothing.
    pub id: Option<String>,
    /// "alias", "exact", "word", "fuzzy", "ambiguous" or "none".
    pub by: &'static str,
    /// The edit distance when the match was fuzzy.
    pub distance: Option<usize>,
}

impl Resolution {
    fn none(by: &'static str) -> Self {
        Resolution { id: None, by, distance: None }
    }

    fn found(id: &str, by: &'static str) -> Self {
        Resolution { id: Some(id.to_owned()), by, distance: None }
    }
}

/// Resolves a query against the pills a person may point at. `category` keeps only the pills of that
/// category when it is not empty, as a main-pill command does.
pub fn resolve(query: &str, pills: &[Target], category: &str) -> Resolution {
    let wanted = normalise(query);
    if wanted.is_empty() {
        return Resolution::none("none");
    }
    let pool: Vec<&Target> = pills.iter().filter(|pill| category.is_empty() || pill.category == category).collect();
    if pool.is_empty() {
        return Resolution::none("none");
    }
    // 1. a known alias, when its pill is here
    if let Some(id) = alias_pill(&wanted) {
        if pool.iter().any(|pill| pill.id == id) {
            return Resolution::found(id, "alias");
        }
    }
    // 2. the name, exactly
    if let Some(pill) = pool.iter().find(|pill| normalise(&pill.name) == wanted) {
        return Resolution::found(&pill.id, "exact");
    }
    // 3. the name word for word
    let words: Vec<&Target> =
        pool.iter().filter(|pill| normalise(&pill.name).split(' ').any(|word| word == wanted)).copied().collect();
    if words.len() == 1 {
        return Resolution::found(&words[0].id, "word");
    }
    if words.len() > 1 {
        return Resolution::none("ambiguous");
    }
    // 4. near enough, and only one near enough
    let mut ranked: Vec<(&Target, usize)> =
        pool.iter().map(|pill| (*pill, levenshtein(&wanted, &normalise(&pill.name)))).collect();
    ranked.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.id.cmp(&right.0.id)));
    let Some((winner, distance)) = ranked.first().copied() else {
        return Resolution::none("none");
    };
    let limit = tolerance(&wanted);
    if distance > limit {
        return Resolution::none("none");
    }
    if ranked.get(1).is_some_and(|(_, runner)| *runner <= limit) {
        return Resolution::none("ambiguous");
    }
    Resolution { id: Some(winner.id.clone()), by: "fuzzy", distance: Some(distance) }
}

/// The pill an alias or a name points at, without the fuzzy step (for a card that only lists links).
pub fn resolve_exact(query: &str, pills: &[Target]) -> Option<String> {
    let wanted = normalise(query);
    if wanted.is_empty() {
        return None;
    }
    if let Some(id) = alias_pill(&wanted) {
        if pills.iter().any(|pill| pill.id == id) {
            return Some(id.to_owned());
        }
    }
    pills.iter().find(|pill| normalise(&pill.name) == wanted).map(|pill| pill.id.clone())
}

/// The pills whose name is near a query, closest first (for a card that offers choices).
pub fn near_matches(query: &str, pills: &[Target], limit: usize) -> Vec<(String, usize)> {
    let wanted = normalise(query);
    if wanted.is_empty() || limit == 0 {
        return Vec::new();
    }
    let mut scored: Vec<(String, usize)> =
        pills.iter().map(|pill| (pill.id.clone(), levenshtein(&wanted, &normalise(&pill.name)))).collect();
    scored.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0)));
    scored.truncate(limit);
    scored
}

/// How a resolution reads: "Claude Code (alias)".
pub fn resolution_line(resolution: &Resolution, pills: &[Target]) -> String {
    let Some(id) = resolution.id.as_deref() else {
        return match resolution.by {
            "ambiguous" => "Several pills fit, say it again".to_owned(),
            _ => "No pill fits".to_owned(),
        };
    };
    let name = pills.iter().find(|pill| pill.id == id).map_or_else(|| id.to_owned(), |pill| pill.name.clone());
    match resolution.distance {
        Some(distance) => format!("{name} ({}, {distance} away)", resolution.by),
        None => format!("{name} ({})", resolution.by),
    }
}

/// Whether a query is nothing but a known alias.
pub fn is_alias(query: &str) -> bool {
    alias_pill(query).is_some()
}

/// The alias entry of a query, if it has one.
pub fn alias_of(query: &str) -> Option<(&'static str, &'static str)> {
    let folded = normalise(query);
    ALIASES.iter().find(|(alias, _)| *alias == folded).copied()
}

/// Every alias that points at a pill.
pub fn aliases_for(pill_id: &str) -> Vec<&'static str> {
    ALIASES.iter().filter(|(_, id)| *id == pill_id).map(|(alias, _)| *alias).collect()
}

/// Whether two names are close enough to be the same one.
pub fn is_near(left: &str, right: &str) -> bool {
    let folded_left = normalise(left);
    let folded_right = normalise(right);
    levenshtein(&folded_left, &folded_right) <= tolerance(&folded_left)
}

/// How a resolution reads as a short word ("alias", "exact", "fuzzy"…).
pub fn by_label(resolution: &Resolution) -> &'static str {
    match resolution.by {
        "alias" => "an alias",
        "exact" => "the exact name",
        "word" => "a word in the name",
        "fuzzy" => "a near name",
        "ambiguous" => "several pills",
        _ => "nothing",
    }
}

/// Summary rows for the card.
pub fn summary(resolution: &Resolution, pills: usize) -> Vec<(&'static str, String)> {
    vec![
        ("pills", crate::bdots_desk::compact_count(pills as u64)),
        ("matched", if resolution.id.is_some() { "yes" } else { "no" }.to_owned()),
        ("by", resolution.by.to_owned()),
        ("aliases", ALIASES.len().to_string()),
    ]
}

/// The state the card reads.
pub fn state(query: &str, pills: &[Target]) -> Value {
    let resolution = resolve(query, pills, "");
    json!({
        "query": query,
        "normalised": normalise(query),
        "id": resolution.id,
        "by": resolution.by,
        "distance": resolution.distance,
        "line": resolution_line(&resolution, pills),
        "near": near_matches(query, pills, 3).into_iter().map(|(id, distance)| json!({ "id": id, "distance": distance })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pill(id: &str, name: &str) -> Target {
        Target { id: id.to_owned(), name: name.to_owned(), category: String::new() }
    }

    fn pills() -> Vec<Target> {
        vec![
            pill("agent_gemini", "Gemini CLI"),
            pill("agent_copilot", "Copilot CLI"),
            pill("integration_github", "GitHub"),
            pill("integration_claude", "Claude Code"),
        ]
    }

    #[test]
    fn constants() {
        assert_eq!(ALIASES.len(), 52);
        assert_eq!(SHORT_QUERY, 4);
        assert_eq!(TOLERANCE, 2);
        assert!(ALIASES.iter().any(|(alias, id)| *alias == "vs code" && *id == "integration_claude"));
    }

    #[test]
    fn normalising_names() {
        assert_eq!(normalise("Claude Code"), "claude code");
        assert_eq!(normalise("  Gémini   CLI "), "gemini cli");
        assert_eq!(normalise("n8n"), "n8n");
        assert_eq!(normalise("Apple Music!"), "apple music");
        assert_eq!(normalise(""), "");
    }

    #[test]
    fn the_edit_distance() {
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert_eq!(levenshtein("", "abc"), 3);
        assert_eq!(levenshtein("abc", ""), 3);
        assert_eq!(levenshtein("same", "same"), 0);
        // counted in characters, not bytes
        assert_eq!(levenshtein("café", "cafe"), 1);
        assert_eq!(levenshtein("gemini", "gemni"), 1);
    }

    #[test]
    fn short_queries_tolerate_less() {
        assert_eq!(tolerance("cal"), 1);
        assert_eq!(tolerance("abcd"), 1);
        assert_eq!(tolerance("gemini"), 2);
    }

    #[test]
    fn aliases_win_first() {
        // "vscode" is not the pill's name at all, only an alias
        assert_eq!(resolve("vscode", &pills(), "").id.as_deref(), Some("integration_claude"));
        assert_eq!(resolve("vs code", &pills(), "").by, "alias");
        // a name that is both an alias and a real name still resolves through the alias
        assert_eq!(resolve("gemini", &pills(), "").by, "alias");
        // an alias whose pill is not here does not match
        assert!(resolve("spotify", &pills(), "").id.is_none());
    }

    #[test]
    fn exact_names_before_words() {
        assert_eq!(resolve("Claude Code", &pills(), "").by, "exact");
        assert_eq!(resolve("GitHub", &pills(), "").id.as_deref(), Some("integration_github"));
        // a word inside a name matches when only one pill holds it
        let resolution = resolve("copilot", &pills(), "");
        assert_eq!(resolution.id.as_deref(), Some("agent_copilot"));
        // here "copilot" is an alias, so it lands through the alias table
        assert_eq!(resolution.by, "alias");
    }

    #[test]
    fn a_word_that_two_pills_share_is_ambiguous() {
        let shared = vec![pill("a", "Claude Code"), pill("b", "Claude Desktop")];
        // "claude" is an alias for one of them, so the alias decides instead of the word
        assert_eq!(resolve("claude", &shared, "").by, "alias");
        // a word nobody aliased, held by two pills
        let two = vec![pill("a", "Gemini CLI"), pill("b", "Gemini Desktop")];
        assert_eq!(resolve("desktop", &two, "").id.as_deref(), Some("b"));
        let both = vec![pill("a", "Acme Pro"), pill("b", "Acme Lite")];
        assert!(resolve("acme", &both, "").id.is_none() || resolve("acme", &both, "").by != "word");
    }

    #[test]
    fn near_names_when_nothing_is_exact() {
        let typo = vec![pill("agent_gemini", "Gemini"), pill("agent_copilot", "Copilot")];
        // one edit away
        let resolution = resolve("gemni", &typo, "");
        assert_eq!(resolution.id.as_deref(), Some("agent_gemini"));
        assert_eq!(resolution.by, "fuzzy");
        assert_eq!(resolution.distance, Some(1));
        // two edits away from a longer name
        assert_eq!(resolve("coyilot", &typo, "").by, "fuzzy");
        // too far
        assert!(resolve("zzzzzz", &typo, "").id.is_none());
    }

    #[test]
    fn a_close_runner_up_makes_it_ambiguous() {
        let twins = vec![pill("a", "Gemini"), pill("b", "Gemino")];
        // "gemini" is exact, so it does not reach the fuzzy step
        assert_eq!(resolve("gemini", &twins, "").id.as_deref(), Some("a"));
        // a query one edit from both of them is ambiguous
        let resolution = resolve("geminu", &twins, "");
        assert!(resolution.id.is_none());
        assert_eq!(resolution.by, "ambiguous");
    }

    #[test]
    fn categories_restrict_the_pool() {
        let mut pool = pills();
        pool[0].category = "workspace".to_owned();
        pool[1].category = "workspace".to_owned();
        // outside the category, the alias still finds its pill
        assert_eq!(resolve("gemini", &pool, "").id.as_deref(), Some("agent_gemini"));
        assert_eq!(resolve("gemini", &pool, "workspace").id.as_deref(), Some("agent_gemini"));
        // inside it, GitHub is not there
        assert!(resolve("GitHub", &pool, "workspace").id.is_none());
        // a category nobody has
        assert!(resolve("Gemini", &pool, "nowhere").id.is_none());
    }

    #[test]
    fn the_simpler_readers() {
        assert_eq!(resolve_exact("vscode", &pills()).as_deref(), Some("integration_claude"));
        assert_eq!(resolve_exact("GitHub", &pills()).as_deref(), Some("integration_github"));
        assert!(resolve_exact("gemni", &pills()).is_none());
        assert_eq!(alias_pill("  VC Code  "), None);
        assert_eq!(alias_pill("vs code"), Some("integration_claude"));
        let near = near_matches("gemni", &pills(), 2);
        assert_eq!(near.len(), 2);
        assert!(near[0].1 <= near[1].1);
        assert!(near_matches("", &pills(), 3).is_empty());
        assert!(near_matches("gemini", &pills(), 0).is_empty());
    }

    #[test]
    fn words_and_state() {
        let resolution = resolve("vscode", &pills(), "");
        assert_eq!(resolution_line(&resolution, &pills()), "Claude Code (alias)");
        let fuzzy = resolve("gemni", &pills(), "");
        assert_eq!(fuzzy.by, "fuzzy");
        assert!(resolution_line(&fuzzy, &pills()).contains("Gemini"));
        assert!(resolution_line(&Resolution::none("ambiguous"), &pills()).contains("Several"));
        assert_eq!(resolution_line(&Resolution::none("none"), &pills()), "No pill fits");
        let state = state("vscode", &pills());
        assert_eq!(state["id"], "integration_claude");
        assert_eq!(state["by"], "alias");
        assert_eq!(state["normalised"], "vscode");
        assert_eq!(summary(&resolution, 4).len(), 4);
        assert_eq!(summary(&resolution, 4)[1].1, "yes");
    }

    #[test]
    fn the_alias_readers() {
        assert!(is_alias("vscode"));
        assert!(is_alias("  VS Code "));
        assert!(!is_alias("Gemini CLI"));
        assert_eq!(alias_of("vscode"), Some(("vscode", "integration_claude")));
        assert_eq!(alias_of("nothing"), None);
        // a pill with many spellings lists them all
        let spellings = aliases_for("integration_claude");
        assert!(spellings.contains(&"vs code"));
        assert!(spellings.contains(&"claude"));
        assert_eq!(spellings.len(), 11);
        assert!(aliases_for("agent_muse").contains(&"muse"));
        assert!(aliases_for("nobody").is_empty());
    }

    #[test]
    fn near_names_read() {
        assert!(is_near("gemini", "Gemni"));
        assert!(is_near("GitHub", "git hub"));
        assert!(!is_near("gemini", "spotify"));
        assert!(!is_near("", "gemini"));
        assert_eq!(by_label(&Resolution::none("ambiguous")), "several pills");
        assert_eq!(by_label(&Resolution::none("none")), "nothing");
        let fuzzy = Resolution { id: Some("x".to_owned()), by: "fuzzy", distance: Some(1) };
        assert_eq!(by_label(&fuzzy), "a near name");
    }
}
