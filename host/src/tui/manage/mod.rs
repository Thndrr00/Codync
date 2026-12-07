//! The settings the other apps keep next to the chat, as TUI sheets: a bot's memory and
//! routines, the marketplace (agents, connectors, skills), agent sign-in with its setup
//! terminal, and the pieces of a message you can act on (reactions, sent files).

// Key handlers read best with k (key), m / l / f / a (the sheet), n (rows).
#![allow(clippy::many_single_char_names)]

mod account_archive;
mod accounts;
mod agent;
mod analytics;
mod artifact_comments;
mod artifact_links;
mod artifact_versions;
mod backup;
mod bot_chat;
mod brand_kits;
mod catalog;
mod collections;
pub(in crate::tui) mod computer;
mod design_projects;
mod diff;
pub(in crate::tui) mod documents;
mod fields;
mod flow;
mod health;
mod library;
mod library_export;
mod library_items;
mod library_search;
mod market;
pub(in crate::tui) mod mcp_tools;
mod memory;
mod memory_workbench;
mod network;
mod network_rules;
mod network_setup;
mod notifications;
mod notifications_preview;
mod offline;
mod pages;
mod plugin;
mod privacy;
mod prompts;
mod replies;
mod report;
mod review;
mod review_room;
mod routine_calendar;
mod routine_tools;
mod routines;
mod security_center;
mod services;
mod skill;
mod studio;
mod subscription;
mod team;
mod webhooks;
mod when;

pub use account_archive::AccountArchive;
pub use analytics::AnalyticsSheet;
pub use artifact_comments::{CommentField, Comments};
pub use artifact_links::{LinkState, PublicLink, PublicLinks};
pub use artifact_versions::Versions;
pub use backup::Backup;
pub use brand_kits::BrandKits;
pub use collections::{Collection, CollectionPicker, parse_collections};
pub use computer::{ComputerMode, ComputerReply, ComputerResult, ComputerSheet};
pub use design_projects::DesignProjects;
pub use diff::{Diff, DiffKind, counts as diff_counts, line_diff};
pub use documents::{DocumentReply, DocumentSheet};
pub use fields::{
    handoff_fields, image_fields, plugin_install_fields, plugin_scaffold_fields, protected_fill_fields,
    voice_decision_fields,
};
pub use flow::{FlowSheet, FlowStage, Target};
pub use health::{Health, HealthMode};
pub use library_items::{ArtifactTitles, BatchExport, Deck, LibraryItem, Row as LibraryRow, SearchHit};
pub use memory::{MemoryMode, MemorySheet, Scroll, Section};
pub use memory_workbench::MemoryWorkbench;
pub use network::{NetReply, NetworkSheet, Recovery, Step};
pub use network_rules::{RuleField, RuleForm};
pub use network_setup::{CONNECTORS, Setup, SetupField};
pub use notifications::{DeviceField, NotifyField, NotifyRow, NotifySheet, channel_label, event_label, time_label};
pub use notifications_preview::{DeviceRulesSheet, DigestPreviewView, device_name, device_value};
pub use offline::{OfflineConflict, OfflineConflictSheet};
pub use pages::Page;
pub use plugin::PluginSheet;
pub use privacy::Privacy;
pub use prompts::Prompts;
pub use report::{ReportField, ReportSheet, report_state};
pub use review::Review;
pub use review_room::{Line as ReviewRoomLine, ReviewRoom};
pub use routine_calendar::RoutineCalendar;
pub use routine_tools::RoutineTools;
pub use security_center::SecurityCenter;
pub use services::Services;
pub use skill::SkillSheet;
pub use studio::Studio;
pub use subscription::{Confirm, Subscription};
pub use team::{Focus, ROLES, Team};
pub use webhooks::{KINDS, WebhookField, WebhookMode, Webhooks, kind_label};
pub use when::complete_zone;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};

use std::cell::Cell;

use super::app::{After, App, Editor, Entry};

/// Quick reactions, as the other apps offer them.
pub const REACTIONS: [&str; 6] = ["👍", "❤️", "😂", "🎉", "👀", "✅"];

/// Replies to the sheets' commands.
#[derive(Clone)]
pub enum Reply {
    Computer(computer::ComputerReply),
    McpTools(mcp_tools::McpReply),
    Documents(DocumentReply),
    Memory(String),
    MemoryWorkbench(String, bool),
    MemorySaved(String),
    /// A note the bot's memory sheet has open.
    MemoryFile(String),
    Routines(String),
    /// A canvas request, or a change to a flow that needs the canvas again.
    Flow(String),
    RoutineSaved,
    /// A bot's Library (`library {botId}`).
    Library(String),
    /// A Library search's hits (`searchArtifacts`), for the Library open on `bot` with `query`.
    LibrarySearch {
        bot: String,
        query: String,
    },
    /// A chat's collections (`collections`).
    Collections(String),
    /// A collection was saved (`setCollection`): the list after the change.
    CollectionSaved {
        bot: String,
    },
    /// The review inbox (`reviewItems`).
    Review,
    /// The open review room's details (`artifactReviewRoom`).
    ReviewRoom,
    /// The room's verdict or change request was saved: the inbox and the room read again.
    ReviewRoomAction,
    /// The extension health center (`extensionsHealth`).
    Health,
    /// One health action finished; read the center again.
    HealthAction,
    /// `notificationRules` and `setNotificationRules`: the saved document and what waits.
    Notifications,
    /// The upload ids marked as a bot's design reference (`designReferences`).
    DesignReferences(String),
    /// An artifact's versions (`artifactVersions`), for its open list.
    ArtifactVersions {
        bot: String,
        artifact: String,
    },
    /// One saved version's HTML (`readArtifactVersion`), for the versions sheet's comparison. `second` reads the
    /// other marked version, and `at`/`other` pair the two.
    VersionHtml {
        bot: String,
        artifact: String,
        at: i64,
        other: i64,
        second: bool,
    },
    /// An artifact's anchored comments (`artifactComments`).
    ArtifactComments {
        bot: String,
        artifact: String,
    },
    /// An artifact's public links (`artifactLinks`), for its open list.
    ArtifactLinks {
        bot: String,
        artifact: String,
    },
    /// A new public link (`publishArtifactLink`): its URL is copied, then the list reads again.
    ArtifactLinkCreated {
        bot: String,
        artifact: String,
    },
    /// A public link was revoked (`revokeArtifactLink`): the list reads again.
    ArtifactLinkRevoked {
        bot: String,
        artifact: String,
    },
    /// A deck slide's verdict (`setSlideApproval`): the deck's own approval follows its slides.
    DeckApproval {
        bot: String,
        artifact: String,
    },
    /// The design projects shared on this computer (`designProjectsShared`), for a bot's settings. Only the ones
    /// `bot` reads are shown.
    SharedProjects(String),
    /// A comment was stored (`addArtifactComment`): its box empties and the list reads again.
    CommentAdded {
        bot: String,
        artifact: String,
    },
    /// A routine's webhook URL and key: copied as a ready-to-run curl.
    Webhook,
    /// A bot conversation's fetched history.
    BotChat {
        bot: String,
        peer: String,
    },
    /// A voice call's own messages, by call id.
    CallEntries(String),
    /// A registry page: the search it lists and the cursor it was asked at (`None`: the first page).
    Registry {
        search: String,
        cursor: Option<String>,
    },
    Skills,
    Catalog,
    /// A catalog bot or team (its id) was created.
    CatalogAdded(String),
    /// A skill's instructions, for the details sheet with that id.
    SkillDetails(String),
    /// The computer's render templates (`designTemplates`).
    Templates,
    /// This computer's plugins (`plugins`) and their approval state.
    Plugins,
    /// The image prompt catalog (`designPrompts`), for the prompts page.
    Prompts,
    /// The OpenDesign studio overview (`studioOverview`), for the read-only studio page.
    Studio,
    /// The design projects shared on this computer (`designProjectsShared`), read-only.
    DesignProjects,
    /// The next seven days of a bot's routines (`routineCalendar`).
    RoutineCalendar,
    RoutineTools,
    /// The services this computer runs (`servicesOverview`), read-only.
    Services,
    Privacy,
    SecurityCenter,
    Subscription,
    /// Provisioning was retried (`retrySubscriptionProvisioning`): the status it answered.
    SubscriptionRetried,
    /// A setup bundle was prepared (`prepareSubscriptionMigration`): the status it answered.
    SubscriptionPrepared,
    /// A preview of importing an account file (`previewAccountImport`).
    AccountArchive,
    /// The account file was written to this path (`exportAccount`).
    AccountExported(String),
    /// An account file was imported (`importAccount`).
    AccountImported,
    /// The backup schedule and its cloud list (`backupStatus`, `backupList`, `setBackupSchedule`).
    Backup,
    /// A backup was deleted (`deleteBackup`); the answer is the new status.
    BackupDeleted,
    /// A backup was uploaded (`runBackup`).
    BackupRan,
    /// What restoring a backup would do (`previewBackup`).
    BackupPreview,
    /// A backup was restored (`restoreBackup`).
    BackupRestored,
    /// The recovery code (`revealBackupKey`).
    BackupKeyRevealed,
    /// A recovery code was checked and saved (`recoverBackupKey`).
    BackupKeyUsed,
    SecurityRevoked,
    /// The brand kits this computer keeps (`brandKits`), read-only.
    BrandKits,
    /// The team screen (`teamOverview` and safe `teamAction`s).
    Team,
    /// The computer's event webhooks (`eventWebhooks`, `setEventWebhook`, `deleteEventWebhook`).
    Webhooks,
    /// A task or handoff was written: the team screen reads again.
    TeamChanged,
    /// The reports this computer kept (`problemReports`).
    ReportList,
    /// What a report will carry (`problemReportPreview`).
    ReportPreview,
    /// A report was handed over (`submitProblemReport`).
    ReportSubmitted,
    /// A failed report was tried again (`retryProblemReport`).
    ReportRetried,

    /// `pluginScaffold` wrote a minimal plugin: its folder and files.
    PluginScaffolded,
    Auth(String),
    Setup,
    FieldsSaved,
    SignIn,
    Models(String),
    Accounts {
        scope: String,
        authenticate: bool,
    },
    Downloaded,
    /// Something changed: every open sheet loads again.
    Changed,
}

/// A read-only conversation between `bot` and `peer`, scrolled from the bottom.
pub struct BotChatSheet {
    pub bot: String,
    pub peer: String,
    /// The host's history; `None` while it loads.
    pub fetched: Option<Vec<Entry>>,
    /// Lines up from the bottom.
    pub scroll: usize,
    /// Set by the last draw, for clamping the scroll and paging.
    pub max_scroll: Cell<usize>,
    pub page: Cell<usize>,
}

/// A bot's Library tab: its artifacts and the files shared in its chat, newest first.
pub struct Library {
    pub bot: String,
    pub items: Option<Vec<LibraryItem>>,
    /// The row under the cursor, in the list `rows()` returns.
    pub cursor: usize,
    /// Upload ids the user marked as this bot's design references (`designReferences`).
    pub references: std::collections::HashSet<String>,
    /// The search field: `/` focuses it, Esc clears it.
    pub query: Editor,
    /// Whether keys go to the search field.
    pub searching: bool,
    /// The search's hits (`None` while its first read runs).
    pub results: Option<Vec<SearchHit>>,
    /// The query `results` answer: a slower reply for an older one is ignored.
    pub searched: String,
    /// The collection shown (`None`: everything).
    pub collection: Option<String>,
    /// The chat's collections (`collections`), newest change first.
    pub collections: Vec<Collection>,
    /// The artifact a search result opened, placed once the list loads.
    pub focus: Option<String>,
}

pub struct RoutineList {
    pub bot: String,
    pub items: Option<Vec<Value>>,
    /// The bot's runs, newest first.
    pub runs: Vec<Value>,
    pub cursor: usize,
    /// The routine a search result opened, placed once the list loads.
    pub focus: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoutineField {
    Name,
    Instruction,
    When,
}

pub struct RoutineForm {
    pub bot: String,
    pub id: Option<String>,
    pub name: Editor,
    pub instruction: Editor,
    pub when: Editor,
    /// What an edited routine runs on; kept when `when` stays empty.
    pub original: Value,
    pub original_text: String,
    pub field: RoutineField,
    pub error: Option<String>,
    pub saving: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Bots,
    Teams,
    Agents,
    Connectors,
    Skills,
    Templates,
    Plugins,
}

pub const TABS: [(Tab, &str); 7] = [
    (Tab::Bots, "Bots"),
    (Tab::Teams, "Teams"),
    (Tab::Agents, "Agents"),
    (Tab::Connectors, "Connectors"),
    (Tab::Skills, "Skills"),
    (Tab::Templates, "Templates"),
    (Tab::Plugins, "Plugins"),
];

pub struct Market {
    pub tab: Tab,
    pub query: Editor,
    /// The registry search the connector list shows; `None` before the first page.
    pub searched: Option<String>,
    pub registry: Vec<Value>,
    pub next: Option<String>,
    pub skills: Option<Vec<Value>>,
    /// The host's ready-made bots and teams (`botCatalog`); empty on an older host.
    pub catalog: Value,
    /// The render templates (`designTemplates`); `None` until the host lists them, and where it can't.
    pub templates: Option<Vec<Value>>,
    /// This computer's plugins (`plugins`); `None` on a host without the method.
    pub plugins: Option<Vec<Value>>,
    /// Catalog bots and teams added while this sheet is open.
    pub added: Vec<String>,
    pub loading: bool,
    pub cursor: usize,
    pub error: Option<String>,
}

pub enum Row<'a> {
    /// Some agents run on Node.js and the computer has none: adds Codync's copy.
    Node,
    Agent(&'a Value),
    Installed(&'a Value),
    Custom,
    Registry(&'a Value),
    OwnSkill(&'a Value),
    Skill(&'a Value),
    /// A render template: ↵ starts a chat with it.
    Template(&'a Value),
    /// A plugin in this computer's registry: ↵ opens its manifest.
    Plugin(&'a Value),
    /// Starts installing a plugin.
    PluginInstall,
    /// Starts scaffolding a plugin.
    PluginScaffold,
    /// A ready-made bot from the catalog.
    Profile(&'a Value),
    /// A catalog team: a coordinator and the bots it hands work to.
    Team(&'a Value),
}

pub struct AgentSetup {
    pub backend: String,
    pub auth: Option<Value>,
    /// A check or a browser sign-in is running.
    pub busy: bool,
    pub cursor: usize,
    pub error: Option<String>,
}

pub enum SetupRow {
    Install,
    Node,
    Login,
    Method(Value),
    Check,
}

pub struct Input {
    pub name: String,
    pub label: String,
    pub secret: bool,
    pub required: bool,
    pub multiline: bool,
    pub placeholder: String,
    pub ed: Editor,
}

pub enum Submit {
    AgentEnv(String),
    /// The image provider's endpoint, model and (computer-only) key.
    ImageProvider,
    /// A plugin's source: a folder, an https archive or a registry id.
    InstallPlugin,
    /// A new plugin's id: writes a minimal skill plugin to edit.
    ScaffoldPlugin,
    Connection(Box<super::connections::Connection>),
    Connector(Value),
    Import,
    /// A handoff card's text (the card's entry id).
    Handoff(String),
    VoiceDecisions {
        bot: String,
        receipt: String,
    },
    ProtectedFill {
        id: String,
        code: bool,
    },
    RenameArtifact {
        bot: String,
        artifact: String,
    },
}

/// A few labeled text fields: an agent's keys, a connector's setup, a pasted MCP config.
pub struct Fields {
    pub title: String,
    pub note: String,
    /// A connector's ways to run (row 0 when there are several).
    pub choices: Vec<String>,
    pub choice: usize,
    pub inputs: Vec<Input>,
    pub cursor: usize,
    pub error: Option<String>,
    pub saving: bool,
    pub submit: Submit,
}

impl Fields {
    fn offset(&self) -> usize {
        usize::from(self.choices.len() > 1)
    }

    pub fn current(&mut self) -> Option<&mut Input> {
        let i = self.cursor.checked_sub(self.offset())?;
        self.inputs.get_mut(i)
    }
}

/// The running setup terminal, which takes over the whole screen.
pub struct Shell {
    pub id: String,
    /// Keys in the order typed (one sender, one request at a time).
    pub input: tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
    pub backend: String,
    pub exited: Option<i64>,
    /// Output not yet written to the screen.
    pub out: Vec<u8>,
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_owned()
}

fn ctrl(k: KeyEvent) -> bool {
    k.modifiers.contains(KeyModifiers::CONTROL)
}

fn newline(k: KeyEvent) -> bool {
    k.code == KeyCode::Enter && k.modifiers.intersects(KeyModifiers::SHIFT | KeyModifiers::ALT)
        || k.code == KeyCode::Char('j') && ctrl(k)
}

impl App {
    fn sheet(&self, method: &'static str, body: Value, r: Reply) {
        self.call(method, body, After::Sheet(r));
    }

    /// Loads what voice call `call` in `bot`'s chat carried, for its unfolded conversation.
    pub(in crate::tui) fn fetch_call(&self, bot: &str, call: &str) {
        self.sheet("callEntries", json!({"botId": bot, "callId": call}), Reply::CallEntries(call.to_owned()));
    }

    // ---------- a message's actions ----------

    pub(super) fn react(&mut self, entry: &str, i: usize) {
        if let Some(e) = REACTIONS.get(i) {
            self.call("react", json!({"entryId": entry, "emoji": e}), After::Nothing);
        }
    }

    /// `f` while a download runs: stops it.
    fn cancel_download(&mut self) -> bool {
        let running = self.download.take().is_some();
        if running {
            self.flash("Download cancelled · f retries");
        }
        running
    }

    /// Saves a message's files, or its artifact, to Downloads.
    pub(super) fn save_files(&mut self, bot: &str, entry: &str, data: &Value) {
        if self.cancel_download() {
            return;
        }
        if let Some(artifact) = data["artifact"]["id"].as_str() {
            self.fetch_artifact(bot, artifact, super::net::artifacts::ArtifactTo::Downloads);
            return;
        }
        if let Some(meta) = data["files"].as_array().and_then(|files| files.first()) {
            match serde_json::from_value(meta.clone()) {
                Ok(file) => self.download_shared(entry.to_owned(), file),
                Err(error) => self.flash(&format!("Invalid file: {error}")),
            }
            return;
        }
        let files: Vec<(String, String)> = data["attachments"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| Some((a["id"].as_str()?.to_owned(), a["name"].as_str()?.to_owned())))
            .collect();
        if files.is_empty() {
            self.flash("No files on that message");
            return;
        }
        self.save_uploads(bot, files);
    }

    /// Saves a file the bot shared (`readFile`), with progress; `f` again cancels.
    fn download_shared(&mut self, entry: String, file: crate::chat::files::SharedFile) {
        self.download = Some(self.client.download_file(entry, file, self.tx.clone()));
        self.flash("Downloading… · f cancels");
    }

    /// Saves files the user attached (`(upload id, name)`, `readUpload`).
    fn save_uploads(&mut self, bot: &str, files: Vec<(String, String)>) {
        self.flash("Saving…");
        self.client.spawn_download(bot.to_owned(), files, self.tx.clone());
    }

    // ---------- model picker ----------

    /// The models of `backend` on its default account.
    pub(super) fn want_models(&mut self, backend: &str) {
        self.want_models_for(backend, None);
    }

    pub(super) fn cycle_model(&self, backend: &str, current: &str, d: isize) -> Option<String> {
        self.cycle_model_for(backend, None, current, d)
    }

    pub(super) fn want_models_for(&mut self, backend: &str, account: Option<&str>) {
        let key = model_key(backend, account);
        if !backend.is_empty() && !self.models.contains_key(&key) {
            self.models.insert(key.clone(), None);
            self.sheet("agentModels", json!({"backend": backend, "account": account}), Reply::Models(key));
        }
    }

    pub(super) fn cycle_model_for(
        &self,
        backend: &str,
        account: Option<&str>,
        current: &str,
        d: isize,
    ) -> Option<String> {
        let list = self.models.get(&model_key(backend, account))?.as_ref()?;
        let mut ids = vec![String::new()];
        ids.extend(list.iter().filter(|m| !m.id.is_empty()).map(|m| m.id.clone()));
        let i = ids.iter().position(|x| x == current).unwrap_or(0);
        Some(ids[super::app::cycle(i, d, ids.len())].clone())
    }

    pub(crate) fn model_settings_for(
        &self,
        backend: &str,
        account: Option<&str>,
        model: &str,
    ) -> &[super::app::ModelOption] {
        let list = self.models.get(&model_key(backend, account)).and_then(Option::as_ref);
        list.and_then(|l| l.iter().find(|m| m.id == model)).map_or(&[], |m| &m.options)
    }
}

/// Opens `url` in this computer's browser, when the host is this computer.
pub(super) fn open_browser(url: &str, host: &str) -> bool {
    let local = ["//127.0.0.1", "//localhost", "//[::1]"].iter().any(|h| host.contains(h));
    local && !url.is_empty() && crate::shell::open(std::ffi::OsStr::new(url))
}

/// Model catalogs belong to one host-local credential profile.
pub(crate) fn model_key(backend: &str, account: Option<&str>) -> String {
    account.map_or_else(|| backend.to_owned(), |id| format!("{backend}\0{id}"))
}
