//! What the running `OpenDesign` studio can actually do (`studioCapabilities`).
//!
//! The desktop app ships a studio build Codync didn't write, and the person may connect their own
//! daemon instead, so every adapter asks this host what that daemon answers before it uses a route.
//! Each capability is `true`, `false`, or the string `"unknown"` when the probe couldn't tell (the
//! studio is off, or it answered something the host can't read). A probe never returns an error:
//! an unknown capability is information, not a failure.
//!
//! Probes run side by side under egress's "user-chosen host" policy to the configured loopback
//! address, five seconds each, and the answer is cached for a minute: a client that shows the
//! capability rows or a bot that reads two files asks the studio once. The project plane takes two
//! rounds at most: the list names the project, then its files name the HTML file the export and
//! version probes use.

use super::source::{self, Source};
use crate::LockExt;
use crate::hub::Hub;
use serde_json::{Value, json};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &["studioCapabilities"];

/// A capability's answer stays fresh this long; a studio restarts and its token changes with it.
const TTL: Duration = Duration::from_secs(60);
/// Each probe is one loopback request.
const TIMEOUT: Duration = Duration::from_secs(5);
/// A capability answer larger than this is not a catalog.
const MAX_BODY: usize = 256 * 1024;

/// OpenDesign 0.27 keeps comments inside a project's conversation: the standalone route is gone.
pub const COMMENTS_UNSUPPORTED: &str =
    "OpenDesign keeps comments in a project's conversation; Codync doesn't read them.";

/// Whether a capability is there, absent, or could not be probed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capability {
    Yes,
    No,
    Unknown,
}

impl Capability {
    /// The answer a capability a probe couldn't reach gets, unless it already said `false`.
    fn unknown(self) -> Self {
        if self == Self::No { Self::No } else { Self::Unknown }
    }
}

impl serde::Serialize for Capability {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Yes => serializer.serialize_bool(true),
            Self::No => serializer.serialize_bool(false),
            Self::Unknown => serializer.serialize_str("unknown"),
        }
    }
}

/// One studio's answers, kept for [`TTL`] and keyed by its address and token.
#[derive(Clone)]
pub struct Snapshot {
    pub configured: bool,
    pub url: Option<String>,
    pub version: Option<String>,
    pub health: Capability,
    pub skills: Capability,
    pub templates: Capability,
    pub design_systems: Capability,
    pub plugins: Capability,
    pub projects: Capability,
    pub files: Capability,
    /// `GET /api/projects/<id>/export/manifest` answers, so the bundled HTML export exists.
    pub export: Capability,
    /// `GET /api/projects/<id>/files/<html>/versions` answers.
    pub versions: Capability,
    /// `GET /api/media/models` carries the media catalog.
    pub media: Capability,
    /// Whether an MCP server answered, how it is reached, and the HTTP path when it is HTTP.
    pub mcp: Capability,
    pub mcp_path: Option<String>,
    pub mcp_transport: Option<&'static str>,
    pub comments: Capability,
    /// Whether the studio's MCP server lists a file writer.
    pub write_files: Capability,
}

impl Snapshot {
    /// Nothing connected: every capability is unknown rather than an error.
    fn unconfigured() -> Self {
        Self {
            configured: false,
            url: None,
            version: None,
            health: Capability::Unknown,
            skills: Capability::Unknown,
            templates: Capability::Unknown,
            design_systems: Capability::Unknown,
            plugins: Capability::Unknown,
            projects: Capability::Unknown,
            files: Capability::Unknown,
            export: Capability::Unknown,
            versions: Capability::Unknown,
            media: Capability::Unknown,
            mcp: Capability::Unknown,
            mcp_path: None,
            mcp_transport: None,
            comments: Capability::No,
            write_files: Capability::Unknown,
        }
    }

    /// One named capability, for an adapter's gate.
    pub fn capability(&self, name: &str) -> Capability {
        match name {
            "health" => self.health,
            "skills" => self.skills,
            "templates" => self.templates,
            "designSystems" => self.design_systems,
            "plugins" => self.plugins,
            "projects" => self.projects,
            "files" => self.files,
            "export" => self.export,
            "versions" => self.versions,
            "media" => self.media,
            "comments" => self.comments,
            "writeFiles" => self.write_files,
            "mcp" => self.mcp,
            _ => Capability::Unknown,
        }
    }

    /// The answer clients read. `mcp` carries its path beside `initialized`, its transport and,
    /// for `comments`, the one sentence that explains why it is unsupported. `version` is the
    /// studio's own `package.json` version when it names one.
    pub fn to_json(&self) -> Value {
        json!({
            "configured": self.configured,
            "url": self.url,
            "checkedAt": crate::store::now_ms(),
            "version": self.version,
            "health": self.health,
            "skills": self.skills,
            "templates": self.templates,
            "designSystems": self.design_systems,
            "plugins": self.plugins,
            "projects": self.projects,
            "files": self.files,
            "export": self.export,
            "versions": self.versions,
            "media": self.media,
            "mcp": {"path": self.mcp_path, "initialized": self.mcp, "transport": self.mcp_transport},
            "comments": self.comments,
            "commentsNote": COMMENTS_UNSUPPORTED,
            "writeFiles": self.write_files,
        })
    }
}

/// The last answer: the studio it belongs to, when it was read, and the answer itself.
static CACHE: Mutex<Option<(String, Instant, Snapshot)>> = Mutex::new(None);

pub async fn call(hub: &Hub, method: &str, b: &Value) -> anyhow::Result<Value> {
    match method {
        "studioCapabilities" => {
            let refresh = b["refresh"].as_bool().unwrap_or(false);
            Ok(snapshot(hub, refresh).await.to_json())
        }
        other => anyhow::bail!("unknown studio capability method {other}"),
    }
}

/// The running studio's capabilities, cached for [`TTL`] unless `refresh` asks again.
pub async fn snapshot(hub: &Hub, refresh: bool) -> Snapshot {
    let source = match source::active(hub) {
        Ok(Some(source)) => source,
        Ok(None) => return Snapshot::unconfigured(),
        Err(error) => {
            tracing::warn!(error = format!("{error:#}"), "reading the OpenDesign source for its capabilities");
            return Snapshot::unconfigured();
        }
    };
    let key = format!("{}\u{0}{}", source.url, source.token);
    if !refresh {
        let cache = CACHE.locked();
        if let Some((cached, at, snapshot)) = &*cache
            && cached == &key
            && at.elapsed() < TTL
        {
            return snapshot.clone();
        }
    }
    let mut snapshot = probe(&source).await;
    // A studio that names no version in `/api/health` still has one in the install Codync runs.
    if snapshot.version.is_none() && hub.opendesign.studio().is_some_and(|(url, _)| url == source.url) {
        snapshot.version = hub.opendesign.state()["version"].as_str().map(str::to_owned);
    }
    *CACHE.locked() = Some((key, Instant::now(), snapshot.clone()));
    snapshot
}

/// One named capability of the active studio, for an adapter that has no use for the rest.
pub async fn of(hub: &Hub, name: &str) -> Capability {
    snapshot(hub, false).await.capability(name)
}

/// Degrades an adapter in one sentence when the studio says it has no such capability. `Unknown`
/// passes: a probe that couldn't run must not block a route that may answer on its own.
pub fn require(capability: Capability, what: &str) -> anyhow::Result<()> {
    if capability == Capability::No {
        anyhow::bail!(
            "This OpenDesign studio doesn't offer {what}; update it in Settings → OpenDesign, or use a file instead."
        );
    }
    Ok(())
}

/// Forgets the cached answer: the source or the managed studio changed.
pub fn forget() {
    *CACHE.locked() = None;
}

/// Every probe. Most run side by side; the project plane takes a second round because export and
/// versions need the first project's id and, for versions, an HTML file it lists.
async fn probe(source: &Source) -> Snapshot {
    let (health, skills, templates, systems, plugins, media, projects_files, mcp) = tokio::join!(
        health(source),
        listed(source, "/api/skills", "skills"),
        templates(source),
        listed_any(source, "/api/design-systems", &["designSystems", "systems"]),
        listed(source, "/api/plugins", "plugins"),
        media(source),
        projects_and_files(source),
        mcp_surface(source),
    );
    let (health, version) = health;
    let (projects, files, project, files_body) = projects_files;
    let (export, versions) = match project.as_deref() {
        Some(project) => {
            tokio::join!(export_manifest(source, project), file_versions(source, project, files_body.as_ref()))
        }
        None => (Capability::Unknown, Capability::Unknown),
    };
    let (mcp, mcp_path, mcp_transport, write_files) = mcp;
    Snapshot {
        configured: true,
        url: Some(source.url.clone()),
        version,
        health,
        skills,
        templates,
        design_systems: systems,
        plugins,
        projects,
        files,
        export,
        versions,
        media,
        mcp,
        mcp_path,
        mcp_transport,
        comments: Capability::No,
        write_files,
    }
}

/// One JSON answer: its capability and, when the body is JSON, the body.
struct Answer {
    state: Capability,
    body: Option<Value>,
}

/// `GET path` on the studio: `true` on 2xx, `false` when the route is refused or missing, unknown
/// when this computer couldn't ask.
async fn get(source: &Source, path: &str) -> Answer {
    let url = format!("{}{path}", source.url);
    let client = match crate::egress::client(crate::egress::Policy::UserChosen, &url).await {
        Ok(client) => client,
        Err(_) => return Answer { state: Capability::Unknown, body: None },
    };
    let response = match client.get(&url).bearer_auth(&source.token).timeout(TIMEOUT).send().await {
        Ok(response) => response,
        Err(_) => return Answer { state: Capability::Unknown, body: None },
    };
    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND || status == reqwest::StatusCode::METHOD_NOT_ALLOWED {
        return Answer { state: Capability::No, body: None };
    }
    // A wrong token isn't "the studio doesn't offer this": the adapter's own call says what happened.
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Answer { state: Capability::Unknown, body: None };
    }
    if status.is_client_error() {
        return Answer { state: Capability::No, body: None };
    }
    if !status.is_success() {
        return Answer { state: Capability::Unknown, body: None };
    }
    let body = match crate::egress::body(response, MAX_BODY).await {
        Ok(bytes) => serde_json::from_slice(&bytes).ok(),
        Err(_) => None,
    };
    Answer { state: Capability::Yes, body }
}

/// `GET path`, accepted only when the answer carries one of the lists the route is about.
async fn listed_any(source: &Source, path: &str, keys: &[&str]) -> Capability {
    let answer = get(source, path).await;
    match answer.state {
        Capability::Yes => match answer.body {
            Some(body) if keys.iter().any(|key| has_list(&body, key)) => Capability::Yes,
            Some(_) => Capability::No,
            None => Capability::Unknown,
        },
        state => state,
    }
}

/// `GET path`, accepted only when the answer carries the list the route is about.
async fn listed(source: &Source, path: &str, key: &str) -> Capability {
    listed_any(source, path, &[key]).await
}

/// Whether `body` is a list, or an object carrying the list `key` names.
pub(crate) fn has_list(body: &Value, key: &str) -> bool {
    body[key].is_array() || body.is_array()
}

/// The health route also names the studio's version, when it does.
async fn health(source: &Source) -> (Capability, Option<String>) {
    let answer = get(source, "/api/health").await;
    let version = answer.body.as_ref().and_then(version_of);
    (answer.state, version)
}

/// The version a health answer names, under any of the keys a build has used.
pub(crate) fn version_of(body: &Value) -> Option<String> {
    ["version", "appVersion"]
        .iter()
        .find_map(|key| body[*key].as_str())
        .map(str::trim)
        .filter(|version| !version.is_empty())
        .map(str::to_owned)
}

/// `design-templates` is the recorded route and carries `designTemplates` in 0.27; older builds
/// use `templates`. `/api/templates` is the older route name.
async fn templates(source: &Source) -> Capability {
    let first = listed_any(source, "/api/design-templates", &["designTemplates", "templates"]).await;
    if first == Capability::No {
        return listed(source, "/api/templates", "templates").await;
    }
    first
}

/// The project list, whether its files answer, the first project's id and the files answer. With no
/// project yet the file route can't be asked, so it stays unknown; a 404 there may be an older
/// build without the listing route rather than no files, so it stays unknown too instead of
/// blocking a read that may still work.
async fn projects_and_files(source: &Source) -> (Capability, Capability, Option<String>, Option<Value>) {
    let answer = get(source, "/api/projects").await;
    if answer.state != Capability::Yes {
        return (answer.state, answer.state.unknown(), None, None);
    }
    let Some(body) = answer.body else { return (Capability::Unknown, Capability::Unknown, None, None) };
    if !has_list(&body, "projects") {
        return (Capability::No, Capability::Unknown, None, None);
    }
    let Some(id) = first_project(&body) else { return (Capability::Yes, Capability::Unknown, None, None) };
    let answer = get(source, &format!("/api/projects/{}/files", source::urlencode(&id))).await;
    let files = match answer.state {
        Capability::Yes => match &answer.body {
            Some(body) if has_list(body, "files") => Capability::Yes,
            Some(_) => Capability::Unknown,
            None => Capability::Unknown,
        },
        state => state.unknown(),
    };
    (Capability::Yes, files, Some(id), answer.body)
}

/// The first project's id in a `/api/projects` answer, whichever shape the build uses.
pub(crate) fn first_project(body: &Value) -> Option<String> {
    let list = body["projects"].as_array().or_else(|| body.as_array())?;
    list.first()?.get("id")?.as_str().filter(|id| !id.is_empty()).map(str::to_owned)
}

/// The first HTML file in a `/api/projects/<id>/files` answer: the entry export and file versions
/// can both be asked about.
pub(crate) fn first_html_file(body: &Value) -> Option<String> {
    let list = body["files"].as_array().or_else(|| body.as_array())?;
    list.iter()
        .find(|file| {
            file["kind"].as_str() == Some("html")
                || file["name"].as_str().is_some_and(|name| {
                    let lower = name.to_ascii_lowercase();
                    lower.ends_with(".html") || lower.ends_with(".htm")
                })
        })
        .and_then(|file| file["name"].as_str().or_else(|| file["path"].as_str()))
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// `GET /api/projects/<id>/export/manifest`: the bundle export exists and names its files.
async fn export_manifest(source: &Source, project: &str) -> Capability {
    let path = format!("/api/projects/{}/export/manifest", source::urlencode(project));
    let answer = get(source, &path).await;
    match answer.state {
        Capability::Yes => match answer.body {
            Some(body) if body["projectId"].as_str().is_some_and(|id| !id.is_empty()) && has_list(&body, "files") => {
                Capability::Yes
            }
            Some(_) => Capability::No,
            None => Capability::Unknown,
        },
        state => state,
    }
}

/// `GET /api/projects/<id>/files/<html>/versions`: history is kept for HTML files only, so with no
/// HTML in the project there is nothing to ask and the answer stays unknown.
async fn file_versions(source: &Source, project: &str, files: Option<&Value>) -> Capability {
    let Some(file) = files.and_then(first_html_file) else { return Capability::Unknown };
    let encoded: Vec<String> = file.split('/').map(source::urlencode).collect();
    let path = format!("/api/projects/{}/files/{}/versions", source::urlencode(project), encoded.join("/"));
    let answer = get(source, &path).await;
    match answer.state {
        Capability::Yes => match answer.body {
            Some(body) if has_list(&body, "versions") && body["file"].is_object() => Capability::Yes,
            Some(_) => Capability::No,
            None => Capability::Unknown,
        },
        state => state,
    }
}

/// `GET /api/media/models`: the image/video/audio catalog the studio generates into projects.
async fn media(source: &Source) -> Capability {
    let answer = get(source, "/api/media/models").await;
    match answer.state {
        Capability::Yes => match answer.body {
            Some(body) if body["image"].is_array() && body["video"].is_array() => Capability::Yes,
            Some(_) => Capability::No,
            None => Capability::Unknown,
        },
        state => state,
    }
}

/// The studio's MCP server: HTTP when a handshake answered, else the stdio install info 0.27
/// serves at `/api/mcp/install-info`. Answers the capability, the HTTP path, the transport and
/// whether the observed tool list names a writer.
async fn mcp_surface(source: &Source) -> (Capability, Option<String>, Option<&'static str>, Capability) {
    let http = crate::mcp::studio::surface(&source.url, &source.token).await;
    if let Ok(Some(surface)) = &http {
        let writes = match &surface.tools {
            Some(tools) => {
                let writer =
                    tools.iter().any(|name| crate::mcp::policy::is_write(crate::mcp::policy::DESIGN_CONNECTOR, name));
                if writer { Capability::Yes } else { Capability::No }
            }
            None => Capability::Unknown,
        };
        return (Capability::Yes, Some(surface.path.clone()), Some("http"), writes);
    }
    if let Err(error) = &http {
        tracing::debug!(error = format!("{error:#}"), "probing the studio's MCP endpoint");
    }
    // A build without HTTP MCP (0.27) still offers the studio over stdio, and the command it
    // names is what the connector runs.
    match crate::mcp::studio::install_info(&source.url, &source.token).await {
        Ok(_) => (Capability::Yes, None, Some("stdio"), Capability::Unknown),
        Err(error) => {
            tracing::debug!(error = format!("{error:#}"), "probing the studio's MCP install info");
            // The daemon answered and speaks no MCP, rather than this computer failing to ask.
            let state = if http.is_ok() { Capability::No } else { Capability::Unknown };
            (state, None, None, state)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_capability_is_a_boolean_or_the_word_unknown() {
        assert_eq!(serde_json::to_value(Capability::Yes).unwrap(), json!(true));
        assert_eq!(serde_json::to_value(Capability::No).unwrap(), json!(false));
        assert_eq!(serde_json::to_value(Capability::Unknown).unwrap(), json!("unknown"));
    }

    #[test]
    fn an_unconfigured_studio_answers_unknown_and_never_an_error() {
        let snapshot = Snapshot::unconfigured();
        let answer = snapshot.to_json();
        assert_eq!(answer["configured"], false);
        for key in [
            "health",
            "skills",
            "templates",
            "designSystems",
            "plugins",
            "projects",
            "files",
            "export",
            "versions",
            "media",
            "writeFiles",
        ] {
            assert_eq!(answer[key], "unknown", "{key}");
        }
        assert_eq!(answer["comments"], false, "0.27 keeps comments in a conversation");
        assert!(answer["commentsNote"].as_str().is_some_and(|note| note.ends_with('.')));
        assert_eq!(answer["mcp"]["initialized"], "unknown");
        assert!(answer["mcp"]["path"].is_null());
        assert!(answer["mcp"]["transport"].is_null());
    }

    #[test]
    fn only_a_false_capability_degrades_an_adapter() {
        assert!(require(Capability::Yes, "a project list").is_ok());
        assert!(require(Capability::Unknown, "a project list").is_ok(), "an unprobed studio isn't refused");
        let message = require(Capability::No, "a project list").unwrap_err().to_string();
        assert!(message.starts_with("This OpenDesign studio doesn't offer a project list;"), "{message}");
        assert_eq!(message.matches('.').count(), 1, "one sentence");
    }

    #[test]
    fn the_cache_answers_for_a_minute() {
        assert_eq!(TTL, Duration::from_secs(60));
        let snapshot = Snapshot::unconfigured();
        let cache = (String::from("studio"), Instant::now(), snapshot);
        assert!(cache.1.elapsed() < TTL);
    }
}
