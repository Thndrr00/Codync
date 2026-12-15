#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/link-pills.ts` (Apache 2.0): how a bare address of a known service
//! shows in a message, its logo and a few words, all read from the address.
//!
//! The address split into its authority and path, and the paths a browser rewrites (left as plain links); the host, lower
//! case and without `www.`; a segment decoded, a title kept in an address as words, a short commit; which service a host
//! is and whether a path fits its shapes (GitHub's pull, issue, commit, release, blob and repository pages; GitLab's
//! merge requests, issues and commits under any group; Linear's issue; Jira's browse; Figma's files; Notion's pages;
//! Google's documents, sheets, slides, files and folders; Stripe's customers, payments, invoices and subscriptions;
//! Vercel's deployments); the pill of an address, or none when it stays a plain link; and what a pill says, how a screen
//! reader says it, and where its mark is drawn.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// What a number points at, drawn as an icon beside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Pull,
    Merge,
    Issue,
}

impl Kind {
    /// The word the kind is read by, as its i18n key's last part.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Pull => "pull",
            Kind::Merge => "merge",
            Kind::Issue => "issue",
        }
    }

    /// A kind read from its word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "pull" => Some(Kind::Pull),
            "merge" => Some(Kind::Merge),
            "issue" => Some(Kind::Issue),
            _ => None,
        }
    }
}

/// What a pill says when the address carries no title (`linkPills.{word}`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Word {
    #[default]
    Document,
    Spreadsheet,
    Presentation,
    File,
    Folder,
    Customer,
    Payment,
    Invoice,
    Subscription,
}

impl Word {
    /// The word the pill's kind is read by.
    pub fn as_str(self) -> &'static str {
        match self {
            Word::Document => "document",
            Word::Spreadsheet => "spreadsheet",
            Word::Presentation => "presentation",
            Word::File => "file",
            Word::Folder => "folder",
            Word::Customer => "customer",
            Word::Payment => "payment",
            Word::Invoice => "invoice",
            Word::Subscription => "subscription",
        }
    }

    /// A word read from its name.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "document" => Some(Word::Document),
            "spreadsheet" => Some(Word::Spreadsheet),
            "presentation" => Some(Word::Presentation),
            "file" => Some(Word::File),
            "folder" => Some(Word::Folder),
            "customer" => Some(Word::Customer),
            "payment" => Some(Word::Payment),
            "invoice" => Some(Word::Invoice),
            "subscription" => Some(Word::Subscription),
            _ => None,
        }
    }
}

/// What an address says: what holds it, which one in there, the word when it has no title, and what a number points at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub name: Option<String>,
    pub reference: Option<String>,
    pub word: Option<Word>,
    pub kind: Option<Kind>,
}

impl Said {
    /// What a pill says as one line: the word's key, or what holds it and which one.
    pub fn text(&self) -> String {
        if let Some(word) = self.word {
            return format!("linkPills.{}", word.as_str());
        }
        [self.name.clone(), self.reference.clone()].into_iter().flatten().collect::<Vec<_>>().join(" ")
    }
}

/// A pill: its service, its mark, its brand color and what it says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pill {
    pub service: &'static str,
    pub mark: &'static str,
    pub color: Option<&'static str>,
    pub said: Said,
}

/// A service whose addresses have a fixed shape: an exact host, or one ending with `.atlassian.net` and the like.
#[derive(Clone, Copy, Debug)]
pub struct Service {
    pub host: &'static str,
    pub service: &'static str,
    pub mark: &'static str,
    pub color: Option<&'static str>,
}

/// Every service whose addresses have a fixed shape. A path that fits no rule stays a plain link.
pub const SERVICES: [Service; 10] = [
    Service { host: "github.com", service: "GitHub", mark: "github", color: None },
    Service { host: "gitlab.com", service: "GitLab", mark: "gitlab", color: Some("#FC6D26") },
    Service { host: "linear.app", service: "Linear", mark: "linear", color: Some("#5E6AD2") },
    Service { host: ".atlassian.net", service: "Jira", mark: "jira", color: Some("#0052CC") },
    Service { host: "figma.com", service: "Figma", mark: "figma", color: None },
    Service { host: "notion.so", service: "Notion", mark: "notion", color: None },
    Service { host: ".notion.site", service: "Notion", mark: "notion", color: None },
    Service { host: "drive.google.com", service: "Google Drive", mark: "googledrive", color: Some("#4285F4") },
    Service { host: "dashboard.stripe.com", service: "Stripe", mark: "stripe", color: Some("#635BFF") },
    Service { host: "vercel.com", service: "Vercel", mark: "vercel", color: None },
];

/// github.com's own pages at two segments, which read like `owner/repo`.
pub const GITHUB_PAGES: [&str; 39] = [
    "about",
    "account",
    "apps",
    "codespaces",
    "collections",
    "contact",
    "copilot",
    "customer-stories",
    "dashboard",
    "enterprise",
    "explore",
    "features",
    "issues",
    "join",
    "login",
    "marketplace",
    "mobile",
    "new",
    "notifications",
    "open-source",
    "orgs",
    "organizations",
    "pricing",
    "pulls",
    "readme",
    "resources",
    "search",
    "security",
    "sessions",
    "settings",
    "site",
    "solutions",
    "sponsors",
    "stars",
    "team",
    "topics",
    "trending",
    "users",
    "watching",
];

/// The address split into its authority and its path: parsed by hand, so the phone's partial URL never matters.
pub fn address_of(href: &str) -> Option<(&str, &str)> {
    let rest = if href.get(..8).is_some_and(|head| head.eq_ignore_ascii_case("https://")) {
        href.get(8..)?
    } else if href.get(..7).is_some_and(|head| head.eq_ignore_ascii_case("http://")) {
        href.get(7..)?
    } else {
        return None;
    };
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = rest.get(..authority_end)?;
    if authority.is_empty() || authority.contains(['@', ':']) {
        return None;
    }
    let after = rest.get(authority_end..).unwrap_or("");
    let path_end = after.find(['?', '#']).unwrap_or(after.len());
    let path = after.get(..path_end).unwrap_or("");
    Some((authority, if path.is_empty() { "/" } else { path }))
}

/// Whether a browser would rewrite the path before leaving: `\`, or a `.` or `%2e` segment.
pub fn is_rewritten(path: &str) -> bool {
    if path.contains('\\') {
        return true;
    }
    path.split('/').any(|segment| {
        let dotted = segment.to_ascii_lowercase().replace("%2e", ".");
        !dotted.is_empty() && dotted.len() <= 2 && dotted.chars().all(|ch| ch == '.')
    })
}

/// The host, lower case and without `www.`.
pub fn host_of(authority: &str) -> String {
    authority.to_ascii_lowercase().trim_start_matches("www.").to_owned()
}

/// A part of an address as it reads, without characters that would reorder the line it shows on.
pub fn decoded(segment: &str) -> String {
    let bytes = segment.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = segment.get(index + 1..index + 3).unwrap_or("");
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).chars().filter(|ch| !ch.is_control()).collect()
}

/// A title kept in an address ("Plano-de-Q4", "Plano%20de%20Q4") as words.
pub fn title_of(slug: &str) -> String {
    decoded(slug).split(['-', '_', '+', ' ', '\t']).filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ")
}

/// A commit's first seven characters.
fn short_sha(sha: &str) -> String {
    sha.chars().take(7).collect()
}

/// Whether a segment is one of github.com's own pages.
pub fn is_github_page(segment: &str) -> bool {
    GITHUB_PAGES.contains(&segment)
}

/// The segments of a path, without its edges' slashes.
fn parts(path: &str) -> Vec<&str> {
    let trimmed = path.trim_start_matches('/').trim_end_matches('/');
    if trimmed.is_empty() { Vec::new() } else { trimmed.split('/').collect() }
}

/// Whether a segment is all lower-case hex of a commit's length.
fn is_sha(segment: &str) -> bool {
    segment.len() >= 7
        && segment.len() <= 40
        && segment.chars().all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase())
}

/// Whether a number is one an address carries.
fn is_number(segment: &str) -> bool {
    !segment.is_empty() && segment.chars().all(|ch| ch.is_ascii_digit())
}

/// The service a host is, exact or by its ending.
pub fn service_of(host: &str) -> Option<&'static Service> {
    SERVICES.iter().find(|service| {
        if let Some(suffix) = service.host.strip_prefix('.') {
            host.ends_with(&format!(".{suffix}"))
        } else {
            service.host == host
        }
    })
}

/// GitHub's shapes: a pull, an issue, a commit, a release's tag, a file in a branch, or a repository's own page.
pub fn github_said(path: &str) -> Option<Said> {
    let parts = parts(path);
    let referenced = |reference: String, kind: Option<Kind>| {
        Some(Said {
            name: parts.get(1).map(|repo| (*repo).to_owned()),
            reference: Some(reference),
            kind,
            ..Said::default()
        })
    };
    match (parts.len(), parts.get(2).copied()) {
        (4.., Some("pull")) if is_number(parts[3]) => referenced(format!("#{}", parts[3]), Some(Kind::Pull)),
        (4.., Some("issues")) if is_number(parts[3]) => referenced(format!("#{}", parts[3]), Some(Kind::Issue)),
        (4.., Some("commit")) if is_sha(parts[3]) => referenced(short_sha(parts[3]), None),
        (5.., Some("releases")) if parts[3] == "tag" => referenced(decoded(parts[4]), None),
        (5.., Some("blob")) => referenced(decoded(parts.last().copied().unwrap_or("")), None),
        (2, None) if !is_github_page(parts[0]) && !parts[1].ends_with(".git") => {
            Some(Said { name: Some(format!("{}/{}", parts[0], parts[1])), ..Said::default() })
        }
        _ => None,
    }
}

/// GitLab's shapes, under any number of groups: a merge request, an issue or a commit, all after `/-/`.
pub fn gitlab_said(path: &str) -> Option<Said> {
    let parts = parts(path);
    let dash = parts.iter().position(|part| *part == "-")?;
    let name = parts.get(dash.wrapping_sub(1)).map(|project| (*project).to_owned())?;
    let rest = parts.get(dash + 1..)?;
    let first = *rest.first()?;
    let second = *rest.get(1)?;
    let said = match first {
        "merge_requests" if is_number(second) => {
            Said { name: Some(name), reference: Some(format!("!{second}")), kind: Some(Kind::Merge), ..Said::default() }
        }
        "issues" if is_number(second) => {
            Said { name: Some(name), reference: Some(format!("#{second}")), kind: Some(Kind::Issue), ..Said::default() }
        }
        "commit" if is_sha(second) => Said { name: Some(name), reference: Some(short_sha(second)), ..Said::default() },
        _ => return None,
    };
    Some(said)
}

/// Linear's shape: `/{workspace}/issue/{TEAM-123}`, the id upper case.
pub fn linear_said(path: &str) -> Option<Said> {
    let parts = parts(path);
    if parts.get(1) != Some(&"issue") {
        return None;
    }
    let id = *parts.get(2)?;
    let (team, number) = id.split_once('-')?;
    if !is_number(number)
        || team.is_empty()
        || !team.chars().next().is_some_and(char::is_ascii_alphabetic)
        || !team.chars().all(|ch| ch.is_ascii_alphanumeric())
    {
        return None;
    }
    Some(Said { reference: Some(id.to_ascii_uppercase()), ..Said::default() })
}

/// Jira's shape: `/browse/{ENG-123}`.
pub fn jira_said(path: &str) -> Option<Said> {
    let parts = parts(path);
    if parts.first() != Some(&"browse") {
        return None;
    }
    let id = *parts.get(1)?;
    let (project, number) = id.split_once('-')?;
    if !is_number(number)
        || project.is_empty()
        || !project.chars().all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_')
    {
        return None;
    }
    Some(Said { reference: Some(id.to_owned()), ..Said::default() })
}

/// Figma's shapes: `/{file|design|board|slides|proto}/{id}/{title}`, or the same without a title.
pub fn figma_said(path: &str) -> Option<Said> {
    let parts = parts(path);
    let kind = *parts.first()?;
    if !["file", "design", "board", "slides", "proto"].contains(&kind) {
        return None;
    }
    match parts.get(2) {
        Some(slug) => Some(Said { name: Some(title_of(slug)), ..Said::default() }),
        None if parts.len() == 2 => Some(Said { word: Some(Word::File), ..Said::default() }),
        None => None,
    }
}

/// Notion's shape: `/{page?}/{title}-{32 hex}`.
pub fn notion_said(path: &str) -> Option<Said> {
    let last = *parts(path).last()?;
    if last.len() < 34 || !last.is_char_boundary(last.len() - 32) {
        return None;
    }
    let (head, digest) = last.split_at(last.len() - 32);
    if !digest.chars().all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase()) {
        return None;
    }
    let slug = head.strip_suffix('-')?;
    if slug.is_empty() {
        return None;
    }
    Some(Said { name: Some(title_of(slug)), ..Said::default() })
}

/// Google's document shapes: a document, a spreadsheet or a presentation, with or without the user's segment.
pub fn docs_said(path: &str, word: Word) -> Option<Said> {
    let parts = parts(path);
    let first = *parts.first()?;
    if parts.len() < 3 {
        return None;
    }
    let expected = match word {
        Word::Spreadsheet => "spreadsheets",
        Word::Presentation => "presentation",
        _ => "document",
    };
    if first != expected {
        return None;
    }
    Some(Said { word: Some(word), ..Said::default() })
}

/// Google Drive's shapes: a file or a folder.
pub fn drive_said(path: &str) -> Option<Said> {
    let parts = parts(path);
    match parts.first().copied() {
        Some("file") if parts.len() >= 3 => Some(Said { word: Some(Word::File), ..Said::default() }),
        Some("drive") if parts.contains(&"folders") => Some(Said { word: Some(Word::Folder), ..Said::default() }),
        _ => None,
    }
}

/// The word a Stripe dashboard section says.
fn stripe_word(segment: &str) -> Option<Word> {
    match segment {
        "customers" => Some(Word::Customer),
        "payments" => Some(Word::Payment),
        "invoices" => Some(Word::Invoice),
        "subscriptions" => Some(Word::Subscription),
        _ => None,
    }
}

/// Stripe's shape: `/{account?}/{test?}/{customers|payments|invoices|subscriptions}/{id}`.
pub fn stripe_said(path: &str) -> Option<Said> {
    let parts = parts(path);
    for (index, part) in parts.iter().enumerate() {
        if let Some(word) = stripe_word(part) {
            if parts.get(index + 1).is_some() {
                return Some(Said { word: Some(word), ..Said::default() });
            }
        }
    }
    None
}

/// Vercel's shape: `/{scope}/{project}/{deployment}`, the deployment long and without dashes.
pub fn vercel_said(path: &str) -> Option<Said> {
    let parts = parts(path);
    if parts.len() != 3 {
        return None;
    }
    let deployment = parts[2];
    if deployment.len() < 20 || !deployment.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        return None;
    }
    Some(Said { name: Some(parts[1].to_owned()), ..Said::default() })
}

/// The Google service a document address belongs to, and what it says: docs, sheets or slides.
fn google_service(path: &str) -> Option<(Service, Said)> {
    let first = *parts(path).first()?;
    let (service, mark, color, word) = match first {
        "document" => ("Google Docs", "googledocs", Some("#4285F4"), Word::Document),
        "spreadsheets" => ("Google Sheets", "googlesheets", Some("#34A853"), Word::Spreadsheet),
        "presentation" => ("Google Slides", "googleslides", Some("#FBBC04"), Word::Presentation),
        _ => return None,
    };
    let said = docs_said(path, word)?;
    Some((Service { host: "docs.google.com", service, mark, color }, said))
}

/// The pill of a bare address, or none when it stays a plain link. Only from the address: nothing is fetched.
pub fn link_pill(href: &str) -> Option<Pill> {
    let (authority, path) = address_of(href)?;
    if is_rewritten(path) {
        return None;
    }
    let host = host_of(authority);
    if host == "docs.google.com" {
        let (service, said) = google_service(path)?;
        return Some(Pill { service: service.service, mark: service.mark, color: service.color, said });
    }
    let service = service_of(&host)?;
    let said = match service.mark {
        "github" => github_said(path),
        "gitlab" => gitlab_said(path),
        "linear" => linear_said(path),
        "jira" => jira_said(path),
        "figma" => figma_said(path),
        "notion" => notion_said(path),
        "googledrive" => drive_said(path),
        "stripe" => stripe_said(path),
        "vercel" => vercel_said(path),
        _ => None,
    }?;
    if said.name.is_none() && said.reference.is_none() && said.word.is_none() {
        return None;
    }
    Some(Pill { service: service.service, mark: service.mark, color: service.color, said })
}

/// What a pill says, as one line.
pub fn pill_text(pill: &Pill) -> String {
    pill.said.text()
}

/// A pill as a screen reader says it: the service and what its icon shows, then its words.
pub fn pill_label(pill: &Pill) -> String {
    let kind = pill.said.kind.map(|kind| format!("linkPills.{}", kind.as_str())).unwrap_or_default();
    [pill.service.to_owned(), kind, pill_text(pill)]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Where a pill's mark is drawn.
pub fn pill_icon(pill: &Pill) -> String {
    format!("/connectors/{}.svg", pill.mark)
}

/// The state the card reads.
pub fn view() -> Value {
    let pull = link_pill("https://github.com/codync/host/pull/148");
    let repo = link_pill("https://www.github.com/codync/codync?tab=readme");
    let merge = link_pill("https://gitlab.com/group/sub/project/-/merge_requests/12");
    let issue = link_pill("https://linear.app/codync/issue/ENG-123/title");
    let sheet = link_pill("https://docs.google.com/spreadsheets/d/abc/edit");
    let customer = link_pill("https://dashboard.stripe.com/acct_1/test/customers/cus_1");
    let plain = link_pill("https://example.com/anything");
    let rewritten = link_pill("https://github.com/codync/repo/../pull/1");
    let title = title_of("Plano%20de-Q4");
    json!({
        "headline": format!("{} services · {} pages", SERVICES.len(), GITHUB_PAGES.len()),
        "tone": "accent",
        "icon": "link",
        "limits": { "services": SERVICES.len(), "pages": GITHUB_PAGES.len() },
        "pull": pull.as_ref().map(|pill| json!({
            "service": pill.service,
            "icon": pill_icon(pill),
            "text": pill_text(pill),
            "label": pill_label(pill),
            "kind": pill.said.kind.map(|kind| kind.as_str()),
            "name": pill.said.name,
            "ref": pill.said.reference,
            "color": pill.color,
        })),
        "repo": repo.as_ref().map(|pill| pill_text(pill)),
        "merge": merge.as_ref().map(|pill| json!({ "text": pill_text(pill), "kind": pill.said.kind.map(|kind| kind.as_str()) })),
        "issue": issue.as_ref().map(|pill| pill_text(pill)),
        "sheet": sheet.as_ref().map(|pill| pill_text(pill)),
        "customer": customer.as_ref().map(|pill| pill_text(pill)),
        "plain": plain.is_some(),
        "rewritten": rewritten.is_some(),
        "title": title,
        "short": short_sha("a1b2c3d4e5"),
        "decoded": decoded("Plano%20de%20Q4"),
        "kinds": [Kind::Pull.as_str(), Kind::Merge.as_str(), Kind::Issue.as_str()],
        "words": [Word::Document.as_str(), Word::Spreadsheet.as_str(), Word::Presentation.as_str(), Word::File.as_str()],
        "checks": {
            "parse": [Kind::parse("merge").is_some(), Kind::parse("nope").is_none(), Word::parse("invoice").is_some()],
            "rewrite": [is_rewritten("/a/../b"), is_rewritten("/a/b"), is_rewritten("/a/%2e/b")],
            "page": [is_github_page("settings"), is_github_page("codync")],
            "host": host_of("WWW.GitHub.com"),
        },
        "line": format!("{} · {}", SERVICES.len(), title),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address() {
        // the authority and the path, by hand
        assert_eq!(address_of("https://github.com/a/b?x=1"), Some(("github.com", "/a/b")));
        assert_eq!(address_of("http://x.dev"), Some(("x.dev", "/")));
        assert_eq!(address_of("HTTPS://GitHub.com/a#top"), Some(("GitHub.com", "/a")));
        assert_eq!(address_of("github.com/a"), None);
        assert_eq!(address_of("https://user@x.dev/a"), None);
        assert_eq!(address_of("https://x.dev:8080/a"), None);
        assert_eq!(address_of("https:///a"), None);
        // what a browser rewrites before leaving
        assert!(is_rewritten("/a/../b"));
        assert!(is_rewritten("/a/%2e/b"));
        assert!(is_rewritten("/a\\./b"));
        assert!(!is_rewritten("/a/b"));
        assert!(!is_rewritten("/a/.../b"));
        // the host, a segment, a title kept in an address
        assert_eq!(host_of("WWW.GitHub.com"), "github.com");
        assert_eq!(host_of("github.com"), "github.com");
        assert_eq!(decoded("Plano%20de%20Q4"), "Plano de Q4");
        assert_eq!(decoded("100%25"), "100%");
        assert_eq!(decoded("stray%2"), "stray%2");
        assert_eq!(title_of("Plano-de-Q4"), "Plano de Q4");
        assert_eq!(title_of("Plano%20de%20Q4"), "Plano de Q4");
        assert_eq!(title_of("a__b++c"), "a b c");
        assert_eq!(short_sha("a1b2c3d4e5"), "a1b2c3d");
        assert!(is_sha("a1b2c3d"));
        assert!(!is_sha("A1B2C3D"));
        assert!(!is_sha("a1b2c3"));
        assert!(is_number("123"));
        assert!(!is_number(""));
        assert!(is_github_page("settings"));
        assert!(!is_github_page("codync"));
    }

    #[test]
    fn the_github_shapes() {
        let said = github_said("/codync/host/pull/148").unwrap_or_default();
        assert_eq!(said.name.as_deref(), Some("host"));
        assert_eq!(said.reference.as_deref(), Some("#148"));
        assert_eq!(said.kind, Some(Kind::Pull));
        let said = github_said("/codync/host/issues/12").unwrap_or_default();
        assert_eq!(said.kind, Some(Kind::Issue));
        let said = github_said("/codync/host/commit/a1b2c3d4e5").unwrap_or_default();
        assert_eq!(said.reference.as_deref(), Some("a1b2c3d"));
        assert_eq!(said.kind, None);
        let said = github_said("/codync/host/releases/tag/v1.2.3").unwrap_or_default();
        assert_eq!(said.reference.as_deref(), Some("v1.2.3"));
        let said = github_said("/codync/host/blob/main/src/main.rs").unwrap_or_default();
        assert_eq!(said.name.as_deref(), Some("host"));
        assert_eq!(said.reference.as_deref(), Some("main.rs"));
        let said = github_said("/codync/codync").unwrap_or_default();
        assert_eq!(said.name.as_deref(), Some("codync/codync"));
        assert_eq!(said.reference, None);
        // its own pages, a repository's .git address and a shape that fits no rule
        assert_eq!(github_said("/settings/profile"), None);
        assert_eq!(github_said("/orgs/codync"), None);
        assert_eq!(github_said("/codync/repo.git"), None);
        assert_eq!(github_said("/codync/host/pull/x"), None);
        assert_eq!(github_said("/codync/host"), Some(Said { name: Some("codync/host".to_owned()), ..Said::default() }));
        assert_eq!(github_said("/"), None);
    }

    #[test]
    fn the_other_shapes() {
        // GitLab, under any number of groups
        let said = gitlab_said("/group/sub/project/-/merge_requests/12").unwrap_or_default();
        assert_eq!(said.name.as_deref(), Some("project"));
        assert_eq!(said.reference.as_deref(), Some("!12"));
        assert_eq!(said.kind, Some(Kind::Merge));
        assert_eq!(gitlab_said("/group/project/-/issues/7").unwrap_or_default().reference.as_deref(), Some("#7"));
        assert_eq!(
            gitlab_said("/group/project/-/commit/a1b2c3d4").unwrap_or_default().reference.as_deref(),
            Some("a1b2c3d")
        );
        assert_eq!(gitlab_said("/group/project"), None);
        // Linear and Jira
        assert_eq!(
            linear_said("/codync/issue/ENG-123/title").unwrap_or_default().reference.as_deref(),
            Some("ENG-123")
        );
        assert_eq!(linear_said("/codync/issue/eng-123").unwrap_or_default().reference.as_deref(), Some("ENG-123"));
        assert_eq!(linear_said("/codync/issue/123"), None);
        assert_eq!(jira_said("/browse/ENG-123").unwrap_or_default().reference.as_deref(), Some("ENG-123"));
        assert_eq!(jira_said("/browse/eng-123"), None);
        // Figma
        assert_eq!(figma_said("/design/abc/Plano-de-Q4").unwrap_or_default().name.as_deref(), Some("Plano de Q4"));
        assert_eq!(figma_said("/file/abc").unwrap_or_default().word, Some(Word::File));
        assert_eq!(figma_said("/settings/x"), None);
        // Notion
        let digest = "a".repeat(32);
        let slug = format!("/Plano-de-Q4-{digest}");
        assert_eq!(notion_said(&slug).unwrap_or_default().name.as_deref(), Some("Plano de Q4"));
        assert_eq!(notion_said("/page/Plano-de-Q4"), None);
        // Google
        assert_eq!(docs_said("/document/d/abc/edit", Word::Document).unwrap_or_default().word, Some(Word::Document));
        assert_eq!(
            docs_said("/spreadsheets/d/abc/edit", Word::Spreadsheet).unwrap_or_default().word,
            Some(Word::Spreadsheet)
        );
        assert_eq!(docs_said("/document/abc", Word::Document), None);
        assert_eq!(docs_said("/presentation/d/abc", Word::Spreadsheet), None);
        assert_eq!(drive_said("/file/d/abc").unwrap_or_default().word, Some(Word::File));
        assert_eq!(drive_said("/drive/u/0/folders/abc").unwrap_or_default().word, Some(Word::Folder));
        // Stripe and Vercel
        assert_eq!(stripe_said("/acct_1/test/customers/cus_1").unwrap_or_default().word, Some(Word::Customer));
        assert_eq!(stripe_said("/invoices/in_1").unwrap_or_default().word, Some(Word::Invoice));
        assert_eq!(stripe_said("/customers"), None);
        assert_eq!(
            vercel_said("/scope/project/a1b2c3d4e5f6g7h8i9j0").unwrap_or_default().name.as_deref(),
            Some("project")
        );
        assert_eq!(vercel_said("/scope/project/settings"), None);
    }

    #[test]
    fn the_pills() {
        // a pill from an address, and none when it stays a plain link
        let pill = link_pill("https://github.com/codync/host/pull/148").unwrap_or_default();
        assert_eq!(pill.service, "GitHub");
        assert_eq!(pill.mark, "github");
        assert_eq!(pill.color, None);
        assert_eq!(pill_text(&pill), "host #148");
        assert_eq!(pill_label(&pill), "GitHub linkPills.pull host #148");
        assert_eq!(pill_icon(&pill), "/connectors/github.svg");
        assert_eq!(link_pill("https://github.com.evil.example/a/b/pull/1"), None);
        assert_eq!(link_pill("https://evil.example/github.com/a/b/pull/1"), None);
        assert_eq!(link_pill("https://example.com/a/b"), None);
        assert_eq!(link_pill("https://github.com/a/repo/../pull/1"), None);
        assert_eq!(
            link_pill("https://www.github.com/codync/codync"),
            Some(Pill {
                service: "GitHub",
                mark: "github",
                color: None,
                said: Said { name: Some("codync/codync".to_owned()), ..Said::default() },
            })
        );
        // a word instead of a title, and the service's color
        let pill = link_pill("https://docs.google.com/spreadsheets/d/abc/edit").unwrap_or_default();
        assert_eq!(pill.service, "Google Sheets");
        assert_eq!(pill_text(&pill), "linkPills.spreadsheet");
        let pill = link_pill("https://dashboard.stripe.com/acct_1/test/customers/cus_1").unwrap_or_default();
        assert_eq!(pill.color, Some("#635BFF"));
        assert_eq!(pill_text(&pill), "linkPills.customer");
        // which service a host is
        assert_eq!(service_of("codync.atlassian.net").map(|service| service.service), Some("Jira"));
        assert_eq!(service_of("codync.notion.site").map(|service| service.service), Some("Notion"));
        assert_eq!(service_of("notion.so").map(|service| service.service), Some("Notion"));
        assert_eq!(service_of("atlassian.net").map(|service| service.service), None);
        assert_eq!(service_of("example.com"), None);
        // the kinds and the words
        assert_eq!(Kind::parse("merge"), Some(Kind::Merge));
        assert_eq!(Kind::Issue.as_str(), "issue");
        assert_eq!(Word::parse("invoice"), Some(Word::Invoice));
        assert_eq!(Word::File.as_str(), "file");
        assert_eq!(Said { reference: Some("#1".to_owned()), ..Said::default() }.text(), "#1");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["services"], 10);
        assert_eq!(state["limits"]["pages"], 39);
        assert_eq!(state["pull"]["service"], "GitHub");
        assert_eq!(state["pull"]["icon"], "/connectors/github.svg");
        assert_eq!(state["pull"]["text"], "host #148");
        assert_eq!(state["pull"]["kind"], "pull");
        assert_eq!(state["repo"], "codync/codync");
        assert_eq!(state["merge"]["text"], "project !12");
        assert_eq!(state["merge"]["kind"], "merge");
        assert_eq!(state["issue"], "ENG-123");
        assert_eq!(state["sheet"], "linkPills.spreadsheet");
        assert_eq!(state["customer"], "linkPills.customer");
        assert_eq!(state["plain"], false);
        assert_eq!(state["rewritten"], false);
        assert_eq!(state["title"], "Plano de Q4");
        assert_eq!(state["short"], "a1b2c3d");
        assert_eq!(state["kinds"], json!(["pull", "merge", "issue"]));
        assert_eq!(state["checks"]["parse"], json!([true, true, true]));
        assert_eq!(state["checks"]["rewrite"], json!([true, false, true]));
        assert_eq!(state["checks"]["page"], json!([true, false]));
        assert_eq!(state["checks"]["host"], "github.com");
        assert_eq!(state["line"], "10 · Plano de Q4");
    }
}
