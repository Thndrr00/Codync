//! Artifacts, Grok Bot's way: a self-contained HTML document a bot publishes for the user to come back to (a report,
//! a tracker, a dashboard). The host keeps each artifact's latest HTML and title; publishing again with its id replaces
//! it, and the apps show the newest. A publish in the bot's own chat also posts an artifact card there, and the user's
//! replies to that card reach the bot as messages about the artifact (`chat::replies`).

use crate::agent::bot::Cmd;
use crate::chat::files;
use crate::hub::Hub;
use crate::store::{BotConfig, EntryKind, Lane, Store, now_ms};
use anyhow::{Context as _, Result, anyhow, bail, ensure};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::oneshot;

pub mod deck;
pub use deck::{ArtifactKind, Slide};

const MAX_TITLE: usize = 200;

/// The one sentence a share answers once someone set the artifact's expiry and it passed.
pub const EXPIRED_SENTENCE: &str =
    "This artifact has expired, so it can no longer be shared; ask its owner to clear the expiry or extend it.";

/// The `chat` server's artifact tools (when to use them: `outbox::INSTRUCTIONS`).
pub const TOOLS: [&str; 2] = ["publish_artifact", "list_artifacts"];

/// What an artifact follows, as it was when this version was published: its bot's design system and
/// `OpenDesign` project, and the template it was started from. Additive: an artifact saved before it
/// existed, or published by a bot with none of them, has no provenance.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Provenance {
    /// The design system's name, as the user picked it (`Terminal`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design_system: Option<String>,
    /// The `OpenDesign` project id (`acme`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design_project: Option<String>,
    /// The render template's name (`Landing page`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// When this version was published (epoch ms).
    pub at: i64,
}

impl Provenance {
    /// The one line under an artifact's title: "Follows Terminal · `OpenDesign` acme"; None when it follows none.
    pub fn line(&self) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(system) = self.design_system.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            parts.push(system.to_owned());
        }
        if let Some(project) = self.design_project.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            parts.push(format!("OpenDesign {project}"));
        }
        if let Some(template) = self.template.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            parts.push(template.to_owned());
        }
        if parts.is_empty() {
            return None;
        }
        let text = parts.join(" · ");
        Some(if self.design_system.as_deref().is_some_and(|s| !s.trim().is_empty()) {
            format!("Follows {text}")
        } else {
            text
        })
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Artifact {
    pub id: String,
    pub bot_id: String,
    pub title: String,
    pub size: u64,
    pub sha256: String,
    pub created_at: i64,
    pub updated_at: i64,
    /// Its newest card in the bot's chat: what a message about the artifact replies to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<String>,
    /// The bot turn that published the version shown: what the turn's trace and the Library can point
    /// to. `None` for an artifact saved before turns were recorded and for a publish outside a turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<i64>,
    /// The sync rev of its last change, so a client's catch-up brings changes it missed.
    #[serde(default)]
    pub rev: i64,
    /// The user pinned it to the top of the Library.
    #[serde(default)]
    pub pinned: bool,
    /// A page, or a deck its viewer pages through. Older artifacts are pages.
    #[serde(default)]
    pub kind: ArtifactKind,
    /// A deck's slides, in order; empty for a page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slides: Vec<Slide>,
    /// A deck's review, slide by slide (`setSlideApproval`): the slides the user approved, by position in
    /// `slides` (0-based). A deck with any slide not approved is in review.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slide_approval: Vec<SlideApproval>,
    /// Where this computer keeps its HTML: the file a client names when it sends the artifact's bot a message to
    /// implement the design. Filled in as the details leave the host, not saved with them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Where it is in the user's review, and whether they approved the version they see.
    #[serde(default)]
    pub approval: Approval,
    /// What it follows (a design system, an `OpenDesign` project, a template), when it follows any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<Provenance>,
    /// This computer's signature over the version it shows (`signArtifact`), when the user signed it.
    /// A new version clears it: the bytes it covered are gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<crate::signing::Signature>,
    /// A label every viewer keeps in a corner and every PDF or PNG export carries (`watermarkArtifact`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watermark: Option<String>,
    /// When the artifact stops being shareable, in epoch milliseconds (`setArtifactExpiry`); `None`
    /// keeps it shareable. A reviewer link refuses it once this moment passes, and a new public link
    /// is refused; a public link made earlier keeps its own expiry until it is revoked or the artifact
    /// is deleted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<i64>,
    /// Not announced until the actor decides whether this turn is a private check-in.
    #[serde(default, skip_serializing_if = "announced")]
    publication: Publication,
}

/// The user's review of an artifact: a new one comes as a draft, the user may ask for a review, and approving it is
/// what lets a shared link (or a handoff) rely on this version. Publishing a new version of an approved artifact sends
/// it back to draft. Artifacts saved before approvals existed are approved.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Approval {
    Draft,
    InReview,
    ChangesRequested,
    #[default]
    Approved,
}

impl Approval {
    /// Parses the API's `approval`: `draft`, `in_review` or `approved`.
    fn parse(value: Option<&str>) -> Result<Self> {
        let value = value.ok_or_else(|| anyhow!("`approval` is required"))?;
        serde_json::from_value(Value::String(value.to_owned()))
            .map_err(|_| anyhow!("approval must be draft, in_review, changes_requested or approved"))
    }

    /// What the apps call it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::InReview => "In review",
            Self::ChangesRequested => "Changes requested",
            Self::Approved => "Approved",
        }
    }
}

/// One slide's place in its deck's review (`setSlideApproval`), by position in `slides` (0-based).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SlideApproval {
    pub index: u32,
    pub status: Approval,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Publication {
    #[default]
    Public,
    Pending,
    Internal,
}

impl Publication {
    fn is_public(self) -> bool {
        self == Self::Public
    }
}

/// Serde's predicate: public metadata omits the flag on the wire, so clients keep their legacy shape.
#[allow(clippy::trivially_copy_pass_by_ref)] // serde calls it with a reference.
fn announced(publication: &Publication) -> bool {
    publication.is_public()
}

impl Artifact {
    pub(crate) fn is_public(&self) -> bool {
        self.publication.is_public()
    }

    /// Exports and public links require the user to approve the current revision.
    pub(crate) fn ensure_approved(&self) -> Result<()> {
        ensure!(
            self.approval == Approval::Approved,
            "Approve this artifact revision before exporting or publishing a link."
        );
        Ok(())
    }

    /// Whether the moment it stops being shareable has passed.
    pub fn is_expired(&self) -> bool {
        self.expires_at.is_some_and(|at| now_ms() >= at)
    }

    /// A new version of an approved artifact needs the user's approval again; a revision that answers requested
    /// changes goes straight back to review, which closes the review room's loop.
    pub(crate) fn republished(&mut self) {
        // A signature covers the version it was made for; these bytes are gone.
        self.signature = None;
        self.approval = match self.approval {
            Approval::Approved => Approval::Draft,
            Approval::ChangesRequested => Approval::InReview,
            other => other,
        };
    }

    /// A new version's slides are reviewed anew, so its per-slide approvals go with the old ones.
    fn slides_replaced(&mut self) {
        self.slide_approval.clear();
    }

    /// Whether the slide at `index` (0-based, as `slides` is) was approved.
    fn slide_approved(&self, index: usize) -> bool {
        self.slide_approval
            .iter()
            .any(|slide| usize::try_from(slide.index) == Ok(index) && slide.status == Approval::Approved)
    }

    /// What a deck's slides add up to: approved only when every slide is, otherwise in review.
    fn slide_verdict(&self) -> Approval {
        let every = !self.slides.is_empty() && (0..self.slides.len()).all(|at| self.slide_approved(at));
        if self.slide_approval.iter().any(|slide| slide.status == Approval::ChangesRequested) {
            Approval::ChangesRequested
        } else if every {
            Approval::Approved
        } else {
            Approval::InReview
        }
    }

    /// An artifact card entry's data, as published: what the tests post as its card.
    #[cfg(test)]
    fn card_entry(&self) -> Value {
        card(&self.id, &self.title, self.updated_at, self.kind, &self.slides, self.approval)
    }
}

/// An artifact card's data. A replacement's card is built from its own title and time, before that version is public.
fn card(id: &str, title: &str, updated_at: i64, kind: ArtifactKind, slides: &[Slide], approval: Approval) -> Value {
    let mut artifact = json!({"id": id, "title": title, "updatedAt": updated_at, "approval": approval});
    // A deck's card shows its first slide and how many it has; a page's shape stays what older apps know.
    if kind == ArtifactKind::Deck {
        artifact["kind"] = json!("deck");
        artifact["slides"] = serde_json::to_value(slides).unwrap_or_default();
    }
    json!({
        "text": card_text(title),
        "final": true,
        "artifact": artifact,
    })
}

/// An artifact card's text: what older apps show, and what a reply to the card quotes.
pub fn card_text(title: &str) -> String {
    format!("Artifact: {title}")
}

pub fn tools() -> [Value; 2] {
    [
        json!({
            "name": "publish_artifact",
            "description": "Publish an Artifact: one self-contained HTML file (up to this computer's design quota, 5 MiB by default) the user opens from a card in your chat and from its Library. Without artifact, it creates a new artifact (title required). With artifact (an id from an earlier publish or list_artifacts), it replaces that artifact's HTML, and its title when given. A deck is the same HTML with one element per slide (id=\"slide-<n>\" or data-slide=\"<n>\", numbered from 1) and a slides manifest the apps page through. Paths are absolute or relative to your working directory.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "The HTML file."},
                    "title": {"type": "string", "description": "The artifact's title, as the user should see it."},
                    "artifact": {"type": "string", "description": "The id of the artifact to update."},
                    "template": {"type": "string", "description": "The render template id you started from (from designTemplates), so the artifact records what it follows."},
                    "kind": {"type": "string", "enum": ["page", "deck"], "description": "\"page\" (the default) or \"deck\"."},
                    "slides": {
                        "type": "array",
                        "description": "A deck's slides, in order (up to 200): the first is what its card shows.",
                        "items": {
                            "type": "object",
                            "properties": {
                                "title": {"type": "string", "description": "The slide's title, up to 200 bytes."},
                                "notes": {"type": "string", "description": "Speaker notes for the slide."},
                            },
                            "required": ["title"],
                        },
                    },
                },
                "required": ["path"],
            },
            "annotations": {"readOnlyHint": false, "idempotentHint": false},
        }),
        json!({
            "name": "list_artifacts",
            "description": "Your artifacts, newest first: id, title, when each was last published, and the path of its current HTML (to make changes, edit a copy and publish that; never edit this file in place).",
            "inputSchema": {"type": "object", "properties": {}},
            "annotations": {"readOnlyHint": true},
        }),
    ]
}

const KEY_PREFIX: &str = "artifact.";

fn key(bot: &str, id: &str) -> String {
    format!("{KEY_PREFIX}{bot}.{id}")
}

/// The artifacts whose details are saved under keys starting with `prefix`. Only the artifacts themselves: a staged
/// replacement lives under `<id>.staged`, which isn't one.
fn saved<'a>(store: &'a Store, prefix: &str) -> impl Iterator<Item = Artifact> + 'a {
    store
        .kv_prefix(prefix)
        .into_iter()
        .filter(|key| key.rsplit('.').next().is_some_and(|id| uuid::Uuid::parse_str(id).is_ok()))
        .filter_map(|k| serde_json::from_str(&store.kv_get(&k)?).ok())
        .map(located)
}

/// Where a bot's artifacts live: `<id>.html` each.
pub fn root(bot: &str) -> PathBuf {
    crate::service::data_dir().join("bots").join(bot).join("artifacts")
}

/// The file holding an artifact's current HTML. Ids are UUIDs, so they never leave the folder.
pub fn html_path(bot: &str, id: &str) -> Result<PathBuf> {
    let id = uuid::Uuid::parse_str(id).context("invalid artifact id")?;
    Ok(root(bot).join(format!("{id}.html")))
}

/// The artifact as an app reads it: its saved details plus where this computer keeps its HTML (`path`), the file a
/// bot reads when the user asks to implement the design.
fn located(mut artifact: Artifact) -> Artifact {
    artifact.path = html_path(&artifact.bot_id, &artifact.id).ok().map(|path| path.display().to_string());
    artifact
}

pub fn get(store: &Store, bot: &str, id: &str) -> Option<Artifact> {
    serde_json::from_str(&store.kv_get(&key(bot, id))?).ok().map(located)
}

/// A scheduled turn's replacement of a public artifact: its HTML waits beside the current one until the turn proves
/// useful, so a silent or failed check-in never replaces or hides what the user already has.
#[derive(Clone, Debug, Deserialize, Serialize)]
struct StagedUpdate {
    title: String,
    size: u64,
    sha256: String,
    updated_at: i64,
    #[serde(default)]
    kind: ArtifactKind,
    #[serde(default)]
    slides: Vec<Slide>,
    #[serde(default)]
    provenance: Option<Provenance>,
    /// The turn that published the staged version; it becomes the artifact's turn when it lands.
    #[serde(default)]
    turn: Option<i64>,
}

fn staged_key(bot: &str, id: &str) -> String {
    format!("{}.staged", key(bot, id))
}

/// Where a staged replacement's HTML waits: `<id>.staged.html`, next to the published `<id>.html`.
fn staged_path(bot: &str, id: &str) -> Result<PathBuf> {
    Ok(html_path(bot, id)?.with_extension("staged.html"))
}

fn staged(store: &Store, bot: &str, id: &str) -> Option<StagedUpdate> {
    serde_json::from_str(&store.kv_get(&staged_key(bot, id))?).ok()
}

fn save_staged(store: &Store, bot: &str, id: &str, update: &StagedUpdate) -> Result<()> {
    store.kv_set(&staged_key(bot, id), &serde_json::to_string(update)?)
}

/// Applies a staged replacement: the public metadata and HTML become the check-in's version, whole or not at all.
fn commit_staged(store: &Store, bot: &str, artifact: &mut Artifact) -> Result<bool> {
    let Some(update) = staged(store, bot, &artifact.id) else { return Ok(false) };
    let (from, to) = (staged_path(bot, &artifact.id)?, html_path(bot, &artifact.id)?);
    ensure!(from.exists(), "the staged artifact update is missing");
    // The version about to be replaced joins the artifact's history before its file goes.
    crate::chat::artifact_versions::remember(store, bot, artifact)?;
    std::fs::rename(&from, &to).context("applying the staged artifact update")?;
    artifact.title = update.title;
    artifact.size = update.size;
    artifact.sha256 = update.sha256;
    artifact.updated_at = update.updated_at;
    artifact.kind = update.kind;
    artifact.slides = update.slides;
    artifact.slides_replaced();
    artifact.provenance = update.provenance;
    artifact.turn = update.turn;
    artifact.republished();
    store.kv_delete(&staged_key(bot, &artifact.id))?;
    Ok(true)
}

/// A bot's artifacts, the most recently published first.
pub fn list(store: &Store, bot: &str) -> Vec<Artifact> {
    let mut artifacts: Vec<Artifact> = saved(store, &format!("{KEY_PREFIX}{bot}.")).collect();
    artifacts.sort_by_key(|artifact| std::cmp::Reverse(artifact.updated_at));
    artifacts
}

/// Saves an artifact's details under a new rev and tells the apps (`artifact` event; they upsert it by id).
pub(crate) fn put(hub: &Hub, artifact: &mut Artifact) -> Result<()> {
    if !artifact.is_public() {
        // Private metadata is durable control state, not a sync mutation. Promotion stamps its public rev.
        artifact.rev = 0;
        return save(&hub.store, artifact);
    }
    hub.emit_change(|| {
        hub.store.kv_set_stamped(&key(&artifact.bot_id, &artifact.id), |rev| {
            artifact.rev = rev;
            Ok(serde_json::to_string(artifact)?)
        })?;
        Ok(event(artifact))
    })
}

/// Saves details without a new rev or an event: nothing the apps show has changed yet.
fn save(store: &Store, artifact: &Artifact) -> Result<()> {
    store.kv_set(&key(&artifact.bot_id, &artifact.id), &serde_json::to_string(artifact)?)
}

fn event(artifact: &Artifact) -> Value {
    json!({"type": "artifact", "rev": artifact.rev, "artifact": artifact})
}

/// The `artifact` events a client's catch-up holds: every artifact changed after `since`.
// ponytail: scans every artifact's details; an index by rev if a computer ever keeps thousands.
pub fn since(store: &Store, since: i64) -> Vec<Value> {
    saved(store, KEY_PREFIX)
        .filter(|artifact| artifact.is_public() && artifact.rev > since)
        .map(|artifact| event(&artifact))
        .collect()
}

/// The actor classifies the saved artifact before the card's first event, including ordinary public turns.
pub(crate) fn prepare_card(hub: &Hub, bot: &str, data: &Value, internal: bool) -> Result<()> {
    let Some(id) = data["artifact"]["id"].as_str() else { return Ok(()) };
    let mut artifact = get(&hub.store, bot, id).context("the artifact metadata is missing")?;
    if internal {
        // A check-in's replacement waits aside until the turn has something useful: the user's version stays public.
        if artifact.is_public() {
            return Ok(());
        }
        artifact.publication = Publication::Internal;
    } else {
        commit_staged(&hub.store, bot, &mut artifact)?;
        artifact.publication = Publication::Public;
    }
    put(hub, &mut artifact)
}

/// A successful scheduled turn announces metadata before its useful artifact card becomes visible.
pub(crate) fn promote_card(hub: &Hub, bot: &str, id: &str, entry: &str) -> Result<()> {
    let mut artifact = get(&hub.store, bot, id).context("the artifact metadata is missing")?;
    if artifact.entry_id.as_deref() != Some(entry) {
        return Ok(());
    }
    if artifact.is_public() && staged(&hub.store, bot, id).is_none() {
        return Ok(());
    }
    commit_staged(&hub.store, bot, &mut artifact)?;
    artifact.publication = Publication::Public;
    put(hub, &mut artifact)
}

pub fn title(value: &str) -> Result<String> {
    let value = value.trim();
    ensure!(!value.is_empty() && value.len() <= MAX_TITLE, "title must be 1–{MAX_TITLE} bytes");
    ensure!(!value.chars().any(char::is_control), "title can't hold control characters");
    Ok(value.to_owned())
}

/// The longest watermark: a corner label, not a paragraph.
const MAX_WATERMARK: usize = 120;

/// A watermark from `watermarkArtifact`: trimmed, one line, or `None` to clear it.
fn watermark(value: Option<&str>) -> Result<Option<String>> {
    let Some(value) = value.map(str::trim).filter(|text| !text.is_empty()) else { return Ok(None) };
    ensure!(value.len() <= MAX_WATERMARK, "the watermark must be at most {MAX_WATERMARK} bytes");
    ensure!(!value.chars().any(char::is_control), "the watermark can't hold control characters");
    Ok(Some(value.to_owned()))
}

/// What this publish follows: the effective design system (its own, its group's or its workspace's,
/// by the name the user picked) and `OpenDesign` project, and the template it named. `None` when it
/// follows none of them.
fn provenance(store: &Store, cfg: &BotConfig, template: Option<&str>) -> Option<Provenance> {
    let design_system =
        crate::design::effective_system(store, cfg).map(|id| crate::design::name_of(store, &id).unwrap_or(id));
    let design_project = cfg.design_project.as_deref().map(str::trim).filter(|id| !id.is_empty()).map(str::to_owned);
    // An id this host doesn't have is simply not recorded; the template still shaped the work.
    let template = template
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .and_then(|id| crate::design::TEMPLATES.iter().find(|template| template.id == id))
        .map(|template| template.name.to_owned());
    let follows = design_system.is_some() || design_project.is_some() || template.is_some();
    follows.then(|| Provenance { design_system, design_project, template, at: now_ms() })
}

/// Blocking: copies the bot's HTML file over the artifact's own, whole or not at all. Returns its size, SHA-256
/// and what the design lint found. `max` is the computer's artifact size quota (`design_quotas`).
fn write(dest: &Path, source: &Path, max: u64) -> Result<Written> {
    let max_mb = max / (1024 * 1024);
    let input = files::open_regular(source)?;
    ensure!(input.metadata()?.len() <= max, "an artifact can be at most {max_mb} MiB (the design quota for artifacts)");
    let mut html = Vec::new();
    input.take(max + 1).read_to_end(&mut html)?;
    ensure!(
        u64::try_from(html.len())? <= max,
        "an artifact can be at most {max_mb} MiB (the design quota for artifacts)"
    );
    ensure!(!html.is_empty(), "the artifact is empty");
    let issues = crate::design::lint::check(&String::from_utf8_lossy(&html));
    std::fs::create_dir_all(dest.parent().context("artifact folder")?).context("creating the artifacts folder")?;
    let partial = dest.with_extension("partial");
    std::fs::write(&partial, &html)?;
    std::fs::rename(&partial, dest)?;
    Ok(Written { size: u64::try_from(html.len())?, sha256: files::digest_hex(&Sha256::digest(&html)), issues })
}

#[derive(Debug)]
struct Written {
    size: u64,
    sha256: String,
    issues: Vec<crate::design::lint::Issue>,
}

/// The `chat` server's artifact tools.
pub async fn call(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        "publish_artifact" => publish(hub, bot, args).await,
        "list_artifacts" => {
            let artifacts: Vec<Value> = list(&hub.store, bot)
                .iter()
                .map(|artifact| {
                    let path = html_path(bot, &artifact.id).map(|path| path.display().to_string()).unwrap_or_default();
                    json!({"id": artifact.id, "title": artifact.title, "updatedAt": artifact.updated_at, "kind": artifact.kind, "path": path})
                })
                .collect();
            Ok(json!({"artifacts": artifacts}))
        }
        _ => bail!("unknown artifact tool: {name}"),
    }
}

async fn publish(hub: &Arc<Hub>, bot: &str, args: &Value) -> Result<Value> {
    let row = hub.store.bot(bot)?.filter(|r| !r.deleted).ok_or_else(|| anyhow!("unknown bot"))?;
    // The turn this publish belongs to, so the Library and the turn's trace agree on where it came from.
    let turn = hub.store.max_turn(bot);
    let turn = (turn > 0).then_some(turn);
    // A bot with `view` in its design project reads it but never publishes into it.
    crate::design_roles::check(
        &hub.store,
        bot,
        row.config.design_project.as_deref(),
        crate::design_roles::Action::Publish,
    )?;
    // Old versions go before a new one is written, so a full history never outlives the setting.
    if let Err(error) = crate::chat::artifact_versions::prune(
        &hub.store,
        bot,
        crate::chat::artifact_versions::retention_days(&hub.store),
        now_ms(),
    ) {
        tracing::info!(error = format!("{error:#}"), "pruning old artifact versions");
    }
    let source = args["path"].as_str().filter(|s| !s.is_empty()).ok_or_else(|| anyhow!("path is required"))?;
    let existing = match args["artifact"].as_str().filter(|s| !s.is_empty()) {
        Some(id) => {
            Some(get(&hub.store, bot, id).ok_or_else(|| anyhow!("no artifact {id}: list_artifacts shows yours"))?)
        }
        None => None,
    };
    if let Some(artifact) = &existing {
        crate::design_roles::check_artifact(&hub.store, bot, artifact, crate::design_roles::Action::Publish)?;
    }
    let title = match (args["title"].as_str(), &existing) {
        (Some(value), _) => title(value)?,
        (None, Some(artifact)) => artifact.title.clone(),
        (None, None) => bail!("title is required for a new artifact"),
    };
    let id = existing.as_ref().map_or_else(|| uuid::Uuid::new_v4().to_string(), |artifact| artifact.id.clone());
    // What it is and, for a deck, what its viewer pages through: a publish that leaves them out keeps them.
    let manifest = args.get("slides").is_some_and(|slides| slides.as_array().is_some_and(|slides| !slides.is_empty()));
    let kind = deck::kind(args.get("kind"), existing.as_ref().map(|artifact| artifact.kind), manifest)?;
    let slides = deck::slides(args.get("slides"), kind, existing.as_ref().map(|artifact| artifact.slides.as_slice()))?;
    // Replacing what the user already has waits aside: a silent or failed check-in must leave that version intact.
    let public = existing.as_ref().is_some_and(Artifact::is_public);
    // A direct replacement keeps the version it replaces. A staged one is remembered when it lands (`commit_staged`),
    // so a check-in that never promotes anything leaves no empty version behind.
    if let Some(artifact) = existing.as_ref().filter(|_| !public)
        && let Err(e) = crate::chat::artifact_versions::remember(&hub.store, bot, artifact)
    {
        tracing::info!(
            artifact = %artifact.id,
            error = format!("{e:#}"),
            "couldn't keep the artifact's previous version"
        );
    }
    let dest = if public { staged_path(bot, &id)? } else { html_path(bot, &id)? };
    let (dest, source) = (dest, Path::new(&row.config.cwd).join(source));
    let max = crate::design_quotas::artifact_bytes(&hub.store);
    let follows = provenance(&hub.store, &row.config, args["template"].as_str());
    let written = tokio::task::spawn_blocking(move || write(&dest, &source, max)).await??;
    let (size, sha256) = (written.size, written.sha256);
    let issues = written.issues;
    let now = now_ms();
    let artifact = match existing {
        Some(artifact) if public => {
            save_staged(
                &hub.store,
                bot,
                &id,
                &StagedUpdate {
                    title: title.clone(),
                    size,
                    sha256,
                    updated_at: now,
                    kind,
                    slides: slides.clone(),
                    provenance: follows.clone(),
                    turn,
                },
            )?;
            artifact
        }
        Some(mut artifact) => {
            // Not public yet (another card this turn): the same artifact keeps waiting for its turn's decision.
            artifact.title = title.clone();
            artifact.size = size;
            artifact.sha256 = sha256;
            artifact.updated_at = now;
            artifact.kind = kind;
            artifact.slides = slides.clone();
            artifact.slides_replaced();
            artifact.provenance = follows.clone();
            artifact.turn = turn;
            artifact.republished();
            put(hub, &mut artifact)?;
            artifact
        }
        None => {
            let mut artifact = Artifact {
                id: id.clone(),
                bot_id: bot.to_owned(),
                title: title.clone(),
                size,
                sha256,
                created_at: now,
                updated_at: now,
                entry_id: None,
                turn,
                rev: 0,
                pinned: false,
                kind,
                slides: slides.clone(),
                slide_approval: Vec::new(),
                path: None,
                approval: Approval::Draft,
                provenance: follows.clone(),
                signature: None,
                watermark: None,
                expires_at: None,
                publication: Publication::Pending,
            };
            // Saved before its card goes out, so an app opening the card finds it.
            put(hub, &mut artifact)?;
            artifact
        }
    };
    // A new artifact's details are built here, not read back: it gets the same `path` every read carries.
    let mut artifact = located(artifact);
    let mut answer = json!({
        "published": true,
        "artifact": {"id": artifact.id, "title": title, "kind": kind},
        "lint": {"ok": issues.is_empty(), "issues": issues},
    });
    let (reply, posted) = oneshot::channel();
    hub.send_cmd(
        bot,
        Cmd::PostArtifact { data: card(&artifact.id, &title, now, kind, &slides, artifact.approval), reply },
    )?;
    let posted = tokio::time::timeout(Duration::from_secs(10), posted)
        .await
        .map_err(|_| anyhow!("the artifact was saved, but its card wasn't posted in time"))?
        .map_err(|_| anyhow!("the artifact was saved, but the bot shut down before posting its card"))?;
    match posted {
        Ok(entry) => {
            // The actor decided visibility before emitting its card. Do not overwrite that decision with Pending.
            artifact = get(&hub.store, bot, &artifact.id).context("the artifact metadata is missing")?;
            artifact.entry_id = Some(entry);
            // A staged replacement is announced only when the turn promotes it.
            if staged(&hub.store, bot, &artifact.id).is_some() {
                save(&hub.store, &artifact)?;
            } else {
                put(hub, &mut artifact)?;
            }
            // The actor may have made this version public (and sent it back to draft); its card says so.
            refresh_card(hub, &artifact);
        }
        // A routine, a room or a bot request: the artifact is in the chat's Library, and its reply says so.
        Err(error) => {
            artifact = get(&hub.store, bot, &artifact.id).context("the artifact metadata is missing")?;
            if artifact.is_public() {
                // No check-in to wait for: the replacement lands in the Library, as before.
                if commit_staged(&hub.store, bot, &mut artifact)? {
                    put(hub, &mut artifact)?;
                }
            } else if artifact.publication == Publication::Pending {
                // Rooms, routines and bot requests publish in Library without a card, as before.
                artifact.publication = Publication::Public;
                put(hub, &mut artifact)?;
            }
            answer["card"] = format!("not posted ({error:#}); mention the artifact in your reply").into();
        }
    }
    if artifact.is_public() {
        let actor = hub.bot_name(bot);
        if let Err(error) = crate::design::activity::record_artifact(
            &hub.store,
            crate::design::activity::Kind::Publish,
            &actor,
            bot,
            &artifact.id,
            &artifact.title,
        ) {
            tracing::warn!(
                artifact = artifact.id.as_str(),
                error = format!("{error:#}"),
                "couldn't record the publish"
            );
        }
        crate::design::webhooks::notify(&hub.store, crate::design::webhooks::Event::Publish, bot, &artifact.id);
    }
    // A watched token file follows the design system: rewrite it after the publish that used it,
    // and say so in one line (`watchDesignTokens`).
    if let Some(notice) = crate::design::library::tokens_watch::after_publish(hub, bot).await {
        answer["tokenNotice"] = notice.clone().into();
        if let Err(error) = crate::chat::outbox::call(hub, bot, "send_message", &json!({"text": notice})).await {
            tracing::info!(error = format!("{error:#}"), "posting the design token notice");
        }
    }
    Ok(answer)
}

/// The apps' artifact methods: `readArtifact {botId, artifactId, offset}`, `readArtifactVersion {botId, artifactId,
/// at}`, `renameArtifact {botId, artifactId, title}`, `setArtifactApproval {botId, artifactId, approval}`,
/// `setSlideApproval {botId, artifactId, index, approval}`, `artifactVersions {botId, artifactId}`, `restoreArtifact
/// {botId, artifactId, at}`, `pinArtifact {botId, artifactId, pinned}`, `setArtifactExpiry {botId,
/// artifactId, at}` (epoch milliseconds, or null to keep it shareable), `exportArtifact {botId, artifactId}` (its
/// whole HTML, counted against the day's export quota), `exportArtifactFile {botId, artifactId, format}` (a PDF or
/// PNG the hidden renderer prints from it, counted the same), `artifactQr {botId, artifactId}` (an SVG QR for its
/// `codync://artifact/<id>` link), `watermarkArtifact {botId, artifactId, text}` (a corner label the viewers and
/// exports carry, cleared with an empty text), `publishArtifactLink {botId, artifactId, days?}` (an HTTPS public
/// snapshot, "Anyone with the link"), `artifactLinks {botId, artifactId}` (its public links, without tokens),
/// `revokeArtifactLink {botId, artifactId, linkId}` and `deleteArtifact {botId, artifactId}`. The list is the
/// chat's Library (`chat::library`); `searchArtifacts` finds in it, and `resolveArtifact` turns an id from a link
/// inside one into its owner.
pub async fn api(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    let bot = b["botId"].as_str().ok_or_else(|| anyhow!("`botId` is required"))?;
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let id = b["artifactId"].as_str().ok_or_else(|| anyhow!("`artifactId` is required"))?;
    let mut artifact = get(&hub.store, bot, id).ok_or_else(|| anyhow!("unknown artifact"))?;
    // A link can still be listed or revoked after its artifact stops being public, so only the methods
    // that show or change the artifact itself need a published one.
    if !matches!(method, "artifactLinks" | "revokeArtifactLink") {
        ensure!(artifact.is_public(), "artifact is not yet published");
    }
    match method {
        "artifactLinks" => Ok(crate::chat::artifact_links::list(&hub.store, bot, id)),
        "publishArtifactLink" => crate::chat::artifact_links::publish(hub, bot, &artifact, b).await,
        "revokeArtifactLink" => crate::chat::artifact_links::revoke(hub, bot, id, b).await,
        "readArtifact" => {
            let offset = b["offset"].as_u64().ok_or_else(|| anyhow!("offset must be a nonnegative integer"))?;
            let path = html_path(bot, id)?;
            let size = artifact.size;
            let data = tokio::task::spawn_blocking(move || read(&path, size, offset)).await??;
            Ok(
                json!({"data": base64::engine::general_purpose::STANDARD.encode(data), "size": size, "artifact": artifact}),
            )
        }
        "renameArtifact" => {
            artifact.title = title(b["title"].as_str().unwrap_or_default())?;
            put(hub, &mut artifact)?;
            refresh_card(hub, &artifact);
            Ok(json!({"artifact": artifact}))
        }
        // A note ("looks good", "check the pricing") reaches the bot with the verdict: its chat line, the project's
        // activity and the `artifactApproval` event all carry it. `note` is at most 2,000 characters.
        "setArtifactApproval" => {
            let approval = Approval::parse(b["approval"].as_str())?;
            let note = b["note"].as_str().map(str::trim).filter(|note| !note.is_empty());
            if let Some(note) = note {
                ensure!(
                    note.chars().count() <= MAX_APPROVAL_NOTE,
                    "the note must be at most {MAX_APPROVAL_NOTE} characters"
                );
            }
            artifact = set_approval_with_note(hub, bot, id, approval, "You", note)?;
            Ok(json!({"artifact": artifact}))
        }
        // One slide of a deck, by its position in `slides` (0-based): the deck is approved once every slide is.
        "setSlideApproval" => {
            ensure!(artifact.kind == ArtifactKind::Deck, "only a deck has slides to approve");
            let index = b["index"].as_u64().ok_or_else(|| anyhow!("`index` must be a nonnegative integer"))?;
            let index = u32::try_from(index).context("`index` is too large")?;
            ensure!(
                usize::try_from(index).is_ok_and(|at| at < artifact.slides.len()),
                "this deck has no slide {}",
                index + 1
            );
            let status = Approval::parse(b["approval"].as_str())?;
            let before = artifact.approval;
            artifact.slide_approval.retain(|slide| slide.index != index);
            artifact.slide_approval.push(SlideApproval { index, status });
            artifact.slide_approval.sort_by_key(|slide| slide.index);
            artifact.approval = artifact.slide_verdict();
            put(hub, &mut artifact)?;
            refresh_card(hub, &artifact);
            if artifact.approval != before {
                approval_changed(hub, &artifact, "You", None);
            }
            Ok(json!({"artifact": artifact}))
        }
        "artifactVersions" => Ok(json!({"versions": crate::chat::artifact_versions::list(&hub.store, bot, id)})),
        // A QR for the artifact's `codync://artifact/<id>` link, as SVG (N87).
        "artifactQr" => {
            let payload = crate::chat::artifact_qr::link(&artifact.id);
            let qr = crate::chat::artifact_qr::encode(&payload)?;
            Ok(json!({"svg": qr.svg(), "payload": payload, "version": qr.version, "size": qr.size}))
        }
        // A corner label every viewer keeps and every PDF or PNG export carries (N88).
        "watermarkArtifact" => {
            let text = b["text"].as_str().context("`text` is required")?;
            artifact.watermark = watermark(Some(text))?;
            put(hub, &mut artifact)?;
            Ok(json!({"artifact": artifact}))
        }
        "readArtifactVersion" => {
            let at = b["at"].as_i64().ok_or_else(|| anyhow!("`at` must be an integer"))?;
            let data = crate::chat::artifact_versions::read(&hub.store, bot, id, at)?;
            Ok(json!({"data": base64::engine::general_purpose::STANDARD.encode(&data), "size": data.len(), "at": at}))
        }
        "restoreArtifact" => {
            let at = b["at"].as_i64().ok_or_else(|| anyhow!("`at` must be an integer"))?;
            let artifact = crate::chat::artifact_versions::restore(hub, bot, id, at)?;
            Ok(json!({"artifact": artifact}))
        }
        "pinArtifact" => {
            artifact.pinned = b["pinned"].as_bool().ok_or_else(|| anyhow!("`pinned` must be true or false"))?;
            put(hub, &mut artifact)?;
            Ok(json!({"artifact": artifact}))
        }
        // `at`: epoch milliseconds, or null to keep it shareable for as long as it exists.
        "setArtifactExpiry" => {
            artifact.expires_at = match b.get("at") {
                None | Some(Value::Null) => None,
                Some(value) => Some(value.as_i64().context("`at` must be epoch milliseconds or null")?),
            };
            put(hub, &mut artifact)?;
            Ok(json!({"artifact": artifact}))
        }
        "exportArtifact" => {
            artifact.ensure_approved()?;
            // One export a call, counted before the file is read: the day's quota is what it names,
            // and a project's own cap comes first.
            let project = crate::design_quotas::project_of(&hub.store, bot);
            crate::design_quotas::reserve_export(&hub.store, project.as_deref())?;
            let path = html_path(bot, id)?;
            let size = artifact.size;
            let sha256 = artifact.sha256.clone();
            let data = tokio::task::spawn_blocking(move || std::fs::read(&path)).await??;
            ensure!(u64::try_from(data.len())? == size, "the artifact is missing or damaged");
            Ok(json!({
                "data": base64::engine::general_purpose::STANDARD.encode(&data),
                "size": size,
                "sha256": sha256,
                "artifact": artifact,
            }))
        }
        "exportArtifactFile" => crate::chat::artifact_export::call(hub, &artifact, b).await,
        "deleteArtifact" => {
            // A public link outlives the artifact's files, so the cloud copy goes before them.
            crate::chat::artifact_links::revoke_all(hub, bot, id).await?;
            delete(hub, bot, &artifact)?;
            Ok(json!({"deleted": true}))
        }
        _ => bail!("unknown artifact method: {method}"),
    }
}

/// `resolveArtifact {artifactId}` → `{botId, artifact}`: the bot that owns a public artifact, so a
/// `codync://artifact/<id>` link inside an artifact can open it whatever chat it belongs to.
pub fn resolve(hub: &Hub, b: &Value) -> Result<Value> {
    let id = b["artifactId"].as_str().ok_or_else(|| anyhow!("`artifactId` is required"))?;
    for row in hub.store.bots()?.into_iter().filter(|row| !row.deleted) {
        if let Some(artifact) = get(&hub.store, &row.config.id, id).filter(Artifact::is_public) {
            let bot = artifact.bot_id.clone();
            return Ok(json!({"botId": bot, "artifact": artifact}));
        }
    }
    bail!("unknown artifact")
}

/// `reviewItems {botId?, projectId?, approval?}` → `{items}`: the artifacts waiting for the user to look at
/// them (a draft or in review by default, or the state `approval` names), newest first. `botId` narrows to one
/// bot and `projectId` to one design project. Each names its bot (for `setArtifactApproval`), its title, how old
/// it is in milliseconds and in whole hours, its approval, its author, and whether it passed the review deadline
/// (`reviewSla`, `slaHours` in the answer; `0` turns that off).
pub fn review_items(hub: &Hub, bot: Option<&str>, project: Option<&str>, approval: Option<&str>) -> Result<Value> {
    let bots: Vec<String> = match bot.filter(|b| !b.is_empty()) {
        Some(bot) => {
            ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
            vec![bot.to_owned()]
        }
        None => hub.store.bots()?.into_iter().filter(|row| !row.deleted).map(|row| row.config.id).collect(),
    };
    let wanted = approval.map(|approval| Approval::parse(Some(approval))).transpose()?;
    let project = project.map(str::trim).filter(|project| !project.is_empty());
    let now = now_ms();
    let sla = crate::design::review::sla_hours(&hub.store);
    let mut items: Vec<Value> = bots
        .iter()
        .flat_map(|owner| list(&hub.store, owner))
        .filter(Artifact::is_public)
        .filter(|artifact| match wanted {
            Some(wanted) => artifact.approval == wanted,
            None => artifact.approval != Approval::Approved,
        })
        .filter(|artifact| project.is_none_or(|project| artifact_project(hub, artifact).as_deref() == Some(project)))
        .map(|artifact| {
            let age = now.saturating_sub(artifact.updated_at);
            let age_hours = age / 3_600_000;
            json!({
                "botId": artifact.bot_id,
                "artifactId": artifact.id,
                "title": artifact.title,
                "approval": artifact.approval,
                "author": hub.bot_name(&artifact.bot_id),
                "at": artifact.updated_at,
                "age": age,
                "ageHours": age_hours,
                "overdue": sla > 0 && age_hours >= sla,
                "projectId": artifact_project(hub, &artifact),
            })
        })
        .collect();
    items.sort_by_key(|item| std::cmp::Reverse(item["at"].as_i64().unwrap_or_default()));
    Ok(json!({"items": items, "slaHours": sla}))
}

/// The design project an artifact belongs to: the one its version recorded, else the bot's own.
fn artifact_project(hub: &Hub, artifact: &Artifact) -> Option<String> {
    artifact
        .provenance
        .as_ref()
        .and_then(|provenance| provenance.design_project.clone())
        .or_else(|| crate::design_quotas::project_of(&hub.store, &artifact.bot_id))
}

/// Longest annotation note, in characters.
const MAX_ANNOTATION: usize = 1000;
/// Longest note a person leaves with an approval verdict, in characters.
const MAX_APPROVAL_NOTE: usize = 2000;
/// Longest annotation selector, in characters.
const MAX_SELECTOR: usize = 500;

/// A note the user left on one part of an artifact with their reply: the node (a CSS selector) and what to change
/// there. The bot reads it before the reply's own text, so the change lands in that part.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Annotation {
    pub selector: String,
    pub note: String,
}

impl Annotation {
    /// The reply's `annotation`, checked: a selector and a short note, neither with control characters.
    pub fn parse(value: Option<&Value>) -> Result<Option<Self>> {
        let Some(value) = value.filter(|value| !value.is_null()) else { return Ok(None) };
        let selector = value["selector"].as_str().unwrap_or_default();
        let note = value["note"].as_str().unwrap_or_default();
        Ok(Some(Self {
            selector: checked(selector, MAX_SELECTOR, "selector")?,
            note: checked(note, MAX_ANNOTATION, "note")?,
        }))
    }

    /// The line the bot reads before the reply: `[Codync: about "<title>" at <selector>: <note>]`.
    pub fn prompt(&self, title: &str) -> String {
        format!("[Codync: about \"{title}\" at {}: {}]", self.selector, self.note)
    }
}

/// A trimmed field with no control characters, at most `max` characters.
fn checked(value: &str, max: usize, field: &str) -> Result<String> {
    let value = value.trim();
    ensure!(!value.is_empty(), "{field} is required");
    ensure!(value.chars().count() <= max, "{field} must be at most {max} characters");
    ensure!(!value.chars().any(char::is_control), "{field} can't hold control characters");
    Ok(value.to_owned())
}

/// Removes an artifact for good: its details, its HTML, a staged replacement and every saved version. A pending
/// artifact is refused before this point (`artifact is not yet published`).
fn delete(hub: &Hub, bot: &str, artifact: &Artifact) -> Result<()> {
    crate::chat::artifact_versions::forget(&hub.store, bot, &artifact.id)?;
    hub.store.kv_delete(&staged_key(bot, &artifact.id))?;
    crate::design::ui::forget(bot, &artifact.id);
    for path in [html_path(bot, &artifact.id)?, staged_path(bot, &artifact.id)?] {
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e).with_context(|| format!("removing {}", path.display())),
        }
    }
    hub.store.kv_delete(&key(bot, &artifact.id))
}

/// The artifact's newest card takes its title and its approval too: older apps and a cache that never saw the change
/// show the card's.
fn refresh_card(hub: &Hub, artifact: &Artifact) {
    let Some(id) = artifact.entry_id.as_deref() else { return };
    let refreshed = hub.edit_entry(id, |card| {
        if card.data["artifact"]["id"] != artifact.id.as_str() {
            return Ok(false);
        }
        card.data["text"] = card_text(&artifact.title).into();
        card.data["artifact"]["title"] = artifact.title.clone().into();
        card.data["artifact"]["approval"] = serde_json::to_value(artifact.approval).unwrap_or_default();
        Ok(true)
    });
    if let Err(e) = refreshed {
        tracing::info!(artifact = artifact.id, error = format!("{e:#}"), "couldn't update the artifact's card");
    }
}

/// Changes where the artifact is in the user's review: saves it, tells the apps and records it. Returns the
/// artifact as it is now; asking for the state it already has changes nothing. `note` is what the person said with
/// the decision (a reviewer's "looks good" or what to change); it reaches the bot in its chat and the project's
/// activity, and is left out of both when empty.
pub fn set_approval(hub: &Arc<Hub>, bot: &str, id: &str, approval: Approval, actor: &str) -> Result<Artifact> {
    set_approval_with_note(hub, bot, id, approval, actor, None)
}

/// [`set_approval`] with the note the person left. A note on the state the artifact already has is still recorded,
/// since the person may have meant to say something new.
pub fn set_approval_with_note(
    hub: &Arc<Hub>,
    bot: &str,
    id: &str,
    approval: Approval,
    actor: &str,
    note: Option<&str>,
) -> Result<Artifact> {
    let note = note.map(str::trim).filter(|note| !note.is_empty());
    let mut artifact = get(&hub.store, bot, id).context("unknown artifact")?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    if artifact.approval == approval && note.is_none() {
        return Ok(artifact);
    }
    let before = artifact.approval;
    artifact.approval = approval;
    put(hub, &mut artifact)?;
    refresh_card(hub, &artifact);
    if artifact.approval != before {
        approval_changed(hub, &artifact, actor, note);
    } else if let Some(note) = note {
        // The same state, said again with a note: it still reaches the bot and the activity ring.
        announce_approval(hub, &artifact, Some(note));
        record_approval(hub, &artifact, actor, note);
    }
    Ok(artifact)
}

/// What follows an approval the user changed: its own event, a notice in the bot's chat when that bot has
/// notifications on, and an entry in the project's activity.
fn approval_changed(hub: &Hub, artifact: &Artifact, actor: &str, note: Option<&str>) {
    let _ = hub.events.send(json!({
        "type": "artifactApproval",
        "botId": artifact.bot_id.as_str(),
        "artifactId": artifact.id.as_str(),
        "title": artifact.title.as_str(),
        "approval": artifact.approval,
        "note": note,
    }));
    announce_approval(hub, artifact, note);
    record_approval(hub, artifact, actor, note);
    if artifact.approval == Approval::Approved {
        crate::design::webhooks::notify(
            &hub.store,
            crate::design::webhooks::Event::Approve,
            &artifact.bot_id,
            &artifact.id,
        );
    }
}

/// Records the verdict in the project's activity ring, with the note when there was one.
fn record_approval(hub: &Hub, artifact: &Artifact, actor: &str, note: Option<&str>) {
    let recorded = crate::design::activity::record_artifact_with_note(
        &hub.store,
        crate::design::activity::Kind::Approval,
        actor,
        &artifact.bot_id,
        &artifact.id,
        &artifact.title,
        note,
    );
    if let Err(error) = recorded {
        tracing::warn!(artifact = artifact.id.as_str(), error = format!("{error:#}"), "couldn't record the approval");
    }
}

/// A line in the artifact's own chat, on the bot's settings: a bot told not to notify is left alone.
fn announce_approval(hub: &Hub, artifact: &Artifact, note: Option<&str>) {
    let Ok(Some(row)) = hub.store.bot(&artifact.bot_id) else { return };
    if row.deleted || row.config.notify == Some(false) {
        return;
    }
    let verdict = match artifact.approval {
        Approval::Approved => "approved",
        Approval::InReview => "sent for review",
        Approval::ChangesRequested => "changes requested",
        Approval::Draft => "sent back to draft",
    };
    let mut text = format!("Artifact {verdict}: {}", artifact.title);
    if let Some(note) = note {
        text.push_str(&format!("\n\n{note}"));
    }
    hub.add_entry(
        &Lane::main(&artifact.bot_id),
        EntryKind::Notice,
        hub.store.max_turn(&artifact.bot_id),
        &json!({"text": text}),
    );
}

/// One chunk of an artifact's HTML, from `offset`.
fn read(path: &Path, size: u64, offset: u64) -> Result<Vec<u8>> {
    ensure!(offset <= size, "invalid artifact offset");
    files::read_chunk(path, size, offset, "the artifact is missing or damaged")
}

/// The note a bot reads before a message about one of its artifacts (a reply to the artifact's card).
pub fn note(store: &Store, bot: &str, id: &str) -> Option<String> {
    let artifact = get(store, bot, id)?;
    let path = html_path(bot, id).ok()?;
    Some(format!(
        "[Codync: this is about your artifact \"{}\" (id {id}). Its current HTML is {}; to change the artifact, edit a copy \
         and publish_artifact with artifact: \"{id}\".]",
        artifact.title,
        path.display()
    ))
}

#[cfg(test)]
#[path = "artifact_visibility_tests.rs"]
mod visibility_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artifacts_saved_before_decks_are_pages() {
        let saved = json!({"id": "a", "botId": "bot", "title": "Report", "size": 1, "sha256": "0".repeat(64),
                           "createdAt": 1, "updatedAt": 1});
        let artifact: Artifact = serde_json::from_value(saved).unwrap();
        assert_eq!(artifact.kind, ArtifactKind::Page);
        assert!(artifact.slides.is_empty(), "a page has no slides");
        let page = card("a", "Report", 1, ArtifactKind::Page, &[], Approval::Draft);
        assert!(page["artifact"].get("kind").is_none(), "a page's card keeps its old shape");
        assert_eq!(page["artifact"]["approval"], "draft");
        let slides = [Slide { title: "Intro".into(), notes: None }];
        let deck = card("a", "Report", 1, ArtifactKind::Deck, &slides, Approval::Approved);
        assert_eq!(deck["artifact"]["kind"], "deck");
        assert_eq!(deck["artifact"]["slides"][0]["title"], "Intro");
    }

    #[test]
    fn artifacts_saved_before_approvals_are_approved() {
        let saved = json!({"id": "a", "botId": "bot", "title": "Report", "size": 1, "sha256": "0".repeat(64),
                           "createdAt": 1, "updatedAt": 1});
        let artifact: Artifact = serde_json::from_value(saved).unwrap();
        assert_eq!(artifact.approval, Approval::Approved, "an artifact from before approvals stays usable");
        assert_eq!(Approval::parse(Some("in_review")).unwrap(), Approval::InReview);
        assert_eq!(Approval::parse(Some("draft")).unwrap(), Approval::Draft);
        assert!(Approval::parse(Some("published")).is_err());
        assert!(Approval::parse(None).is_err());
    }

    #[test]
    fn a_deck_is_approved_only_when_every_slide_is() {
        let mut deck: Artifact = serde_json::from_value(json!({
            "id": "a", "botId": "bot", "title": "Deck", "size": 1, "sha256": "0".repeat(64),
            "createdAt": 1, "updatedAt": 1, "kind": "deck", "slides": [{"title": "One"}, {"title": "Two"}]
        }))
        .unwrap();
        assert!(deck.slide_approval.is_empty(), "an artifact saved before slide approvals has none");
        assert_eq!(deck.slide_verdict(), Approval::InReview, "no slide approved yet");
        deck.slide_approval = vec![SlideApproval { index: 0, status: Approval::Approved }];
        assert_eq!(deck.slide_verdict(), Approval::InReview, "one slide is not the deck");
        deck.slide_approval.push(SlideApproval { index: 1, status: Approval::Approved });
        assert_eq!(deck.slide_verdict(), Approval::Approved);
        deck.slide_approval[1].status = Approval::Draft;
        assert_eq!(deck.slide_verdict(), Approval::InReview, "a slide sent back is not approved");
        // The wire keeps each slide's verdict by its position, and a page carries none.
        deck.slide_approval = vec![SlideApproval { index: 0, status: Approval::Approved }];
        let wire = serde_json::to_value(&deck).unwrap();
        assert_eq!(wire["slideApproval"][0]["index"], 0);
        assert_eq!(wire["slideApproval"][0]["status"], "approved");
        let page: Artifact = serde_json::from_value(json!({
            "id": "a", "botId": "bot", "title": "Page", "size": 1, "sha256": "0".repeat(64),
            "createdAt": 1, "updatedAt": 1
        }))
        .unwrap();
        assert!(serde_json::to_value(&page).unwrap().get("slideApproval").is_none());
        // A new version of the deck starts its review over.
        deck.approval = Approval::Approved;
        deck.slides_replaced();
        assert!(deck.slide_approval.is_empty());
    }

    #[test]
    fn an_annotation_needs_a_selector_and_a_short_note() {
        let annotation =
            Annotation::parse(Some(&json!({"selector": " #pricing .card ", "note": " make it 2 columns "})))
                .unwrap()
                .unwrap();
        assert_eq!(annotation.selector, "#pricing .card");
        assert_eq!(annotation.note, "make it 2 columns");
        assert_eq!(
            annotation.prompt("Weekly report"),
            "[Codync: about \"Weekly report\" at #pricing .card: make it 2 columns]"
        );
        assert!(Annotation::parse(Some(&json!({"selector": "", "note": "x"}))).is_err(), "no selector");
        assert!(Annotation::parse(Some(&json!({"selector": "#a", "note": ""}))).is_err(), "no note");
        assert!(Annotation::parse(Some(&json!({"selector": "#a\nb", "note": "x"}))).is_err(), "a line break");
        assert!(Annotation::parse(Some(&json!({"selector": "#a", "note": "x".repeat(MAX_ANNOTATION + 1)}))).is_err());
        assert!(Annotation::parse(None).unwrap().is_none(), "an ordinary reply keeps its shape");
    }

    #[test]
    fn titles_are_trimmed_and_bounded() {
        assert_eq!(title("  Weekly report ").unwrap(), "Weekly report");
        assert!(title("   ").is_err());
        assert!(title(&"x".repeat(MAX_TITLE + 1)).is_err());
        assert!(title("a\nb").is_err());
    }

    #[test]
    fn a_watermark_is_saved_with_the_artifact_and_cleared_by_an_empty_text() {
        let store = crate::store::tests::temp_store();
        let id = uuid::Uuid::new_v4().to_string();
        let mut artifact: Artifact = serde_json::from_value(json!({
            "id": id.clone(), "botId": "bot", "title": "Report", "size": 1, "sha256": "0".repeat(64),
            "createdAt": 1, "updatedAt": 1
        }))
        .unwrap();
        assert!(artifact.watermark.is_none(), "an artifact from before watermarks has none");
        artifact.watermark = watermark(Some("  Draft for review  ")).unwrap();
        save(&store, &artifact).unwrap();
        let read = get(&store, "bot", &id).expect("the artifact");
        assert_eq!(read.watermark.as_deref(), Some("Draft for review"));
        assert_eq!(serde_json::to_value(&read).unwrap()["watermark"], "Draft for review");
        // An empty text clears it, and the wire leaves the key out again.
        artifact.watermark = watermark(Some("   ")).unwrap();
        save(&store, &artifact).unwrap();
        assert_eq!(get(&store, "bot", &id).unwrap().watermark, None);
        let wire = serde_json::to_value(get(&store, "bot", &id).unwrap()).unwrap();
        assert!(wire.get("watermark").is_none(), "{wire}");
        // A corner label is one short line.
        let long = "x".repeat(MAX_WATERMARK + 1);
        assert!(watermark(Some(long.as_str())).is_err());
        assert!(watermark(Some("a\nb")).is_err());
    }

    #[test]
    fn a_watermark_keeps_the_latest_version() {
        let mut artifact: Artifact = serde_json::from_value(json!({
            "id": "a", "botId": "bot", "title": "Report", "size": 1, "sha256": "0".repeat(64),
            "createdAt": 1, "updatedAt": 1, "watermark": "Draft"
        }))
        .unwrap();
        artifact.republished();
        assert_eq!(artifact.watermark.as_deref(), Some("Draft"), "a new version keeps the label");
        assert_eq!(artifact.approval, Approval::Draft, "and sends an approved artifact back to draft");
    }

    #[test]
    fn an_artifact_the_apps_read_names_the_file_bots_implement_from() {
        let store = crate::store::tests::temp_store();
        let id = uuid::Uuid::new_v4().to_string();
        let mut artifact: Artifact = serde_json::from_value(json!({
            "id": id.clone(), "botId": "bot", "title": "Landing page", "size": 1, "sha256": "0".repeat(64),
            "createdAt": 1, "updatedAt": 1
        }))
        .unwrap();
        assert!(artifact.path.is_none(), "saved details carry no file");
        store.kv_set(&key("bot", &id), &serde_json::to_string(&artifact).unwrap()).unwrap();
        let read = get(&store, "bot", &id).expect("the artifact");
        let expected = html_path("bot", &id).expect("a path").display().to_string();
        assert_eq!(read.path.as_deref(), Some(expected.as_str()));
        assert_eq!(event(&read)["artifact"]["path"], expected);
        // A non-UUID id (only a test's) has no file to name.
        artifact.id = "a".into();
        assert_eq!(located(artifact).path, None);
    }

    #[test]
    fn artifacts_are_written_whole_and_read_in_chunks() {
        let dir = std::env::temp_dir().join(format!("codync-artifacts-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let (source, dest) = (dir.join("artifact.html"), dir.join("artifacts/p.html"));
        let html = "<h1>Hi</h1>".repeat(50_000);
        std::fs::write(&source, &html).unwrap();
        let max = crate::design_quotas::DEFAULT_ARTIFACT_MB * 1024 * 1024;
        let written = write(&dest, &source, max).unwrap();
        let (size, sha) = (written.size, written.sha256);
        assert_eq!(size, html.len() as u64);
        assert_eq!(sha, files::digest_hex(&Sha256::digest(html.as_bytes())));
        assert!(written.issues.iter().any(|issue| issue.rule == "no-html"), "a fragment is reported");
        let first = read(&dest, size, 0).unwrap();
        assert_eq!(first.len(), files::CHUNK_SIZE);
        let rest = read(&dest, size, first.len() as u64).unwrap();
        assert_eq!([first, rest].concat(), html.as_bytes());
        assert!(read(&dest, size, size + 1).is_err(), "past the end");
        std::fs::write(&source, "").unwrap();
        assert!(write(&dest, &source, max).is_err(), "an empty artifact");
        // The design quota is what a publish writes; one MiB refuses this file and names the quota.
        std::fs::write(&source, "<p>x</p>".repeat(200_000)).unwrap();
        let refused = write(&dest, &source, 1024 * 1024).unwrap_err().to_string();
        assert!(refused.contains("1 MiB (the design quota for artifacts)"), "{refused}");
        assert!(html_path("b", "../x").is_err(), "ids are UUIDs");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn provenance_names_what_the_artifact_follows_and_an_older_record_has_none() {
        let store = crate::store::tests::temp_store();
        let cfg: BotConfig = serde_json::from_value(
            json!({"id": "bot", "name": "Bot", "designSystem": "terminal", "designProject": "acme"}),
        )
        .unwrap();
        let follows = provenance(&store, &cfg, Some("landing")).expect("a bot with a design system follows it");
        assert_eq!(follows.design_system.as_deref(), Some("Terminal"));
        assert_eq!(follows.design_project.as_deref(), Some("acme"));
        assert_eq!(follows.template.as_deref(), Some("Landing page"));
        assert!(follows.at > 0);
        // Unknown ids are left out rather than refused.
        let mut unknown: BotConfig = cfg.clone();
        unknown.design_project = Some("  ".into());
        let follows = provenance(&store, &unknown, Some("no-such-template")).unwrap();
        assert_eq!(follows.design_project, None);
        assert_eq!(follows.template, None);
        // A bot with none of them, and metadata saved before provenance existed.
        let plain: BotConfig = serde_json::from_value(json!({"id": "plain", "name": "Plain"})).unwrap();
        assert_eq!(provenance(&store, &plain, None), None);
        let saved = json!({"id": "a", "botId": "bot", "title": "Report", "size": 1, "sha256": "0".repeat(64),
                           "createdAt": 1, "updatedAt": 1});
        let artifact: Artifact = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(artifact.provenance, None);
        // The wire keeps it, and omits it when there is none.
        let wire = serde_json::to_value(&follows).unwrap();
        assert_eq!(wire["designSystem"], "Terminal");
        let round: Provenance = serde_json::from_value(wire).unwrap();
        assert_eq!(round, follows);
        let mut newer = artifact.clone();
        newer.provenance = Some(round);
        let read: Artifact = serde_json::from_value(serde_json::to_value(&newer).unwrap()).unwrap();
        assert_eq!(read.provenance, newer.provenance);
        assert!(serde_json::to_value(&artifact).unwrap().get("provenance").is_none());
    }
}

#[cfg(test)]
#[path = "artifact_history_tests.rs"]
mod history_tests;
