//! The screen's state: panes, overlays and their forms, and where clicks land.

use ratatui::layout::Rect;
use std::collections::BTreeMap;
use std::time::Instant;

use super::super::manage::{
    AgentSetup, AnalyticsSheet, BotChatSheet, CollectionPicker, DocumentSheet, Fields, FlowSheet, Library, Market,
    MemorySheet, NetworkSheet, RoutineForm, RoutineList, SkillSheet,
};
use super::{Editor, Mark, cycle};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Focus {
    Roster,
    Chat,
    Trace,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TraceMode {
    Off,
    Pane,
    Full,
}

/// Width class, set by the last draw.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Width {
    /// < 80 columns: roster and chat are separate pages.
    Narrow,
    /// 80–99: compact roster.
    Mid,
    /// 100–149.
    Wide,
    /// ≥ 150.
    Huge,
}

pub const FILTERS: [(&str, Option<Mark>); 5] = [
    ("all", None),
    ("needs you", Some(Mark::Need)),
    ("working", Some(Mark::Work)),
    ("unread", Some(Mark::Unread)),
    ("error", Some(Mark::Error)),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    NewBot,
    NewGroup,
    Market,
    Memory,
    Details,
    Documents,
    Computer,
    Library,
    Studio,
    DesignProjects,
    BrandKits,
    Services,
    Privacy,
    SecurityCenter,
    Subscription,
    Health,
    AccountArchive,
    Backup,
    Team,
    RefreshAgents,
    Pair,
    Network,
    Rules,
    Notifications,
    Webhooks,
    /// Work this terminal wrote while the computer was away, still waiting to sync.
    Offline,
    Channels,
    Beliefs,
    Proposals,
    Demo,
    Usage,
    CheckUpdate,
    Analytics,
    AboutAnalytics,
    Report,
    Language,
    ThinkingDetails,
    ImageProvider,
    ImagePrompts,
    Keys,
    Appearance(super::super::appearance::Appearance),
}

pub const ACTIONS: [(&str, &str, Action); 43] = [
    ("New bot…", "n", Action::NewBot),
    ("New group chat…", "m", Action::NewGroup),
    ("Extensions: agents, connectors, skills…", "A", Action::Market),
    ("Memory of this bot…", "M", Action::Memory),
    ("Details of this bot…", "R", Action::Details),
    ("Documents, reviews and computer activity…", "", Action::Documents),
    ("Computer: permissions, files, terminal and activity…", "", Action::Computer),
    ("Library of this bot: artifacts and files…", "L", Action::Library),
    ("OpenDesign studio of this computer…", "", Action::Studio),
    ("Design projects shared on this computer…", "", Action::DesignProjects),
    ("Brand kits of this computer: tokens, fonts and logos…", "", Action::BrandKits),
    ("Services of this computer…", "", Action::Services),
    ("Data and privacy…", "", Action::Privacy),
    ("Security center…", "", Action::SecurityCenter),
    ("Codync Cloud: plan, hosted computer and setup bundle…", "", Action::Subscription),
    ("Extension health: connectors, credentials and plugins…", "", Action::Health),
    ("Account archive…", "", Action::AccountArchive),
    ("Cloud backup…", "", Action::Backup),
    ("Team: control room, tasks, handoffs and roles…", "", Action::Team),
    ("Refresh agents", "", Action::RefreshAgents),
    ("Pair a phone…", "P", Action::Pair),
    ("Network: your other computers…", "N", Action::Network),
    ("Approval rules of this bot…", "", Action::Rules),
    ("Notification rules: quiet hours, the daily summary and per device…", "", Action::Notifications),
    ("Event webhooks: signed events for scripts…", "", Action::Webhooks),
    ("Saved offline: sync routines and drafts written while the computer was away…", "", Action::Offline),
    ("Channels: Telegram and Slack…", "", Action::Channels),
    ("What this bot knows about you…", "", Action::Beliefs),
    ("Skills this bot proposes…", "", Action::Proposals),
    ("Demo mode: try it, or leave it", "", Action::Demo),
    ("Usage", "U", Action::Usage),
    ("Check for updates", "", Action::CheckUpdate),
    ("Share usage analytics", "", Action::Analytics),
    ("About usage analytics…", "", Action::AboutAnalytics),
    ("Report a problem: what will be sent, then send it…", "", Action::Report),
    ("Appearance: System", "", Action::Appearance(super::super::appearance::Appearance::System)),
    ("Appearance: Light", "", Action::Appearance(super::super::appearance::Appearance::Light)),
    ("Appearance: Dark", "", Action::Appearance(super::super::appearance::Appearance::Dark)),
    ("App language…", "", Action::Language),
    ("Image and audio generation: endpoints, models and keys…", "", Action::ImageProvider),
    ("Image prompts…", "", Action::ImagePrompts),
    ("Show thinking details", "", Action::ThinkingDetails),
    ("Keys", "?", Action::Keys),
];

pub enum GotoItem {
    Bot(String),
    Action(Action),
    /// Shows a hidden bot in the roster again.
    Unhide(String),
}

pub struct Goto {
    pub query: Editor,
    pub filter: usize,
    pub cursor: usize,
}

/// Two devices changed one draft: the terminal offers the same two choices as the apps.
#[derive(Clone)]
pub struct DraftConflict {
    pub bot: String,
    pub local: String,
    pub remote: String,
    pub remote_rev: i64,
    /// Which choice is highlighted (0 keeps this terminal's text).
    pub choice: usize,
}

pub enum ConfirmAct {
    Delete(String),
    NewSession(String),
    /// Keeps a bot's harness's own memory on beside Codync's.
    KeepHarnessMemory(String),
    DeleteRoutine(String, String),
    RotateRoutineKey(String, String),
    RemoveConnector(String),
    RemoveSkill(String),
    /// Deletes a bot's artifact and every version of it; its cards stay in the chat.
    DeleteArtifact(String, String),
    /// Puts an artifact's version published at the given time back; what it replaces is saved first.
    RestoreArtifact(String, String, i64),
    /// Stops an artifact's public link at once, so its URL no longer opens anything.
    RevokeArtifactLink(String, String, String),
}

pub struct Confirm {
    pub title: String,
    pub detail: String,
    pub note: String,
    pub button: &'static str,
    pub act: ConfirmAct,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NewBotField {
    Name,
    Purpose,
    Agent,
    Profile,
    Color,
    Shape,
}

/// A new bot: a name (optional: the host names it after its first conversations), what it should help with,
/// its agent and its looks. Everything else takes the defaults and is changed afterwards in Settings.
pub struct NewBot {
    pub name: Editor,
    /// Its standing instructions.
    pub purpose: Editor,
    /// `None`: the host picks the agent.
    pub backend: Option<String>,
    /// The security profile (`None`: the host's default, which approves everything).
    pub profile: Option<String>,
    pub color: usize,
    pub shape: usize,
    pub field: NewBotField,
    pub error: Option<String>,
    pub saving: bool,
}

#[derive(Clone)]
pub struct Dir {
    pub name: String,
    pub path: String,
    pub git: bool,
}

pub struct FolderPicker {
    pub path: String,
    pub parent: Option<String>,
    pub dirs: Vec<Dir>,
    pub query: Editor,
    pub cursor: usize,
    pub error: Option<String>,
}

pub use crate::store::{AVATAR_COLORS as COLORS, AVATAR_SHAPES as SHAPES};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Name,
    Instructions,
    Check,
    Soul,
    Persona,
    Heartbeat,
    Background,
    Saver,
    DesignSystem,
    DesignProject,
    /// This bot's own image and audio endpoints (else the computer's).
    Provider,
    ImageUrl,
    ImageModel,
    AudioUrl,
    AudioModel,
    AudioVoice,
    Agent,
    Account,
    Model,
    ModelOptions,
    Fast,
    Fallbacks,
    SelfFallbacks,
    Folder,
    Approvals,
    Notify,
    Computer,
    Team,
    Network,
    Assistants,
    Color,
    Shape,
    Connectors,
    Skills,
}

pub const FIELDS: [Field; 34] = [
    Field::Name,
    Field::Instructions,
    Field::Check,
    Field::Soul,
    Field::Persona,
    Field::Heartbeat,
    Field::Background,
    Field::Saver,
    Field::DesignSystem,
    Field::DesignProject,
    Field::Provider,
    Field::ImageUrl,
    Field::ImageModel,
    Field::AudioUrl,
    Field::AudioModel,
    Field::AudioVoice,
    Field::Agent,
    Field::Account,
    Field::Model,
    Field::ModelOptions,
    Field::Fast,
    Field::Fallbacks,
    Field::SelfFallbacks,
    Field::Folder,
    Field::Approvals,
    Field::Notify,
    Field::Computer,
    Field::Team,
    Field::Network,
    Field::Assistants,
    Field::Color,
    Field::Shape,
    Field::Connectors,
    Field::Skills,
];

pub struct Toggle {
    pub id: String,
    pub name: String,
    pub on: bool,
}

#[allow(clippy::struct_excessive_bools, reason = "independent bot settings and save state")]
pub struct Form {
    pub bot_id: String,
    pub name: Editor,
    pub instructions: Editor,
    /// What the user writes about how the bot works: check before done, soul, persona, heartbeat, background
    /// model (see [`Field::slot`]).
    pub character: [Editor; 5],
    /// `None`: the host has no saver.
    pub saver: Option<bool>,
    pub backend: String,
    pub account: Option<String>,
    pub account_scope: String,
    pub accounts: Option<Vec<(String, String)>>,
    pub account_busy: bool,
    pub model: Editor,
    /// Model settings (effort, fast…) and the model they were picked for.
    pub model_options: (String, BTreeMap<String, String>),
    pub fast: bool,
    /// Agents that carry on, in order, when the bot's own can't answer.
    pub fallbacks: Vec<crate::store::Fallback>,
    pub self_fallbacks: bool,
    pub cwd: String,
    pub auto: bool,
    pub notify: bool,
    pub computer: bool,
    /// `None`: the host has no Manage the team.
    pub manage_team: Option<bool>,
    /// `None`: the host has no per-bot network switches.
    pub offered_to_network: Option<bool>,
    pub reachable_by_assistants: Option<bool>,
    pub color: usize,
    pub shape: usize,
    /// Index into "None" followed by the host's design systems (`crate::design::SYSTEMS`).
    pub design: usize,
    /// The design system it had when opened; kept when the form only changes other fields, so a
    /// system the terminal can't list (an imported one) isn't cleared by accident.
    pub design_original: Option<String>,
    /// Whether left/right changed `design`.
    pub design_touched: bool,
    /// The `OpenDesign` project its visual work reads (empty: none).
    pub project: Editor,
    /// This bot's own image and audio providers (else the computer's).
    pub provider: bool,
    /// Its image endpoint and model (see [`Field::ImageUrl`]).
    pub image: [Editor; 2],
    /// Its audio endpoint, model and voice (see [`Field::AudioUrl`]).
    pub audio: [Editor; 3],
    /// What the computer's providers hold, as placeholders: image URL and model, then audio URL, model and voice.
    pub provider_defaults: [String; 5],
    /// Names the form in the replies that fill the provider placeholders.
    pub provider_scope: String,
    /// The design projects shared on this computer that this bot reads, by name (`designProjectsShared`).
    /// Read-only: the desktop app shares them; the form names them beside its `OpenDesign` project.
    pub shared: Vec<String>,
    pub connectors: Vec<Toggle>,
    pub skills: Vec<Toggle>,
    pub field: usize,
    /// Cursor inside the connector / skill toggles, the model options or the fallbacks.
    pub sub: usize,
    pub error: Option<String>,
    pub saving: bool,
    /// The settings as opened, to tell edits apart.
    pub opened: serde_json::Value,
}

impl Field {
    /// Where a text field of the bot's character keeps its editor in [`Form::character`].
    pub fn slot(self) -> Option<usize> {
        match self {
            Self::Check => Some(0),
            Self::Soul => Some(1),
            Self::Persona => Some(2),
            Self::Heartbeat => Some(3),
            Self::Background => Some(4),
            _ => None,
        }
    }

    /// Whether Shift+Enter starts a new line in it.
    pub fn multiline(self) -> bool {
        matches!(self, Self::Instructions | Self::Soul | Self::Persona | Self::Heartbeat)
    }
}

impl Form {
    pub fn current(&self) -> Field {
        FIELDS[self.field]
    }

    /// Whether `field` shows with the settings as they are (a bot's own provider fields only when it has one).
    pub fn visible(&self, field: Field) -> bool {
        match field {
            Field::ImageUrl | Field::ImageModel | Field::AudioUrl | Field::AudioModel | Field::AudioVoice => {
                self.provider
            }
            _ => true,
        }
    }

    /// The index of the field `d` fields away from this one, skipping what isn't shown.
    pub fn step(&self, d: isize) -> usize {
        let mut i = self.field;
        for _ in 0..FIELDS.len() {
            i = cycle(i, d, FIELDS.len());
            if self.visible(FIELDS[i]) {
                break;
            }
        }
        i
    }

    /// The text editor behind `field`, when it is one.
    pub fn editor_mut(&mut self, field: Field) -> Option<&mut Editor> {
        match field {
            Field::Name => Some(&mut self.name),
            Field::Instructions => Some(&mut self.instructions),
            Field::Model => Some(&mut self.model),
            Field::DesignProject => Some(&mut self.project),
            Field::ImageUrl => Some(&mut self.image[0]),
            Field::ImageModel => Some(&mut self.image[1]),
            Field::AudioUrl => Some(&mut self.audio[0]),
            Field::AudioModel => Some(&mut self.audio[1]),
            Field::AudioVoice => Some(&mut self.audio[2]),
            other => other.slot().map(|slot| &mut self.character[slot]),
        }
    }

    /// The settings picked for the model now in the field; another model has none yet.
    pub fn model_options(&self) -> Option<&BTreeMap<String, String>> {
        (self.model_options.0 == self.model.text.trim()).then_some(&self.model_options.1)
    }

    /// The design system picked in `design`, when it isn't None.
    pub fn design_system(&self) -> Option<&'static crate::design::System> {
        self.design.checked_sub(1).and_then(|i| crate::design::SYSTEMS.get(i))
    }

    /// The system to show: the picked built-in, the imported one the form opened with, or None.
    pub fn design_label(&self) -> Option<&str> {
        self.design_system()
            .map(|system| system.name)
            .or_else(|| (!self.design_touched).then_some(self.design_original.as_deref()).flatten())
    }

    /// The system to save: the picked one once the field was touched, else the one it opened with.
    pub fn design_value(&self) -> Option<String> {
        if self.design_touched {
            self.design_system().map(|system| system.id.to_owned())
        } else {
            self.design_original.clone()
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GroupField {
    Name,
    About,
    DesignSystem,
    Bots,
}

impl GroupField {
    /// The field after this one; a new group has no About (it is written afterwards, in the editor).
    pub(super) fn next(self, about: bool) -> Self {
        match self {
            Self::Name if about => Self::About,
            Self::Name | Self::About => Self::DesignSystem,
            Self::DesignSystem => Self::Bots,
            Self::Bots => Self::Name,
        }
    }

    pub(super) fn prev(self, about: bool) -> Self {
        match self {
            Self::Name => Self::Bots,
            Self::Bots => Self::DesignSystem,
            Self::DesignSystem if about => Self::About,
            Self::DesignSystem | Self::About => Self::Name,
        }
    }
}

/// Create a group chat, or rename one and change who's in it.
pub struct GroupForm {
    /// The group being edited; `None` creates one.
    pub group_id: Option<String>,
    pub name: Editor,
    /// What the group is for; sent as `description`, shown to its members. Edited only:
    /// a new group starts without one.
    pub about: Editor,
    /// The design system its members inherit; 0 is None, then the built-in systems.
    pub design: usize,
    /// The system it had when opened, kept when the field isn't touched (an imported one).
    pub design_original: Option<String>,
    /// Whether left/right changed `design`.
    pub design_touched: bool,
    /// Picked bot ids, in the order they were picked.
    pub members: Vec<String>,
    pub field: GroupField,
    pub cursor: usize,
    pub error: Option<String>,
    pub saving: bool,
}

impl GroupForm {
    /// The design system picked in `design`, when it isn't None.
    pub fn design_system(&self) -> Option<&'static crate::design::System> {
        self.design.checked_sub(1).and_then(|i| crate::design::SYSTEMS.get(i))
    }

    /// The system to show: the picked built-in, the imported one the form opened with, or None.
    pub fn design_label(&self) -> Option<&str> {
        self.design_system()
            .map(|system| system.name)
            .or_else(|| (!self.design_touched).then_some(self.design_original.as_deref()).flatten())
    }

    /// The system to save: the picked one once the field was touched, else the one it opened with.
    pub fn design_value(&self) -> Option<String> {
        if self.design_touched {
            self.design_system().map(|system| system.id.to_owned())
        } else {
            self.design_original.clone()
        }
    }
}

/// The pair-a-phone sheet's code: on its way, shown (its pairing link), or why none came.
pub enum PairCode {
    Loading,
    Ready(String),
    Failed(String),
}

pub enum Overlay {
    Replies(super::replies::Replies),
    Attention(Box<super::attention::Inbox>),
    Outline(Box<super::outline::Outline>),
    Branches(Box<super::branches::Branches>),
    BranchChat(Box<super::branches::BranchChat>),
    /// One of the user's own messages, its versions and its diff (`E`).
    MessageEdit(Box<super::message_edit::MessageEdit>),
    /// The reply a person types for a thread of its own (`t`).
    ThreadReply(Box<super::message_edit::ThreadReply>),
    /// The project's prompt templates (`/template`).
    Templates(Box<super::templates::Templates>),
    Channels(Box<super::ChannelsSheet>),
    Beliefs(Box<super::BeliefsSheet>),
    Proposals(Box<super::ProposalsSheet>),
    Computer(Box<super::super::manage::computer::ComputerSheet>),
    McpTools(Box<super::super::manage::mcp_tools::McpToolsSheet>),
    RosterTools,
    /// One search across the computer (⌘P/Ctrl+P).
    Palette(Box<super::Palette>),
    /// A draft another device changed while this terminal had newer text.
    DraftConflict(DraftConflict),
    Goto(Goto),
    Help(Editor),
    LeadAgent(usize),
    Confirm(Confirm),
    NewBot(NewBot),
    Folder(FolderPicker),
    Form(Box<Form>),
    Group(GroupForm),
    /// How far its list is scrolled.
    Usage(usize),
    Pair(PairCode),
    Memory(MemorySheet),
    MemoryWorkbench(Box<super::super::manage::MemoryWorkbench>),
    Documents(Box<DocumentSheet>),
    /// A read-only conversation between two bots.
    BotChat(BotChatSheet),
    Routines(RoutineList),
    RoutineCalendar(super::super::manage::RoutineCalendar),
    RoutineTools(super::super::manage::RoutineTools),
    Flow(Box<FlowSheet>),
    Routine(Box<RoutineForm>),
    Library(Library),
    /// The OpenDesign studio overview, read-only.
    Studio(super::super::manage::Studio),
    /// The design projects shared on this computer, read-only.
    DesignProjects(super::super::manage::DesignProjects),
    BrandKits(super::super::manage::BrandKits),
    /// The services this computer runs, read-only.
    Services(super::super::manage::Services),
    Privacy(super::super::manage::Privacy),
    SecurityCenter(super::super::manage::SecurityCenter),
    /// Codync Cloud: the plan, its cloud computer and limits, read-only.
    Subscription(super::super::manage::Subscription),
    /// Extension health: connectors, vault references, plugins and adapters.
    Health(super::super::manage::Health),
    /// Export an account file, or preview and import one.
    AccountArchive(super::super::manage::AccountArchive),
    /// Encrypted cloud backups: schedule, run, restore and the recovery code.
    Backup(super::super::manage::Backup),
    /// The team: control room, tasks, handoffs and roles.
    Team(super::super::manage::Team),
    /// The collections an artifact belongs to, over its Library.
    Collections(CollectionPicker),
    /// The review inbox: artifacts waiting for the user's look, over the bot's pages.
    Review(super::super::manage::Review),
    /// A deck, slide by slide, over its Library.
    Deck(super::super::manage::Deck),
    /// An artifact's saved versions, over its Library.
    Versions(super::super::manage::Versions),
    /// An artifact's public links, over its Library or deck.
    PublicLinks(super::super::manage::PublicLinks),
    /// An artifact's anchored comments, over its Library.
    Comments(super::super::manage::Comments),
    Market(Box<Market>),
    Agent(AgentSetup),
    Fields(Box<Fields>),
    Skill(SkillSheet),
    /// A plugin's manifest and the owner's verdict.
    Plugin(super::super::manage::PluginSheet),
    /// The image prompt catalog (`designPrompts`).
    Prompts(super::super::manage::Prompts),
    Analytics(AnalyticsSheet),
    /// Report a problem: what will be sent, the person's consent, and the reports kept here.
    Report(super::super::manage::ReportSheet),
    Network(Box<NetworkSheet>),
    /// A bot's approval rules.
    Rules(Box<super::rules::RulesSheet>),
    /// The computer's notification rules, quiet hours and daily summary.
    Notifications(Box<super::super::manage::NotifySheet>),
    /// Event webhooks: each address, its kinds and its last delivery.
    Webhooks(super::super::manage::Webhooks),
    /// What the next daily summary will send.
    DigestPreview(super::super::manage::DigestPreviewView),
    /// One device's own channel, summary and quiet window.
    DeviceRules(Box<super::super::manage::DeviceRulesSheet>),
    /// Work this terminal wrote while the computer was away, that the computer couldn't apply.
    OfflineConflicts(Box<super::super::manage::OfflineConflictSheet>),
    /// "Always allow" on a card: the rule to keep, to edit.
    Always(Box<super::always::AlwaysSheet>),
}

pub struct Toast {
    pub text: String,
    pub need: bool,
    pub until: Instant,
}

#[derive(Clone)]
pub enum Click {
    LeadAgent,
    Bot(String),
    Option {
        entry: String,
        option: String,
    },
    Filter(usize),
    Composer,
    /// The working line: unfolds or folds the turn's steps.
    Steps,
    /// A bot-message row (entry id): opens the conversation.
    BotChat(String),
}

#[derive(Default)]
pub struct Hits {
    pub roster: Rect,
    pub chat: Rect,
    pub trace: Rect,
    pub clicks: Vec<(Rect, Click)>,
}
