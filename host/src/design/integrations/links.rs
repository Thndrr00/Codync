//! The links a design brief starts from: a GitHub issue, a Linear ticket, a Figma file and a
//! Notion page, each reduced to the ids their APIs need.
//!
//! Parsing stays apart from the network so every accepted shape is tested without a token, and so
//! a malformed link is refused before a request names a host this computer shouldn't reach.

use reqwest::Url;

/// `owner/repo#12`, from a link or from the shorthand a person types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct GitHubIssue {
    pub owner: String,
    pub repo: String,
    pub number: u64,
}

impl GitHubIssue {
    pub(super) fn url(&self) -> String {
        format!("https://github.com/{}/{}/issues/{}", self.owner, self.repo, self.number)
    }
}

/// `https://github.com/owner/repo/issues/12` or `owner/repo#12`.
pub(super) fn github_issue(value: &str) -> Option<GitHubIssue> {
    let value = value.trim();
    if let Some((left, number)) = value.split_once('#') {
        let (owner, repo) = left.split_once('/')?;
        if !left.contains("://") && number.bytes().all(|b| b.is_ascii_digit()) {
            return issue(owner, repo, number);
        }
    }
    let url = Url::parse(value).ok()?;
    if !matches!(url.scheme(), "https" | "http") || !github_host(&url) {
        return None;
    }
    let segments: Vec<&str> = url.path_segments()?.filter(|part| !part.is_empty()).collect();
    match segments.as_slice() {
        [owner, repo, "issues", number] => issue(owner, repo, number),
        _ => None,
    }
}

/// `github.com` and its `www` form; an Enterprise host is a different service this module doesn't know.
fn github_host(url: &Url) -> bool {
    matches!(url.host_str().map(str::to_ascii_lowercase).as_deref(), Some("github.com" | "www.github.com"))
}

fn issue(owner: &str, repo: &str, number: &str) -> Option<GitHubIssue> {
    if !names_ok(owner) || !names_ok(repo) {
        return None;
    }
    let number = number.parse::<u64>().ok().filter(|number| *number > 0)?;
    Some(GitHubIssue { owner: owner.to_owned(), repo: repo.to_owned(), number })
}

/// One owner or repository name: what GitHub itself allows, and short enough to stay a name.
fn names_ok(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// A Linear ticket and the address a brief cites it by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LinearIssue {
    pub identifier: String,
    pub url: String,
}

/// `https://linear.app/team/issue/ENG-123/title`, or the identifier `ENG-123` on its own.
pub(super) fn linear_issue(value: &str) -> Option<LinearIssue> {
    let value = value.trim();
    if !value.contains("://") {
        let identifier = linear_identifier(value)?;
        return Some(LinearIssue { url: format!("https://linear.app/issue/{identifier}"), identifier });
    }
    let url = Url::parse(value).ok()?;
    if url.scheme() != "https" || !linear_host(&url) {
        return None;
    }
    let segments: Vec<&str> = url.path_segments()?.filter(|part| !part.is_empty()).collect();
    let (workspace, identifier) = match segments.as_slice() {
        [workspace, "issue", rest @ ..] if !rest.is_empty() => (Some(*workspace), rest[0]),
        ["issue", rest @ ..] if !rest.is_empty() => (None, rest[0]),
        _ => return None,
    };
    let identifier = linear_identifier(identifier)?;
    let url = match workspace {
        Some(workspace) => format!("https://linear.app/{workspace}/issue/{identifier}"),
        None => format!("https://linear.app/issue/{identifier}"),
    };
    Some(LinearIssue { identifier, url })
}

fn linear_host(url: &Url) -> bool {
    url.host_str().is_some_and(|host| {
        let host = host.to_ascii_lowercase();
        host == "linear.app" || host.ends_with(".linear.app")
    })
}

/// `eng-123` → `ENG-123`: a team key of letters, a hyphen and the ticket's number.
pub(super) fn linear_identifier(value: &str) -> Option<String> {
    let value = value.trim();
    let (team, number) = value.rsplit_once('-')?;
    let team_ok = (1..=12).contains(&team.len())
        && team.starts_with(|character: char| character.is_ascii_alphabetic())
        && team.bytes().all(|byte| byte.is_ascii_alphanumeric());
    let number_ok = (1..=9).contains(&number.len()) && number.bytes().all(|byte| byte.is_ascii_digit());
    (team_ok && number_ok).then(|| format!("{}-{number}", team.to_ascii_uppercase()))
}

/// A Figma file, its address, and the node a comment filter names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FigmaFile {
    pub key: String,
    pub url: String,
    pub node: Option<String>,
}

/// `https://www.figma.com/file/<key>/Name?node-id=1-2`, in any of the editor's link shapes.
pub(super) fn figma_file(value: &str) -> Option<FigmaFile> {
    let url = Url::parse(value.trim()).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    let host = url.host_str()?.to_ascii_lowercase();
    if host != "figma.com" && !host.ends_with(".figma.com") {
        return None;
    }
    let segments: Vec<&str> = url.path_segments()?.filter(|part| !part.is_empty()).collect();
    let (kind, key) = segments.split_first()?;
    if !matches!(*kind, "file" | "design" | "proto" | "board" | "slides" | "make") {
        return None;
    }
    let key = key.first().filter(|key| figma_key(key))?;
    let node = url.query_pairs().find(|(name, _)| name.as_ref() == "node-id").and_then(|(_, value)| figma_node(&value));
    Some(FigmaFile { key: (*key).to_owned(), url: format!("https://www.figma.com/file/{key}"), node })
}

/// Figma's file keys are alphanumeric and about 22 characters; this accepts the range it uses
/// without letting a path or a query ride along as one.
fn figma_key(key: &str) -> bool {
    (8..=128).contains(&key.len()) && key.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// `1-2` or `1:2` → `1:2`: the form Figma's API reports a node in.
pub(super) fn figma_node(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 64 || !value.bytes().all(|b| b.is_ascii_digit() || b == b':' || b == b'-') {
        return None;
    }
    let node = value.replace('-', ":");
    let parts: Vec<&str> = node.split(':').collect();
    (parts.len() >= 2 && parts.iter().all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())))
        .then_some(node)
}

/// A Notion page: its dashed id for the API and the address a brief cites it by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct NotionPage {
    pub id: String,
    pub url: String,
}

/// `https://www.notion.so/Team/Page-<32 hex>`, or the id on its own.
pub(super) fn notion_page(value: &str) -> Option<NotionPage> {
    let value = value.trim();
    let (id, url) = if value.contains("://") {
        let url = Url::parse(value).ok()?;
        if url.scheme() != "https" || !notion_host(&url) {
            return None;
        }
        let id = url.path_segments()?.filter(|part| !part.is_empty()).next_back().and_then(notion_id)?;
        (id, value.split(['?', '#']).next()?.trim_end_matches('/').to_owned())
    } else {
        let id = notion_id(value)?;
        (id.clone(), format!("https://www.notion.so/{}", id.replace('-', "")))
    };
    Some(NotionPage { id, url })
}

fn notion_host(url: &Url) -> bool {
    url.host_str().is_some_and(|host| {
        let host = host.to_ascii_lowercase();
        host == "notion.so" || host.ends_with(".notion.so") || host == "notion.site" || host.ends_with(".notion.site")
    })
}

/// The 32 hex characters of a page id, written back as the dashed UUID Notion's API accepts.
/// Read from `…-<32 hex>`, a bare id or an already dashed one.
pub(super) fn notion_id(value: &str) -> Option<String> {
    let segment = value.trim().rsplit('/').next()?.split(['?', '#']).next()?.trim();
    if !segment.is_ascii() || segment.len() < 32 {
        return None;
    }
    let compact: String = segment.chars().filter(|character| *character != '-').collect();
    let hex = |text: &str| text.len() == 32 && text.bytes().all(|byte| byte.is_ascii_hexdigit());
    let tail = if hex(&compact) {
        compact
    } else {
        let tail = &segment[segment.len() - 32..];
        if !hex(tail) {
            return None;
        }
        tail.to_owned()
    }
    .to_ascii_lowercase();
    Some(format!("{}-{}-{}-{}-{}", &tail[0..8], &tail[8..12], &tail[12..16], &tail[16..20], &tail[20..32]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_issues_arrive_as_a_link_or_a_shorthand() {
        let expected = GitHubIssue { owner: "codync".into(), repo: "host".into(), number: 42 };
        assert_eq!(github_issue("https://github.com/codync/host/issues/42").unwrap(), expected);
        assert_eq!(github_issue(" http://www.github.com/codync/host/issues/42/ ").unwrap(), expected);
        assert_eq!(github_issue("https://github.com/codync/host/issues/42#issuecomment-9").unwrap(), expected);
        assert_eq!(github_issue("codync/host#42").unwrap(), expected);
        assert_eq!(expected.url(), "https://github.com/codync/host/issues/42");
    }

    #[test]
    fn github_refuses_other_hosts_repositories_and_pull_requests() {
        for bad in [
            "",
            "codync/host",
            "codync/host#0",
            "codync/host#abc",
            "https://gitlab.com/codync/host/issues/42",
            "https://github.com/codync/host/pull/42",
            "https://github.com/codync/host/issues",
            "https://github.com/codync/host/issues/42/files",
            "https://github.com/codync#42",
            "https://github.com//host/issues/42",
        ] {
            assert!(github_issue(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn linear_tickets_keep_their_team_and_number() {
        let issue = linear_issue("https://linear.app/codync/issue/ENG-123/design-the-settings-page").unwrap();
        assert_eq!(issue.identifier, "ENG-123");
        assert_eq!(issue.url, "https://linear.app/codync/issue/ENG-123");
        assert_eq!(linear_issue("eng-77").unwrap().identifier, "ENG-77");
        assert_eq!(linear_issue("https://linear.app/issue/OPS-9").unwrap().url, "https://linear.app/issue/OPS-9");
        assert_eq!(linear_issue("https://codync.linear.app/codync/issue/UI-4").unwrap().identifier, "UI-4");
    }

    #[test]
    fn linear_refuses_what_is_not_a_ticket() {
        for bad in [
            "",
            "ENG",
            "ENG-",
            "-12",
            "ENG-12x",
            "https://example.com/codync/issue/ENG-123",
            "https://linear.app/codync/issue",
            "https://linear.app/codync/project/abc",
            "http://linear.app/codync/issue/ENG-123",
        ] {
            assert!(linear_issue(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn figma_files_are_keyed_and_nodes_normalized() {
        let file = figma_file("https://www.figma.com/file/abc123XYZdef456ghi789/Design?node-id=12-34").unwrap();
        assert_eq!(file.key, "abc123XYZdef456ghi789");
        assert_eq!(file.url, "https://www.figma.com/file/abc123XYZdef456ghi789");
        assert_eq!(file.node.as_deref(), Some("12:34"));
        assert_eq!(figma_file("https://figma.com/design/abc123XYZdef456ghi789/Name").unwrap().node, None);
        assert_eq!(figma_node("12:34").unwrap(), "12:34");
        assert_eq!(figma_node("7-8").unwrap(), "7:8");
    }

    #[test]
    fn figma_refuses_other_hosts_and_bad_nodes() {
        for bad in [
            "",
            "https://example.com/file/abc123XYZdef456ghi789/Name",
            "https://www.figma.com/team/abc123XYZdef456ghi789",
            "https://www.figma.com/file/short/Name",
            "http://www.figma.com/file/abc123XYZdef456ghi789/Name",
        ] {
            assert!(figma_file(bad).is_none(), "{bad}");
        }
        for bad in ["", "12", "12-", ":34", "a-b", "12:34:56;7:8"] {
            assert!(figma_node(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn notion_pages_are_read_from_a_link_or_an_id() {
        let id = "8f0f9c0e1a2b4c3d8e9f0a1b2c3d4e5f";
        let dashed = "8f0f9c0e-1a2b-4c3d-8e9f-0a1b2c3d4e5f";
        assert_eq!(notion_id(id).unwrap(), dashed);
        assert_eq!(notion_id(dashed).unwrap(), dashed);
        assert_eq!(notion_id(&format!("Design-System-{id}")).unwrap(), dashed);
        let page = notion_page(&format!("https://www.notion.so/Team/Design-System-{id}?pvs=4")).unwrap();
        assert_eq!(page.id, dashed);
        assert_eq!(page.url, format!("https://www.notion.so/Team/Design-System-{id}"));
        assert_eq!(notion_page(id).unwrap().url, format!("https://www.notion.so/{id}"));
    }

    #[test]
    fn notion_refuses_other_hosts_and_short_ids() {
        for bad in ["", "8f0f9c0e", "https://example.com/8f0f9c0e1a2b4c3d8e9f0a1b2c3d4e5f", "https://www.notion.so/"] {
            assert!(notion_page(bad).is_none(), "{bad}");
        }
        assert!(notion_id("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz").is_none());
    }
}
