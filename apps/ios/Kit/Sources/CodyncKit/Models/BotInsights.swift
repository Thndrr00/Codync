import Foundation

/// A read-only summary of one bot, computed by the host from its own data and the bdots helpers.
public struct BotInsights: Decodable, Sendable {
    public let botId: String
    public let description: String
    public let model: String
    public let provider: String?
    public let recentWork: [String]
    public let activity: InsightActivity
    public let health: InsightHealth
    public let profile: InsightProfile
    public let week: InsightWeek
    public let routineSummary: InsightRoutineSummary
    public let library: InsightLibrary
    public let trust: InsightTrust
    public let resilience: InsightResilience
    public let identity: InsightIdentity
    public let connectors: InsightConnectors
    public let tuning: InsightTuning
    public let memory: InsightMemory
    public let workspace: InsightWorkspace
    public let session: InsightSession
    public let advice: InsightAdvice
    public let digest: InsightDigest
    public let timezone: InsightTimezone
    public let approvals: InsightApprovals
    public let failures: InsightFailures
    public let conversation: InsightConversation
    public let agent: InsightAgentProfile
    public let fresh: InsightFresh
    public let prompts: InsightPrompts
    public let directory: InsightDirectory
    public let blocks: InsightBlocks
    public let access: InsightAccess
    public let dictation: InsightDictation
    public let liveness: InsightLiveness
    public let context: InsightContext
    public let opendots: InsightOpenDots
    public let openbot: InsightOpenBot
    public let agenteschat: InsightAgentesChat
    public let textfmt: InsightTextFmt
    public let localfmt: InsightLocalFmt
    public let markdown: InsightMarkdown
    public let notify: InsightNotify
    public let mailtext: InsightMailText
    public let connstate: InsightConnState
    public let eval: InsightEval
    public let search: InsightSearch
    public let appearance: InsightAppearance
    public let quota: InsightQuota
    public let i18n: InsightI18n
    public let stream: InsightStream
    public let blueprint: InsightBlueprint
    public let review: InsightReview
    public let history: InsightHistory
    public let apierror: InsightApiError
    public let memoryctx: InsightMemoryCtx
    public let searchextra: InsightSearchExtra
    public let evalextra: InsightEvalExtra
    public let connextra: InsightConnExtra
    public let shortcuts: InsightShortcuts
    public let palette: InsightPalette
    public let picker: InsightPicker
    public let contextselect: InsightContextSelect
    public let mdtables: InsightMdTables
    public let contextpin: InsightContextPin
    public let verify: InsightVerify
    public let autofill: InsightAutofill
    public let rrule: InsightRrule
    public let iteration: InsightIteration
    public let approvalrules: InsightApprovalRules
    public let brainpicker: InsightBrainPicker
    public let engine: InsightEngine
    public let accounts: InsightAccounts
    public let plans: InsightPlans
    public let providers: InsightProviders
    public let avatar: InsightAvatar
    public let secretcleanup: InsightSecretCleanup
    public let toolreplay: InsightToolReplay
    public let vault: InsightVault
    public let devices: InsightDevices
    public let noai: InsightNoAi
    public let missions: InsightMissions
    public let cmdpolicy: InsightCmdPolicy
    public let router: InsightRouter
    public let modelprefs: InsightModelPrefs
    public let botstore: InsightBotStore
    public let promptactions: InsightPromptActions
    public let csiterm: InsightCsiTerm
    public let plugins: InsightPlugins
    public let service: InsightService
    public let draftstash: InsightDraftStash
    public let layout: InsightLayout
    public let channelaccess: InsightChannelAccess
    public let work: InsightWork
    public let contextblocks: InsightContextBlocks
    public let toollabels: InsightToolLabels
    public let mail: InsightMail
    public let media: InsightMedia
    public let replypolicy: InsightReplyPolicy
    public let notices: InsightNotices
    public let github: InsightGithub
    public let aurora: InsightAurora
    public let whatsapp: InsightWhatsapp
    public let coucoumail: InsightCoucouMail
    public let pills: InsightPills
    public let coucoushortcuts: InsightCoucouShortcuts
    public let islandlayout: InsightIslandLayout
    public let recap: InsightRecap
    public let whatsnew: InsightWhatsNew
    public let mochidesktop: InsightMochiDesktop
    public let spotify: InsightSpotify
    public let anim: InsightAnim
    public let closed: InsightClosed
    public let plan: InsightPlan
    public let diff: InsightDiff
    public let launch: InsightLaunch
    public let state: InsightState
    public let phonechat: InsightPhoneChat
    public let updatestate: InsightUpdateState
    public let settingssearch: InsightSettingsSearch
    public let fsm: InsightFsm
    public let hooks: InsightHooks
    public let islandagents: InsightIslandAgents
    public let wardrobe: InsightWardrobe
    public let greeting: InsightGreeting
    public let pillcolors: InsightPillColors
    public let calendar: InsightCalendar
    public let keycombos: InsightKeyCombos
    public let uploadseq: InsightUploadSeq
    public let subscriptions: InsightSubscriptions
    public let sounds: InsightSounds
    public let frames: InsightFrames
    public let sharecard: InsightShareCard
    public let recapphone: InsightRecapPhone
    public let ticker: InsightTicker
    public let minibots: InsightMiniBots
    public let planpills: InsightPlanPills
    public let uploadcanvas: InsightUploadCanvas
    public let fonts: InsightFonts
    public let hubthemes: InsightHubThemes
    public let desktopframes: InsightDesktopFrames
    public let viewrules: InsightViewRules
    public let flow: InsightFlow
    public let integrationcards: InsightIntegrationCards
    public let forgecard: InsightForgeCard
    public let whatsnewview: InsightWhatsNewView
    public let calendardetail: InsightCalendarDetail
    public let liveframes: InsightLiveFrames
    public let appaccounts: InsightAppAccounts
    public let mcpbridge: InsightMcpBridge
    public let pcmaudio: InsightPcmAudio
    public let authreturn: InsightAuthReturn
    public let diffcard: InsightDiffCard
    public let cloudcache: InsightCloudCache
    public let ogg: InsightOgg
    public let mailplan: InsightMailPlan
    public let credit: InsightCredit
    public let analytics: InsightAnalytics
    public let cloudfiles: InsightCloudFiles
    public let cloudpages: InsightCloudPages
    public let appsdir: InsightAppsDir
    public let devicelogin: InsightDeviceLogin
    public let mochigeometry: InsightMochiGeometry
    public let cloudexport: InsightCloudExport
    public let appupdate: InsightAppUpdate
    public let updateresume: InsightUpdateResume
    public let characters: InsightCharacters
    public let agentinput: InsightAgentInput
    public let agentsetup: InsightAgentSetup
    public let botscreens: InsightBotScreens
    public let backups: InsightBackups
    public let backupfile: InsightBackupFile
    public let botbundle: InsightBotBundle
    public let telegramshared: InsightTelegram
    public let agentcursor: InsightAgentCursor
    public let acpregistry: InsightAcpRegistry
    public let skilllibrary: InsightSkillLibrary
    public let filestore: InsightFileStore
    public let planlimits: InsightPlanLimits
    public let loginscopes: InsightLoginScopes
    public let osnotices: InsightOsNotices
    public let phonepush: InsightPhonePush
    public let usagelogs: InsightUsageLogs
    public let usagedb: InsightUsageDb
    public let usagesources: InsightUsageSources
    public let chatgoals: InsightChatGoals
    public let handoffs: InsightHandoffs
    public let todaydigest: InsightTodayDigest
    public let docmake: InsightDocMake
    public let worknotes: InsightWorkNotes
    public let docsheets: InsightDocSheets
    public let sidethreads: InsightSideThreads
    public let slidelayout: InsightSlideLayout
    public let docblocks: InsightDocBlocks
    public let voicetext: InsightVoiceText
    public let msgsearch: InsightMessageSearch
    public let agentprofiles: InsightAgentProfiles
    public let teachsteps: InsightTeach
    public let freeday: InsightFreeDay
    public let tailnet: InsightTailnet
    public let powerlid: InsightPowerLid
    public let inputsteps: InsightInputSteps
    public let mcpremote: InsightMcpRemote
    public let composio: InsightComposio
    public let computerrules: InsightComputerRules
    public let storage: InsightStorage
    public let groups: InsightGroups
    public let focusedwindow: InsightFocusedWindow
    public let agentupdates: InsightAgentUpdates
    public let directapps: InsightDirectApps
    public let pairgrants: InsightPairGrants
    public let outsideapi: InsightOutsideApi
    public let linkedcomputer: InsightLinkedComputer
    public let screencontrol: InsightScreenControl
    public let windowrows: InsightWindowRows
    public let memoryembed: InsightMemoryEmbed
    public let modelcatalog: InsightModelCatalog
    public let globaldefaults: InsightGlobalDefaults
    public let dictationflow: InsightDictationFlow
    public let voicefollow: InsightVoiceFollowup
    public let releasepick: InsightReleasePick
    public let focusclock: InsightFocusClock
    public let dictationkeys: InsightDictationKeys
    public let pillsessions: InsightPillSessions
    public let dictationstats: InsightDictationStats
    public let dictationlanes: InsightDictationLanes
    public let echofilter: InsightEchoFilter
    public let mailtriage: InsightMailTriage
    public let islandplacement: InsightIslandPlacement
    public let focusdisplay: InsightFocusDisplay
    public let voicepick: InsightVoicePick
    public let linkadmission: InsightLinkAdmission
    public let linkprotocol: InsightLinkProtocol
    public let sessionboard: InsightSessionBoard
    public let turnend: InsightTurnEnd
    public let wakephrase: InsightWakePhrase
    public let energyvad: InsightEnergyVad
    public let transcriptlog: InsightTranscriptLog
    public let entityresolve: InsightEntityResolve
    public let voiceintents: InsightVoiceIntents
    public let captionbox: InsightCaptionBox
    public let questionqueue: InsightQuestionQueue
    public let approvalqueue: InsightApprovalQueue
    public let shortcutspecs: InsightShortcutSpecs
    public let workstreak: InsightWorkStreak
    public let claudehost: InsightClaudeHost
    public let launchscript: InsightLaunchScript
    public let settingsfile: InsightSettingsFile
    public let contributions: InsightContributions
    public let pulseevents: InsightPulseEvents
    public let phoneinstructions: InsightPhoneInstructions
    public let notebuilder: InsightNoteBuilder
    public let stripebalance: InsightStripeBalance
    public let nowplayingbar: InsightNowPlayingBar
    public let clipboardpaste: InsightClipboardPaste
    public let inboxsweep: InsightInboxSweep
    public let cryptoquotes: InsightCryptoQuotes
    public let portfolio: InsightPortfolio
    public let spotlightindex: InsightSpotlightIndex
    public let turnarchive: InsightTurnArchive
    public let agentbackdrop: InsightAgentBackdrop
    public let servicedetail: InsightServiceDetail
    public let servicesnapshot: InsightServiceSnapshot
    public let phonenotify: InsightPhoneNotify
    public let liveactivity: InsightLiveActivity
    public let notesummary: InsightNoteSummary
    public let notecorrect: InsightNoteCorrect
    public let flowhistory: InsightFlowHistory
    public let cleanup: InsightCleanup
    public let insightbars: InsightChartBars
    public let flowsettings: InsightFlowSettings
    public let dictionary: InsightDictionary
    public let mochitroupe: InsightMochiTroupe
    public let pillframe: InsightPillFrame
    public let modeldownload: InsightModelDownload
    public let flowlanguages: InsightFlowLanguages
    public let voicemail: InsightVoiceMail
    public let voicetopics: InsightVoiceTopics
    public let voiceanswer: InsightVoiceAnswer
    public let voicesettings: InsightVoiceSettings
    public let turnsnapshot: InsightTurnSnapshot
    public let voiceparse: InsightVoiceParse
    public let voiceweb: InsightVoiceWeb
    public let whatsappgateway: InsightWhatsappGateway
    public let whatsapprest: InsightWhatsappRest
    public let hubpages: InsightHubPages
    public let phoneactions: InsightPhoneActions
    public let chatpull: InsightChatPull
    public let applinks: InsightAppLinks
    public let typescale: InsightTypeScale
    public let picturezoom: InsightPictureZoom
    public let humancheck: InsightHumanCheck
    public let messagereceipts: InsightMessageReceipts
    public let chatlook: InsightChatLook
    public let wallpaper: InsightWallpaper
    public let canvascamera: InsightCanvasCamera
    public let sheetcamera: InsightSheetCamera
    public let serverplaces: InsightServerPlaces
    public let conversations: InsightConversations
    public let skyfield: InsightSkyField
    public let canvasboard: InsightCanvasBoard
    public let livetalk: InsightLiveTalk
    public let fileview: InsightFileView
    public let slidedeck: InsightSlideDeck
    public let calendarpager: InsightCalendarPager
    public let connectorgallery: InsightConnectorGallery
    public let vaultshelf: InsightVaultShelf
    public let routineboard: InsightRoutineBoard
    public let settingsboard: InsightSettingsBoard
    public let chatrows: InsightChatRows
    public let yousky: InsightYouSky
    public let dashboardboard: InsightDashboardBoard
    public let videocontrols: InsightVideoControls
    public let issueboard: InsightIssueBoard
    public let voicegesture: InsightVoiceGesture
    public let codesessions: InsightCodeSessions
    public let screenviewport: InsightScreenViewport
    public let memberinvites: InsightMemberInvites
    public let dockplaces: InsightDockPlaces
    public let reminders: InsightReminders
    public let wiki: InsightWiki
    public let constellation: InsightConstellation
    public let accountform: InsightAccountForm
    public let colorpick: InsightColorPick
    public let agentedit: InsightAgentEdit
    public let dashboardkinds: InsightDashboardKinds
    public let teamboard: InsightTeamBoard
    public let sheetedit: InsightSheetEdit
    public let devicenotices: InsightDeviceNotices
    public let presence: InsightPresence
    public let docedit: InsightDocEdit
    public let liveroom: InsightLiveRoom
    public let liveroutes: InsightLiveRoutes
    public let toolreview: InsightToolReview
    public let chatpeek: InsightChatPeek
    public let waitingnow: InsightWaitingNow
    public let authinvites: InsightAuthInvites
    public let chatsarrange: InsightChatsArrange
    public let teamlines: InsightTeamLines
    public let signinsteps: InsightSignInSteps
    public let pickersections: InsightPickerSections
    public let missiontrack: InsightMissionTrack
    public let pixelstrips: InsightPixelStrips
    public let importphone: InsightImportPhone
    public let taskmanager: InsightTaskManager
    public let approvalcard: InsightApprovalCard
    public let artifacts: InsightArtifacts
    public let liveblocks: InsightLiveBlocks
    public let fencedblocks: InsightFencedBlocks
    public let billingplans: InsightBillingPlans
    public let appshell: InsightAppShell
    public let chatnotices: InsightChatNotices
    public let storagescopes: InsightStorageScopes
    public let chatreach: InsightChatReach
    public let chatcomposer: InsightChatComposer
    public let usagelimits: InsightUsageLimits
    public let approvalwords: InsightApprovalWords
    public let errorfacts: InsightErrorFacts
    public let machinesetup: InsightMachineSetup
    public let listslimits: InsightListsLimits
    public let auditrows: InsightAuditRows
    public let skilllinks: InsightSkillLinks
    public let computerentry: InsightComputerEntry
    public let clientvitals: InsightClientVitals
    public let accesslevels: InsightAccessLevels
    public let appclients: InsightAppClients
    public let agentwork: InsightAgentWork
    public let agentowners: InsightAgentOwners
    public let approvalreview: InsightApprovalReview
    public let machineoutages: InsightMachineOutages
    public let routineview: InsightRoutineView
    public let deletion: InsightDeletion
    public let computerqueue: InsightComputerQueue
    public let agentbrain: InsightAgentBrain
    public let longwork: InsightLongWork
    public let righthand: InsightRightHand
    public let onboarding: InsightOnboarding
    public let rolesmatrix: InsightRolesMatrix
    public let audience: InsightAudienceView
    public let timeline: InsightTimeline
    public let threadranges: InsightThreadRanges
    public let voicenotes: InsightVoiceNotes
    public let quotepassages: InsightQuotePassages
    public let channelrefs: InsightChannelRefs
    public let linkpills: InsightLinkPills
    public let msgmarks: InsightMessageMarks
    public let consultations: InsightConsultations
    public let chartspec: InsightChartSpec
    public let choicecards: InsightChoiceCards
    public let recents: InsightRecents
    public let msglength: InsightMessageLength
    public let scopegroups: InsightScopeGroups
    public let guards: InsightGuards
    public let tablecells: InsightTableCells
    public let msrefs: InsightMessageRefs
    public let retries: InsightRetries
    public let routines: [InsightRoutine]
    public let usage: InsightUsage
    public let skills: InsightSkills
}

/// A host-computed eval metrics summary from the child-agent port.
public struct InsightEvalExtra: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let lines: Int
    public let code: Int
    public let median: Int
    public let p90: Int
    public let over1k: Int
    public let over2k: Int
    public let skip: Bool
    public let module: String
    public let verdicts: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed connection selection summary from the child-agent port.
public struct InsightConnExtra: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let channels: [String]
    public let providers: [String]
    public let selected: Int
    public let rows: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed input recording summary.
public struct InsightInputSteps: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let steps: Int
    public let typed: String
    public let count: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed remote MCP connector summary.
public struct InsightMcpRemote: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let servers: Int
    public let tools: Int
    public let signedIn: Int
    public let secure: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed Composio connection summary.
public struct InsightComposio: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let signedIn: Bool
    public let tools: Int
    public let text: String
    public let failed: Bool
    public let expiresAt: Int?
    public let summary: [InsightSummaryRow]
}

/// A host-computed computer-use summary.
public struct InsightComputerRules: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let actions: Int
    public let browsers: Int
    public let app: String
    public let masked: String
    public let line: String
    public let wait: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed storage summary.
public struct InsightStorage: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let spaces: Int
    public let stale: Int
    public let kept: Int
    public let freed: String
    public let share: Int
    public let sweep: String
    public let cleaned: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed group room summary.
public struct InsightGroups: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let members: Int
    public let mentions: Int
    public let answering: Int
    public let lead: String
    public let paused: Bool
    public let tile: Int
    public let preview: String
    public let reply: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the window in front.
public struct InsightFocusedWindow: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let app: String
    public let title: String
    public let own: Bool
    public let answer: Int
    public let apps: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of agent CLI updates.
public struct InsightAgentUpdates: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let agents: Int
    public let available: Int
    public let current: String
    public let latest: String
    public let kind: String
    public let via: String
    public let source: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of apps on their own servers.
public struct InsightDirectApps: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let apps: Int
    public let open: Int
    public let tools: Int
    public let ranked: Int
    public let best: String
    public let owned: String
    public let slug: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the pairing grants taken.
public struct InsightPairGrants: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let kept: Int
    public let cap: Int
    public let full: Int
    public let left: String
    public let refused: Bool
    public let soonest: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the API reached from outside.
public struct InsightOutsideApi: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let keys: Int
    public let mcp: Bool
    public let tailscale: Bool
    public let isPublic: Bool
    public let url: String
    public let hint: String
    public let hash: String
    public let idle: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the linked computer.
public struct InsightLinkedComputer: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let linked: Bool
    public let name: String
    public let since: Int
    public let allowed: Int
    public let kind: String
    public let inside: Bool
    public let max: Int
    public let refused: Bool
    public let inbox: String
    public let file: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of who has the live view's control.
public struct InsightScreenControl: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let held: Bool
    public let mine: Bool
    public let canTake: Bool
    public let via: String
    public let left: Int
    public let idle: Int
    public let refused: Bool
    public let text: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what a bot has read of a window.
public struct InsightWindowRows: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let rows: Int
    public let known: Int
    public let changes: Int
    public let max: Int
    public let text: String
    public let line: String
    public let shown: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the memory's vectors.
public struct InsightMemoryEmbed: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let dims: Int
    public let tokens: Int
    public let mask: Int
    public let similarity: Int
    public let ranked: Int
    public let preview: String
    public let kind: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of an agent's model catalog.
public struct InsightModelCatalog: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let models: Int
    public let batches: Int
    public let stale: Bool
    public let defaultModel: String?
    public let route: String
    public let line: String
    public let version: String?
    public let own: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what a bot takes from the settings.
public struct InsightGlobalDefaults: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let follows: Int
    public let fields: Int
    public let sameModel: Bool
    public let mode: String
    public let provider: String
    public let kept: Int
    public let dropped: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what a dictation does to its words.
public struct InsightDictationFlow: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let words: Int
    public let rate: Int
    public let saved: Double
    public let streak: Int
    public let snippets: Int
    public let short: String
    public let line: String
    public let text: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of relative voice follow-ups.
public struct InsightVoiceFollowup: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let last: String
    public let reversible: String?
    public let repeat: String?
    public let undo: String?
    public let leads: Int
    public let remembered: Int
    public let targets: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the release to offer.
public struct InsightReleasePick: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let version: String
    public let current: String
    public let newer: Bool
    public let headlineText: String?
    public let size: Int
    public let canReplace: Bool
    public let announced: Bool
    public let host: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the work/rest countdown.
public struct InsightFocusClock: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let phase: String
    public let paused: Bool
    public let clock: String
    public let left: Int?
    public let work: Int
    public let rest: Int
    public let stretched: Bool
    public let pausedClock: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the push-to-talk key.
public struct InsightDictationKeys: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let phase: String
    public let active: Bool
    public let hold: Double
    public let doubleTap: Double
    public let locked: String
    public let down: String
    public let problem: String
    public let bands: Int
    public let bins: Int
    public let modifier: Int?
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the sessions behind one card.
public struct InsightPillSessions: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let live: Int
    public let working: Int
    public let scope: String
    public let card: String
    public let owner: String?
    public let silence: Int
    public let turnSilence: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of dictation statistics by period.
public struct InsightDictationStats: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let period: String
    public let label: String
    public let days: Int?
    public let words: Int
    public let wordsText: String
    public let dictations: Int
    public let saved: String
    public let apps: Int
    public let topApp: String?
    public let topShare: Int?
    public let next: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of multi-language dictation.
public struct InsightDictationLanes: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let lanes: Int
    public let automatic: Int
    public let best: String?
    public let confidence: Double
    public let chosen: Bool
    public let text: String
    public let listen: Bool
    public let joined: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what came from the speakers.
public struct InsightEchoFilter: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let kept: Int
    public let removed: Int
    public let lag: Int?
    public let gain: Double?
    public let frames: Int
    public let margin: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the mail triage.
public struct InsightMailTriage: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let action: String?
    public let reason: String?
    public let junk: String?
    public let banned: String?
    public let vip: String?
    public let needsText: Bool
    public let query: [Int]
    public let matched: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what the focus timer says.
public struct InsightFocusDisplay: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let phase: String
    public let paused: Bool
    public let pill: String
    public let banner: String?
    public let stale: String?
    public let percent: Int
    public let pausedLine: String
    public let polling: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of which system voice speaks.
public struct InsightVoicePick: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let voice: String?
    public let gender: String?
    public let quality: String
    public let count: Int
    public let available: Bool
    public let label: String?
    public let usable: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of who may open a link.
public struct InsightLinkAdmission: Decodable, Sendable {
    public struct Ticket: Decodable, Sendable {
        public let address: String
        public let stranger: Bool
        public let wait: Int
        public let label: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let slots: Int
    public let free: Int
    public let strangers: Int
    public let strangersFree: Int
    public let known: String
    public let pressure: String
    public let hurried: Bool
    public let firstWait: String?
    public let perAddress: Int
    public let refused: Bool
    public let full: Bool
    public let admitLine: String
    public let ticket: Ticket?
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of how long to wait before trying again: reconnect steps, busy retries and the pacer.
public struct InsightRetries: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let base: Int
        public let cap: Int
        public let healthy: Int
        public let busy: Int
        public let restart: Int
        public let delayCap: Int
    }
    public struct Reasons: Decodable, Sendable {
        public let reason: String
        public let from: Int?
        public let cap: Int?
        public let none: Int?
        public let missing: Int?
    }
    public struct Pacer: Decodable, Sendable {
        public let first: Bool
        public let second: Bool
        public let queued: Bool
        public let released: Bool
        public let after: Bool
        public let unknown: Bool
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let steps: [Int]
    public let delays: [Int]
    public let hints: [Int]
    public let reasons: Reasons
    public let kinds: [String]
    public let retry: [Bool?]
    public let waits: [Int]
    public let healthy: [Bool]
    public let pacer: Pacer
    public let line: String
}

/// A host-computed summary of how one message points at another: permalinks, quotes and replies.
public struct InsightMessageRefs: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let excerpt: Int
    }
    public struct Paths: Decodable, Sendable {
        public let channel: String
        public let thread: String
        public let root: String
        public let file: String
        public let latest: String
    }
    public struct FileRef: Decodable, Sendable {
        public let artifact: String
        public let version: Int?
    }
    public struct Links: Decodable, Sendable {
        public let channel: String?
        public let thread: String?
        public let message: String?
        public let remote: Bool
        public let foreign: Bool
        public let bad: Bool
        public let file: FileRef?
        public let api: Int?
    }
    public struct Excerpt: Decodable, Sendable {
        public let short: String
        public let long: Int
    }
    public struct Reply: Decodable, Sendable {
        public let id: String
        public let thread: String?
        public let author: String
        public let authorId: String?
        public let name: String
        public let excerpt: String
        public let media: String?
        public let deleted: Bool
        public let plain: String?
        public let bad: Bool
        public let none: Bool
    }
    public struct Artifact: Decodable, Sendable {
        public let id: String
        public let title: String
    }
    public struct Local: Decodable, Sendable {
        public struct Empty: Decodable, Sendable {}
        public let excerpt: String
        public let media: String?
        public let artifacts: [Artifact]?
        public let bareExcerpt: String
        public let bareMedia: String?
        public let none: Empty
    }
    public struct Checks: Decodable, Sendable {
        public let origin: [Bool]
        public let version: [Int?]
        public let param: [String?]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let paths: Paths
    public let links: Links
    public let keys: [String]
    public let excerpt: Excerpt
    public let reply: Reply
    public let media: [String?]
    public let local: Local
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of a Markdown table: its columns, its cells, its link sites and its clipboard text.
public struct InsightTableCells: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let short: Int
        public let preview: Int
        public let previewed: Bool
    }
    public struct Cell: Decodable, Sendable {
        public let text: String
        public let link: Bool
    }
    public struct Sites: Decodable, Sendable {
        public let github: String?
        public let mobile: String?
        public let web: String?
        public let ftp: String?
        public let bad: String?
        public let name: String
    }
    public struct Kinds: Decodable, Sendable {
        public let link: Bool
        public let nope: Bool
        public let text: String
    }
    public struct Checks: Decodable, Sendable {
        public let cells: [Int]
        public let kinds: Kinds
        public let clean: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let kinds: [String]
    public let read: Cell
    public let links: [Bool]
    public let numbers: [Bool]
    public let counts: [Bool]
    public let sites: Sites
    public let previews: [Bool]
    public let tsv: String
    public let breaks: String
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of safe redirects and links, invitations, and where a sign-in leads.
public struct InsightGuards: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let proofChars: Int
        public let access: String
        public let invitation: String
        public let mail: String
        public let mailParam: String
    }
    public struct Redirects: Decodable, Sendable {
        public let ok: String?
        public let plain: String?
        public let open: String?
        public let decoded: String?
        public let control: String?
        public let backslash: String?
        public let none: String?
        public let web: String?
        public let http: String?
        public let bad: String?
        public let empty: String?
    }
    public struct Proofs: Decodable, Sendable {
        public let mail: String?
        public let token: String?
        public let short: String?
        public let bad: String?
        public let none: String?
    }
    public struct Headers: Decodable, Sendable {
        public let early: [[String]]
        public let none: [[String]]
        public let state: String?
        public let stateNone: String?
    }
    public struct SignIn: Decodable, Sendable {
        public let kind: String
        public let value: String
    }
    public struct Signin: Decodable, Sendable {
        public let path: String
        public let email: String
        public let invite: SignIn?
        public let connect: SignIn?
        public let create: SignIn?
        public let authorize: SignIn?
        public let none: SignIn?
        public let empty: SignIn?
        public let encoded: String
    }
    public struct Landing: Decodable, Sendable {
        public let kind: String
        public let orgId: String?
        public let token: String?
    }
    public struct Workspaces: Decodable, Sendable {
        public let joining: String?
        public let setUp: String?
        public let landing: Landing
        public let studying: Landing
        public let alone: Landing
        public let first: String?
        public let member: String?
        public let none: Bool
    }
    public struct Checks: Decodable, Sendable {
        public let settingUp: [Bool]
        public let ready: [String]
        public let unsafe: [Bool]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let redirects: Redirects
    public let proofs: Proofs
    public let headers: Headers
    public let signin: Signin
    public let workspaces: Workspaces
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of an agent's permissions: the scope groups, their rows and the profile's summary.
public struct InsightScopeGroups: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let builtin: String
        public let access: [String]
    }
    public struct Keys: Decodable, Sendable {
        public let grant: String
        public let builtin: String
        public let safe: String
        public let scope: String
        public let tool: String
        public let name: String
        public let description: String
    }
    public struct Row: Decodable, Sendable {
        public let key: String
        public let label: String
        public let sensitive: Bool
    }
    public struct Group: Decodable, Sendable {
        public let id: String
        public let name: String
        public let note: String
        public let scopes: [Row]
    }
    public struct Custom: Decodable, Sendable {
        public let note: String
        public let plain: String
        public let scopes: [String]
    }
    public struct SummaryRow: Decodable, Sendable {
        public let id: String
        public let granted: String
        public let gated: [String]
    }
    public struct Summary: Decodable, Sendable {
        public let rows: [SummaryRow]
        public let total: Int
        public let granted: Int
        public let connectors: Int
    }
    public struct Checks: Decodable, Sendable {
        public let keys: [String]
        public let plain: [String]
        public let gated: [String]
        public let group: Int
        public let total: Int
        public let connector: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let keys: Keys
    public let brands: [String]
    public let groups: [Group]
    public let custom: Custom
    public let summary: Summary
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of how long a message may be, and how a long one shows.
public struct InsightMessageLength: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let max: Int
        public let near: Double
        public let over: Int
        public let shows: Int
    }
    public struct Sizes: Decodable, Sendable {
        public let counted: Int
        public let tooLong: [Bool]
        public let ratio: [Double]
        public let near: [Bool]
    }
    public struct Text: Decodable, Sendable {
        public let key: String
        public let length: String
        public let max: String
    }
    public struct Texts: Decodable, Sendable {
        public let long: Text
        public let over: String
    }
    public struct Refusal: Decodable, Sendable {
        public let key: String
        public let length: String?
        public let max: String?
        public let fix: String
    }
    public struct Fixed: Decodable, Sendable {
        public let length: String?
        public let fix: String
    }
    public struct Long: Decodable, Sendable {
        public let clipped: Int?
        public let whole: Bool
        public let again: Bool
    }
    public struct Answers: Decodable, Sendable {
        public let afterMine: [String]
        public let allMine: [String]
        public let allTheirs: [String]
        public let empty: Int
        public let is: [Bool]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let sizes: Sizes
    public let joined: String
    public let plain: String
    public let formatted: String
    public let texts: Texts
    public let refusal: Refusal?
    public let fixed: Fixed?
    public let other: Bool
    public let long: Long
    public let shown: [String]
    public let answers: Answers
    public let line: String
}

/// A host-computed summary of where I was lately: the places, their visits, and the DMs the sidebar lists.
public struct InsightRecents: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let emptyDmMs: Int
        public let toldMax: Int
    }
    public struct Where: Decodable, Sendable {
        public let key: String
        public let name: String?
    }
    public struct Place: Decodable, Sendable {
        public let kind: String
        public let name: String
        public let `where`: Where
        public let did: String
        public let face: String?
        public let visit: String
        public let wereAt: String
    }
    public struct Target: Decodable, Sendable {
        public let to: String
        public let param: String
        public let path: String
    }
    public struct Bad: Decodable, Sendable {
        public let none: Int
        public let nope: Int
        public let mixed: [String]
    }
    public struct Visit: Decodable, Sendable {
        public let told: [String]
        public let again: Bool
        public let opened: Bool
        public let stored: String
        public let bad: Bad
    }
    public struct Sidebar: Decodable, Sendable {
        public let recent: [String]
        public let kept: [Bool]
        public let activity: [Int?]
    }
    public struct DmList: Decodable, Sendable {
        public let all: [String]
        public let recent: [String]
        public let at: [Int?]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let places: [Place]
    public let target: Target
    public let fallback: String
    public let visit: Visit
    public let conversations: [String]
    public let sidebar: Sidebar
    public let list: DmList
    public let line: String
}

/// A host-computed summary of choice cards: letters, the draft, picks, Back and Next, the summary and the reply's rows.
public struct InsightChoiceCards: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let letterA: Int
        public let answeredCode: String
    }
    public struct Keys: Decodable, Sendable {
        public let b: Int?
        public let B: Int?
        public let d: Int?
        public let one: Int?
        public let two: Int?
        public let letter: Int?
    }
    public struct Question: Decodable, Sendable {
        public let question: String
        public let options: [String]
        public let other: Int
    }
    public struct Draft: Decodable, Sendable {
        public let step: Int
        public let picks: [Int?]
        public let others: [String?]
    }
    public struct Send: Decodable, Sendable {
        public let picks: [Int]
        public let others: [String?]?
    }
    public struct First: Decodable, Sendable {
        public let step: Int
        public let picks: [Int?]
        public let send: Send?
    }
    public struct Second: Decodable, Sendable {
        public let step: Int
        public let picks: [Int?]
        public let others: [String?]
        public let send: Send?
    }
    public struct Moved: Decodable, Sendable {
        public let back: Int
        public let blocked: Int
    }
    public struct SummaryRow: Decodable, Sendable {
        public let question: String
        public let letter: String
        public let label: String
        public let written: Bool
    }
    public struct ReplyRow: Decodable, Sendable {
        public let question: String
        public let answer: String
    }
    public struct Reply: Decodable, Sendable {
        public let line: String
        public let rows: [ReplyRow]?
        public let broken: Bool
        public let none: Bool
    }
    public struct Checks: Decodable, Sendable {
        public let answered: [Bool]
        public let other: [Int]
        public let open: [Int?]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let letters: [String]
    public let keys: Keys
    public let questions: [Question]
    public let empty: Draft
    public let first: First
    public let second: Second
    public let moved: Moved
    public let summary: [SummaryRow]
    public let reply: Reply
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of charts in messages: the spec, its segments, its values and its table.
public struct InsightChartSpec: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let points: Int
        public let series: Int
        public let title: Int
        public let label: Int
        public let unit: Int
    }
    public struct Series: Decodable, Sendable {
        public let name: String
        public let values: [Double]
    }
    public struct Chart: Decodable, Sendable {
        public let kind: String
        public let title: String
        public let unit: String?
        public let vertical: Bool
        public let stacked: Bool
        public let labels: [String]
        public let series: [Series]
    }
    public struct Segment: Decodable, Sendable {
        public let series: Int
        public let value: Double
        public let from: Double
        public let to: Double
        public let end: Bool
    }
    public struct Table: Decodable, Sendable {
        public let header: [String]
        public let rows: [[String]]
    }
    public struct NumberChart: Decodable, Sendable {
        public let kind: String
        public let value: Double?
        public let unit: String?
        public let delta: String?
    }
    public struct Checks: Decodable, Sendable {
        public let bad: Bool
        public let pie: Bool
        public let stacked: Bool
        public let digits: [Int]
        public let prefix: [Bool]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let spec: Chart
    public let segments: [[Segment]]
    public let point: String
    public let values: [String]
    public let shares: [Double]
    public let table: Table
    public let number: NumberChart
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of consultations between agents: the subject, the answer, the relay line and the times.
public struct InsightConsultations: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let minutes: Int
        public let subjectChars: Int
    }
    public struct Relay: Decodable, Sendable {
        public let line: String?
        public let text: String
        public let plain: String
    }
    public struct Consultation: Decodable, Sendable {
        public let agent: String
        public let id: String
        public let status: String
        public let answered: Bool
        public let question: String
        public let answer: String?
    }
    public struct Talk: Decodable, Sendable {
        public let question: String
        public let messages: [String]
    }
    public struct TimeWord: Decodable, Sendable {
        public let key: String
        public let time: String
    }
    public struct Times: Decodable, Sendable {
        public let live: TimeWord
        public let took: TimeWord
        public let minutes: String
    }
    public struct Checks: Decodable, Sendable {
        public let parse: [String]
        public let answered: [String]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let relay: Relay
    public let subject: String
    public let cut: String
    public let first: String
    public let consultations: [Consultation]
    public let talk: Talk?
    public let preview: String
    public let times: Times
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of the marks over channels, DMs and messages: unread, seen, pins and reactions.
public struct InsightMessageMarks: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let channelUnread: Int
        public let badgeMax: Int
    }
    public struct Totals: Decodable, Sendable {
        public let dms: Int
        public let mentions: Int
        public let all: Int
        public let badge: String
        public let big: String
    }
    public struct Threads: Decodable, Sendable {
        public let count: Int
        public let waiting: Int
    }
    public struct Seen: Decodable, Sendable {
        public let id: String?
        public let readAt: Int
    }
    public struct Read: Decodable, Sendable {
        public let user: String
        public let at: Int
    }
    public struct Pins: Decodable, Sendable {
        public let thread: [String]
        public let all: Int
    }
    public struct Given: Decodable, Sendable {
        public let reaction: String
        public let count: Int
        public let mine: Bool
    }
    public struct Taken: Decodable, Sendable {
        public let reaction: String
        public let count: Int
    }
    public struct Reactions: Decodable, Sendable {
        public let total: Int
        public let given: [Given]
        public let taken: [Taken]
    }
    public struct Titles: Decodable, Sendable {
        public let first: String
        public let prefix: String
        public let again: String
        public let own: String
        public let ownPrefix: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let totals: Totals
    public let looks: [Bool]
    public let hidden: [Bool]
    public let threads: Threads
    public let seen: Seen
    public let reads: [Read]
    public let pins: Pins
    public let reactions: Reactions
    public let titles: Titles
    public let line: String
}

/// A host-computed summary of link pills: a bare address of a known service read as its logo and a few words.
public struct InsightLinkPills: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let services: Int
        public let pages: Int
    }
    public struct Pill: Decodable, Sendable {
        public let service: String
        public let icon: String
        public let text: String
        public let label: String
        public let kind: String?
        public let name: String?
        public let ref: String?
        public let color: String?
    }
    public struct Merge: Decodable, Sendable {
        public let text: String
        public let kind: String?
    }
    public struct Checks: Decodable, Sendable {
        public let parse: [Bool]
        public let rewrite: [Bool]
        public let page: [Bool]
        public let host: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let pull: Pill?
    public let repo: String?
    public let merge: Merge?
    public let issue: String?
    public let sheet: String?
    public let customer: String?
    public let plain: Bool
    public let rewritten: Bool
    public let title: String
    public let short: String
    public let decoded: String
    public let kinds: [String]
    public let words: [String]
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of `#channel` references: where they are, which channel each means, and the picker's rules.
public struct InsightChannelRefs: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let pick: Int
        public let nameMax: Int
    }
    public struct Part: Decodable, Sendable {
        public let text: String
        public let name: String?
    }
    public struct Query: Decodable, Sendable {
        public let start: Int
        public let query: String
    }
    public struct Written: Decodable, Sendable {
        public let text: String
        public let caret: Int
    }
    public struct Ref: Decodable, Sendable {
        public let name: String
        public let id: String
    }
    public struct Known: Decodable, Sendable {
        public let id: String
        public let known: String?
    }
    public struct Unknown: Decodable, Sendable {
        public let id: String
        public let known: Bool
    }
    public struct Resolved: Decodable, Sendable {
        public let stored: Known?
        public let byName: String?
        public let unknown: Unknown?
    }
    public struct At: Decodable, Sendable {
        public let start: Int
        public let name: String
    }
    public struct Fact: Decodable, Sendable {
        public let key: String
        public let count: Int
    }
    public struct Checks: Decodable, Sendable {
        public let valid: [Bool]
        public let links: [Bool]
        public let start: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let parts: [Part]
    public let names: [String]
    public let query: Query
    public let written: Written
    public let options: [String]
    public let ranks: [Int]
    public let refs: [Ref]
    public let stored: String?
    public let resolved: Resolved
    public let at: At?
    public let facts: [Fact]
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of quoted passages in a draft: normalization, quote lines, insertion and their sources.
public struct InsightQuotePassages: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let maxQuotes: Int
        public let chars: Int
        public let remembered: Int
    }
    public struct Passage: Decodable, Sendable {
        public let text: String
        public let caret: Int
    }
    public struct Remember: Decodable, Sendable {
        public let drafts: Int
        public let count: Int
        public let sources: [String]
        public let texts: [String]
        public let ids: [Int]
    }
    public struct Posted: Decodable, Sendable {
        public let text: String
        public let messageId: String?
        public let artifactId: String?
    }
    public struct Checks: Decodable, Sendable {
        public struct Kind: Decodable, Sendable {
            public let message: String
            public let file: Bool
            public let unknown: Bool
        }
        public let empty: Bool
        public let cut: Int
        public let kept: Int
        public let kind: Kind
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let passage: String
    public let lines: String
    public let inserted: Passage
    public let insertedStart: Passage
    public let lead: [String]
    public let remember: Remember
    public let posted: [Posted]
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of voice messages: the recording, its halves, its clock, its store and the microphone's asks.
public struct InsightVoiceNotes: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let maxMs: Int
        public let minMs: Int
        public let countdownMs: Int
        public let peaks: Int
        public let speeds: [Double]
    }
    public struct Voice: Decodable, Sendable {
        public let clip: String
        public let duration: Int
        public let peaks: [Double]
        public let expiresAt: String?
        public let noWords: Bool
        public let text: String?
        public let clock: String
        public let expired: Bool
    }
    public struct Closed: Decodable, Sendable {
        public let noWords: Bool?
        public let length: Int?
    }
    public struct Gone: Decodable, Sendable {
        public let expired: Bool?
        public let length: Int?
    }
    public struct Parts: Decodable, Sendable {
        public let typed: String
        public let words: String?
    }
    public struct Word: Decodable, Sendable {
        public let key: String
        public let time: String?
    }
    public struct Store: Decodable, Sendable {
        public let path: String
        public let url: String
    }
    public struct Checks: Decodable, Sendable {
        public let slip: Bool
        public let countsDown: Bool
        public let overMax: Bool
        public let next: [Double]
        public let kept: Double
        public let mic: [Bool]
        public let askOther: Bool?
        public let askOwner: Bool?
        public let askFresh: Bool
        public let askReady: Bool
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let voice: Voice
    public let closed: Closed
    public let gone: Gone
    public let parts: Parts
    public let listed: String
    public let word: Word
    public let plain: Word
    public let store: Store
    public let wave: [Double]
    public let checks: Checks
    public let line: String
}

/// A host-computed summary of a thread made from a range: the suggestion, the selection, and what the channel hides.
public struct InsightThreadRanges: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let gapMs: Int
        public let max: Int
    }
    public struct Suggested: Decodable, Sendable {
        public let first: String
        public let last: String
        public let ids: [String]
    }
    public struct Selection: Decodable, Sendable {
        public let ia: Int
        public let ib: Int
        public let count: Int
        public let from: String?
        public let to: String?
        public let range: [String]
        public let included: [String]
        public let left: [String]
    }
    public struct Chosen: Decodable, Sendable {
        public let a: String
        public let b: String
        public let excluded: [String]
    }
    public struct Runs: Decodable, Sendable {
        public struct Run: Decodable, Sendable {
            public let head: String
            public let rows: [String]
        }
        public let heads: [Run]
        public let hidden: [String]
    }
    public struct Threads: Decodable, Sendable {
        public let chips: [String]
        public let counts: [Int]
        public let anchors: [String?]
        public let conversations: [Bool]
        public let work: Int
        public let byItself: [Bool]
    }
    public struct Start: Decodable, Sendable {
        public let title: String
        public let first: String
        public let last: String
        public let count: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let suggested: Suggested?
    public let title: String
    public let span: String
    public let spanDays: String
    public let selection: Selection
    public let picked: Chosen
    public let moved: Chosen
    public let stepped: Chosen
    public let runs: Runs
    public let hidden: [String]
    public let threads: Threads
    public let context: Chosen?
    public let start: Start
    public let line: String
}

/// A host-computed summary of a channel's timeline: order, day dividers, grouping and quoted replies.
public struct InsightTimeline: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let placeKeptMs: Int
        public let groupWindowMs: Int
    }
    public struct Counts: Decodable, Sendable {
        public let messages: Int
        public let approvals: Int
        public let runs: Int
        public let rows: Int
        public let days: Int
    }
    public struct Keys: Decodable, Sendable {
        public let grouped: Int
        public let quoted: Int
        public let unshown: Int
        public let pending: Int
    }
    public struct Posted: Decodable, Sendable {
        public let last: String?
        public let at: Int?
        public let landed: Bool
    }
    public struct KeysOf: Decodable, Sendable {
        public let plain: String
        public let optimistic: String
    }
    public struct GroupedWith: Decodable, Sendable {
        public let same: Bool
        public let later: Bool
        public let other: Bool
    }
    public struct Context: Decodable, Sendable {
        public let messageId: String
        public let media: String?
    }
    public struct Row: Decodable, Sendable {
        public let kind: String
        public let key: String
        public let iso: String?
        public let message: String?
        public let grouped: Bool?
        public let context: Context?
        public let approval: String?
        public let run: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let counts: Counts
    public let keys: Keys
    public let order: [String]
    public let posted: Posted
    public let keysOf: KeysOf
    public let groupedWith: GroupedWith
    public let rows: [Row]
    public let line: String
}

/// A host-computed summary of who an agent answers: its audience, who it admits, its DM and its consulting.
public struct InsightAudienceView: Decodable, Sendable {
    public struct Audience: Decodable, Sendable {
        public let mode: String
        public let userIds: [String]
        public let roleIds: [String]
        public let consultable: Bool
    }
    public struct Flags: Decodable, Sendable {
        public let canTalk: Bool
        public let plan: Bool?
        public let sees: Bool
        public let opens: Bool
        public let dm: Bool
        public let write: Bool
        public let starts: Bool
        public let lists: Bool
    }
    public struct Admits: Decodable, Sendable {
        public let owner: Bool
        public let role: Bool
        public let listed: Bool
        public let roleListed: Bool
        public let stranger: Bool
        public let unknownRoles: Bool
        public let everyone: Bool
    }
    public struct WithAudience: Decodable, Sendable {
        public let person: Audience?
        public let fromEveryone: Audience?
        public let unknown: Audience?
    }
    public struct Roles: Decodable, Sendable {
        public let talks: [Bool]
        public let on: Audience
        public let off: Audience
    }
    public struct Org: Decodable, Sendable {
        public let mayAsk: Bool
        public let mayAskClosed: Bool
        public let mayAskNo: Bool
        public let writes: [Bool]
        public let ownerWrites: Bool
        public let all: Bool
        public let notAll: Bool
    }
    public struct Call: Decodable, Sendable {
        public let member: String?
        public let first: String?
        public let none: String?
    }
    public struct Widens: Decodable, Sendable {
        public let more: Bool
        public let same: Bool
        public let ownerOnly: Bool
        public let consult: Bool
    }
    public struct Consultable: Decodable, Sendable {
        public let people: Bool
        public let everyone: Bool
        public let ownerPlan: Bool
        public let ownerNoPlan: Bool
    }
    public struct Summary: Decodable, Sendable {
        public let key: String
        public let value: String
    }
    public struct PrivateAgent: Decodable, Sendable {
        public let mode: String?
        public let canTalk: Bool?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let modes: [String]
    public let audience: AudienceBundle
    public let flags: FlagsBundle
    public let admits: Admits
    public let `with`: WithAudience
    public let roles: Roles
    public let org: Org
    public let call: Call
    public let hidden: [String]
    public let widens: Widens
    public let consultable: Consultable
    public let `private`: PrivateAgent
    public let line: String
    public let summary: [Summary]

    public struct AudienceBundle: Decodable, Sendable {
        public let everyone: Audience
        public let people: Audience
        public let owner: Audience
        public let legacy: Audience
    }
    public struct FlagsBundle: Decodable, Sendable {
        public let agent: Flags
        public let closed: Flags
    }
}

/// A host-computed summary of a workspace's roles: grants, computer levels, rows, holders and channels.
public struct InsightRolesMatrix: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let max: Int
        public let computersRow: String
        public let steps: Int
    }
    public struct Grants: Decodable, Sendable {
        public let admin: Int
        public let computers: [String]
        public let plain: [String]
    }
    public struct Computers: Decodable, Sendable {
        public let level: String
        public let base: String
        public let dev: [String]
        public let none: [String]
        public let everyone: [String]
        public let everyoneBase: String
    }
    public struct Rows: Decodable, Sendable {
        public let alone: [String]
        public let withComputers: [String]
        public let maxKey: Int
        public let maxComputers: Int
        public let levelKey: Int
        public let levelComputers: Int
        public let setKey: [String]
        public let setComputers: [String]
        public let clear: [String]
    }
    public struct RowState: Decodable, Sendable {
        public let own: Int
        public let everyone: Int
        public let level: Int
        public let fromEveryone: Bool
    }
    public struct States: Decodable, Sendable {
        public let chat: RowState
        public let agents: RowState
        public let computers: RowState
        public let everyone: RowState
    }
    public struct Holder: Decodable, Sendable {
        public let id: String
        public let level: Int
    }
    public struct Holders: Decodable, Sendable {
        public let everyone: Int
        public let roles: [Holder]
    }
    public struct HolderChanges: Decodable, Sendable {
        public let after: [String]
        public let everyone: [String]?
        public let dev: [String]?
        public let losing: [String]
        public let gaining: [String]
    }
    public struct Reach: Decodable, Sendable {
        public let rows: [String]
        public let everyone: [String]
        public let all: Bool
        public let permissions: Int
        public let channels: Int
        public let agents: Int
    }
    public struct Dialog: Decodable, Sendable {
        public let everyone: Holders
        public let ticked: Holders
        public let from: Holders
        public let holders: [String]
        public let all: [String]
        public let but: [String]
    }
    public struct Channels: Decodable, Sendable {
        public let `public`: String
        public let `private`: String
        public let roles: [String]
        public let sees: [Bool]
        public let kind: String
        public let kindRoles: [String]
        public let leavers: [String]
    }
    public struct Levels: Decodable, Sendable {
        public let chat: String
        public let agents: String
        public let everyone: String
        public let manage: [String]
        public let none: [String]
    }
    public struct Summary: Decodable, Sendable {
        public let dev: [String]
        public let admin: [String]
        public let order: [String]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let limits: Limits
    public let grants: Grants
    public let computers: Computers
    public let rows: Rows
    public let state: States
    public let holders: HolderChanges
    public let reach: Reach
    public let dialog: Dialog
    public let channels: Channels
    public let levels: Levels
    public let summary: Summary
    public let line: String
}

/// A host-computed summary of a new workspace's onboarding: presets, steps, the rail and the phone's.
public struct InsightOnboarding: Decodable, Sendable {
    public struct Preset: Decodable, Sendable {
        public let id: String
        public let color: String
        public let eyes: String
        public let accessory: String
        public let role: String?
        public let nameKey: String
        public let roleKey: String
        public let instructionsKey: String
    }
    public struct Step: Decodable, Sendable {
        public let id: String
        public let optional: Bool
    }
    public struct Index: Decodable, Sendable {
        public let workspace: Int?
        public let agents: Int?
        public let ai: Int?
        public let unknown: Int?
        public let optional: Bool?
    }
    public struct Counts: Decodable, Sendable {
        public let who: [Int]?
        public let name: [Int]?
        public let agent: [Int]?
        public let plan: [Int]?
        public let ai: [Int]?
    }
    public struct RailState: Decodable, Sendable {
        public let steps: [String]
        public let at: String
        public let reached: Int
        public let step: String
        public let waitsForPlan: Bool
        public let hasPlanStep: Bool
        public let planLater: Bool
        public let thinks: Bool
        public let aiLater: Bool
    }
    public struct Rail: Decodable, Sendable {
        public let area: RailState
        public let agent: RailState
        public let plan: RailState
        public let ai: RailState
        public let celebrate: RailState
        public let picked: RailState
        public let armed: RailState
        public let planLater: RailState
        public let custom: RailState
    }
    public struct PhoneRail: Decodable, Sendable {
        public let steps: [String]
        public let at: String
    }
    public struct Phones: Decodable, Sendable {
        public let name: PhoneRail
        public let business: PhoneRail
        public let team: PhoneRail
        public let plan: PhoneRail
        public let open: PhoneRail
        public let personal: PhoneRail
    }
    public struct First: Decodable, Sendable {
        public let routine: String?
        public let role: String?
        public let none: String?
    }
    public struct Landing: Decodable, Sendable {
        public let paid: String
        public let done: String
        public let skipped: String
        public let personal: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let presets: [Preset]
    public let steps: [Step]
    public let index: Index
    public let count: Counts
    public let rail: Rail
    public let phone: Phones
    public let first: First
    public let landing: Landing
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the workspace's right hand: memory groups, your AI, the scene and its greeting's cards.
public struct InsightRightHand: Decodable, Sendable {
    public struct Group: Decodable, Sendable {
        public let key: String
        public let channel: String?
        public let items: [String]
    }
    public struct Power: Decodable, Sendable {
        public let id: String
        public let grants: [String]
    }
    public struct Flags: Decodable, Sendable {
        public let rightHand: Bool
        public let other: Bool
        public let joins: [Bool]
        public let reaches: [Bool]
        public let nameStory: [Bool]
    }
    public struct Fallback: Decodable, Sendable {
        public let key: InsightRoutineView.Words
        public let platform: InsightRoutineView.Words
        public let plan: InsightRoutineView.Words
        public let none: InsightRoutineView.Words
        public let yours: InsightRoutineView.Words
        public let noKey: InsightRoutineView.Words
    }
    public struct Mine: Decodable, Sendable {
        public let kind: String
        public let brain: String?
        public let label: String?
        public let ownerId: String?
        public let provider: String?
        public let maker: String?
    }
    public struct MineSet: Decodable, Sendable {
        public let own: Mine?
        public let key: Mine?
        public let platform: Mine?
        public let plan: Mine?
        public let nobody: Mine?
        public let none: Mine?
    }
    public struct FirstVisit: Decodable, Sendable {
        public let never: Bool?
        public let read: Bool?
        public let unknown: Bool?
    }
    public struct PlanFlags: Decodable, Sendable {
        public let leads: Bool
        public let noPay: Bool
        public let notRightHand: Bool
    }
    public struct Welcomes: Decodable, Sendable {
        public let greeting: Bool
        public let other: Bool
    }
    public struct TeamSetup: Decodable, Sendable {
        public let offers: Bool
        public let open: Bool
        public let held: Bool
    }
    public struct Cards: Decodable, Sendable {
        public let connect: [String]
        public let connectAfterCard: [String]
        public let style: [String]
        public let styleWaiting: [String]
        public let open: [String]
    }
    public struct Computer: Decodable, Sendable {
        public let noHome: String?
        public let server: String?
        public let other: String?
        public let single: String
        public let yours: String
    }
    public struct Audiences: Decodable, Sendable {
        public let owner: String
        public let people: String
        public let everyone: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let defaultName: String
    public let powers: [Power]
    public let flags: Flags
    public let memory: [Group]
    public let fallback: Fallback
    public let mine: MineSet
    public let firstVisit: FirstVisit
    public let scene: [String]
    public let sceneNone: [String]
    public let plan: PlanFlags
    public let welcomes: Welcomes
    public let teamSetup: TeamSetup
    public let cards: Cards
    public let answered: [Bool]
    public let computer: Computer
    public let audiences: Audiences
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of long work as every app draws it: lines, handed lines, statuses and ends.
public struct InsightLongWork: Decodable, Sendable {
    public struct Question: Decodable, Sendable {
        public let text: String
        public let messageId: String?
    }
    public struct Line: Decodable, Sendable {
        public let tone: String
        public let key: String
        public let values: [String: String]
        public let update: String?
        public let question: Question?
        public let taskNumber: Int?
        public let stopRunId: String?
        public let resultMessageId: String?
        public let resultKey: String?
        public let threadId: String?
        public let next: InsightRoutineView.Words?
        public let pausedUntil: Int?
    }
    public struct Durations: Decodable, Sendable {
        public let minutes: InsightRoutineView.Words
        public let hours: InsightRoutineView.Words
        public let hoursMinutes: InsightRoutineView.Words
    }
    public struct Lines: Decodable, Sendable {
        public let working: Line
        public let asking: Line
        public let done: Line
        public let failed: Line
        public let canceled: Line
        public let queued: Line
        public let paused: Line
        public let approval: Line
    }
    public struct HandedLine: Decodable, Sendable {
        public let tone: String
        public let stateKey: String
        public let facts: [InsightRoutineView.Words]
        public let whyKey: String?
        public let stopRunId: String?
        public let resultMessageId: String?
        public let question: Question?
    }
    public struct Handed: Decodable, Sendable {
        public let working: HandedLine
        public let done: HandedLine
    }
    public struct HandedRow: Decodable, Sendable {
        public let kind: String
        public let works: [Int]
        public let key: String?
    }
    public struct Flags: Decodable, Sendable {
        public let waits: [Bool]
        public let over: [Bool]
    }
    public struct Continuable: Decodable, Sendable {
        public let go: Bool
        public let continuedRunId: String?
    }
    public struct ContinuableSet: Decodable, Sendable {
        public let provider: Continuable
        public let continued: Continuable
        public let other: Continuable
        public let none: Continuable
    }
    public struct PlanProgress: Decodable, Sendable {
        public let done: Int
        public let total: Int
    }
    public struct Plan: Decodable, Sendable {
        public let progress: PlanProgress?
        public let none: PlanProgress?
    }
    public struct Status: Decodable, Sendable {
        public let two: InsightRoutineView.Words
        public let many: InsightRoutineView.Words
        public let wait: InsightRoutineView.Words
    }
    public struct Talker: Decodable, Sendable {
        public let budget: InsightRoutineView.Words
        public let turn: InsightRoutineView.Words
    }
    public struct Blocked: Decodable, Sendable {
        public let failed: InsightRoutineView.Words?
        public let paused: InsightRoutineView.Words?
        public let unknown: InsightRoutineView.Words?
        public let none: InsightRoutineView.Words?
    }
    public struct Ends: Decodable, Sendable {
        public let failedWhy: String
        public let failed: String
        public let canceledBy: String
        public let canceled: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let tones: [String]
    public let duration: Durations
    public let lines: Lines
    public let question: Question
    public let next: InsightRoutineView.Words?
    public let nextNone: InsightRoutineView.Words?
    public let handed: Handed
    public let rows: [HandedRow]
    public let reports: [String]
    public let flags: Flags
    public let continuable: ContinuableSet
    public let plan: Plan
    public let status: Status
    public let talker: Talker
    public let auto: InsightRoutineView.Words
    public let blocked: Blocked
    public let ends: Ends
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of an agent's "who thinks" and autonomy, its setup results, and a private agent's facts.
public struct InsightAgentBrain: Decodable, Sendable {
    public struct Setup: Decodable, Sendable {
        public let brain: String
        public let machineId: String
        public let account: String?
        public let model: String?
        public let effort: String?
        public let speed: String?
        public let contextTokens: Int?
        public let onlyOwner: Bool
        public let autonomy: String?
    }
    public struct StartAccount: Decodable, Sendable {
        public let id: String
        public let kind: String
        public let label: String
        public let named: Bool
        public let email: String?
        public let plan: String?
        public let mine: Bool
        public let keyHint: String?
        public let provider: String
    }
    public struct StartInput: Decodable, Sendable {
        public let brain: String
        public let account: String?
        public let model: String?
        public let effort: String?
        public let contextTokens: Int?
    }
    public struct Start: Decodable, Sendable {
        public let brain: String
        public let model: String?
        public let key: String?
        public let contextTokens: Int?
        public let machineId: String?
        public let computer: String?
        public let account: StartAccount?
        public let input: StartInput?
        public let autonomy: String?
    }
    public struct Fact: Decodable, Sendable {
        public let key: String
        public let text: String?
        public let keyValue: String?
    }
    public struct Outcome: Decodable, Sendable {
        public let done: Int
        public let autonomyOnly: Int
        public let missed: Int
    }
    public struct WordsSet: Decodable, Sendable {
        public let same: InsightRoutineView.Words
        public let now: InsightRoutineView.Words
        public let keeps: InsightRoutineView.Words
        public let keepsOwn: InsightRoutineView.Words
        public let notAllowed: InsightRoutineView.Words
        public let notAllowedNobody: InsightRoutineView.Words
        public let admins: InsightRoutineView.Words
        public let ownerOf: InsightRoutineView.Words
        public let single: InsightRoutineView.Words
        public let otherComputer: InsightRoutineView.Words
        public let missing: InsightRoutineView.Words
        public let failed: InsightRoutineView.Words
    }
    public struct Results: Decodable, Sendable {
        public let changes: [Bool]
        public let sorted: [String]
        public let takers: [String]
        public let outcome: Outcome
        public let words: WordsSet
    }
    public struct Autonomy: Decodable, Sendable {
        public let name: String
        public let words: InsightRoutineView.Words
    }
    public struct SetupSet: Decodable, Sendable {
        public let computer: Setup?
        public let noSpeed: Setup?
        public let model: Setup?
    }
    public struct Starts: Decodable, Sendable {
        public let model: Start?
        public let computer: Start?
        public let notOwner: Start?
        public let noRoom: Start?
    }
    public struct Created: Decodable, Sendable {
        public let named: String
        public let anonymous: String
    }
    public struct Locked: Decodable, Sendable {
        public let owner: InsightRoutineView.Words
        public let nobody: InsightRoutineView.Words
    }
    public struct Facts: Decodable, Sendable {
        public let sees: [Bool]
        public let title: String
        public let list: [Fact]
        public let quiet: [Fact]
        public let created: Created
        public let locked: Locked
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let defaultAutonomy: String
    public let setup: SetupSet
    public let results: Results
    public let autonomy: Autonomy
    public let start: Starts
    public let facts: Facts
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a shared computer's line: estimates, rows, purposes, waits and the fan-out strip.
public struct InsightComputerQueue: Decodable, Sendable {
    public struct Eta: Decodable, Sendable {
        public let soon: Int
        public let past: Int
    }
    public struct Nth: Decodable, Sendable {
        public let one: String
        public let two: String
        public let other: String
    }
    public struct Stats: Decodable, Sendable {
        public let working: Int
        public let waiting: Int
        public let mine: Int
        public let full: Bool
        public let allStarted: Int?
    }
    public struct Fill: Decodable, Sendable {
        public let kind: String
        public let count: Int
    }
    public struct Keys: Decodable, Sendable {
        public let button: String
        public let idle: String
        public let status: String
        public let free: String
    }
    public struct Purpose: Decodable, Sendable {
        public let you: InsightRoutineView.Words
        public let person: InsightRoutineView.Words
        public let someone: InsightRoutineView.Words
        public let agent: InsightRoutineView.Words
        public let routine: InsightRoutineView.Words
    }
    public struct Where: Decodable, Sendable {
        public let key: String
        public let name: String?
        public let text: String?
    }
    public struct WhereSet: Decodable, Sendable {
        public let channel: Where
        public let thread: Where
        public let dm: Where
        public let mine: Where
        public let agents: Where
        public let hidden: Where
    }
    public struct Left: Decodable, Sendable {
        public let left: InsightRoutineView.Words?
        public let overdue: InsightRoutineView.Words?
        public let none: InsightRoutineView.Words?
    }
    public struct Start: Decodable, Sendable {
        public let `in`: InsightRoutineView.Words?
        public let after: InsightRoutineView.Words?
        public let none: InsightRoutineView.Words?
    }
    public struct Wait: Decodable, Sendable {
        public let after: InsightRoutineView.Words
        public let head: InsightRoutineView.Words
    }
    public struct Waiting: Decodable, Sendable {
        public let agentId: String
        public let runId: String
        public let position: Int
    }
    public struct WaitingFor: Decodable, Sendable {
        public let run: Waiting?
        public let channel: Waiting?
        public let none: Waiting?
    }
    public struct WaitItem: Decodable, Sendable {
        public let key: String
        public let runId: String?
    }
    public struct Waits: Decodable, Sendable {
        public let count: Int
        public let items: [WaitItem]
    }
    public struct Away: Decodable, Sendable {
        public let away: Int
        public let past: Int
    }
    public struct FanStates: Decodable, Sendable {
        public let handled: String?
        public let passed: String?
        public let none: String?
    }
    public struct FanOut: Decodable, Sendable {
        public let called: Int
        public let answered: Int
        public let working: Int
        public let inLine: Int
        public let failed: Int
        public let order: [String]
    }
    public struct FanShows: Decodable, Sendable {
        public let agent: Bool
        public let human: Bool
        public let none: Bool
    }
    public struct FanChips: Decodable, Sendable {
        public let nth: InsightRoutineView.Words
        public let answered: InsightRoutineView.Words
    }
    public struct Fan: Decodable, Sendable {
        public let states: FanStates
        public let out: FanOut?
        public let shows: FanShows
        public let chips: FanChips
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let eta: Eta
    public let nth: Nth
    public let queue: Stats
    public let fill: [Fill]
    public let keys: Keys
    public let allStarted: Int?
    public let oneInLine: Int?
    public let purpose: Purpose
    public let `where`: WhereSet
    public let left: Left
    public let start: Start
    public let wait: Wait
    public let waitingFor: WaitingFor
    public let waits: Waits
    public let away: Away
    public let fan: Fan
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of deleting a workspace or an account: dates, sections, proofs and notes.
public struct InsightDeletion: Decodable, Sendable {
    public struct Note: Decodable, Sendable {
        public let id: String
        public let key: String
        public let date: Int?
        public let made: Int?
    }
    public struct ProofSend: Decodable, Sendable {
        public let input: [String: String]
        public let ready: Bool
    }
    public struct CodeProof: Decodable, Sendable {
        public let input: [String: String]
        public let ready: Bool
        public let short: Bool
    }
    public struct Ready: Decodable, Sendable {
        public let ready: Bool
    }
    public struct OutOfReach: Decodable, Sendable {
        public let none: Bool
        public let one: Bool
    }
    public struct Other: Decodable, Sendable {
        public let count: Int
        public let order: [String]
    }
    public struct Deletable: Decodable, Sendable {
        public let count: Int
        public let ids: [String]
    }
    public struct States: Decodable, Sendable {
        public let open: String
        public let suspended: String
        public let deleting: String
    }
    public struct Workspaces: Decodable, Sendable {
        public let opens: [Bool]
        public let outOfReach: OutOfReach
        public let other: Other
        public let deletable: Deletable
        public let states: States
    }
    public struct Dates: Decodable, Sendable {
        public let due: Int
        public let restorable: [Bool]
        public let banner: String
        public let late: String
        public let byYou: String?
        public let by: String?
        public let none: String?
    }
    public struct Settings: Decodable, Sendable {
        public let open: Bool
        public let closed: Bool
        public let frozen: Bool
        public let kept: Bool
        public let active: Bool
    }
    public struct Account: Decodable, Sendable {
        public let text: String
        public let late: String
        public let none: String
    }
    public struct Proof: Decodable, Sendable {
        public let email: String
        public let mac: String
        public let add: String
        public let password: String
        public let unknown: String
        public let code: CodeProof
        public let passwordSend: ProofSend
        public let macSend: Ready
        public let addSend: Ready
    }
    public struct Stays: Decodable, Sendable {
        public let key: String
        public let other: String
    }
    public struct Way: Decodable, Sendable {
        public let people: String
        public let delete: String
    }
    public struct Ways: Decodable, Sendable {
        public let onboarding: Way
        public let org: Way
    }
    public struct NotePair: Decodable, Sendable {
        public let deleting: String
        public let label: String
    }
    public struct Closes: Decodable, Sendable {
        public let with: String
        public let empty: String
        public let unknown: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let days: Int
    public let codeLength: Int
    public let openSections: [String]
    public let workspaces: Workspaces
    public let deletion: Dates
    public let settings: Settings
    public let account: Account
    public let proof: Proof
    public let stays: Stays
    public let ways: Ways
    public let notes: [Note]
    public let note: NotePair
    public let closes: Closes
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of how a routine is drawn: runs, outcomes, pauses, the week and how often it runs.
public struct InsightRoutineView: Decodable, Sendable {
    public struct Words: Decodable, Sendable {
        public let key: String
        public let values: [String: String]
        public let fallback: String?
    }
    public struct Pixel: Decodable, Sendable {
        public let status: String
        public let at: Int
        public let weight: Int?
    }
    public struct Usage: Decodable, Sendable {
        public let runs: Int
        public let tokens: Int?
        public let costUsd: Double?
    }
    public struct Cron: Decodable, Sendable {
        public let freq: String
        public let interval: Int
        public let times: [String]
        public let byWeekday: [String]
        public let byMonth: [Int]
        public let byMonthDay: [Int]
        public let timezone: String
    }
    public struct Stop: Decodable, Sendable {
        public let usage: String
        public let running: String
    }
    public struct States: Decodable, Sendable {
        public let atWork: [Bool]
        public let stoppable: [Bool]
        public let stop: Stop
        public let continueOffered: [Bool]
    }
    public struct Statuses: Decodable, Sendable {
        public let reported: String?
        public let waiting: String?
        public let missed: String?
    }
    public struct Pixels: Decodable, Sendable {
        public let count: Int
        public let first: Pixel?
        public let last: Pixel?
        public let statuses: Statuses
    }
    public struct Outcomes: Decodable, Sendable {
        public let waiting: Words
        public let queued: Words
        public let stopped: Words
        public let provider: Words
        public let unknown: Words
        public let reported: Words
        public let atWork: Words
        public let atWorkNone: Words
    }
    public struct Notification: Decodable, Sendable {
        public let failed: Words?
        public let paused: Words?
        public let silentPause: Words?
        public let other: Words?
    }
    public struct Target: Decodable, Sendable {
        public let channel: String?
        public let dm: String?
    }
    public struct Fix: Decodable, Sendable {
        public let add: String?
        public let noChannel: String?
        public let take: String?
        public let resume: String?
        public let archived: String?
        public let active: String?
    }
    public struct Refetch: Decodable, Sendable {
        public let soon: Int?
        public let past: Int?
        public let none: Int?
    }
    public struct Block: Decodable, Sendable {
        public let forbidden: String?
        public let extraOff: String?
        public let extraUsed: String?
        public let allowed: String?
    }
    public struct Health: Decodable, Sendable {
        public let week: [Words]
        public let empty: [Words]?
    }
    public struct UsageBundle: Decodable, Sendable {
        public let plan: Usage?
        public let api: Usage?
        public let hidden: Usage?
        public let none: Usage?
    }
    public struct PerDay: Decodable, Sendable {
        public let hourly: Int
        public let daily: Int
        public let cron: Int
        public let once: Int
    }
    public struct Busy: Decodable, Sendable {
        public let named: Words?
        public let any: Words?
        public let quiet: Words?
        public let cloud: Words?
        public let none: Words?
    }
    public struct Webhooks: Decodable, Sendable {
        public let sentry: String?
        public let github: String?
        public let deploy: String?
        public let none: String?
    }
    public struct CronBundle: Decodable, Sendable {
        public let daily: Cron?
        public let weekly: Cron?
        public let monthly: Cron?
        public let yearly: Cron?
        public let hourly: Cron?
        public let none: Cron?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let busyRunsPerDay: Int
    public let runCodes: [String]
    public let states: States
    public let pixels: Pixels
    public let outcomes: Outcomes
    public let notification: Notification
    public let target: Target
    public let fix: Fix
    public let refetch: Refetch
    public let block: Block
    public let health: Health
    public let usage: UsageBundle
    public let perDay: PerDay
    public let busy: Busy
    public let webhooks: Webhooks
    public let cron: CronBundle
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of waiting for a computer that went offline: counts, notices, targets and cards.
public struct InsightMachineOutages: Decodable, Sendable {
    public struct NameParts: Decodable, Sendable {
        public let first: String
        public let second: String?
        public let more: Int
    }
    public struct Names: Decodable, Sendable {
        public let first: NameParts
        public let none: NameParts
    }
    public struct Notice: Decodable, Sendable {
        public let machineId: String
        public let computer: String
        public let platform: String
        public let first: String
        public let second: String?
        public let more: Int
        public let agentIds: [String]
        public let tasks: Int
    }
    public struct Counts: Decodable, Sendable {
        public let total: Int
        public let tasks: Int
        public let serverTasks: Int
        public let idle: Int
    }
    public struct Phrase: Decodable, Sendable {
        public let kind: String
        public let count: Int
    }
    public struct Phrases: Decodable, Sendable {
        public let routines: Phrase?
        public let conversations: Phrase?
        public let tasks: Phrase?
        public let none: Phrase?
    }
    public struct Visible: Decodable, Sendable {
        public let count: Int
        public let first: String?
    }
    public struct Waiting: Decodable, Sendable {
        public let count: Int
        public let agents: [String]
    }
    public struct Target: Decodable, Sendable {
        public let key: String
        public let machineId: String
        public let name: String
        public let platform: String
        public let managed: Bool
        public let online: Bool
        public let brains: [String]
        public let enabled: Bool
        public let reason: String?
        public let missing: String?
    }
    public struct Targets: Decodable, Sendable {
        public let count: Int
        public let enabled: Int
        public let keys: [String]
        public let first: Target?
        public let offline: Target?
        public let missing: Target?
    }
    public struct Keys: Decodable, Sendable {
        public let `default`: String?
        public let picked: String?
        public let kept: String?
    }
    public struct MoveCounts: Decodable, Sendable {
        public let moved: Int
        public let skipped: Int
        public let resumed: Int
        public let stillWaiting: Int
        public let tone: String
    }
    public struct Move: Decodable, Sendable {
        public let mixed: MoveCounts
        public let clean: MoveCounts
    }
    public struct Card: Decodable, Sendable {
        public let kind: String
        public let machineId: String?
        public let computer: String?
        public let waiting: Bool?
        public let maintenance: Bool?
    }
    public struct Cards: Decodable, Sendable {
        public let waiting: Card
        public let moved: Card
        public let maintenance: Card
        public let back: Card
        public let unknown: Card
    }
    public struct Waits: Decodable, Sendable {
        public let offline: Bool
        public let busy: Bool
        public let none: Bool
    }
    public struct Notices: Decodable, Sendable {
        public let hidden: [String]
        public let offline: Bool
        public let busy: Bool
    }
    public struct Meta: Decodable, Sendable {
        public let brain: String
        public let code: String?
        public let machineId: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let offlineCodes: [String]
    public let moveErrors: [String]
    public let brains: [String: String]
    public let names: Names
    public let notice: Notice
    public let counts: Counts
    public let phrases: Phrases
    public let visible: Visible
    public let waiting: Waiting
    public let needed: [String]
    public let targets: Targets
    public let keys: Keys
    public let move: Move
    public let cards: Cards
    public let waits: Waits
    public let notices: Notices
    public let meta: Meta?
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what an approval would do, and a request as its review reads it.
public struct InsightApprovalReview: Decodable, Sendable {
    public struct Case: Decodable, Sendable {
        public let action: String
        public let risk: String
        public let traits: [String]
        public let effect: String?
        public let undo: String?
        public let warning: String?
        public let tone: String?
    }
    public struct Kinds: Decodable, Sendable {
        public let merge: Case
        public let deploy: Case
        public let delete: Case
        public let send: Case
        public let draft: Case
        public let read: Case
        public let widget: Case
    }
    public struct Sql: Decodable, Sendable {
        public let target: String?
        public let none: String?
    }
    public struct Always: Decodable, Sendable {
        public let offered: Bool
        public let decided: Bool
        public let undeclared: Bool
    }
    public struct Phase: Decodable, Sendable {
        public let asking: String?
        public let scheduled: String?
        public let ran: String?
        public let lapsed: String?
        public let unapproved: String?
        public let canceled: String?
        public let none: String?
    }
    public struct Ended: Decodable, Sendable {
        public let pending: Int?
        public let decided: Int?
        public let expired: Int?
        public let lapsed: Int?
        public let canceled: Int?
    }
    public struct Mail: Decodable, Sendable {
        public let key: String
        public let to: String
        public let more: Int
    }
    public struct Text: Decodable, Sendable {
        public let key: String?
        public let text: String?
    }
    public struct Target: Decodable, Sendable {
        public let repo: String?
        public let channel: String?
        public let none: String?
    }
    public struct Card: Decodable, Sendable {
        public let marked: String?
        public let named: String?
        public let builtin: String?
    }
    public struct Detail: Decodable, Sendable {
        public let connector: String
        public let email: String
        public let values: String
    }
    public struct Change: Decodable, Sendable {
        public let kind: String?
        public let key: String?
        public let text: String?
        public let none: Change?
    }
    public struct WarningLine: Decodable, Sendable {
        public let warning: String?
        public let tone: String?
    }
    public struct Steps: Decodable, Sendable {
        public let before: Int
        public let after: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let sqlPrefix: String
    public let productionKeys: [String]
    public let actions: [String]
    public let traits: [String]
    public let kinds: Kinds
    public let sql: Sql
    public let always: Always
    public let phase: Phase
    public let ended: Ended
    public let email: Mail
    public let draft: Mail
    public let text: Text
    public let target: Target
    public let place: String?
    public let card: Card
    public let detail: Detail
    public let change: Change
    public let warning: WarningLine
    public let steps: Steps
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of who answers for an agent, and many agents changed at once.
public struct InsightAgentOwners: Decodable, Sendable {
    public struct Kind: Decodable, Sendable {
        public let kind: String
        public let id: String?
    }
    public struct Patch: Decodable, Sendable {
        public let userId: String?
        public let roleId: String?
    }
    public struct Input: Decodable, Sendable {
        public let ownerUserId: String?
        public let ownerRoleId: String?
    }
    public struct Owners: Decodable, Sendable {
        public let role: Kind
        public let person: Kind
        public let none: Kind
        public let empty: Kind
    }
    public struct Flags: Decodable, Sendable {
        public let hasRole: Bool
        public let hasEmpty: Bool
        public let ownsAs: Bool
        public let ownsOther: Bool
        public let ownsMe: Bool
        public let ownsName: Bool
        public let ownsNoMe: Bool
    }
    public struct Values: Decodable, Sendable {
        public let role: String
        public let person: String
        public let none: String
    }
    public struct Patches: Decodable, Sendable {
        public let role: Patch
        public let person: Patch
        public let none: Patch
    }
    public struct RoleOf: Decodable, Sendable {
        public let role: String?
        public let person: String?
    }
    public struct Roles: Decodable, Sendable {
        public let kept: Int
        public let ids: [String]
    }
    public struct Names: Decodable, Sendable {
        public let role: String?
        public let person: String?
        public let none: String?
    }
    public struct Split: Decodable, Sendable {
        public let can: Int
        public let cannot: Int
    }
    public struct Sectors: Decodable, Sendable {
        public let count: Int
        public let order: [String]
        public let firstGroup: String?
        public let firstIndex: Int?
        public let ungrouped: Int
    }
    public struct Setups: Decodable, Sendable {
        public let before: Int
        public let groups: Int
        public let firstCount: Int
    }
    public struct Inputs: Decodable, Sendable {
        public let role: Input
        public let person: Input
        public let none: Input
    }
    public struct Outcome: Decodable, Sendable {
        public let done: Int
        public let partial: Int
        public let failed: Int
        public let strictFailed: Int
    }
    public struct Said: Decodable, Sendable {
        public let setKey: String
        public let noneKey: String
        public let count: Int
        public let owner: String?
        public let onApi: Int?
    }
    public struct Toasts: Decodable, Sendable {
        public let clean: Int
        public let split: Int
        public let first: String
        public let hasError: Bool
    }
    public struct Back: Decodable, Sendable {
        public let type: String
        public let changes: Int
        public let setups: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let prefix: String
    public let owner: Owners
    public let flags: Flags
    public let values: Values
    public let patch: Patches
    public let roleOf: RoleOf
    public let roles: Roles
    public let names: Names
    public let split: Split
    public let sectors: Sectors
    public let setups: Setups
    public let inputs: Inputs
    public let outcome: Outcome
    public let said: Said
    public let toasts: Toasts
    public let back: Back
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of an agent's work in the lists and a thread's chip: states, lines and returns.
public struct InsightAgentWork: Decodable, Sendable {
    public struct Note: Decodable, Sendable {
        public let key: String
        public let channel: String?
        public let name: String?
        public let context: String?
        public let at: Int?
    }
    public struct Line: Decodable, Sendable {
        public let text: String
        public let short: String
        public let time: String?
        public let tone: String
        public let place: Note?
        public let at: Int?
    }
    public struct Tones: Decodable, Sendable {
        public let working: String
        public let you: String
        public let neutral: String
    }
    public struct Lines: Decodable, Sendable {
        public let working: Line
        public let elsewhere: Line?
        public let you: Line?
        public let queued: Line?
        public let later: Line?
        public let outage: Line?
        public let handing: Line?
        public let routine: Line?
        public let `private`: Line?
        public let none: Line?
    }
    public struct Times: Decodable, Sendable {
        public let minutes: String?
        public let hours: String?
        public let long: String?
        public let fresh: String?
    }
    public struct Detail: Decodable, Sendable {
        public let approval: Note?
        public let answer: Note?
        public let later: Note?
        public let routine: Note?
        public let `private`: Note?
        public let queued: Note?
    }
    public struct Handoff: Decodable, Sendable {
        public let same: String?
        public let other: String?
        public let working: String?
        public let none: String?
    }
    public struct Live: Decodable, Sendable {
        public let state: String
        public let channel: String?
        public let count: Int
    }
    public struct Grammar: Decodable, Sendable {
        public let ada: Bool
        public let theo: Bool
        public let iris: Bool
        public let beatriz: Bool
    }
    public struct Thread: Decodable, Sendable {
        public let needsYou: String?
        public let working: String?
        public let waiting: String?
        public let live: String?
        public let later: String?
        public let none: String?
        public let word: String
        public let tone: String
    }
    public struct Returns: Decodable, Sendable {
        public let here: Int
        public let other: Int
        public let faces: [String]
        public let when: String
        public let whenLabel: String
        public let near: String
        public let today: String
        public let clock: String?
        public let clockNear: String?
        public let todayClock: String?
        public let held: String
        public let heldElse: String
        public let short: String
        public let at: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let tickMs: Int
    public let returnDayAfterMs: Int
    public let returnsShown: Int
    public let tones: Tones
    public let states: [String]
    public let line: Lines
    public let times: Times
    public let text: String
    public let detail: Detail
    public let handoff: Handoff
    public let live: Live?
    public let grammar: Grammar
    public let thread: Thread
    public let returns: Returns
    public let lineText: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the apps that can connect to this server: their cards, commands, links and configs.
public struct InsightAppClients: Decodable, Sendable {
    public struct Clients: Decodable, Sendable {
        public let total: Int
        public let chat: Int
        public let code: Int
        public let other: Int
        public let last: String
        public let chatNames: [String]
        public let codeNames: [String]
    }
    public struct Commands: Decodable, Sendable {
        public let claudeCode: String
        public let codex: String
        public let gemini: String
        public let cline: String
        public let copilotCli: String
        public let openclaw: String
    }
    public struct Links: Decodable, Sendable {
        public let cursor: String
        public let vscode: String
        public let goose: String
    }
    public struct Files: Decodable, Sendable {
        public let codex: String
        public let goose: String
        public let hermes: String
        public let `continue`: String
    }
    public struct Configs: Decodable, Sendable {
        public let cursor: String
        public let vscode: String
        public let gemini: String
        public let devin: String
        public let jetbrains: String
        public let copilotIdes: String
        public let visualStudio: String
        public let zed: String
        public let warp: String
        public let opencode: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let serverName: String
    public let tokenPlaceholder: String
    public let groups: [String]
    public let clients: Clients
    public let commands: Commands
    public let links: Links
    public let files: Files
    public let configs: Configs
    public let grokBot: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of one access model for everything an agent can use: resources, levels and the PUT body.
public struct InsightAccessLevels: Decodable, Sendable {
    public struct Words: Decodable, Sendable {
        public let sandboxRead: String
        public let driveRead: String
        public let write: String
        public let none: String
    }
    public struct AreasOf: Decodable, Sendable {
        public let drive: String
        public let memory: String
        public let artifacts: String
        public let none: String
    }
    public struct Resources: Decodable, Sendable {
        public let count: Int
        public let connectors: Int
        public let builtins: Int
        public let first: String
        public let skillsLevel: String
        public let sandboxWhole: Bool
        public let driveWhole: Bool
    }
    public struct Levels: Decodable, Sendable {
        public let github: String
        public let drive: String
        public let calendar: String
        public let skills: String
        public let sandbox: String
        public let unknown: String
    }
    public struct Shared: Decodable, Sendable {
        public let same: String?
        public let differ: String?
        public let none: String?
    }
    public struct Next: Decodable, Sendable {
        public let none: String
        public let read: String
        public let write: String
        public let custom: String
        public let offList: String
    }
    public struct Tools: Decodable, Sendable {
        public let read: Int
        public let write: Int
        public let custom: Int
        public let none: Int
    }
    public struct Asks: Decodable, Sendable {
        public let read: Int
        public let write: Int
    }
    public struct Input: Decodable, Sendable {
        public let scopes: Int
        public let allow: Int
        public let deny: Int
        public let connectors: Int
        public let all: Bool
    }
    public struct Changed: Decodable, Sendable {
        public let all: Bool
        public let scopes: Int
        public let allow: Int
        public let connectors: Int
    }
    public struct Classes: Decodable, Sendable {
        public let sensitive: String
        public let read: String
        public let write: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let levelList: [String]
    public let areas: [String]
    public let notInAll: [String]
    public let filesOnly: String
    public let words: Words
    public let areasOf: AreasOf
    public let resources: Resources
    public let levels: Levels
    public let shared: Shared
    public let next: Next
    public let tools: Tools
    public let asks: Asks
    public let input: Input
    public let changed: Changed
    public let classes: Classes
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of how fast an app runs where people use it: lag, heap, first rows and a launch's phases.
public struct InsightClientVitals: Decodable, Sendable {
    public struct Lag: Decodable, Sendable {
        public let p95: Int?
        public let max: Int?
        public let none: Int?
    }
    public struct Report: Decodable, Sendable {
        public let heap: Int?
        public let noHeap: Int?
        public let noneHeap: Int?
        public let reconnects: Int?
        public let noReconnects: Int?
        public let reads: Int
    }
    public struct Probe: Decodable, Sendable {
        public let counted: Int
        public let due: Int
        public let suspended: Int
        public let suspendedDue: Int
    }
    public struct Marks: Decodable, Sendable {
        public let inView: Int?
        public let kept: Int?
        public let launched: Int?
        public let rows: Int?
        public let rowsKept: Int?
        public let since: Int?
        public let sinceNone: Int?
    }
    public struct Wait: Decodable, Sendable {
        public let ready: Bool
        public let early: Bool
        public let pending: Bool
        public let startup: Bool
        public let waited: Bool
        public let notWaited: Bool
        public let windowOver: Bool
        public let noWindow: Bool
        public let skips: Bool
        public let keeps: Bool
    }
    public struct Presence: Decodable, Sendable {
        public let front: String
        public let parsed: String
        public let unknown: String
        public let probeFront: Bool
        public let probeAway: Bool
        public let returns: Bool
        public let same: Bool
        public let kept: String
        public let moved: String
    }
    public struct Startup: Decodable, Sendable {
        public let measured: [String]
        public let empty: [String]
        public let warm: Bool?
        public let snapshotHit: Bool?
        public let requests: Int?
        public let bundleMs: Int?
        public let readyMs: Int?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let probeMs: Int
    public let lagsKept: Int
    public let suspendedMs: Int
    public let returnWindowMs: Int
    public let firstRowsWaitMs: Int
    public let startupWindowMs: Int
    public let platforms: [String]
    public let lag: Lag
    public let report: Report
    public let probe: Probe
    public let marks: Marks
    public let wait: Wait
    public let presence: Presence
    public let startup: Startup
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of an agent's computer as one entry and one dialog: states, causes and stages.
public struct InsightComputerEntry: Decodable, Sendable {
    public struct Buttons: Decodable, Sendable {
        public let help: String
        public let choose: String
        public let open: String
    }
    public struct Kinds: Decodable, Sendable {
        public let cloud: String
        public let managed: String
        public let mac: String
        public let windows: String
        public let linux: String
    }
    public struct Portraits: Decodable, Sendable {
        public let held: String
        public let preparing: String
        public let offline: String
        public let online: String
    }
    public struct Setup: Decodable, Sendable {
        public let pending: Bool
        public let ready: Bool
    }
    public struct Surface: Decodable, Sendable {
        public let held: String
        public let preparing: String
        public let driving: String
        public let offline: String
        public let available: String
        public let page: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let workspaceKind: String
    public let phases: [String]
    public let entry: [String: String]
    public let eta: Int?
    public let cause: String
    public let browserOff: String
    public let asksMe: Bool
    public let asksOther: Bool
    public let buttons: Buttons
    public let kinds: Kinds
    public let portraits: Portraits
    public let setup: Setup
    public let surface: Surface
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of skills brought from a link: picks, hidden repositories, updates and their views.
public struct InsightSkillLinks: Decodable, Sendable {
    public struct Picks: Decodable, Sendable {
        public let one: [String]
        public let all: [String]
        public let off: [String]
        public let count: Int
    }
    public struct Link: Decodable, Sendable {
        public let repo: String
        public let owner: String
        public let none: String
    }
    public struct Hidden: Decodable, Sendable {
        public let repo: String
        public let connection: String
        public let app: Bool
        public let connect: Bool
        public let askAccess: Bool
    }
    public struct Missing: Decodable, Sendable {
        public let repo: String
    }
    public struct Repos: Decodable, Sendable {
        public let all: Int
        public let loja: [String]
        public let none: [String]
    }
    public struct Kept: Decodable, Sendable {
        public let edited: Bool
    }
    public struct Update: Decodable, Sendable {
        public let relights: Bool
        public let other: Bool
        public let waiting: String?
        public let kept: Kept?
    }
    public struct Text: Decodable, Sendable {
        public let body: String
        public let description: String
    }
    public struct View: Decodable, Sendable {
        public let id: String
        public let before: Text
        public let after: Text
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let filesShown: Int
    public let toasts: [[String]]
    public let picks: Picks
    public let link: Link
    public let hidden: Hidden?
    public let missing: Missing?
    public let repos: Repos
    public let update: Update
    public let views: [View]
    public let changes: [String]
    public let give: [Int]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of an audit row read as the apps draw it.
public struct InsightAuditRows: Decodable, Sendable {
    public struct Actions: Decodable, Sendable {
        public let tool: String
        public let read: String
        public let replied: String
        public let disclosed: String
    }
    public struct Row: Decodable, Sendable {
        public let `operator`: Bool
        public let disclosed: Bool
        public let said: String?
        public let quietSaid: String?
        public let hint: String?
        public let `where`: String?
        public let dm: String?
        public let routine: String?
    }
    public struct Behind: Decodable, Sendable {
        public let kind: String
        public let name: String?
    }
    public struct Beings: Decodable, Sendable {
        public let routine: Behind?
        public let person: Behind?
        public let none: Behind?
    }
    public struct Outcome: Decodable, Sendable {
        public let mood: String
        public let mark: String
        public let key: String
    }
    public struct Outcomes: Decodable, Sendable {
        public let refused: Outcome?
        public let approved: Outcome?
        public let decided: Outcome?
        public let none: Outcome?
        public let reason: String
        public let reasonOther: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let actions: Actions
    public let shows: [String]
    public let hidden: String
    public let row: Row
    public let behind: Beings
    public let outcomes: Outcomes
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of context and field limits, lists split by owner, and retries of a busy read.
public struct InsightListsLimits: Decodable, Sendable {
    public struct Auto: Decodable, Sendable {
        public let claude: Int?
        public let codex: Int?
        public let agent: Int?
    }
    public struct IsLimit: Decodable, Sendable {
        public let yes: Bool
        public let no: Bool
    }
    public struct Context: Decodable, Sendable {
        public let limits: [Int]
        public let sizes: [String]
        public let under400: [Int]
        public let under100: [Int]
        public let within: Int
        public let withinNone: Int
        public let auto: Auto
        public let choicesWindow: [Int]
        public let choicesPlan: [Int]
        public let choicesNone: [Int]
        public let isLimit: IsLimit
    }
    public struct Fields: Decodable, Sendable {
        public let instructions: Int?
        public let memory: Int?
        public let unknown: Int?
    }
    public struct Scope: Decodable, Sendable {
        public let team: String
        public let mine: String
        public let theirs: String
        public let empty: String
    }
    public struct Split: Decodable, Sendable {
        public let team: [String]
        public let mine: [String]
        public let others: [String]
    }
    public struct Tabs: Decodable, Sendable {
        public let one: Bool
        public let many: Bool
        public let personal: Bool
    }
    public struct Tab: Decodable, Sendable {
        public let hidden: String
        public let picked: String
        public let manager: String
        public let member: String
        public let empty: String
    }
    public struct Owners: Decodable, Sendable {
        public let scope: Scope
        public let split: Split
        public let tabs: Tabs
        public let tab: Tab
    }
    public struct Retry: Decodable, Sendable {
        public let busy: Bool
        public let busyOut: Bool
        public let proxy: Bool
        public let proxyOut: Bool
        public let offline: Bool
        public let refused: Bool
        public let otherwise: Bool
        public let delayBusy: Int
        public let delayProxy: Int
        public let delayCapped: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let context: Context
    public let fields: Fields
    public let owners: Owners
    public let retry: Retry
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of connected computers: device codes, commands, folders, disks and pauses.
public struct InsightMachineSetup: Decodable, Sendable {
    public struct Codes: Decodable, Sendable {
        public let normalized: String
        public let formatted: String
        public let shortCode: String
    }
    public struct Location: Decodable, Sendable {
        public let object: String?
        public let text: String?
        public let none: String?
        public let absent: String?
    }
    public struct Commands: Decodable, Sendable {
        public let pair: String
        public let install: String
        public let allow: String
        public let allowPlain: String
        public let quoted: String
        public let plain: String
    }
    public struct Limits: Decodable, Sendable {
        public let mac: Bool
        public let windows: Bool
        public let linux: Bool
        public let tools: [String]
        public let brain: String
        public let codex: String
    }
    public struct Folders: Decodable, Sendable {
        public let name: String
        public let root: String
        public let ofAgent: [String]
        public let other: [String]
    }
    public struct StoragePart: Decodable, Sendable {
        public let key: String
        public let gb: Double
        public let light: String
        public let dark: String
    }
    public struct Storage: Decodable, Sendable {
        public let sizeGb: Double
        public let usedGb: Double
        public let freeGb: Double
        public let full: Bool
        public let parts: [StoragePart]
    }
    public struct Paused: Decodable, Sendable {
        public let now: Bool
        public let later: Bool
        public let manual: Bool
        public let off: Bool
        public let none: Bool
    }
    public struct Until: Decodable, Sendable {
        public let hour: Int?
        public let tomorrow: Int?
        public let manual: Int?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let codes: Codes
    public let location: Location
    public let commands: Commands
    public let limits: Limits
    public let folders: Folders
    public let storage: Storage?
    public let noStorage: Storage?
    public let paused: Paused
    public let until: Until
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a failure read by what the apps can do about it.
public struct InsightErrorFacts: Decodable, Sendable {
    public struct Proxy: Decodable, Sendable {
        public let unreachable: Bool
        public let refused: Bool
    }
    public struct Code: Decodable, Sendable {
        public let unreachable: String?
        public let none: String?
    }
    public struct Flagged: Decodable, Sendable {
        public let fraud: String?
        public let other: String?
        public let ended: String?
    }
    public struct CanContinue: Decodable, Sendable {
        public let busy: Bool
        public let other: Bool
    }
    public struct Email: Decodable, Sendable {
        public let address: String?
        public let code: String?
        public let wait: String?
        public let other: String?
        public let none: String?
    }
    public struct Send: Decodable, Sendable {
        public let kept: String?
        public let offline: String?
        public let edit: Bool
        public let waits: Bool
        public let waitsProxy: Bool
        public let fails: Bool
    }
    public struct Voice: Decodable, Sendable {
        public let retry: Bool
        public let limit: Bool
        public let refused: Bool
    }
    public struct Answer: Decodable, Sendable {
        public let offline: Bool
        public let proxy: Bool
        public let refused: Bool
    }
    public struct Session: Decodable, Sendable {
        public let ended: Bool
        public let gone: Bool
    }
    public struct TextOnly: Decodable, Sendable {
        public let yes: String?
        public let no: String?
    }
    public struct Fix: Decodable, Sendable {
        public let model: String?
        public let modelOther: String?
        public let account: String?
        public let key: String?
        public let keyOther: String?
        public let none: String?
    }
    public struct Words: Decodable, Sendable {
        public let reason: String?
        public let code: String?
        public let dotted: String?
        public let none: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let unreachable: [Int]
    public let continueErrors: [String]
    public let fixScreen: [[String]]
    public let proxy: Proxy
    public let code: Code
    public let flagged: Flagged
    public let canContinue: CanContinue
    public let email: Email
    public let send: Send
    public let voice: Voice
    public let answer: Answer
    public let session: Session
    public let textOnly: TextOnly
    public let fix: Fix
    public let words: Words
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of an approval's own details: reads, a letter, values, who decides and how it ended.
public struct InsightApprovalWords: Decodable, Sendable {
    public struct Letter: Decodable, Sendable {
        public let subject: String
        public let body: String
        public let to: String
        public let reply: Bool
        public let toKey: String
    }
    public struct Owner: Decodable, Sendable {
        public let userId: String?
        public let roleId: String?
    }
    public struct Reads: Decodable, Sendable {
        public let scope: Bool
        public let write: Bool
    }
    public struct Vault: Decodable, Sendable {
        public let key: String?
        public let app: String?
        public let empty: String?
    }
    public struct Split: Decodable, Sendable {
        public let apps: [String]
        public let keys: [String]
    }
    public struct Owners: Decodable, Sendable {
        public let own: Owner
        public let agent: Owner
        public let none: Owner
    }
    public struct Waits: Decodable, Sendable {
        public let asked: String?
        public let owner: String?
        public let group: String?
    }
    public struct Deciding: Decodable, Sendable {
        public let plain: [String]
        public let profile: [String]
        public let permission: [String]
    }
    public struct Requester: Decodable, Sendable {
        public let yes: Bool
        public let no: Bool
    }
    public struct Outcome: Decodable, Sendable {
        public let covering: String
        public let mine: String
        public let superseded: String
        public let expired: String
        public let plain: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let reads: Reads
    public let letter: Letter?
    public let noLetter: Letter?
    public let values: [[String]]
    public let long: Int
    public let vault: Vault
    public let split: Split
    public let owner: Owners
    public let waits: Waits
    public let deciding: Deciding
    public let requester: Requester
    public let outcome: Outcome
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of usage pauses near a plan or budget limit, and a workspace's own limits.
public struct InsightUsageLimits: Decodable, Sendable {
    public struct Pause: Decodable, Sendable {
        public let kind: String
        public let state: String
        public let runId: String?
        public let agentId: String
        public let forUserId: String?
        public let source: String
        public let percent: Int
        public let window: String?
        public let plan: String
        public let resetsAt: String?
        public let continuedByUserId: String?
        public let continuedAt: String?
    }
    public struct Closed: Decodable, Sendable {
        public let reason: String
        public let whoName: String?
        public let askers: [String]
        public let at: Int
    }
    public struct Wait: Decodable, Sendable {
        public let runId: String
        public let count: Int
        public let canceled: Bool
        public let ended: Bool
        public let closed: Closed?
        public let continuedByUserId: String?
    }
    public struct Level: Decodable, Sendable {
        public let used: Int
        public let limit: Int
        public let level: String
    }
    public struct Constants: Decodable, Sendable {
        public let answerAnyway: Int
        public let storageNear: Double
        public let platformCap: String
    }
    public struct CanContinue: Decodable, Sendable {
        public let admin: Bool
        public let forMe: Bool
        public let owner: Bool
        public let other: Bool
    }
    public struct Fix: Decodable, Sendable {
        public let budget: String?
        public let budgetOwner: String?
        public let model: String?
        public let modelOther: String?
        public let plan: String?
        public let none: String?
    }
    public struct Accept: Decodable, Sendable {
        public let recent: Bool
        public let old: Bool
    }
    public struct ClosedNote: Decodable, Sendable {
        public let key: String
        public let admin: Bool
        public let asker: Bool
        public let other: Bool
        public let owner: Bool
    }
    public struct PlanNote: Decodable, Sendable {
        public let limit: Bool
        public let other: Bool
        public let none: Bool
    }
    public struct Members: Decodable, Sendable {
        public let full: [Int]?
        public let room: [Int]?
        public let key: String
        public let one: String
    }
    public struct Refusal: Decodable, Sendable {
        public let members: String?
        public let tooLong: String?
        public let storage: String?
        public let daily: String?
        public let other: String?
        public let missing: String?
    }
    public struct Storage: Decodable, Sendable {
        public let level: Level?
        public let own: Level?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let constants: Constants
    public let pause: Pause?
    public let made: Pause?
    public let canContinue: CanContinue
    public let wait: Wait?
    public let old: Wait?
    public let fix: Fix
    public let accept: Accept
    public let closed: ClosedNote
    public let plan: PlanNote
    public let members: Members
    public let refusal: Refusal
    public let storage: Storage
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the composer: channel references, drafts kept on the device and folds of long messages.
public struct InsightChatComposer: Decodable, Sendable {
    public struct Channel: Decodable, Sendable {
        public let id: String
        public let name: String
        public let isMember: Bool
    }
    public struct Part: Decodable, Sendable {
        public let text: String
        public let name: String?
    }
    public struct Resolved: Decodable, Sendable {
        public let id: String
        public let known: Channel?
    }
    public struct Draft: Decodable, Sendable {
        public let text: String
        public let at: Int
    }
    public struct Query: Decodable, Sendable {
        public let start: Int
        public let query: String
    }
    public struct Inserted: Decodable, Sendable {
        public let text: String
        public let caret: Int
    }
    public struct Drafts: Decodable, Sendable {
        public let key: String
        public let thread: String
        public let refreshed: Draft?
        public let blanked: [String]
        public let read: [String]
    }
    public struct Talks: Decodable, Sendable {
        public let answers: Bool
        public let opens: Bool
        public let selfTalk: Bool
        public let person: Bool
        public let joined: Bool
        public let plain: Bool
    }
    public struct Fold: Decodable, Sendable {
        public let lead: String
        public let more: Int
    }
    public struct TalkLines: Decodable, Sendable {
        public let web: Int
        public let phone: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let pickLimit: Int
    public let draftTtl: Int
    public let maxDrafts: Int
    public let talkLines: TalkLines
    public let parts: [Part]
    public let refs: [String: String]
    public let resolved: Resolved?
    public let renamed: Resolved?
    public let unknown: Resolved?
    public let options: [Channel]
    public let query: Query?
    public let queryNone: Query?
    public let inserted: Inserted
    public let drafts: Drafts
    public let talks: Talks
    public let fold: Fold?
    public let short: Fold?
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the chat timeline's small decisions and why a message didn't wake an agent it named.
public struct InsightChatReach: Decodable, Sendable {
    public struct ChatUsage: Decodable, Sendable {
        public struct Line: Decodable, Sendable {
            public let model: String
            public let tokens: Int
        }
        public let model: String
        public let input: Int
        public let output: Int
        public let line: Line
    }
    public struct ReachEntry: Decodable, Sendable {
        public let agentId: String
        public let handle: String
        public let reason: String
        public let consultationId: String?
        public let outside: Bool
        public let keptPrivate: Bool
        public let noAi: Bool
        public let routinePost: Bool
        public let userId: String?
        public let key: String
        public let opens: Bool
    }
    public struct Motion: Decodable, Sendable {
        public let fresh: Bool
        public let old: Bool
        public let loaded: Bool
    }
    public struct Runs: Decodable, Sendable {
        public let solo: String
        public let start: String
        public let mid: String
        public let end: String
        public let cut: String
    }
    public struct Bottom: Decodable, Sendable {
        public let near: Bool
        public let far: Bool
    }
    public struct Screen: Decodable, Sendable {
        public let above: Bool
        public let not: Bool
    }
    public struct Keys: Decodable, Sendable {
        public let up: Bool
        public let page: Bool
        public let space: Bool
        public let plainSpace: Bool
        public let down: Bool
    }
    public struct Topics: Decodable, Sendable {
        public let dev: String
        public let support: String
        public let marketing: String
        public let data: String
        public let product: String
        public let general: String
        public let none: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let window: Int
    public let bottomPx: Double
    public let topics: [String]
    public let usage: ChatUsage?
    public let noUsage: [String: String]?
    public let motion: Motion
    public let runs: Runs
    public let bottom: Bottom
    public let screen: Screen
    public let keys: Keys
    public let topicsOf: Topics
    public let suggestions: [String]
    public let reach: [ReachEntry]
    public let handoffs: [String]
    public let byAccess: [Bool]
    public let warnings: [String]
    public let own: [String]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the storage services and the scope grants agents may be given.
public struct InsightStorageScopes: Decodable, Sendable {
    public struct S3Input: Decodable, Sendable {
        public let provider: String
        public let endpoint: String
        public let region: String
        public let bucket: String
        public let prefix: String?
        public let pathStyle: Bool
        public let accessKeyId: String?
        public let secretAccessKey: String?
    }
    public struct ScopeRowView: Decodable, Sendable {
        public let key: String
        public let label: String
        public let sensitive: Bool
    }
    public struct Group: Decodable, Sendable {
        public let id: String
        public let name: String
        public let note: String
        public let scopes: [ScopeRowView]
    }
    public struct SummaryRow: Decodable, Sendable {
        public let id: String
        public let name: String
        public let granted: String
        public let gated: [String]
    }
    public struct Summary: Decodable, Sendable {
        public let rows: [SummaryRow]
        public let total: Int
        public let granted: Int
        public let connectors: Int
    }
    public struct Fields: Decodable, Sendable {
        public let r2: [String]?
        public let other: [String]?
    }
    public struct Inputs: Decodable, Sendable {
        public let r2: S3Input
        public let b2: S3Input
        public let s3: S3Input
        public let other: S3Input
    }
    public struct Missing: Decodable, Sendable {
        public let r2: [String]
        public let saved: [String]
        public let s3: [String]
    }
    public struct Form: Decodable, Sendable {
        public let endpoint: String
        public let prefix: String
        public let keys: String
        public let empty: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let providers: [String]
    public let regions: Int
    public let fields: Fields
    public let inputs: Inputs
    public let missing: Missing
    public let region: String
    public let none: String
    public let form: Form
    public let policy: String
    public let brand: String
    public let key: String
    public let scopeKey: String
    public let groups: [Group]
    public let summary: Summary
    public let custom: [ScopeRowView]
    public let line: String
    public let summaryLine: [InsightSummaryRow]
}

/// A host-computed summary of the events an agent's conversation got: notice cards, joins, reports and stopped runs.
public struct InsightChatNotices: Decodable, Sendable {
    public struct Notice: Decodable, Sendable {
        public let kind: String
        public let text: String
        public let from: String?
        public let refs: [String: String]
    }
    public struct Member: Decodable, Sendable {
        public let kind: String
        public let id: String
    }
    public struct Join: Decodable, Sendable {
        public let kind: String
        public let members: [Member]
        public let byUserId: String?
    }
    public struct Stopped: Decodable, Sendable {
        public let runId: String
        public let byUserId: String
        public let byName: String
        public let byAgentId: String?
        public let byAgentName: String
        public let label: String
        public let was: String
        public let reason: String?
    }
    public struct Stopper: Decodable, Sendable {
        public let kind: String
        public let agentId: String?
        public let userId: String?
    }
    public struct GitHub: Decodable, Sendable {
        public let comment: String
        public let merged: String
        public let review: String
        public let other: String
    }
    public struct Stoppers: Decodable, Sendable {
        public let agent: Stopper?
        public let you: Stopper?
        public let person: Stopper?
        public let none: Stopper?
    }
    public struct Names: Decodable, Sendable {
        public let agent: String?
        public let person: String?
        public let you: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let kinds: [String]
    public let agentOnly: [String]
    public let notice: Notice?
    public let talker: Notice?
    public let quiet: Bool
    public let event: Bool
    public let returnLine: Bool
    public let talkerReply: Bool
    public let waited: Bool
    public let routine: String?
    public let handle: String?
    public let skipped: [String]?
    public let join: Join?
    public let github: GitHub
    public let settled: [String]
    public let answered: [String]
    public let answeredNotice: Bool
    public let report: String?
    public let stopped: Stopped?
    public let stopper: Stoppers
    public let names: Names
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the app as a person sees it: its icon choices and the screens a card opens.
public struct InsightAppShell: Decodable, Sendable {
    public struct MadeIcon: Decodable, Sendable {
        public let sky: String
        public let color: String
        public let look: String
        public let pose: String
    }
    public struct Page: Decodable, Sendable {
        public let id: String
        public let web: String
        public let phone: String?
        public let may: String?
        public let label: String
    }
    public struct Made: Decodable, Sendable {
        public let skies: [String]
        public let expressions: [String]
        public let poses: [String]
        public let faces: [String]
        public let accessories: [String]
        public let looks: [String]
        public let `default`: MadeIcon
        public let count: Int
        public let first: MadeIcon?
        public let last: MadeIcon?
    }
    public struct Bad: Decodable, Sendable {
        public let prefix: MadeIcon?
        public let sky: MadeIcon?
        public let look: MadeIcon?
        public let extra: MadeIcon?
    }
    public struct Names: Decodable, Sendable {
        public let night: String
        public let phone: String
    }
    public struct Checks: Decodable, Sendable {
        public let yes: Bool
        public let no: Bool
    }
    public struct Paths: Decodable, Sendable {
        public let agent: String?
        public let channel: String?
        public let missingAgent: String?
        public let plain: String?
        public let none: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let icons: [String]
    public let defaultIcon: String
    public let phoneIcon: String
    public let made: Made
    public let madeId: String
    public let parsed: MadeIcon?
    public let leaningAccessory: MadeIcon?
    public let facingAccessory: Bool
    public let bad: Bad
    public let names: Names
    public let pages: [Page]
    public let page: Page?
    public let missing: Page?
    public let app: Checks
    public let paths: Paths
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a workspace's standing and plan: holds, the paid return, the offer and its discount.
public struct InsightBillingPlans: Decodable, Sendable {
    public struct Line: Decodable, Sendable {
        public let key: String
        public let plan: String?
    }
    public struct Room: Decodable, Sendable {
        public let key: String
        public let people: Int?
        public let files: String?
    }
    public struct Offer: Decodable, Sendable {
        public let key: String
        public let name: String
        public let price: String?
        public let people: Int?
    }
    public struct Discount: Decodable, Sendable {
        public let percent: Int
        public let months: Int
        public let price: String
    }
    public struct Standing: Decodable, Sendable {
        public let active: Bool
        public let none: Bool
        public let held: Bool
        public let payment: String?
        public let unknown: String?
        public let activeHold: String?
    }
    public struct Paid: Decodable, Sendable {
        public let isPaid: Bool
        public let plan: String?
        public let period: String?
        public let notPaid: Bool
    }
    public struct Lines: Decodable, Sendable {
        public let on: Line
        public let month: Line
        public let year: Line
        public let plan: Line
    }
    public struct Rooms: Decodable, Sendable {
        public let both: Room?
        public let own: Room?
        public let none: Room?
        public let people: Room?
    }
    public struct Computer: Decodable, Sendable {
        public let on: String
        public let startingTold: String
        public let starting: String
    }
    public struct Held: Decodable, Sendable {
        public let turnedOn: Bool
        public let after: [String]
        public let silently: Bool
        public let none: [String]
        public let firstLook: Bool
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let holds: [String]
    public let periods: [String]
    public let standing: Standing
    public let move: [String]
    public let paid: Paid
    public let line: Lines
    public let room: Rooms
    public let computer: Computer
    public let held: Held
    public let offer: Offer?
    public let alone: Offer?
    public let discount: Discount?
    public let none: Offer?
    public let lineText: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a message's fenced blocks: a chart's data and a code block's language and tokens.
public struct InsightFencedBlocks: Decodable, Sendable {
    public struct Series: Decodable, Sendable {
        public let name: String
        public let values: [Double]
    }
    public struct Chart: Decodable, Sendable {
        public let kind: String
        public let title: String
        public let labels: [String]
        public let series: [Series]
        public let unit: String?
        public let stacked: Bool
        public let vertical: Bool
    }
    public struct BarSegment: Decodable, Sendable {
        public let series: Int
        public let value: Double
        public let from: Double
        public let to: Double
        public let end: Bool
    }
    public struct Table: Decodable, Sendable {
        public let header: [String]
        public let rows: [[String]]
    }
    public struct Token: Decodable, Sendable {
        public let kind: String
        public let text: String
    }
    public struct Values: Decodable, Sendable {
        public let percent: String
        public let money: String
        public let ms: String
        public let plain: String
    }
    public struct Kpi: Decodable, Sendable {
        public let value: Double?
        public let delta: String?
        public let unit: String?
    }
    public struct Code: Decodable, Sendable {
        public let label: String
        public let unknown: String
        public let path: String
        public let noPath: String
        public let json: String
        public let isJson: Bool
        public let lines: [[Token]]
        public let diff: [Token]
        public let removed: [Token]
        public let plain: [[Token]]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let maxPoints: Int
    public let maxSeries: Int
    public let chart: Chart
    public let bars: [[BarSegment]]
    public let point: String
    public let shares: [Double]
    public let table: Table
    public let value: Values
    public let number: Kpi
    public let code: Code
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of live blocks: what a page may say, a poll, the shared state and reconnect waits.
public struct InsightLiveBlocks: Decodable, Sendable {
    public struct Event: Decodable, Sendable {
        public let type: String
        public let height: Int?
        public let used: Bool?
        public let name: String?
        public let options: [String]?
        public let text: String?
        public let label: String?
        public let ready: Bool?
        public let hint: String?
        public let message: String?
    }
    public struct Events: Decodable, Sendable {
        public let ready: Event?
        public let height: Event?
        public let draft: Event?
        public let draw: Event?
        public let foreign: Event?
        public let notJson: Bool
        public let drawUnused: Bool
    }
    public struct Tally: Decodable, Sendable {
        public let option: Int
        public let label: String
        public let voters: [String]
        public let share: Double
    }
    public struct Polls: Decodable, Sendable {
        public let options: [String]
        public let tallies: [Tally]
        public let answered: Int
        public let open: Bool
        public let closed: Bool
        public let toggled: [Int]
        public let multiple: [Int]
        public let removed: [Int]
    }
    public struct Shared: Decodable, Sendable {
        public let changesKeys: [String]
        public let pageKeys: [String]
    }
    public struct Backoff: Decodable, Sendable {
        public let step0: Int
        public let step4: Int
        public let capped: Int
        public let delay: Int
        public let hinted: Int
        public let reason: String
        public let parsed: Int?
        public let none: Int?
        public let healthy: Int
    }
    public struct Boot: Decodable, Sendable {
        public let script: String
        public let escaped: Bool
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let viewport: String
    public let settle: Int
    public let events: Events
    public let poll: Polls
    public let state: Shared
    public let backoff: Backoff
    public let boot: Boot
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of artifact kinds, patches, tables and file names.
public struct InsightArtifacts: Decodable, Sendable {
    public struct Ref: Decodable, Sendable {
        public let id: String
        public let kind: String
        public let version: Int?
        public let deleted: Bool
    }
    public struct PatchLine: Decodable, Sendable {
        public let kind: String
        public let text: String
        public let old: Int?
        public let new: Int?
    }
    public struct SideCell: Decodable, Sendable {
        public let n: Int
        public let text: String
        public let kind: String
    }
    public struct SideRow: Decodable, Sendable {
        public let hunk: String?
        public let left: SideCell?
        public let right: SideCell?
    }
    public struct Patch: Decodable, Sendable {
        public struct Counts: Decodable, Sendable {
            public let added: Int
            public let removed: Int
        }
        public let counts: Counts
        public let lines: [PatchLine]
        public let side: [SideRow]
    }
    public struct Texts: Decodable, Sendable {
        public let document: String?
        public let file: String?
        public let table: String?
    }
    public struct Shown: Decodable, Sendable {
        public let files: Int
        public let videos: Int
    }
    public struct ShownFiles: Decodable, Sendable {
        public let five: Int
        public let six: Int
        public let seven: Int
    }
    public struct Names: Decodable, Sendable {
        public let document: String
        public let table: String
        public let file: String
        public let empty: String
    }
    public struct Icon: Decodable, Sendable {
        public let kind: String
        public let icon: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let kinds: [String]
    public let cards: [String]
    public let icons: [Icon]
    public let shown: Shown
    public let text: Texts
    public let shownFiles: ShownFiles
    public let refs: [Ref]
    public let patch: Patch
    public let csv: String
    public let sorted: [String]
    public let descending: [String]
    public let names: Names
    public let start: String
    public let preview: [String]
    public let delimited: [[String]]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of one approval card: its requests, the line, the runs and the phases.
public struct InsightApprovalCard: Decodable, Sendable {
    public struct Place: Decodable, Sendable {
        public let id: String
        public let position: Int
        public let count: Int
        public let waitsOn: String?
        public let waitsOnAt: Int?
        public let freeSince: Int?
    }
    public struct DigestRow: Decodable, Sendable {
        public let id: String
        public let title: String
        public let agentId: String
        public let count: Int
        public let detail: String
    }
    public struct Timing: Decodable, Sendable {
        public let running: Int
        public let stale: Int
        public let digestRows: Int
    }
    public struct Scope: Decodable, Sendable {
        public let ids: [String]
        public let waiting: Int
        public let blocked: Int
    }
    public struct AgentGroup: Decodable, Sendable {
        public let agentId: String
        public let ids: [String]
    }
    public struct OwnWords: Decodable, Sendable {
        public let why: String?
        public let origin: String?
    }
    public struct Digest: Decodable, Sendable {
        public let routine: [String]
        public let rows: [DigestRow]
        public let hidden: Int
        public let folds: Bool
    }
    public struct Phases: Decodable, Sendable {
        public let waiting: String
        public let queued: String
        public let running: String
        public let ahead: String
        public let late: String
        public let cancelled: String
    }
    public struct Ahead: Decodable, Sendable {
        public let asking: String?
        public let scheduled: String?
        public let lapsed: String?
        public let unapproved: String?
    }
    public struct Statuses: Decodable, Sendable {
        public let done: String?
        public let queued: String?
        public let waiting: String?
    }
    public struct Escaped: Decodable, Sendable {
        public let late: String
        public let open: String
    }
    public struct Words: Decodable, Sendable {
        public let third: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let reasonMax: Int
    public let timing: Timing
    public let card: [String]
    public let scope: Scope
    public let byAgent: [AgentGroup]
    public let deadline: Int?
    public let cards: [[String]]
    public let line: [Place]
    public let ownWords: OwnWords
    public let always: [String]
    public let alwaysAlso: [String]
    public let runs: [[String]]
    public let runKeys: [String]
    public let digest: Digest
    public let phases: Phases
    public let ahead: Ahead
    public let statuses: Statuses
    public let escaped: Escaped
    public let words: Words
    public let lineText: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the phone's task manager: rows, sections, an agent's tasks and their badge.
public struct InsightTaskManager: Decodable, Sendable {
    public struct Row: Decodable, Sendable {
        public let id: String
        public let state: String
        public let section: String
        public let held: Bool
    }
    public struct Grouped: Decodable, Sendable {
        public let you: [String]
        public let working: [String]
        public let later: [String]
    }
    public struct AgentRow: Decodable, Sendable {
        public let id: String
        public let here: Bool
    }
    public struct Agent: Decodable, Sendable {
        public let rows: [AgentRow]
        public let working: Int
        public let waiting: Int
        public let you: Int
        public let stoppable: [String]
    }
    public struct Badge: Decodable, Sendable {
        public let count: Int
        public let mark: String
        public let waiting: Int?
        public let room: Double
    }
    public struct Hrefs: Decodable, Sendable {
        public let chat: String?
        public let handoff: String?
        public let background: String?
        public let agentTasks: String
        public let plain: String
    }
    public struct Words: Decodable, Sendable {
        public struct Line: Decodable, Sendable {
            public let who: String?
            public let place: String?
        }
        public let routine: Line
        public let person: Line
        public let agent: Line
        public let asked: String?
        public let mine: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let states: [String]
    public let rowStates: [String]
    public let sections: [String]
    public let rows: [Row]
    public let grouped: Grouped
    public let agent: Agent
    public let badge: Badge
    public let busy: [String]
    public let hrefs: Hrefs
    public let words: Words
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the phone's agent import: the picks, the plan and where the person lands.
public struct InsightImportPhone: Decodable, Sendable {
    public struct Agent: Decodable, Sendable {
        public let id: String
        public let name: String
        public let role: String
        public let handle: String?
        public let wanted: String?
        public let status: String
        public let reason: String?
        public let asks: String?
        public let free: Bool
        public let on: Bool
    }
    public struct Group: Decodable, Sendable {
        public let kind: String
        public let coming: Int
        public let total: Int
        public let free: [String]
        public let on: Bool
    }
    public struct Landing: Decodable, Sendable {
        public let href: String
        public let how: String
    }
    public struct Consts: Decodable, Sendable {
        public let maxBytes: Int
        public let textMaxBytes: Int
    }
    public struct Picks: Decodable, Sendable {
        public let read: [Bool]
        public let archive: Bool
        public let archives: Bool
    }
    public struct Caps: Decodable, Sendable {
        public let pasted: Int
        public let manifest: Int
        public let plain: Int
    }
    public struct Secrets: Decodable, Sendable {
        public let env: Bool
        public let ssh: Bool
        public let key: Bool
        public let note: Bool
    }
    public struct Landings: Decodable, Sendable {
        public let single: Landing?
        public let many: Landing?
        public let left: Landing?
    }
    public struct Counts: Decodable, Sendable {
        public let done: Int
        public let total: Int
        public let partial: Bool
        public let capped: Int
    }
    public struct Paste: Decodable, Sendable {
        public let link: String?
        public let text: String?
        public let blank: String?
    }
    public struct Hrefs: Decodable, Sendable {
        public let connection: String?
        public let file: String?
        public let model: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let kinds: [String]
    public let consts: Consts
    public let picks: Picks
    public let agents: [Agent]
    public let groups: [Group]
    public let caps: Caps
    public let secrets: Secrets
    public let arrived: [String]
    public let landing: Landings
    public let counts: Counts
    public let paste: Paste
    public let hrefs: Hrefs
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of an agent's trail and month in pixels.
public struct InsightPixelStrips: Decodable, Sendable {
    public struct Consts: Decodable, Sendable {
        public let trailCell: Double
        public let stripRows: Int
        public let monthCell: Double
        public let monthRows: Int
    }
    public struct Gradient: Decodable, Sendable {
        public let name: String
        public let top: String
        public let bottom: String
    }
    public struct Tones: Decodable, Sendable {
        public let rose: [String]
        public let roseDeep: [String]
        public let sky: [String]
        public let spriteSky: String
        public let spriteRose: String
    }
    public struct CellRun: Decodable, Sendable {
        public let color: String
        public let cells: [[Int]]
    }
    public struct Strip: Decodable, Sendable {
        public let width: Int
        public let runs: [CellRun]
        public let cells: Int
        public let mark: [CellRun]
        public let markCells: Int
    }
    public struct Now: Decodable, Sendable {
        public let days: Int
        public let today: Int
    }
    public struct Month: Decodable, Sendable {
        public let now: Now
        public let width: Int
        public let runs: [CellRun]
        public let cells: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let consts: Consts
    public let gradients: [Gradient]
    public let tones: Tones
    public let strip: Strip
    public let month: Month
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a mission's plan track, waits and sessions.
public struct InsightMissionTrack: Decodable, Sendable {
    public struct Track: Decodable, Sendable {
        public let items: [String]
        public let counted: [String]
        public let single: String?
        public let dropped: String?
    }
    public struct Progress: Decodable, Sendable {
        public let items: [Int]
        public let counted: [Int]
    }
    public struct Cards: Decodable, Sendable {
        public let reviews: [String]
        public let decisions: [String]
    }
    public struct Computer: Decodable, Sendable {
        public let on: String
        public let cloud: String
        public let off: String
    }
    public struct Mission: Decodable, Sendable {
        public let active: Bool
        public let done: Bool
        public let waiting: Int
        public let noAct: Int
        public let cards: Cards
        public let taken: [String]
        public let recommended: String?
        public let notRecommended: String?
        public let rows: [String]
        public let computer: Computer
    }
    public struct Sessions: Decodable, Sendable {
        public let live: [String]
        public let minutes: Int?
        public let hours: Int?
        public let noHours: Int?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let cells: [String]
    public let openStates: [String]
    public let track: Track
    public let progress: Progress
    public let mission: Mission
    public let sessions: Sessions
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the app's picker options, levels and Connectors links.
public struct InsightPickerSections: Decodable, Sendable {
    public struct LevelIcon: Decodable, Sendable {
        public let level: String
        public let icon: String
    }
    public struct Option: Decodable, Sendable {
        public let key: String
        public let label: String
        public let sub: String?
        public let section: String?
        public let depth: Int?
        public let disabled: Bool
        public let value: String?
    }
    public struct Section: Decodable, Sendable {
        public let key: String
        public let title: String?
        public let keys: [String]
    }
    public struct TextPair: Decodable, Sendable {
        public let a: String
        public let b: String
    }
    public struct Filter: Decodable, Sendable {
        public let ada: [String]
        public let keyword: [String]
        public let none: Int
        public let visible: Int
        public let visibleQuery: [String]
    }
    public struct Toggle: Decodable, Sendable {
        public let on: [String]
        public let off: [String]
        public let picked: Bool
        public let unpicked: Bool
    }
    public struct LevelsInfo: Decodable, Sendable {
        public let read: String?
        public let unknown: String?
        public let noneIcon: String
        public let readIcon: String
        public let writeIcon: String
    }
    public struct Hrefs: Decodable, Sendable {
        public let root: String
        public let category: String
    }
    public struct Picks: Decodable, Sendable {
        public let index: Int?
        public let missing: Int?
        public let keys: [String]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let searchFrom: Int
    public let liveUpTo: Int
    public let connectors: String
    public let levels: [String]
    public let levelIcons: [LevelIcon]
    public let options: [Option]
    public let sections: [Section]
    public let text: TextPair
    public let filter: Filter
    public let toggle: Toggle
    public let levelsInfo: LevelsInfo
    public let hrefs: Hrefs
    public let picks: Picks
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of sign-in steps, arrival and thread work.
public struct InsightSignInSteps: Decodable, Sendable {
    public struct PathPair: Decodable, Sendable {
        public let step: String
        public let path: String
    }
    public struct StepInfo: Decodable, Sendable {
        public let password: String?
        public let unknown: String?
        public let path: String
    }
    public struct Href: Decodable, Sendable {
        public let pathname: String
        public let params: [String: String]
    }
    public struct Depth: Decodable, Sendable {
        public let two: Int
        public let zero: Int
        public let word: Int
        public let none: Int
        public let array: Int
    }
    public struct Ids: Decodable, Sendable {
        public let one: String
        public let two: String
        public let zero: String
    }
    public struct Flow: Decodable, Sendable {
        public let start: String
        public let access: String?
        public let email: String
        public let password: Bool?
        public let providers: [String]?
    }
    public struct Arrive: Decodable, Sendable {
        public let general: String?
        public let none: String?
    }
    public struct Setup: Decodable, Sendable {
        public let solo: [String]
        public let people: [String]
        public let shared: [String]
    }
    public struct Threads: Decodable, Sendable {
        public let working: [String]
        public let ask: Bool
        public let noneAsk: Bool
        public let prompt: String
        public let one: String
        public let none: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let steps: [String]
    public let paths: [PathPair]
    public let starts: [String]
    public let step: StepInfo
    public let href: Href
    public let plain: Href
    public let depth: Depth
    public let ids: Ids
    public let flow: Flow
    public let arrive: Arrive
    public let setup: Setup
    public let threads: Threads
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of Agentes' waiting, working and free lines.
public struct InsightTeamLines: Decodable, Sendable {
    public struct Work: Decodable, Sendable {
        public let key: String
        public let kind: String
        public let what: String?
        public let since: Int64
    }
    public struct Approval: Decodable, Sendable {
        public let id: String
        public let title: String
        public let createdAt: Int64
    }
    public struct Line: Decodable, Sendable {
        public let agentId: String
        public let agentName: String
        public let work: Work?
        public let approval: Approval?
        public let waitingCount: Int
        public let at: Int64?
        public let preview: String?
        public let computer: String?
        public let state: String
    }
    public struct Busy: Decodable, Sendable {
        public let agents: [String]
        public let channels: [String]
    }
    public struct AgoInfo: Decodable, Sendable {
        public let now: String
        public let minutes: String
        public let hours: String
        public let days: String
        public let units: [String]
    }
    public struct Spend: Decodable, Sendable {
        public let kind: String
        public let spentUsd: Double?
        public let budgetUsd: Double?
        public let percent: Double?
        public let fraction: Double
    }
    public struct SpendInfo: Decodable, Sendable {
        public let money: Spend
        public let percent: Spend
        public let noBudget: Spend
    }
    public struct CanUse: Decodable, Sendable {
        public let key: String
        public let label: String
        public let app: Bool
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let sections: [String]
    public let kinds: [String]
    public let waiting: [Line]
    public let working: [Line]
    public let free: [Line]
    public let freeNoOffline: [String]
    public let busy: Busy
    public let ago: AgoInfo
    public let spend: SpendInfo
    public let canUse: [CanUse]
    public let canUseAll: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of Conversas' arranged parts and split handoff.
public struct InsightChatsArrange: Decodable, Sendable {
    public struct Layout: Decodable, Sendable {
        public let order: [String]
        public let hidden: [String]
        public let field: Bool
    }
    public struct Parsed: Decodable, Sendable {
        public let layout: Layout
        public let bad: Layout
        public let moved: Layout
        public let shownAgain: Layout
        public let onlyHidden: Layout
        public let serialized: String?
        public let defaultSerialized: String?
        public let isDefault: Bool
    }
    public struct Shows: Decodable, Sendable {
        public let recent: Bool
        public let widgets: Bool
        public let other: Bool
    }
    public struct ChatTarget: Decodable, Sendable {
        public let channelId: String
        public let threadId: String?
    }
    public struct Chats: Decodable, Sendable {
        public let first: ChatTarget?
        public let pushed: ChatTarget?
        public let same: Bool
        public let key: String?
        public let href: ChatTarget?
        public let handoff: ChatTarget?
        public let handoffOff: ChatTarget?
        public let pushedOff: ChatTarget?
    }
    public struct Handoff: Decodable, Sendable {
        public let kind: String
        public let chat: ChatTarget
    }
    public struct Handoffs: Decodable, Sendable {
        public let toPush: Handoff?
        public let toSplit: Handoff?
        public let none: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let parts: [String]
    public let last: String
    public let `default`: Layout
    public let parsed: Parsed
    public let shows: Shows
    public let chats: Chats
    public let handoffs: Handoffs
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of invitation links and the join ask.
public struct InsightAuthInvites: Decodable, Sendable {
    public struct Tokens: Decodable, Sendable {
        public let good: Bool
        public let short: Bool
        public let spaced: Bool
    }
    public struct Target: Decodable, Sendable {
        public let kind: String
        public let email: String?
        public let access: String?
    }
    public struct SignUp: Decodable, Sendable {
        public let pendingSignUp: Target?
        public let signedIn: Target?
        public let signedOut: Target?
        public let noAccess: Target?
    }
    public struct Stored: Decodable, Sendable {
        public let token: String
        public let kind: String
        public let mail: String?
    }
    public struct After: Decodable, Sendable {
        public let kind: String
        public let token: String?
        public let mail: String?
        public let path: String?
    }
    public struct Purpose: Decodable, Sendable {
        public let key: String
        public let org: String
    }
    public struct Purposes: Decodable, Sendable {
        public let link: Purpose?
        public let join: Purpose?
        public let closed: String?
        public let none: String?
    }
    public struct Bold: Decodable, Sendable {
        public let text: String
        public let bold: Bool
    }
    public struct Where: Decodable, Sendable {
        public let own: String
        public let cloud: String
        public let already: String
    }
    public struct Ask: Decodable, Sendable {
        public let email: [Int]
        public let you: [Int]
        public let actionEmail: String?
        public let actionYou: String?
    }
    public struct ReadAsked: Decodable, Sendable {
        public let token: String
        public let key: String
        public let name: String
        public let email: String
        public let org: String
        public let server: String
    }
    public struct AskedInfo: Decodable, Sendable {
        public let stored: String
        public let read: ReadAsked?
        public let bad: String?
    }
    public struct Answer: Decodable, Sendable {
        public let state: String
        public let orgId: String?
        public let reason: String?
    }
    public struct Answers: Decodable, Sendable {
        public let joined: Answer?
        public let pending: Answer?
        public let denied: Answer?
        public let ended: Answer?
    }
    public struct Resumes: Decodable, Sendable {
        public let signIn: Bool
        public let other: Bool
    }
    public struct Invites: Decodable, Sendable {
        public let email: Stored?
        public let link: Stored?
        public let none: Stored?
        public let bad: Stored?
        public let afterEmail: After?
        public let afterLink: After?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let steps: [String]
    public let tokens: Tokens
    public let signUp: SignUp
    public let invites: Invites
    public let purpose: Purposes
    public let bold: [Bold]
    public let whereTo: Where
    public let ask: Ask
    public let asked: AskedInfo
    public let answers: Answers
    public let resumes: Resumes
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what waits on you and what just finished.
public struct InsightWaitingNow: Decodable, Sendable {
    public struct Icon: Decodable, Sendable {
        public let kind: String
        public let icon: String
    }
    public struct Item: Decodable, Sendable {
        public let key: String
        public let kind: String
        public let agentId: String?
        public let title: String
        public let createdAt: Int64?
        public let expiresAt: Int64?
        public let weight: Int
        public let href: String?
        public let threadId: String?
        public let missionId: String?
    }
    public struct Stack: Decodable, Sendable {
        public let first: Item?
        public let rest: Int
        public let stacked: Bool
        public let faces: [String]
    }
    public struct Words: Decodable, Sendable {
        public let approvalVerb: String
        public let questionChip: String
        public let missionIcon: String
    }
    public struct Finished: Decodable, Sendable {
        public let key: String
        public let agentId: String
        public let kind: String
        public let what: String?
        public let at: Int64
        public let href: String?
    }
    public struct Greeting: Decodable, Sendable {
        public let kind: String
        public let finished: Finished?
        public let working: Int?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let kinds: [String]
    public let icons: [Icon]
    public let items: [Item]
    public let count: Int
    public let stack: Stack
    public let words: Words
    public let threads: [String]
    public let ended: [String]
    public let finished: [Finished]
    public let inbox: [Finished]
    public let latest: Finished?
    public let dismissed: String?
    public let kept: Int
    public let greeting: Greeting
    public let fresh: Int64
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the agent and team peeking past a conversation's end.
public struct InsightChatPeek: Decodable, Sendable {
    public struct Consts: Decodable, Sendable {
        public let size: Double
        public let at: Double
        public let rearm: Double
        public let rise: Double
        public let step: Double
        public let gap: Double
        public let overEnd: Double
        public let max: Int
        public let toolbarTop: Double
    }
    public struct Field: Decodable, Sendable {
        public let left: Double
        public let right: Double
        public let flatLeft: Double
        public let flatRight: Double
    }
    public struct Pull: Decodable, Sendable {
        public let past: Double
        public let above: Double
        public let rest: Bool
        public let moving: Bool
        public let dragging: Double
        public let released: Double
        public let movingKeyboard: Double
    }
    public struct Arms: Decodable, Sendable {
        public let at: Bool
        public let before: Bool
        public let held: Bool
        public let loose: Bool
    }
    public struct Pose: Decodable, Sendable {
        public let y: Double
        public let opacity: Double
    }
    public struct Poses: Decodable, Sendable {
        public let up: Pose
        public let half: Pose
        public let down: Pose
        public let reduced: Pose
    }
    public struct Who: Decodable, Sendable {
        public let dm: String?
        public let last: String?
        public let peopleOnly: String?
    }
    public struct TeamFace: Decodable, Sendable {
        public let id: String
        public let rank: Int
    }
    public struct Span: Decodable, Sendable {
        public let left: Double
        public let right: Double
        public let faces: Int
    }
    public struct Team: Decodable, Sendable {
        public let peekers: [String]
        public let row: [TeamFace]
        public let width5: Double
        public let width1: Double
        public let width0: Double
        public let floor: Double
        public let floorToolbar: Double
        public let wide: Span
        public let narrow: Span
        public let middle: Pose
        public let outer: Pose
        public let reduced: Pose
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let consts: Consts
    public let field: Field
    public let pull: Pull
    public let arms: Arms
    public let poses: Poses
    public let who: Who
    public let team: Team
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the connector tool review's steps and choices.
public struct InsightToolReview: Decodable, Sendable {
    public struct Key: Decodable, Sendable {
        public let step: String
        public let key: String
    }
    public struct Steps: Decodable, Sendable {
        public let catalog: [String]
        public let address: [String]
        public let keys: [Key]
        public let new: String
        public let existing: String
        public let connectAdmin: String
        public let connectViewer: String
        public let reviewAdmin: String
        public let reviewViewer: String
        public let key: String
        public let unknown: String
    }
    public struct Targets: Decodable, Sendable {
        public let server: String
        public let catalog: String
        public let loading: String
        public let none: String
    }
    public struct Levels: Decodable, Sendable {
        public let read: [String]
        public let sensitive: [String]
        public let usual: [String]
        public let sensitiveChoices: [String]
        public let fewer: [String]
    }
    public struct Tool: Decodable, Sendable {
        public let name: String
        public let label: String
        public let subject: String
        public let level: String
        public let suggested: String
        public let sensitive: Bool
        public let pending: Bool
        public let levels: [String]?
    }
    public struct State: Decodable, Sendable {
        public let empty: Int
        public let chosen: String
        public let waitingBefore: Bool
        public let waitingAfter: Bool
        public let confirmedLevel: String?
        public let accepted: [String]
        public let again: Int
        public let levelsKept: Int
    }
    public struct Hit: Decodable, Sendable {
        public let name: String
        public let tech: Bool
    }
    public struct Subject: Decodable, Sendable {
        public let subject: String
        public let label: String
        public let tools: [String]
        public let hits: [Hit]
    }
    public struct Waiting: Decodable, Sendable {
        public let all: [Hit]
        public let technical: [Hit]
    }
    public struct Href: Decodable, Sendable {
        public let pathname: String
        public let params: [String: String]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let steps: Steps
    public let targets: Targets
    public let levels: Levels
    public let tools: [Tool]
    public let pending: Int
    public let state: State
    public let subjects: [Subject]
    public let subjectsAll: Int
    public let waiting: Waiting
    public let href: Href
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of where live files and slides open.
public struct InsightLiveRoutes: Decodable, Sendable {
    public struct Screen: Decodable, Sendable {
        public let kind: String
        public let screen: String
    }
    public struct Icon: Decodable, Sendable {
        public let kind: String
        public let icon: String
    }
    public struct Symbol: Decodable, Sendable {
        public let kind: String
        public let symbol: String
    }
    public struct SlideScreen: Decodable, Sendable {
        public let key: String
        public let screen: String
    }
    public struct Tool: Decodable, Sendable {
        public let tool: String
        public let symbol: String
    }
    public struct Kind: Decodable, Sendable {
        public let slides: String?
        public let unknown: String?
        public let opens: Bool
        public let closed: Bool
    }
    public struct Route: Decodable, Sendable {
        public let pathname: String
        public let params: [String: String]
    }
    public struct Routes: Decodable, Sendable {
        public let live: Route
        public let anchored: Route
        public let here: Route
        public let slide: Route
        public let showAt: Route
        public let showFollow: Route
        public let text: Route
        public let shape: Route
        public let layoutAt: Route
        public let layoutSlide: Route
    }
    public struct Marks: Decodable, Sendable {
        public let talkImage: String
        public let talkVideo: String
        public let talkPdf: String
        public let talkSlides: String
        public let tool: String
        public let unknownTool: String?
        public let screen: String
        public let icon: String
        public let symbol: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let screens: [Screen]
    public let made: [String]
    public let icons: [Icon]
    public let symbols: [Symbol]
    public let slideScreens: [SlideScreen]
    public let tools: [Tool]
    public let kind: Kind
    public let routes: Routes
    public let marks: Marks
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a live file's status, people and office names.
public struct InsightLiveRoom: Decodable, Sendable {
    public struct Statuses: Decodable, Sendable {
        public let opening: String
        public let offlineLoading: String
        public let saved: String
        public let saving: String
        public let offline: String
        public let kept: String
        public let readOnly: String
    }
    public struct Closed: Decodable, Sendable {
        public let open: String?
        public let signedOut: String?
        public let broken: String?
        public let missing: String?
    }
    public struct Activity: Decodable, Sendable {
        public let full: String
        public let short: String
    }
    public struct Range: Decodable, Sendable {
        public let one: String?
        public let many: String?
        public let none: String?
    }
    public struct Where: Decodable, Sendable {
        public let kind: String
        public let key: String?
        public let label: String?
        public let editing: Bool?
        public let n: Int?
        public let count: Int?
    }
    public struct Wheres: Decodable, Sendable {
        public let activity: Where
        public let range: Where
        public let slide: Where
        public let shapes: Where
        public let editing: Where
        public let viewing: Where
    }
    public struct Peer: Decodable, Sendable {
        public let name: String
        public let own: Bool
        public let editing: Bool
    }
    public struct Group: Decodable, Sendable {
        public let key: String
        public let peers: [Peer]
    }
    public struct Here: Decodable, Sendable {
        public let shown: [Peer]
        public let more: Int
        public let groups: [Group]
        public let room: Int
    }
    public struct Office: Decodable, Sendable {
        public let sheets: String
        public let ods: String
        public let csv: String
        public let deck: String
        public let word: String
        public let bad: String
    }
    public struct Rgba: Decodable, Sendable {
        public let r: Double
        public let g: Double
        public let b: Double
        public let a: Double
    }
    public struct Dots: Decodable, Sendable {
        public let shader: Int
        public let red: Rgba
        public let short: Rgba
        public let alpha: Rgba
        public let plain: Rgba
        public let bad: Rgba
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let statuses: Statuses
    public let words: [String]
    public let closed: Closed
    public let kinds: [String]
    public let activity: Activity
    public let range: Range
    public let wheres: Wheres
    public let here: Here
    public let office: Office
    public let officeKinds: [String]
    public let dots: Dots
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a live document's text changes, marks and block styles.
public struct InsightDocEdit: Decodable, Sendable {
    public struct Mark: Decodable, Sendable {
        public let name: String
        public let kind: String
    }
    public struct Runs: Decodable, Sendable {
        public let text: String
        public let slice: String
        public let bold: Bool
        public let marks: [Mark]
        public let hasBold: Bool
        public let hasItalic: Bool
        public let added: [Mark]
        public let removed: [String]
        public let hashed: String
    }
    public struct TextDiff: Decodable, Sendable {
        public let at: Int
        public let remove: Int
        public let insert: String
    }
    public struct Diff: Decodable, Sendable {
        public let append: TextDiff?
        public let middle: TextDiff?
        public let same: Int?
        public let caretBefore: Int?
        public let caretInside: Int?
        public let caretAfter: Int?
    }
    public struct Block: Decodable, Sendable {
        public let id: String?
        public let style: String?
        public let editable: Bool
        public let text: String
    }
    public struct Numbered: Decodable, Sendable {
        public let id: String
        public let number: Int
    }
    public struct Blocks: Decodable, Sendable {
        public let list: [Block]
        public let picture: Block
        public let quote: Block
        public let heading: Block
        public let code: Block
        public let bullet: Block
        public let unquote: Block
        public let numbers: [Numbered]
    }
    public struct Selection: Decodable, Sendable {
        public let label: String
        public let block: String
        public let text: String?
    }
    public struct Ask: Decodable, Sendable {
        public let selection: Selection?
        public let whole: String?
        public let nobody: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let styles: [String]
    public let runs: Runs
    public let diff: Diff
    public let blocks: Blocks
    public let ask: Ask
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of availability, written lines and agent faces.
public struct InsightPresence: Decodable, Sendable {
    public struct Choice: Decodable, Sendable {
        public let choice: String
        public let presence: String
    }
    public struct Suggestion: Decodable, Sendable {
        public let key: String
        public let emoji: String
        public let until: String
        public let availability: String
    }
    public struct Until: Decodable, Sendable {
        public let never: Int64?
        public let m30: Int64?
        public let h1: Int64?
        public let h2: Int64?
        public let h4: Int64?
        public let today: Int64?
        public let week: Int64?
    }
    public struct Draft: Decodable, Sendable {
        public let availability: String
        public let emoji: String?
        public let text: String
        public let until: String?
    }
    public struct LineText: Decodable, Sendable {
        public let emoji: String
        public let plain: String
    }
    public struct Faces: Decodable, Sendable {
        public let busy: String
        public let held: String
        public let out: String
        public let waiting: String
        public let working: String
        public let free: String
        public let runKeeps: String
        public let noAi: String
        public let noAiFlag: Bool
    }
    public struct Why: Decodable, Sendable {
        public let out: String?
        public let offline: String?
        public let noAi: String?
        public let work: String?
        public let off: Bool
    }
    public struct Lines: Decodable, Sendable {
        public let work: String?
        public let line: String?
        public let why: String?
        public let none: String?
    }
    public struct Live: Decodable, Sendable {
        public let future: Bool
        public let past: Bool
        public let never: Bool
    }
    public struct Words: Decodable, Sendable {
        public let online: String
        public let idle: String
        public let waiting: String
    }
    public struct Notices: Decodable, Sendable {
        public let outOfOffice: Bool
        public let budget: Bool
        public let other: Bool
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let availability: [Choice]
    public let readBack: [String]
    public let suggestions: [Suggestion]
    public let until: Until
    public let draft: Draft
    public let suggestion: Bool
    public let other: Bool
    public let text: LineText
    public let faces: Faces
    public let why: Why
    public let lines: Lines
    public let live: Live
    public let words: Words
    public let notices: Notices
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of device notices, waits and setup steps.
public struct InsightDeviceNotices: Decodable, Sendable {
    public struct Notice: Decodable, Sendable {
        public let kind: String
        public let requestId: String?
        public let phoneId: String?
        public let machineId: String?
        public let device: String
        public let forUserId: String?
        public let doing: String?
        public let tool: String?
        public let path: String?
    }
    public struct Wait: Decodable, Sendable {
        public let runId: String?
        public let device: String
        public let host: String?
        public let reason: String?
        public let lastSeenAt: String?
        public let over: Bool
    }
    public struct Notices: Decodable, Sendable {
        public let join: Notice?
        public let tool: Notice?
        public let folder: Notice?
        public let none: Notice?
        public let known: Bool
        public let other: Bool
    }
    public struct Waits: Decodable, Sendable {
        public let waiting: Wait?
        public let back: Wait?
        public let other: Wait?
    }
    public struct Hrefs: Decodable, Sendable {
        public let phone: String
        public let machine: String
        public let bad: String
    }
    public struct Devices: Decodable, Sendable {
        public let foundPhone: String?
        public let foundComputer: String?
        public let hosts: [String]
        public let hand: String?
        public let only: String?
        public let up: Bool
        public let down: Bool
    }
    public struct Stages: Decodable, Sendable {
        public let android: [String]
        public let iphone: [Int]
    }
    public struct Connect: Decodable, Sendable {
        public let app: String?
        public let server: String?
        public let other: String?
        public let none: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let notices: Notices
    public let waits: Waits
    public let hrefs: Hrefs
    public let devices: Devices
    public let stages: Stages
    public let steps: [String]
    public let connect: Connect
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of typing into a spreadsheet, its addresses and its lines.
public struct InsightSheetEdit: Decodable, Sendable {
    public struct Problem: Decodable, Sendable {
        public let key: String
        public let params: [String: String]
    }
    public struct Reference: Decodable, Sendable {
        public let afterParen: Bool
        public let afterPlus: Bool
        public let afterCell: Bool
        public let notFormula: Bool
    }
    public struct Insert: Decodable, Sendable {
        public let text: String
        public let caret: Int
        public let swapped: String
        public let swappedCaret: Int
    }
    public struct Labels: Decodable, Sendable {
        public let A: String
        public let Z: String
        public let AA: String
        public let AAA: String
        public let bad: String
        public let index: Int?
        public let indexBad: Int?
        public let cell: String
        public let cellFar: String
        public let box: String
        public let column: String
        public let row: String
    }
    public struct Quotes: Decodable, Sendable {
        public let plain: String
        public let spaced: String
        public let apostrophe: String
        public let cell: String
        public let r1c1: String
    }
    public struct GridBox: Decodable, Sendable {
        public let r1: Int
        public let c1: Int
        public let r2: Int
        public let c2: Int
    }
    public struct Merges: Decodable, Sendable {
        public let at: GridBox?
        public let none: GridBox?
        public let span: GridBox
        public let grown: GridBox
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let problems: [String: Problem]
    public let reference: Reference
    public let insert: Insert
    public let keys: [String]
    public let labels: Labels
    public let quotes: Quotes
    public let merges: Merges
    public let segments: [Double]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the team's sections, org chart and map.
public struct InsightTeamBoard: Decodable, Sendable {
    public struct Section: Decodable, Sendable {
        public let key: String
        public let title: String?
        public let lead: String?
        public let backup: String?
        public let agents: [String]
    }
    public struct Column: Decodable, Sendable {
        public let key: String
        public let title: String?
        public let agents: [String]
    }
    public struct Row: Decodable, Sendable {
        public let name: String
        public let depth: Int
    }
    public struct Lines: Decodable, Sendable {
        public let top: Bool
        public let middle: Bool
        public let last: Bool
        public let gone: Bool
    }
    public struct RightHand: Decodable, Sendable {
        public let views: Int
        public let none: String
    }
    public struct PersonColumn: Decodable, Sendable {
        public let person: String?
        public let role: String?
        public let agents: [String]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let views: [String]
    public let sections: [Section]
    public let chart: [Column]
    public let map: [Column]
    public let rows: [Row]
    public let lines: Lines
    public let rightHand: RightHand
    public let columns: [PersonColumn]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the newer widget kinds' drawing.
public struct InsightDashboardKinds: Decodable, Sendable {
    public struct Note: Decodable, Sendable {
        public let text: String
        public let none: String
    }
    public struct Snap: Decodable, Sendable {
        public let tall: Double
        public let short: Double
        public let none: Double
    }
    public struct MosaicRun: Decodable, Sendable {
        public let wide: String?
        public let left: [String]?
        public let right: [String]?
    }
    public struct FunnelStep: Decodable, Sendable {
        public let label: String
        public let value: Double
        public let kept: Double
        public let lost: Double
        public let went: Int?
    }
    public struct Part: Decodable, Sendable {
        public let label: String
        public let value: Double
        public let share: Double
        public let pct: Int
    }
    public struct Densities: Decodable, Sendable {
        public let parts: [Double]
        public let days: [Double]
    }
    public struct Cell: Decodable, Sendable {
        public let week: Int
        public let day: Int
        public let level: Int
        public let value: Int
        public let today: Bool
    }
    public struct MonthMark: Decodable, Sendable {
        public let week: Int
        public let month: Int
    }
    public struct Grid: Decodable, Sendable {
        public let weeks: Int
        public let cells: [Cell]
        public let months: [MonthMark]
    }
    public struct Narrow: Decodable, Sendable {
        public let weeks: Int
        public let cells: Int
    }
    public struct Ticks: Decodable, Sendable {
        public let ok: String
        public let slow: String
        public let down: String
    }
    public struct Sizes: Decodable, Sendable {
        public let two: Int
        public let three: Int
        public let four: Int
        public let half: Int
        public let wide: Int
    }
    public struct Parsed: Decodable, Sendable {
        public let day: Int?
        public let bad: Int?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let note: Note
    public let snap: Snap
    public let mosaic: [MosaicRun]
    public let rank: [Double]
    public let funnel: [FunnelStep]
    public let parts: [Part]
    public let densities: Densities
    public let grid: Grid
    public let narrow: Narrow
    public let fit: Int
    public let ticks: Ticks
    public let sizes: Sizes
    public let parsed: Parsed
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of an agent's look, fields and save.
public struct InsightAgentEdit: Decodable, Sendable {
    public struct Look: Decodable, Sendable {
        public let color: String
        public let eyes: String
        public let accessory: String
    }
    public struct Looks: Decodable, Sendable {
        public let fallback: Look
        public let preset: Look
        public let custom: String?
        public let bad: String?
        public let same: Bool
        public let shuffled: Look
    }
    public struct Fields: Decodable, Sendable {
        public let admin: [String]
        public let owner: [String]
        public let viewer: [String]
    }
    public struct Changes: Decodable, Sendable {
        public let name: String?
        public let handle: String?
        public let role: String?
        public let instructions: String?
        public let look: Look?
        public let consultable: Bool?
    }
    public struct Handles: Decodable, Sendable {
        public let ok: String?
        public let empty: String?
        public let format: String?
        public let taken: String?
    }
    public struct Position: Decodable, Sendable {
        public let step: Int
        public let total: Int
    }
    public struct Steps: Decodable, Sendable {
        public let blocked: [Bool]
        public let first: String?
        public let ready: String?
        public let next: String?
        public let reviewNext: String?
        public let position: Position?
        public let backwards: Position?
        public let href: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let colors: [String]
    public let eyes: [String]
    public let accessories: [String]
    public let looks: Looks
    public let fields: Fields
    public let changes: Changes?
    public let handles: Handles
    public let steps: Steps
    public let depth: Int
    public let importMarks: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the custom color sheet's math.
public struct InsightColorPick: Decodable, Sendable {
    public struct Hsv: Decodable, Sendable {
        public let h: Double
        public let s: Double
        public let v: Double
    }
    public struct Hsl: Decodable, Sendable {
        public let h: Double
        public let s: Double
        public let l: Double
    }
    public struct Color: Decodable, Sendable {
        public let hex: String
        public let hsv: Hsv
        public let hsl: Hsl?
        public let luminance: Double?
    }
    public struct Colors: Decodable, Sendable {
        public let red: Color
        public let green: Color
        public let blue: Color
        public let gray: Color
    }
    public struct Parsed: Decodable, Sendable {
        public let sharp: String?
        public let bare: String?
        public let bad: String?
    }
    public struct Mix: Decodable, Sendable {
        public let half: String
        public let quarter: String
    }
    public struct Luminance: Decodable, Sendable {
        public let white: Double
        public let black: Double
        public let red: Double
    }
    public struct Tones: Decodable, Sendable {
        public let top: String
        public let bottom: String
    }
    public struct Tiles: Decodable, Sendable {
        public let red: Tones
        public let blue: Tones
        public let white: Tones
        public let redReadable: Bool
        public let whiteReadable: Bool
    }
    public struct RoundTrip: Decodable, Sendable {
        public let red: String
        public let green: String
    }
    public struct Steps: Decodable, Sendable {
        public let bottom: Double
        public let top: Double
        public let step: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let colors: Colors
    public let parsed: Parsed
    public let mix: Mix
    public let luminance: Luminance
    public let tiles: Tiles
    public let roundTrip: RoundTrip
    public let steps: Steps
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the account form and where the app starts.
public struct InsightAccountForm: Decodable, Sendable {
    public struct Handles: Decodable, Sendable {
        public let normalized: String
        public let valid: Bool
        public let short: Bool
        public let long: Bool
        public let spaced: Bool
    }
    public struct Problems: Decodable, Sendable {
        public let ok: String?
        public let empty: String?
        public let bad: String?
    }
    public struct Changes: Decodable, Sendable {
        public let name: String?
        public let handle: String?
        public let timezone: String?
        public let timezoneChanged: Bool
    }
    public struct Errors: Decodable, Sendable {
        public let invalid: String?
        public let taken: String?
        public let agent: String?
        public let other: String?
    }
    public struct Photos: Decodable, Sendable {
        public let jpeg: String
        public let png: String
        public let webp: String
        public let typed: String
        public let fallback: String
        public let max: Int
    }
    public struct Start: Decodable, Sendable {
        public let channel: String?
        public let last: String?
        public let newest: String?
        public let home: String?
    }
    public struct Workspaces: Decodable, Sendable {
        public let others: Int
        public let servers: Int
    }
    public struct Referrals: Decodable, Sendable {
        public let yes: Bool
        public let empty: Bool
        public let none: Bool
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let handles: Handles
    public let problems: Problems
    public let changes: Changes
    public let errors: Errors
    public let photos: Photos
    public let issues: Int
    public let places: [String: String]
    public let withPlace: String
    public let channel: String?
    public let start: Start
    public let conversations: [String]
    public let workspaces: Workspaces
    public let referrals: Referrals
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the team's memory and wiki skies.
public struct InsightConstellation: Decodable, Sendable {
    public struct Star: Decodable, Sendable {
        public let id: String
        public let kind: String
        public let title: String
        public let agentId: String?
        public let folder: String?
        public let weight: Int
    }
    public struct Link: Decodable, Sendable {
        public let from: String
        public let to: String
        public let recent: Bool
    }
    public struct StarMap: Decodable, Sendable {
        public let stars: [Star]
        public let links: [Link]
    }
    public struct Strongest: Decodable, Sendable {
        public let stars: Int
        public let links: Int
    }
    public struct Fitted: Decodable, Sendable {
        public let id: String
        public let x: Double
        public let y: Double
    }
    public struct Around: Decodable, Sendable {
        public let stars: Int
        public let links: Int
    }
    public struct World: Decodable, Sendable {
        public let one: Int
        public let hundred: Int
    }
    public struct Point: Decodable, Sendable {
        public let x: Double
        public let y: Double
    }
    public struct Frame: Decodable, Sendable {
        public let zoom: Double
        public let center: Point
    }
    public struct Sprites: Decodable, Sendable {
        public let star: Int
        public let memory: Int
        public let agent: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let memory: StarMap
    public let wiki: StarMap
    public let pages: StarMap
    public let mostLinked: String?
    public let links: [String: Int]
    public let outOf: [String]
    public let strongest: Strongest
    public let fit: [Fitted]
    public let around: Around
    public let named: [String]
    public let world: World
    public let pixels: [Point]
    public let ring: [Point]
    public let frame: Frame
    public let sprites: Sprites
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the wiki home, search and page runs.
public struct InsightWiki: Decodable, Sendable {
    public struct FolderRef: Decodable, Sendable {
        public let name: String
        public let path: String
        public let count: Int
    }
    public struct Home: Decodable, Sendable {
        public let pinned: [String]
        public let recent: [String]
        public let folders: [FolderRef]
        public let pages: [String]
    }
    public struct FolderScreen: Decodable, Sendable {
        public let folders: [FolderRef]
        public let pages: [String]
    }
    public struct Run: Decodable, Sendable {
        public let kind: String
        public let text: String?
        public let title: String?
        public let label: String?
    }
    public struct Token: Decodable, Sendable {
        public let title: String
        public let label: String
    }
    public struct Slug: Decodable, Sendable {
        public let ok: Bool
        public let bad: Bool
        public let decoded: String?
        public let refused: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let home: Home
    public let folder: FolderScreen
    public let search: [String]
    public let suggest: [String]
    public let runs: [Run]
    public let token: Token
    public let slug: Slug
    public let folders: [String]
    public let recents: [String: [String]]
    public let continueWith: [String]
    public let withoutTitle: String
    public let count: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the quick reminder times and the ISO time the server expects.
public struct InsightReminders: Decodable, Sendable {
    public struct Preset: Decodable, Sendable {
        public let preset: String
        public let at: Int64
        public let day: Int64
    }
    public struct Step: Decodable, Sendable {
        public let hour: Int64
        public let minute: Int64
    }
    public struct DefaultPick: Decodable, Sendable {
        public let offset: Int64
        public let time: Step
    }
    public struct Checks: Decodable, Sendable {
        public let ok: String
        public let past: String
        public let tooFar: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let presets: [Preset]
    public let offered: [Bool]
    public let step: Step
    public let stepBack: Step
    public let days: [Int64]
    public let firstDay: Int64
    public let `default`: DefaultPick
    public let tomorrow: Int64
    public let checks: Checks
    public let iso: String
    public let clock: String
    public let errors: [String]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of where the app's links go from the bottom toolbar.
public struct InsightDockPlaces: Decodable, Sendable {
    public struct LinkPair: Decodable, Sendable {
        public let section: String
        public let href: String
    }
    public struct Named: Decodable, Sendable {
        public let section: String
        public let key: String
    }
    public struct SectionRef: Decodable, Sendable {
        public let sheet: String
        public let preview: String
        public let route: String
        public let groups: [String]
    }
    public struct Conversation: Decodable, Sendable {
        public let channelId: String
        public let threadId: String?
    }
    public struct Place: Decodable, Sendable {
        public let kind: String
        public let path: String?
        public let push: Bool?
        public let section: String?
    }
    public struct Places: Decodable, Sendable {
        public let here: Place
        public let another: Place
        public let docked: Place
        public let tab: Place
        public let grouped: Bool
        public let inside: Place
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let dock: [String]
    public let menu: [String]
    public let sheets: [String]
    public let hrefs: [LinkPair]
    public let labels: [Named]
    public let titles: [Named]
    public let section: SectionRef
    public let path: String
    public let withPath: String
    public let objectPath: String
    public let conversation: Conversation?
    public let objectConversation: Conversation?
    public let route: Conversation?
    public let places: Places
    public let same: Bool
    public let roots: [String]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of members and their invitations on the phone.
public struct InsightMemberInvites: Decodable, Sendable {
    public struct Actions: Decodable, Sendable {
        public let mine: [String]
        public let other: [String]
        public let none: [String]
    }
    public struct Address: Decodable, Sendable {
        public let email: String
        public let valid: Bool
    }
    public struct Channels: Decodable, Sendable {
        public let general: String?
        public let others: [String]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let ordered: [String]
    public let focused: [String]
    public let actions: Actions
    public let inviters: [String]
    public let pending: Int
    public let listed: [Int]
    public let roles: [String]
    public let ownerRoles: [String]
    public let words: [String]
    public let noEmail: [String]
    public let addresses: [Address]
    public let states: [String]
    public let left: Int
    public let link: String?
    public let agent: Bool
    public let typed: [String]
    public let typedKeep: [String]
    public let channels: Channels
    public let refusal: String?
    public let refusals: [[String]]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the camera over the agent's screen.
public struct InsightScreenViewport: Decodable, Sendable {
    public struct Desk: Decodable, Sendable {
        public let w: Double
        public let h: Double
    }
    public struct Spot: Decodable, Sendable {
        public let x: Double
        public let y: Double
    }
    public struct Bound: Decodable, Sendable {
        public let left: Spot
        public let far: Spot
    }
    public struct Gain: Decodable, Sendable {
        public let aim: Double
        public let travel: Double
    }
    public struct Dragged: Decodable, Sendable {
        public let camera: Spot
        public let left: Double
    }
    public struct Edge: Decodable, Sendable {
        public let at: Bool
        public let inside: Bool
    }
    public struct Kept: Decodable, Sendable {
        public let s: Double
        public let camera: Spot
    }
    public struct Press: Decodable, Sendable {
        public let touch: String
        public let pressed: Bool
        public let act: String?
    }
    public struct TapAct: Decodable, Sendable {
        public let tapAt: Int64?
        public let act: String?
    }
    public struct Release: Decodable, Sendable {
        public let touch: String
        public let act: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let desk: Desk
    public let fit: Double
    public let control: Double
    public let bound: Bound
    public let look: Spot
    public let zoom: Spot
    public let desktop: Spot
    public let gain: Gain
    public let drag: Dragged
    public let edge: Edge
    public let follow: Spot
    public let kept: Kept
    public let press: Press
    public let tap: TapAct
    public let release: Release
    public let wheel: Double
    public let tapMs: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of code sessions on the phone.
public struct InsightCodeSessions: Decodable, Sendable {
    public struct Group: Decodable, Sendable {
        public let repo: String
        public let local: Bool
        public let sessions: Int
        public let newest: String
    }
    public struct State: Decodable, Sendable {
        public let waiting: String
        public let pr: Int?
        public let waits: Bool
    }
    public struct Stats: Decodable, Sendable {
        public let words: String?
        public let none: String?
    }
    public struct Path: Decodable, Sendable {
        public let name: String
        public let dir: String
    }
    public struct SplitPaths: Decodable, Sendable {
        public let named: Path
        public let plain: Path
    }
    public struct FolderEntry: Decodable, Sendable {
        public let name: String
        public let path: String
        public let count: Int
    }
    public struct Listing: Decodable, Sendable {
        public let folders: [FolderEntry]
        public let files: [String]
    }
    public struct Folders: Decodable, Sendable {
        public let top: Listing
        public let src: Listing
    }
    public struct Local: Decodable, Sendable {
        public let yes: Bool
        public let no: Bool
        public let empty: Bool
    }
    public struct Hrefs: Decodable, Sendable {
        public let chat: String
        public let code: String
        public let people: String
        public let terminal: String
        public let folder: String
        public let file: String
        public let base: String
        public let uncommitted: String
        public let commit: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let groups: [Group]
    public let state: State
    public let stats: Stats
    public let letters: [String]
    public let split: SplitPaths
    public let folders: Folders
    public let branch: String
    public let local: Local
    public let hrefs: Hrefs
    public let list: String
    public let new: String
    public let `where`: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of voice messages' gestures and wave.
public struct InsightVoiceGesture: Decodable, Sendable {
    public struct Prepare: Decodable, Sendable {
        public let ios: Bool
        public let android: Bool
        public let ready: Bool
    }
    public struct Levels: Decodable, Sendable {
        public let silence: Double
        public let loud: Double
        public let none: Double
    }
    public struct Played: Decodable, Sendable {
        public let count: Int
        public let start: Double
    }
    public struct Handle: Decodable, Sendable {
        public let start: Double
        public let end: Double
    }
    public struct Room: Decodable, Sendable {
        public let left: Double
        public let width: Double
    }
    public struct Wave: Decodable, Sendable {
        public let start: Double
        public let middle: Double
        public let end: Double
    }
    public struct Slide: Decodable, Sendable {
        public let cancel: String?
        public let lock: String?
        public let none: String?
    }
    public struct Clock: Decodable, Sendable {
        public let near: Int?
        public let far: Int?
        public let over: Int?
    }
    public struct Speed: Decodable, Sendable {
        public let next: Double
        public let last: Double
        public let kept: Double
    }
    public struct Verdict: Decodable, Sendable {
        public let ok: String
        public let slow: String
        public let gone: String
    }
    public struct Field: Decodable, Sendable {
        public let key: String
        public let value: String
    }
    public struct Handles: Decodable, Sendable {
        public let cell: Double
        public let pitch: Double
        public let handle: Double
    }
    public struct Limits: Decodable, Sendable {
        public let max: Int
        public let countdown: Int
        public let min: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let prepare: Prepare
    public let levels: Levels
    public let peaks: [Double]
    public let played: Played
    public let handle: Handle
    public let room: Room
    public let wave: Wave
    public let slide: Slide
    public let clock: Clock
    public let speed: Speed
    public let retry: [Int]
    public let verdict: Verdict
    public let fields: [Field]
    public let handles: Handles
    public let limits: Limits
    public let speeds: [Double]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of tasks (issues) on the phone.
public struct InsightIssueBoard: Decodable, Sendable {
    public struct State: Decodable, Sendable {
        public let id: String
        public let state: String
        public let row: String?
    }
    public struct Passes: Decodable, Sendable {
        public let open: Bool
        public let mine: Bool
        public let agents: Bool
        public let done: Bool
    }
    public struct Group: Decodable, Sendable {
        public let column: String?
        public let items: [Int]
    }
    public struct Section: Decodable, Sendable {
        public let stage: String
        public let count: Int
        public let showColumns: Bool
        public let groups: [Group]
    }
    public struct Task: Decodable, Sendable {
        public let key: String
        public let items: Int
    }
    public struct Choice: Decodable, Sendable {
        public let stage: String
        public let columns: Int
    }
    public struct Due: Decodable, Sendable {
        public let today: String?
        public let tomorrow: String?
        public let friday: String?
        public let nextWeek: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let states: [State]
    public let title: String
    public let filters: [String]
    public let passes: Passes
    public let sections: [Section]
    public let tasks: [Task]
    public let order: [String]
    public let choices: [Choice]
    public let criteria: [Int]?
    public let pr: String?
    public let step: String?
    public let minutes: Int
    public let late: Bool
    public let due: Due
    public let number: Int?
    public let badNumber: Int?
    public let stages: [String]
    public let dueChoices: [String]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the video player's rules on the phone.
public struct InsightVideoControls: Decodable, Sendable {
    public struct Tap: Decodable, Sendable {
        public let phase: String
        public let shown: Bool
        public let tap: String
    }
    public struct Parts: Decodable, Sendable {
        public let viewer: [Bool]
        public let tile: [Bool]
        public let narrow: [Bool]
    }
    public struct Unit: Decodable, Sendable {
        public let half: Double
        public let high: Double
        public let bad: Double
    }
    public struct Track: Decodable, Sendable {
        public let start: Double
        public let half: Double
        public let short: Double
    }
    public struct Scrub: Decodable, Sendable {
        public let soon: Bool
        public let later: Bool
        public let same: Bool
    }
    public struct Step: Decodable, Sendable {
        public let forward: Double
        public let back: Double
    }
    public struct Resume: Decodable, Sendable {
        public let middle: Double
        public let nearEnd: Double
        public let ended: Double
    }
    public struct Second: Decodable, Sendable {
        public let whole: Int
        public let changed: Int?
        public let same: Int?
    }
    public struct Rests: Decodable, Sendable {
        public let bar: Int
        public let ended: Int
        public let scrub: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let taps: [Tap]
    public let rest: Bool
    public let restsHeld: Bool
    public let resumes: String
    public let first: String
    public let time: String
    public let short: String
    public let steady: String
    public let parts: Parts
    public let unit: Unit
    public let track: Track
    public let knob: Double
    public let moment: Double
    public let fraction: Double
    public let scrub: Scrub
    public let step: Step
    public let resume: Resume
    public let second: Second
    public let rests: Rests
    public let knobSize: Double
    public let stepSize: Double
    public let every: Double
    public let slack: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of dashboards and widgets on the phone.
public struct InsightDashboardBoard: Decodable, Sendable {
    public struct Place: Decodable, Sendable {
        public let at: Int
        public let count: Int
    }
    public struct Thumb: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let w: Double
        public let h: Double
        public let agent: String
    }
    public struct Bars: Decodable, Sendable {
        public let every: Int
        public let values: Bool
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let notices: [String]
    public let rowSizes: [Int]
    public let order: [String]
    public let moved: [String]
    public let place: Place
    public let changed: Bool
    public let menu: [String]
    public let thumb: Thumb?
    public let dither: Int
    public let pixels: [Int]
    public let numbers: [String]
    public let units: [String]
    public let tip: String
    public let bars: Bars
    public let narrow: Bars
    public let goal: Double
    public let home: String?
    public let key: String
    public let phase: String
    public let action: String
    public let title: String?
    public let agents: Int
    public let searchFrom: Int
    public let phases: [String]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the swipe to You through the workspace's sky.
public struct InsightYouSky: Decodable, Sendable {
    public struct Armed: Decodable, Sendable {
        public let at: Bool
        public let under: Bool
    }
    public struct Opens: Decodable, Sendable {
        public let armed: Bool
        public let short: Bool
        public let flick: Bool
    }
    public struct Dens: Decodable, Sendable {
        public let first: Double
        public let full: Double
    }
    public struct Forming: Decodable, Sendable {
        public let logo: Double
        public let photo: Double
        public let armed: Double
    }
    public struct Band: Decodable, Sendable {
        public let reach: Double
        public let dens: Double
        public let logo: Double
        public let photo: Double
        public let markOn: Double
        public let markX: Double
    }
    public struct Reduced: Decodable, Sendable {
        public let reach: Double
        public let dens: Double
        public let opacity: Double
    }
    public struct Geometry: Decodable, Sendable {
        public let frame: [Double]
        public let logo: [Double]
        public let cut: [Double]
        public let photo: [Double]
        public let cells: Double
    }
    public struct Field: Decodable, Sendable {
        public let solid: Double
        public let past: Double
        public let clearing: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let reach: Double
    public let armed: Armed
    public let opens: Opens
    public let push: Bool
    public let dens: Dens
    public let progress: Double
    public let forming: Forming
    public let noise: Double
    public let cell: Double
    public let pulling: Band
    public let opening: Band
    public let reduced: Reduced
    public let height: Double
    public let shift: Double
    public let geometry: Geometry
    public let field: Field
    public let start: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a conversation's rows, sizes, reactions and pins.
public struct InsightChatRows: Decodable, Sendable {
    public struct Insets: Decodable, Sendable {
        public let left: Double
        public let bubbles: [Double]
        public let quiet: Double
        public let bare: Double
    }
    public struct Sizes: Decodable, Sendable {
        public let name: [Double]
        public let time: [Double]
        public let code: [Double]
        public let cell: [Double]
    }
    public struct Pill: Decodable, Sendable {
        public let reaction: String
        public let emoji: String
        public let people: Int
        public let agents: Int
        public let mine: Bool
    }
    public struct Pin: Decodable, Sendable {
        public let id: String
        public let thread: String?
        public let pinned: Int
        public let created: Int
    }
    public struct Target: Decodable, Sendable {
        public let kind: String
        public let id: String
        public let thread: String?
    }
    public struct Slash: Decodable, Sendable {
        public let command: String
        public let arg: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let insets: Insets
    public let text: Sizes
    public let grouped: Bool
    public let apart: Bool
    public let key: String
    public let alone: Bool
    public let plain: Bool
    public let pills: [Pill]
    public let emoji: String
    public let name: String
    public let pins: [Pin]
    public let target: Target
    public let slash: Slash?
    public let title: String
    public let widths: [Double]
    public let hidden: [Bool]
    public let mark: [String]
    public let window: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the workspace's settings list on the phone.
public struct InsightSettingsBoard: Decodable, Sendable {
    public struct Group: Decodable, Sendable {
        public let group: String
        public let label: String
        public let sections: [String]
    }
    public struct Access: Decodable, Sendable {
        public let general: Bool
        public let members: Bool
    }
    public struct Row: Decodable, Sendable {
        public let group: String?
        public let icon: String?
        public let href: String?
        public let short: String?
    }
    public struct Personal: Decodable, Sendable {
        public let short: [String]
        public let shared: [String]
        public let host: String?
        public let main: [String]
        public let advanced: [String]
        public let ai: [String]
    }
    public struct ValueRow: Decodable, Sendable {
        public let key: String
        public let value: String
    }
    public struct Leave: Decodable, Sendable {
        public let kind: String?
        public let value: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let sections: [String]
    public let groups: [Group]
    public let count: Int
    public let access: Access
    public let row: Row
    public let personal: Personal
    public let values: [ValueRow]
    public let missing: [String]
    public let idea: String
    public let leave: Leave
    public let name: String
    public let text: String
    public let groupsCount: Int
    public let sectionsCount: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the routines board on the phone.
public struct InsightRoutineBoard: Decodable, Sendable {
    public struct Counts: Decodable, Sendable {
        public let all: Int
        public let active: Int
        public let paused: Int
        public let event: Int
    }
    public struct Group: Decodable, Sendable {
        public let agent: String
        public let routines: [String]
    }
    public struct Icons: Decodable, Sendable {
        public let target: String
        public let when: String
        public let reminder: String
    }
    public struct Next: Decodable, Sendable {
        public let kind: String
        public let at: Int?
        public let week: Int?
        public let minutes: Int?
        public let h: Int?
        public let m: Int?
    }
    public struct Caption: Decodable, Sendable {
        public let kind: String
        public let count: Int
        public let total: Int
    }
    public struct Span: Decodable, Sendable {
        public let from: Int
        public let to: Int
    }
    public struct Tick: Decodable, Sendable {
        public let at: Int
        public let day: Bool
        public let pos: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let counts: Counts
    public let filters: [String]
    public let title: String
    public let every: Int?
    public let event: Bool
    public let finished: Bool
    public let trouble: String?
    public let groups: [Group]
    public let icons: Icons
    public let next: Next
    public let caption: Caption
    public let lanes: [String]
    public let range: Span
    public let future: [Int]
    public let ticks: [Tick]
    public let runSlots: Int
    public let back: Int
    public let ahead: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the Vault's tabs, rows and access on the phone.
public struct InsightVaultShelf: Decodable, Sendable {
    public struct Counts: Decodable, Sendable {
        public let team: Int
        public let personal: Int
        public let connections: Int
    }
    public struct Icon: Decodable, Sendable {
        public let kind: String
        public let icon: String
    }
    public struct Access: Decodable, Sendable {
        public let everyone: Bool
        public let agents: [String]
        public let personalEveryone: Bool
    }
    public struct Code: Decodable, Sendable {
        public let length: Int?
        public let complete: Bool
        public let short: Bool
    }
    public struct Caps: Decodable, Sendable {
        public let roles: Int
        public let people: Int
        public let agents: Int
    }
    public struct Limits: Decodable, Sendable {
        public let title: Int
        public let keyName: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let counts: Counts
    public let tab: String
    public let line: String
    public let search: String
    public let listed: Int
    public let kinds: [String]
    public let icons: [Icon]
    public let access: Access
    public let toggled: [String]
    public let on: Bool
    public let same: Bool
    public let problem: String?
    public let keyName: String
    public let reserved: String?
    public let title: String
    public let website: String?
    public let insecure: String?
    public let contactTitle: String
    public let formProblem: String?
    public let editProblem: String?
    public let code: Code
    public let caps: Caps
    public let limits: Limits
    public let lineKey: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the connectors gallery on the phone.
public struct InsightConnectorGallery: Decodable, Sendable {
    public struct Shelf: Decodable, Sendable {
        public let key: String
        public let count: Int
    }
    public struct Tile: Decodable, Sendable {
        public let id: String
        public let connected: Bool
        public let opens: Bool
        public let locked: Bool
    }
    public struct How: Decodable, Sendable {
        public let slack: String
        public let githubApp: String
    }
    public struct Answer: Decodable, Sendable {
        public let kind: String?
        public let state: String?
        public let code: String?
        public let installation: Int?
        public let problem: String?
    }
    public struct Marks: Decodable, Sendable {
        public let icon: String?
        public let own: String?
        public let server: String?
        public let none: String?
    }
    public struct Facts: Decodable, Sendable {
        public let tools: Int?
        public let asks: Int
        public let how: String
        public let host: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let shelves: [Shelf]
    public let suggestions: [String]
    public let tiles: [Tile]
    public let found: String?
    public let actions: [String]
    public let how: How
    public let state: String?
    public let answer: Answer
    public let installation: Int?
    public let marks: Marks
    public let hasMark: Bool
    public let brand: String
    public let tones: [String]
    public let monogram: String
    public let https: Bool
    public let facts: Facts
    public let related: Int
    public let category: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the phone's calendar paging.
public struct InsightCalendarPager: Decodable, Sendable {
    public struct Strip: Decodable, Sendable {
        public let len: Int
        public let first: String
        public let last: String
    }
    public struct Pager: Decodable, Sendable {
        public let len: Int
        public let now: String
    }
    public struct WeekRow: Decodable, Sendable {
        public let cells: [String?]
    }
    public struct Span: Decodable, Sendable {
        public let from: String
        public let to: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let today: String
    public let weekday: Int
    public let weekStart: String
    public let monthStart: String
    public let nextMonth: String
    public let strip: Strip
    public let pager: Pager
    public let week: [String]
    public let weeks: [WeekRow]
    public let range: Span
    public let parsed: String?
    public let over: Bool
    public let on: Bool
    public let allDay: Bool
    public let series: Bool
    public let once: Bool
    public let others: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a presentation's slide on the phone.
public struct InsightSlideDeck: Decodable, Sendable {
    public struct Deck: Decodable, Sendable {
        public let w: Double
        public let h: Double
    }
    public struct Fit: Decodable, Sendable {
        public let w: Double
        public let h: Double
        public let left: Double
        public let top: Double
    }
    public struct Frame: Decodable, Sendable {
        public let left: Double
        public let top: Double
        public let width: Double
        public let height: Double
        public let rot: Double
    }
    public struct Slop: Decodable, Sendable {
        public let top: Double
        public let bottom: Double
        public let left: Double
        public let right: Double
    }
    public struct Paragraph: Decodable, Sendable {
        public let marker: String?
        public let markerAt: Double
        public let indent: Double
        public let align: String?
    }
    public struct Look: Decodable, Sendable {
        public let weight: String?
        public let style: String?
        public let decoration: String?
        public let color: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let deck: Deck
    public let scale: Double
    public let height: Double
    public let fit: Fit
    public let frame: Frame
    public let slop: Slop
    public let numbers: [Int?]
    public let paragraphs: [Paragraph]
    public let look: Look
    public let editor: String
    public let texts: [String]
    public let key: String
    public let move: Int?
    public let start: Int
    public let placeholder: String?
    public let part: String
    public let heldText: Bool
    public let gap: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a file's card, viewer link and PDF preview.
public struct InsightFileView: Decodable, Sendable {
    public struct Document: Decodable, Sendable {
        public let name: String
        public let view: String
        public let type: String
        public let ext: String
        public let size: Int?
    }
    public struct Picture: Decodable, Sendable {
        public let name: String
        public let view: String
        public let type: String
        public let ext: String
        public let mime: String
    }
    public struct Pdf: Decodable, Sendable {
        public let name: String
        public let view: String
        public let type: String
        public let previewable: Bool
    }
    public struct Box: Decodable, Sendable {
        public let w: Double
        public let h: Double
    }
    public struct Tile: Decodable, Sendable {
        public let width: Int
        public let key: String
    }
    public struct Url: Decodable, Sendable {
        public let uri: String
        public let needsSession: Bool
    }
    public struct Decoded: Decodable, Sendable {
        public let id: String
        public let version: Int?
        public let view: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let document: Document
    public let picture: Picture
    public let pdf: Pdf
    public let clock: String
    public let still: Double
    public let video: Box
    public let image: Box
    public let maxPicture: Double
    public let tile: Tile
    public let safe: String
    public let download: Url
    public let outside: Url
    public let list: String
    public let decoded: [Decoded]
    public let media: String?
    public let chunks: Int
    public let pdfMax: Int
    public let localPdf: Bool
    public let path: String
    public let step: Int?
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a live file's own conversation.
public struct InsightLiveTalk: Decodable, Sendable {
    public struct Sheet: Decodable, Sendable {
        public let sheet: String
        public let range: String
    }
    public struct Line: Decodable, Sendable {
        public let state: String
        public let agent: String?
        public let text: String?
        public let count: Int
    }
    public struct Point: Decodable, Sendable {
        public let x: Double
        public let y: Double
    }
    public struct Draft: Decodable, Sendable {
        public let id: String
        public let n: Int
    }
    public struct QuoteMark: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let w: Double?
        public let h: Double?
    }
    public struct Quote: Decodable, Sendable {
        public let label: String
        public let mark: QuoteMark?
        public let time: Double?
        public let page: Int?
        public let version: Int?
    }
    public struct PinSize: Decodable, Sendable {
        public let w: Double
        public let h: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let kind: String?
    public let sheet: Sheet?
    public let line: Line
    public let last: String
    public let ask: String
    public let agent: String?
    public let canvasPins: Int
    public let pins: Int
    public let open: Int
    public let old: Int
    public let anchor: Point
    public let under: Int?
    public let point: Point
    public let draft: Draft?
    public let page: Int
    public let sending: Int
    public let quote: Quote
    public let key: String
    public let draftPin: String
    public let pinSize: PinSize
    public let lineKey: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the canvas board's finger targets, strokes and crops.
public struct InsightCanvasBoard: Decodable, Sendable {
    public struct Note: Decodable, Sendable {
        public let text: Double
        public let pad: Double
        public let colors: [String]
    }
    public struct Size: Decodable, Sendable {
        public let w: Double
        public let h: Double
    }
    public struct Pen: Decodable, Sendable {
        public let color: String
        public let width: Double
        public let marker: Bool
    }
    public struct Stretchable: Decodable, Sendable {
        public let note: Bool
        public let locked: Bool
        public let arrow: Bool
    }
    public struct Ratio: Decodable, Sendable {
        public let image: Bool
        public let note: Bool
    }
    public struct Ink: Decodable, Sendable {
        public let black: Bool
        public let white: Bool
    }
    public struct Crop: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let w: Double
        public let h: Double
    }
    public struct Cropped: Decodable, Sendable {
        public let crop: Crop
        public let x: Double
        public let y: Double
        public let w: Double
        public let h: Double
    }
    public struct Stroke: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let w: Double
        public let h: Double
        public let points: [Double]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let distance: Double
    public let target: Double
    public let frameName: Double
    public let note: Note
    public let newNote: Size
    public let newText: Size
    public let picture: Size
    public let pen: Pen
    public let inks: Int
    public let pending: String
    public let failure: String
    public let retryable: Bool
    public let stretchable: Stretchable
    public let ratio: Ratio
    public let ink: Ink
    public let stroke: Stroke
    public let cropped: Cropped
    public let head: [Double]
    public let minCrop: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the app's pixel drawings.
public struct InsightSkyField: Decodable, Sendable {
    public struct Sprite: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let ghost: Bool
    }
    public struct Grid: Decodable, Sendable {
        public let w: Double
        public let h: Double
    }
    public struct Cell: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let u: Double
        public let v: Double
    }
    public struct Palette: Decodable, Sendable {
        public let pal: [Double]
        public let last: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let bayer: Double
    public let sky: Double
    public let fuse: Double
    public let bar: Double
    public let track: Double
    public let sweep: Double
    public let pill: Double
    public let pillWork: Double
    public let horizon: Double
    public let sprite: Sprite
    public let blink: Bool
    public let grid: Grid
    public let cell: Cell
    public let webTone: Int
    public let shaderTone: Int
    public let rgba: [Double]
    public let palette: Palette
    public let states: [Int]
    public let maxPlanItems: Int
    public let sprites: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of Conversas' one list.
public struct InsightConversations: Decodable, Sendable {
    public struct Badge: Decodable, Sendable {
        public let count: Int
        public let mention: Bool
    }
    public struct Section: Decodable, Sendable {
        public let key: String
        public let rows: Int
    }
    public struct Progress: Decodable, Sendable {
        public let done: Int
        public let total: Int
    }
    public struct Lines: Decodable, Sendable {
        public let kind: String
        public let place: String?
        public let state: String?
        public let progress: Progress?
        public let badge: Int
        enum CodingKeys: String, CodingKey {
            case kind, state, progress, badge
            case place = "where"
        }
    }
    public struct Trouble: Decodable, Sendable {
        public let kind: String
        public let problem: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let rows: Int
    public let unread: Int
    public let badge: Badge
    public let count: Int
    public let recent: Int
    public let threads: Int
    public let favorite: String?
    public let favoritesFirst: String?
    public let quietGeneral: Bool
    public let quietRemoved: Int
    public let rightHand: String?
    public let rest: Int
    public let collapsed: [String]
    public let toggled: [String]
    public let sections: [Section]
    public let mission: String?
    public let lines: Lines
    public let listed: Bool
    public let title: String
    public let latest: Int
    public let questions: Int
    public let waiting: Int
    public let trouble: Trouble
    public let closed: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the servers this phone is signed in to.
public struct InsightServerPlaces: Decodable, Sendable {
    public struct Account: Decodable, Sendable {
        public let place: String
        public let id: String
        public let name: String
        public let email: String
    }
    public struct Plan: Decodable, Sendable {
        public let moves: Bool
        public let signOut: Bool
        public let token: String?
    }
    public struct Pushed: Decodable, Sendable {
        public let kind: String
        public let place: String?
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let place: String
    public let server: String
    public let host: String
    public let slug: String
    public let prefix: String
    public let signedIn: [String]
    public let accounts: [Account]
    public let name: String
    public let cookie: String
    public let otherCookie: String
    public let plan: Plan
    public let pushed: Pushed
    public let twin: String?
    public let shared: [String]
    public let after: String?
    public let returnTo: String?
    public let slot: String?
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a spreadsheet's camera.
public struct InsightSheetCamera: Decodable, Sendable {
    public struct Box: Decodable, Sendable {
        public let r1: Int
        public let c1: Int
        public let r2: Int
        public let c2: Int
    }
    public struct Point: Decodable, Sendable {
        public let x: Double
        public let y: Double
    }
    public struct Cell: Decodable, Sendable {
        public let row: Int
        public let col: Int
    }
    public struct Placed: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let s: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let x: Double
    public let y: Double
    public let zoom: Double
    public let visible: Box
    public let pane: Point
    public let rows: Int
    public let cols: Int
    public let minZoom: Double
    public let maxZoom: Double
    public let headerH: Double
    public let rowHeader: Double
    public let frozen: Point
    public let drawn: Box
    public let cell: Cell
    public let revealed: Point
    public let clamped: Point
    public let zoomed: Placed
    public let edge: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the camera over a canvas.
public struct InsightCanvasCamera: Decodable, Sendable {
    public struct View: Decodable, Sendable {
        public let w: Double
        public let h: Double
    }
    public struct Point: Decodable, Sendable {
        public let x: Double
        public let y: Double
    }
    public struct Placed: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let s: Double
    }
    public struct Peer: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let w: Double
        public let h: Double
        public let zoom: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let x: Double
    public let y: Double
    public let zoom: Double
    public let view: View
    public let center: Point
    public let dots: Double
    public let minZoom: Double
    public let maxZoom: Double
    public let fitPad: Double
    public let dotStep: Double
    public let world: Point
    public let zoomed: Placed
    public let panned: Point
    public let fitted: Placed
    public let peer: Peer
    public let alpha: Double
    public let same: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a conversation's background.
public struct InsightWallpaper: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let kind: String
    public let color: String?
    public let label: String
    public let resolved: String?
    public let photo: String?
    public let dim: Double
    public let own: Bool
    public let kinds: [String]
    public let hues: [String]
    public let neutrals: [String]
    public let sky: [String]
    public let drawings: [String]
    public let autoSky: String?
    public let fallbackAuto: String?
    public let photoPath: String
    public let photoDim: Double?
    public let badPath: Bool
    public let same: Bool
    public let summary: [InsightSummaryRow]
    public let line: String
}

/// A host-computed summary of how a conversation looks.
public struct InsightChatLook: Decodable, Sendable {
    public struct Default: Decodable, Sendable {
        public let key: String
        public let value: String
    }
    public struct DmDefault: Decodable, Sendable {
        public let style: String
        public let faces: Bool
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let style: String
    public let chatTone: String
    public let dm: Bool
    public let right: Bool
    public let faces: Bool
    public let text: String
    public let words: Double
    public let lineHeight: Double
    public let styles: [String]
    public let tones: [String]
    public let sizes: [String]
    public let defaults: [Default]
    public let personal: String
    public let phone: String
    public let dmDefault: DmDefault
    public let chosenLook: [String]
    public let chosenText: [Double]
    public let rhythm: [Double]
    public let summary: [InsightSummaryRow]
    public let line: String
}

/// A host-computed summary of the agents' receipt of a message.
public struct InsightMessageReceipts: Decodable, Sendable {
    public struct PhaseLabel: Decodable, Sendable {
        public let phase: String
        public let label: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let seen: [String]
    public let status: String?
    public let agents: [String]
    public let done: Bool
    public let referenced: [String]
    public let mentionNeeded: Bool
    public let picking: Bool
    public let ticks: String
    public let phases: [String]
    public let phaseLabels: [PhaseLabel]
    public let picked: String
    public let outage: String
    public let handled: [String]
    public let lateSeen: [String]
    public let steer: String
    public let expected: [String]
    public let nobody: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the bot check before public forms.
public struct InsightHumanCheck: Decodable, Sendable {
    public struct Box: Decodable, Sendable {
        public let narrow: Bool
        public let width: Double
        public let height: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let event: String?
    public let token: String?
    public let code: String?
    public let asking: Bool
    public let broken: Bool
    public let stays: Bool
    public let actions: [String]
    public let themes: [String]
    public let events: [String]
    public let origins: [String]
    public let refusal: Bool
    public let header: [String]?
    public let pageUrl: String
    public let box: Box
    public let narrowBox: Double
    public let lookalike: Bool
    public let userPart: Bool
    public let brokenLine: String
    public let tokenLine: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the picture viewer's zoom and pull.
public struct InsightPictureZoom: Decodable, Sendable {
    public struct Size: Decodable, Sendable {
        public let width: Double
        public let height: Double
    }
    public struct Rect: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let width: Double
        public let height: Double
    }
    public struct Placed: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let scale: Double
    }
    public struct Tap: Decodable, Sendable {
        public let x: Double
        public let y: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let scale: Double
    public let doubleTap: Double
    public let max: Double
    public let roomX: Double
    public let roomY: Double
    public let fitted: Size
    public let rect: Rect
    public let placed: Placed
    public let zoomAtMiddle: Double
    public let tap: Tap
    public let rubber: Double
    public let clamped: Double
    public let resisted: Double
    public let closes: Bool
    public let slowClose: Bool
    public let direction: Int
    public let progress: Double
    public let pulled: Placed
    public let line: String
}

/// A host-computed summary of the phone's native type scale.
public struct InsightTypeScale: Decodable, Sendable {
    public struct Count: Decodable, Sendable {
        public let size: Double
        public let line: Double
        public let weight: String
    }
    public struct LabelAndroid: Decodable, Sendable {
        public let size: Double
        public let weight: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let os: String
    public let style: String
    public let size: Double?
    public let lineHeight: Double?
    public let weight: String?
    public let tracking: Double?
    public let variant: String
    public let variantSize: Double?
    public let variantWeight: String?
    public let styles: [String]
    public let variants: [String]
    public let oses: [String]
    public let chromeMax: Double
    public let androidWeight: String?
    public let androidTracking: Double?
    public let labelAndroid: LabelAndroid?
    public let scaleLarge: Double
    public let scaled: [Double]
    public let count: Count
    public let badge: Double
    public let readingMiddle: Double
    public let capsMiddle: Double
    public let lead: [Double]
    public let line: String?
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of where a web address opens in the app.
public struct InsightAppLinks: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let url: String
    public let href: String?
    public let web: String?
    public let app: Bool
    public let sections: Int
    public let webOnly: [String]
    public let general: String?
    public let devices: String?
    public let thread: String?
    public let drive: String?
    public let other: String?
    public let own: String?
    public let chat: String
    public let safe: String
    public let summary: [InsightSummaryRow]
    public let line: String?
}

/// A host-computed summary of the pull that shows a conversation's times.
public struct InsightChatPull: Decodable, Sendable {
    public struct Half: Decodable, Sendable {
        public let opacity: Double
        public let shift: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let pull: Double
    public let reveal: Double
    public let reached: Bool
    public let opacity: Double
    public let shift: Double
    public let settle: String
    public let ms: Double
    public let revealAt: Double
    public let rubber: Double
    public let finger20: Double
    public let finger100: Double
    public let half: Half
    public let giveWay: Double
    public let rowMine: Double
    public let rowOther: Double
    public let pan: Bool
    public let noPan: Bool
    public let reducedMs: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what a tap on a phone banner decides.
public struct InsightPhoneActions: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let kind: String
    public let fingerprint: String
    public let pill: String
    public let approval: Bool
    public let decision: String
    public let unlock: Bool
    public let reply: String?
    public let kinds: [String]
    public let denyDecision: String
    public let reviewDecision: String
    public let answered: Bool
    public let approvalAction: Bool
    public let pickAction: Bool
    public let picked: String?
    public let typed: String?
    public let questionLine: String
    public let present: Bool
    public let alreadyShown: Bool
    public let denial: String
    public let replyAction: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the pages of the hub.
public struct InsightHubPages: Decodable, Sendable {
    public struct SettingsPage: Decodable, Sendable {
        public let page: String
        public let key: String
    }
    public struct IconPage: Decodable, Sendable {
        public let page: String
        public let icon: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let page: String
    public let title: String
    public let group: String
    public let known: Bool
    public let settings: String
    public let index: Int?
    public let next: String
    public let previous: String
    public let pages: [String]
    public let flow: [String]
    public let notch: [String]
    public let mail: [String]
    public let settingsPages: [SettingsPage]
    public let icons: [IconPage]
    public let unknownSection: String
    public let flowLine: String
    public let dictationNext: String
    public let mailPrevious: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what the WhatsApp gateways answer to their calls.
public struct InsightWhatsappRest: Decodable, Sendable {
    public struct QR: Decodable, Sendable {
        public let path: String
        public let seconds: Int
    }
    public struct OpenWA: Decodable, Sendable {
        public let link: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let device: String?
    public let link: String?
    public let me: String?
    public let chats: Int
    public let version: String?
    public let assets: Int?
    public let links: [String]
    public let qrPath: QR?
    public let launch: [String]
    public let errorCode: String?
    public let zip: String?
    public let checksum: String?
    public let binary: String
    public let allowed: Bool
    public let stored: [String]
    public let openwa: OpenWA
    public let line: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what the WhatsApp gateways send.
public struct InsightWhatsappGateway: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let kind: String
    public let name: String
    public let url: String
    public let header: String
    public let received: Bool
    public let chat: String?
    public let sender: String?
    public let media: String?
    public let fromMe: Bool?
    public let mentions: Bool?
    public let kinds: [String]
    public let signature: String
    public let verified: Bool
    public let wrongSecret: Bool
    public let openwaMedia: String?
    public let document: String?
    public let group: Bool
    public let same: Bool
    public let line: String?
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a web search, a question and the text read aloud.
public struct InsightVoiceWeb: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let web: Bool
    public let query: String?
    public let question: Bool
    public let request: Bool
    public let app: String?
    public let webWords: Int
    public let verbs: Int
    public let questionRaw: Bool
    public let requestRaw: Bool
    public let appRaw: String?
    public let spoken: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what a spoken command loses before it is understood.
public struct InsightVoiceParse: Decodable, Sendable {
    public struct Infinitive: Decodable, Sendable {
        public let infinitive: String
        public let imperative: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let words: Int
    public let cleaned: [String]
    public let line: String
    public let volume: Int?
    public let parts: [String]
    public let interjections: [String]
    public let infinitives: [Infinitive]
    public let imperative: String
    public let articles: String
    public let conjunctions: [String]
    public let volumeOf: Int?
    public let overVolume: Int?
    public let split: [String]
    public let instead: [String]
    public let cleanedAgain: [String]
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what a finished turn records.
public struct InsightTurnSnapshot: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let record: String
    public let prompt: String
    public let files: Int
    public let new: Int
    public let added: Int
    public let removed: Int
    public let lines: Int
    public let largest: String?
    public let failed: Int
    public let records: [String]
    public let kinds: [String]
    public let turnPill: String?
    public let servicePill: String?
    public let name: String
    public let share: Double
    public let actionLine: String
    public let filesLine: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the voice preferences and permissions.
public struct InsightVoiceSettings: Decodable, Sendable {
    public struct Key: Decodable, Sendable {
        public let name: String
        public let key: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let language: String
    public let locale: String
    public let french: Bool
    public let listen: String
    public let engine: String
    public let gender: String
    public let rate: Double
    public let pitch: Double
    public let mic: String
    public let speech: String
    public let allowed: Bool
    public let keys: [Key]
    public let engines: [String]
    public let answers: [String]
    public let listens: [String]
    public let frenchLocale: String
    public let unknownLanguage: String
    public let unknownListen: String
    public let malePitch: Double
    public let clampedRate: Double
    public let speakDefault: Bool
    public let weatherReady: Bool
    public let pitchKey: String
    public let micLabel: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the spoken answer to a question.
public struct InsightVoiceAnswer: Decodable, Sendable {
    public struct Service: Decodable, Sendable {
        public let topic: String
        public let name: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let topic: String
    public let service: String
    public let configured: Bool
    public let french: Bool
    public let sessions: Int
    public let services: [Service]
    public let stripe: String
    public let github: String
    public let agents: String
    public let weather: String
    public let notConnected: String
    public let stateText: String
    public let weatherText: String
    public let plural: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the topic of a spoken question.
public struct InsightVoiceTopics: Decodable, Sendable {
    public struct Label: Decodable, Sendable {
        public let topic: String
        public let label: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let question: Bool
    public let action: Bool
    public let topic: String?
    public let label: String
    public let known: Bool
    public let weather: Bool
    public let when: String
    public let plan: Bool
    public let planKind: String
    public let service: Bool
    public let topics: [String]
    public let labels: [Label]
    public let weatherTopic: String?
    public let weatherWhen: String
    public let commandTopic: String?
    public let commandLine: String
    public let codexPlan: String?
    public let sentMail: String?
    public let music: String?
    public let pills: String?
    public let namedOnly: String?
    public let isService: Bool
    public let planKindOf: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a spoken mail request.
public struct InsightVoiceMail: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let recipient: String
    public let file: String?
    public let folder: String?
    public let subject: String?
    public let body: String?
    public let instruction: String?
    public let guided: Bool
    public let attach: Bool
    public let addressed: String
    public let email: String?
    public let spelled: Bool
    public let folderOf: String?
    public let subjectAnswer: String
    public let recipientAnswer: String
    public let repeated: String
    public let candidates: [String]
    public let french: Bool
    public let simple: String
    public let attachment: String?
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the languages a dictation can be pasted in.
public struct InsightFlowLanguages: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let chosen: String
    public let known: Bool
    public let languages: Int
    public let variants: Int
    public let hints: Int
    public let chosenHint: String?
    public let family: String?
    public let asSpoken: String
    public let englishName: String
    public let base: String
    public let subtag: String?
    public let variant: Bool
    public let same: Bool
    public let englishFamily: Int
    public let sortedFirst: String?
    public let unknown: String?
    public let none: String
    public let hintTr: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the speech model's download row.
public struct InsightModelDownload: Decodable, Sendable {
    public struct Label: Decodable, Sendable {
        public let state: String
        public let label: String
    }
    public struct Action: Decodable, Sendable {
        public let state: String
        public let action: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let state: String
    public let known: Bool
    public let label: String
    public let action: String
    public let ready: Bool
    public let needs: Bool
    public let percent: String?
    public let error: String?
    public let languages: Int
    public let model: String
    public let states: [String]
    public let labels: [Label]
    public let actions: [Action]
    public let failedLine: String
    public let unknownState: String
    public let readyLabel: String
    public let fallback: String
    public let fallbackApple: String
    public let line: String
    public let summary: [InsightSummaryRow]
    public let failedSummary: [InsightSummaryRow]
}

/// A host-computed summary of the pill's shape and its dots.
public struct InsightPillFrame: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let phase: String
    public let active: Bool
    public let edge: String
    public let vertical: Bool
    public let width: Double
    public let height: Double
    public let panelWidth: Double
    public let panelHeight: Double
    public let bars: Int
    public let announcement: String?
    public let phases: [String]
    public let edges: [String]
    public let resting: [Double]
    public let open: [Double]
    public let barsLength: Double
    public let barTop: Double
    public let messageWidth: Double
    public let quoteWidth: Double
    public let thinking: Double
    public let frame: [Double]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the walkers of the Mochi troupe.
public struct InsightMochiTroupe: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let walkers: Int
    public let roaming: Int
    public let line: String
    public let order: [Int]
    public let smallest: Double?
    public let largest: Double?
    public let hello: Bool
    public let range: [Double]
    public let speed: [Double]
    public let rest: [Double]
    public let stepMax: Double
    public let meet: Double
    public let helloEvery: Double
    public let pokeShare: Double
    public let liftShare: Double
    public let drawX: Double
    public let shadow: Double
    public let moved: Double
    public let poked: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the words, replacements and snippets of the dictionary.
public struct InsightDictionary: Decodable, Sendable {
    public struct Files: Decodable, Sendable {
        public let folder: String
        public let words: String
        public let history: String
        public let stats: String
        public let snippets: String
        public let styles: String
    }
    public struct Replacement: Decodable, Sendable {
        public let from: String
        public let to: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let words: Int
    public let replacements: Int
    public let snippets: Int
    public let useful: Bool
    public let latestWord: String?
    public let lastReplacement: String?
    public let lastSnippet: String?
    public let files: Files
    public let duplicate: [String]?
    public let added: [String]?
    public let replaced: [Replacement]?
    public let found: String?
    public let preview: String
    public let snippetLine: String
    public let usefulAtZero: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the dictation settings and the per-app styles.
public struct InsightFlowSettings: Decodable, Sendable {
    public struct Keys: Decodable, Sendable {
        public let engine: String
        public let history: String
        public let cleanup: String
        public let prompt: String
        public let translate: String
        public let style: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let engine: String
    public let known: Bool
    public let style: String
    public let days: Int
    public let kept: Bool
    public let forever: Bool
    public let history: String
    public let apps: Int
    public let styles: String
    public let engines: [String]
    public let keys: Keys
    public let fallbackEngine: String
    public let fallbackStyle: String
    public let mail: String
    public let unknownApp: String
    public let mailLine: String
    public let neverLabel: String
    public let foreverLabel: String
    public let cutoff: Int?
    public let keptToday: Bool
    public let translate: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the words-per-day bars of the statistics chart.
public struct InsightChartBars: Decodable, Sendable {
    public struct App: Decodable, Sendable {
        public let name: String
        public let words: Int
        public let share: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let days: Int
    public let wide: Bool
    public let spacing: Double
    public let labelEvery: Int
    public let labels: [String]
    public let heights: [Double]
    public let peak: Int?
    public let quiet: Int
    public let apps: [App]
    public let hasApps: Bool
    public let weekWide: Bool
    public let weekTone: String
    public let weekLabel: String
    public let dayNumber: String
    public let firstHeight: Double
    public let appsLine: String
    public let top: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of whether a dictation's clean-up is believable.
public struct InsightCleanup: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let said: Int
    public let cleaned: Int
    public let growth: Double
    public let believed: Bool
    public let transform: Bool
    public let sections: [String]
    public let model: String
    public let timeout: Double
    public let toolStart: Double
    public let unwrapped: String
    public let tagged: String
    public let tone2: String
    public let app: String?
    public let wordLine: String?
    public let fillerOnly: Bool
    public let cleanSystem: String
    public let promptSystem: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the dictation history grouped by day.
public struct InsightFlowHistory: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let days: Int
    public let entries: Int
    public let today: Int
    public let titles: [String]
    public let todayTitle: String
    public let yesterdayTitle: String
    public let olderTitle: String
    public let found: Int
    public let firstLine: String
    public let words: Int
    public let dayKey: String
    public let apart: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of fixing the speech recognition in a transcript.
public struct InsightNoteCorrect: Decodable, Sendable {
    public struct Parsed: Decodable, Sendable {
        public let lines: [[String]]
        public let speakers: [[String]]
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let lines: Int
    public let fixed: Int
    public let batches: Int
    public let names: Int
    public let fixable: Int
    public let parsed: Parsed?
    public let plausible: Bool
    public let rewrite: Bool
    public let distance: Int
    public let terms: [String]
    public let raw: String?
    public let named: Bool
    public let given: Bool
    public let batch: Int
    public let tokens: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of who writes a call's summary.
public struct InsightNoteSummary: Decodable, Sendable {
    public struct Limits: Decodable, Sendable {
        public let titleWords: Int
        public let keyPoints: Int
    }
    public struct Todo: Decodable, Sendable {
        public let text: String
        public let owner: String?
        public let due: String?
    }
    public struct Shape: Decodable, Sendable {
        public let title: String
        public let summary: String
        public let key_points: [String]
        public let todos: [Todo]
        public let limits: Limits
    }
    public struct Label: Decodable, Sendable {
        public let engine: String
        public let label: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let engine: String
    public let label: String
    public let known: Bool
    public let writes: Bool
    public let words: Int
    public let parts: Int
    public let split: Bool
    public let engines: [String]
    public let labels: [Label]
    public let fallback: String
    public let person: String
    public let limit: Int
    public let tokens: Int
    public let partSize: Int
    public let shape: Shape
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the Live Activity on the Lock Screen.
public struct InsightLiveActivity: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let toneName: String
    public let colour: String
    public let compact: String
    public let active: Bool
    public let bar: [Bool]
    public let approval: Bool
    public let timer: Bool
    public let others: Int
    public let waitingCompact: String
    public let approvalWaiting: Bool
    public let maxSteps: Int
    public let steps: Int
    public let doneText: String
    public let questionText: String
    public let quietText: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the phone's notifications for the Mac.
public struct InsightPhoneNotify: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let quiet: Bool
    public let announced: Int
    public let silenced: Int
    public let waiting: Int
    public let notifyDone: Bool
    public let mochiSounds: Bool
    public let fresh: Int
    public let quietFrom: Int
    public let quietTo: Int
    public let question: String?
    public let answeredInApp: String?
    public let pick: String
    public let picked: Int?
    public let event: String?
    public let repeat_: String?
    public let kept: [String]
    public let approval: String
    public let line: String
    public let summary: [InsightSummaryRow]

    private enum CodingKeys: String, CodingKey {
        case headline, tone, icon, quiet, announced, silenced, waiting, notifyDone, mochiSounds
        case fresh, quietFrom, quietTo, question, answeredInApp, pick, picked, event, kept, approval, line, summary
        case repeat_ = "repeat"
    }
}

/// A host-computed summary of what the phone shows for one service.
public struct InsightServiceSnapshot: Decodable, Sendable {
    public struct Row: Decodable, Sendable {
        public let pill: String
        public let connected: Bool
        public let tone: String?
        public let line: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let connected: Int
    public let services: Int
    public let warnings: Int
    public let rows: [Row]
    public let writes: Int
    public let deleted: [String]
    public let record: String
    public let pill: String?
    public let phone: Bool
    public let session: Bool
    public let notConnected: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a service seen up close on the phone.
public struct InsightServiceDetail: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let toneName: String
    public let label: String
    public let colour: String
    public let face: String
    public let known: Bool
    public let sections: Int
    public let confirmFirst: Int
    public let result: Bool?
    public let record: String
    public let pill: String?
    public let offered: Bool
    public let wrongTarget: Bool
    public let confirm: String?
    public let plainRuns: String?
    public let resultLine: String
    public let bannerFor: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the glow behind a session.
public struct InsightAgentBackdrop: Decodable, Sendable {
    public struct Point: Decodable, Sendable {
        public let x: Double
        public let y: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let glow: String
    public let dull: Bool
    public let points: [Point]
    public let drifting: Int
    public let frameMs: Int
    public let whiteGlow: String
    public let redGlow: String
    public let badGlow: String
    public let center: [Double]
    public let drift: Double
    public let wrapped: Double
    public let alphas: [Double]
    public let grid: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the turns a phone saw and today's tally.
public struct InsightTurnArchive: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let turns: Int
    public let files: Int
    public let added: Int
    public let removed: Int
    public let sessions: Int
    public let kept: Int
    public let pastFirst: Int?
    public let lines: String
    public let todayMidnight: Int
    public let hasContent: Bool
    public let emptyTurn: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of searching turns and indexing them for Spotlight.
public struct InsightSpotlightIndex: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let records: Int
    public let expired: Int
    public let enabled: Bool
    public let domain: String
    public let id: String
    public let pill: String?
    public let title: String
    public let keywords: [String]
    public let snippet: String
    public let short: String
    public let description: String
    public let expiryDays: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of balances from exchange accounts and wallets.
public struct InsightPortfolio: Decodable, Sendable {
    public struct Share: Decodable, Sendable {
        public let symbol: String
        public let share: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let total: String
    public let holdings: Int
    public let exchanges: Int
    public let allocations: [Share]
    public let largest: Share?
    public let formatBig: String
    public let formatDust: String
    public let amountSmall: String
    public let coinbaseKey: String
    public let coinbaseSecret: String
    public let okxPassphrase: Bool
    public let prefix: String
    public let ethChains: Int
    public let btcChains: Int
    public let change: String
    public let exchangesList: [String]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of coin prices and their 24 h change.
public struct InsightCryptoQuotes: Decodable, Sendable {
    public struct Row: Decodable, Sendable {
        public let symbol: String
        public let price: String
        public let change: String
        public let direction: String
        public let spark: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let coins: Int
    public let up: Int
    public let rows: [Row]
    public let pairUsd: String
    public let pairEur: String
    public let ticker: [Double]?
    public let candles: [Double]
    public let parsed: [String]
    public let alert: Double
    public let big: String
    public let small: String
    public let change: String
    public let exchange: [String]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of sweeping the inbox of dropped files.
public struct InsightInboxSweep: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let entries: Int
    public let kept: Int
    public let removing: Int
    public let hidden: Int
    public let keepDays: Int
    public let keepMs: Int
    public let hiddenSwept: Bool
    public let staleAfter: Bool
    public let freshStamp: Bool
    public let animationMs: Int
    public let progressAt: Int
    public let growAt: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of dropping a file on a session and typing its path.
public struct InsightClipboardPaste: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let files: Int
    public let target: String?
    public let outcome: String
    public let playsSound: Bool
    public let refusal: String?
    public let text: String
    public let refusedOutcome: String
    public let refusedWhy: String?
    public let noFiles: String?
    public let noTarget: String?
    public let restores: Bool
    public let keepsTheirs: Bool
    public let restoreMs: Int
    public let waitMs: Int
    public let maxFiles: Int
    public let truncated: Bool
    public let closes: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the now-playing bar and its drag.
public struct InsightNowPlayingBar: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let fraction: Double
    public let elapsed: String
    public let left: String
    public let dragging: Bool
    public let canSeek: Bool
    public let height: Double
    public let knob: Bool
    public let volume: Int
    public let glyph: String
    public let dragFraction: Double
    public let dragElapsed: String
    public let seekHalf: Double
    public let atHalf: Double
    public let idleHeight: Double
    public let activeHeight: Double
    public let volumeAt: Int
    public let long: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a payment account's balance and charges.
public struct InsightStripeBalance: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let primary: String?
    public let currencies: Int
    public let charges: Int
    public let firstCharge: String?
    public let firstStatus: String?
    public let secretKey: String
    public let publishableKey: String
    public let usable: Bool
    public let error401: String
    public let error403: String
    public let symbol: String
    public let noSymbol: String
    public let keep: Int
    public let poll: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a noted call's transcript.
public struct InsightNoteBuilder: Decodable, Sendable {
    public struct Share: Decodable, Sendable {
        public let speaker: String
        public let share: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let speakers: Int
    public let lines: Int
    public let mine: Int
    public let others: Int
    public let shares: [Share]
    public let solid: [String]
    public let merged: [String]
    public let echoRemoved: Bool
    public let pauseSeconds: Double
    public let maxLineSeconds: Double
    public let meId: String
    public let speakersNamed: [String]
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of running a phone-written instruction on the Mac.
public struct InsightPhoneInstructions: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let executable: String?
    public let expired: Bool
    public let refusal: String?
    public let poll: Int
    public let arguments: [String]
    public let pushes: Bool
    public let fastPoll: Int
    public let slowPoll: Int
    public let maxAge: Int
    public let canRun: Bool
    public let noClaude: String?
    public let tooOld: String?
    public let popped: String?
    public let plain: String?
    public let folder: String?
    public let resume: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what changed between two GitHub polls.
public struct InsightPulseEvents: Decodable, Sendable {
    public struct Event: Decodable, Sendable {
        public let kind: String
        public let subject: String
    }
    public struct Alert: Decodable, Sendable {
        public let kind: String
        public let text: String
        public let id: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let mine: Int
    public let review: Int
    public let branches: Int
    public let pending: Bool
    public let stale: Bool
    public let events: [Event]
    public let alert: Alert?
    public let kinds: [String]
    public let ciFailure: String
    public let ciPending: String
    public let reviewApproved: String
    public let failureWord: String
    public let pendingWord: String
    public let pollSeconds: Int
    public let firstPoll: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a GitHub contribution calendar.
public struct InsightContributions: Decodable, Sendable {
    public struct Busiest: Decodable, Sendable {
        public let date: String
        public let count: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let total: Int
    public let weeks: Int
    public let days: Int
    public let active: Int
    public let quiet: Int
    public let longestRun: Int
    public let counted: Int
    public let busiest: Busiest?
    public let levels: [Int]
    public let monthDays: Int
    public let yearWeeks: Int
    public let firstLevel: String
    public let topLevel: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of rewriting a settings file the app does not own.
public struct InsightSettingsFile: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let file: String
    public let safe: Bool
    public let hooks: Int
    public let event: String
    public let backup: String
    public let temp: String
    public let mode: Int
    public let absent: Bool
    public let blank: Bool
    public let badHooks: Bool
    public let shownWins: Bool
    public let staleWins: Bool
    public let backupTaken: String
    public let keptMode: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of how a new Claude Code session is started.
public struct InsightLaunchScript: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let terminal: String
    public let canLaunch: Bool
    public let way: String
    public let opensFile: Bool
    public let warpOpens: Bool
    public let kittyArgv: [String]?
    public let ghosttyArgv: [String]?
    public let prompt: String
    public let hasPrompt: Bool
    public let dropped: Int
    public let drop: String
    public let script: String
    public let quoted: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of where a Claude session runs.
public struct InsightClaudeHost: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let host: String?
    public let name: String
    public let pill: String
    public let terminal: Bool
    public let cards: Bool
    public let hooks: Int
    public let hooksPresent: Bool
    public let fromProgram: String?
    public let programBundle: String?
    public let editorName: String
    public let editorPill: String
    public let terminalNames: Int
    public let warpId: String?
    public let hookLine: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of a work stretch and the review ask.
public struct InsightWorkStreak: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let going: Bool
    public let worked: Int?
    public let tiredness: Double
    public let mood: String
    public let untilSleepy: Int?
    public let breakGap: Int
    public let sleepyAfter: Int
    public let verySleepyAfter: Int
    public let moments: Int
    public let needed: Int
    public let phoneNeeded: Int
    public let shouldAsk: Bool
    public let asked: String?
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the macOS keyboard shortcuts and their defaults.
public struct InsightShortcutSpecs: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let actionCount: Int
    public let display: String?
    public let carbon: Int?
    public let keyCode: Int?
    public let flags: Int?
    public let island: String?
    public let islandEnabled: Bool
    public let clashes: [String]
    public let nonAppStore: [String]
    public let enabled: Int
    public let islandKey: String
    public let chatKey: String
    public let keyName: String
    public let hasModifier: Bool?
    public let line: String
    public let summary: [InsightSummaryRow]?
}

/// A host-computed summary of the permission requests waiting for a decision.
public struct InsightApprovalQueue: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let count: Int
    public let head: String?
    public let pill: String?
    public let tool: String?
    public let position: Int?
    public let mixed: Bool
    public let full: Bool
    public let free: Int
    public let max: Int
    public let timeout: Int
    public let left: Int?
    public let expired: Int
    public let toolResolved: Int
    public let sessionResolved: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the questions waiting for an answer.
public struct InsightQuestionQueue: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let count: Int
    public let head: String?
    public let pill: String?
    public let record: String?
    public let slot: Int?
    public let full: Bool
    public let free: Int
    public let max: Int
    public let claudeCount: Int
    public let secondSlot: Int?
    public let secondRecord: String?
    public let cursorRecord: String?
    public let timeout: Int
    public let left: Int?
    public let timedOut: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the caption capsule under the island.
public struct InsightCaptionBox: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let width: Double
    public let height: Double
    public let textWidth: Double
    public let full: Double
    public let twoLine: Double
    public let body: Double
    public let more: Bool
    public let expanded: Bool
    public let scrolls: Bool
    public let chevron: Int
    public let heard: String
    public let listening: String
    public let hidesIn: Int
    public let hangsAt: Double
    public let maxBody: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what a spoken command becomes.
public struct InsightVoiceIntents: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let kind: String
    public let label: String
    public let intentCount: Int
    public let complete: Bool
    public let reversible: Bool
    public let inverse: String?
    public let missing: String?
    public let musicTargets: [String]
    public let replace: String
    public let replaceComplete: Bool
    public let list: String
    public let listCount: Int
    public let pauseComplete: Bool
    public let playBare: Bool
    public let question: String?
    public let result: String
    public let mail: String
    public let nextMail: String?
    public let askAgain: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of turning a spoken name into a pill.
public struct InsightEntityResolve: Decodable, Sendable {
    public struct NearMatch: Decodable, Sendable {
        public let id: String
        public let distance: Int
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let query: String
    public let normalised: String
    public let id: String?
    public let by: String
    public let aliasWord: String
    public let fuzzy: String?
    public let fuzzyDistance: Int?
    public let ambiguous: String
    public let aliasCount: Int
    public let isAlias: Bool
    public let near: Bool
    public let exact: String?
    public let nearMatches: [NearMatch]
    public let distance: Int
    public let tolerance: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the last things the microphone heard.
public struct InsightTranscriptLog: Decodable, Sendable {
    public struct OriginLabel: Decodable, Sendable {
        public let origin: String
        public let label: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let count: Int
    public let kept: Int
    public let newest: String?
    public let origin: String?
    public let label: String?
    public let common: String?
    public let origins: [String]
    public let labels: [OriginLabel]
    public let parserCount: Int?
    public let lastParser: String?
    public let age: String
    public let short: String
    public let worth: Bool
    public let text: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of when speech starts and ends on the microphone.
public struct InsightEnergyVad: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let rate: Double
    public let active: Bool
    public let calibrating: Bool
    public let noise: Double
    public let power: String
    public let ratio: Double
    public let calibLimit: Int
    public let silenceLimit: Int
    public let activeLimit: Int
    public let silenceMs: Int
    public let calibMs: Int
    public let slowerCalib: Int
    public let rise: Double
    public let fall: Double
    public let quietLine: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of finding the wake phrase in a transcript.
public struct InsightWakePhrase: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let matched: Bool
    public let command: String
    public let end: Int
    public let normalised: String
    public let aliases: Int
    public let patterns: Int
    public let heads: [String]
    public let wakeWord: Bool
    public let head: Bool
    public let repeats: Int
    public let start: Int?
    public let bare: String
    public let missing: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of when a spoken command is taken as finished.
public struct InsightTurnEnd: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let silence: Int
    public let label: String
    public let extending: Bool
    public let words: Int
    public let needsRoom: Bool
    public let answer: Int
    public let ceiling: Int
    public let left: Int
    public let over: Bool
    public let ends: Bool
    public let closer: String?
    public let endLine: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of what several sessions behind one pill show.
public struct InsightSessionBoard: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let sessions: Int
    public let waiting: Int
    public let shown: String?
    public let rank: String?
    public let lists: Bool
    public let best: String?
    public let hold: Bool
    public let popOut: Bool
    public let foldsAt: Int?
    public let places: [String]
    public let steps: Int
    public let maxSteps: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of the phone link's pairing side.
public struct InsightLinkProtocol: Decodable, Sendable {
    public struct Record: Decodable, Sendable {
        public let v: String
        public let fp: String
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let version: Int
    public let port: Int
    public let service: String
    public let fingerprint: String?
    public let txt: Record?
    public let instance: String
    public let tokenOk: Bool
    public let tokenLength: Int
    public let link: String
    public let local: Bool
    public let localV6: Bool
    public let color: Bool
    public let project: String?
    public let steps: [String]
    public let maxLine: Int
    public let sessionsMax: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed summary of where the island lives.
public struct InsightIslandPlacement: Decodable, Sendable {
    public struct Point: Decodable, Sendable {
        public let x: Double
        public let y: Double
    }
    public struct Frame: Decodable, Sendable {
        public let x: Double
        public let y: Double
        public let width: Double
        public let height: Double
    }
    public let headline: String
    public let tone: String
    public let icon: String
    public let placement: String
    public let corner: Bool
    public let pills: Int
    public let origin: Point
    public let island: Frame
    public let arc: Point
    public let snap: String?
    public let tile: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed power summary.
public struct InsightPowerLid: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let state: String
    public let battery: Int?
    public let rule: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed tailnet summary.
public struct InsightTailnet: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let hosts: Int
    public let tailnet: Int
    public let lan: Int
    public let dns: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed free day summary.
public struct InsightFreeDay: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let state: String
    public let bots: Int
    public let left: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed teach mode summary.
public struct InsightTeach: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let steps: Int
    public let shots: Int
    public let place: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed agent profile summary.
public struct InsightAgentProfiles: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let profiles: Int
    public let claude: Int
    public let codex: Int
    public let slug: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed chat search summary.
public struct InsightMessageSearch: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let hits: Int
    public let words: Int
    public let snippet: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed voice text summary.
public struct InsightVoiceText: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let words: Int
    public let seconds: Int
    public let spoken: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed document block summary.
public struct InsightDocBlocks: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let blocks: Int
    public let charts: Int
    public let images: Int
    public let fixed: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed slide layout summary.
public struct InsightSlideLayout: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let slides: Int
    public let visuals: Int
    public let kind: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed side thread summary.
public struct InsightSideThreads: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let threads: Int
    public let live: Int
    public let rollUp: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed document sheet summary.
public struct InsightDocSheets: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let sheets: Int
    public let rows: Int
    public let name: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed work note summary.
public struct InsightWorkNotes: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let sent: Int
    public let left: Int
    public let note: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed bot document summary.
public struct InsightDocMake: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let made: Int
    public let images: Int
    public let name: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed morning digest summary.
public struct InsightTodayDigest: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let needs: Int
    public let done: Int
    public let day: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed bot hand-off summary.
public struct InsightHandoffs: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let hops: Int
    public let bots: Int
    public let paused: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed chat goal summary.
public struct InsightChatGoals: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let goals: Int
    public let active: Int
    public let percent: Int
    public let status: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed usage sources summary.
public struct InsightUsageSources: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let sources: Int
    public let logs: Int
    public let databases: Int
    public let dir: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed usage database summary.
public struct InsightUsageDb: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let rows: Int
    public let databases: Int
    public let skipped: Int
    public let database: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed usage log summary.
public struct InsightUsageLogs: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let models: Int
    public let tokens: Int
    public let cost: Double
    public let summary: [InsightSummaryRow]
}

/// A host-computed phone push summary.
public struct InsightPhonePush: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let devices: Int
    public let queue: Int
    public let collapse: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed OS notification summary.
public struct InsightOsNotices: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let access: String
    public let channel: String
    public let seq: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed login scope summary.
public struct InsightLoginScopes: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let members: Int
    public let mode: String
    public let line: String
    public let scope: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed plan limits summary.
public struct InsightPlanLimits: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let windows: Int
    public let agents: Int
    public let state: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed skill library summary.
public struct InsightSkillLibrary: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let skills: Int
    public let taught: Int
    public let slug: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed file store summary.
public struct InsightFileStore: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let files: Int
    public let pages: Int
    public let name: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed ACP registry summary.
public struct InsightAcpRegistry: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let kind: String
    public let agents: Int
    public let builtins: Int
    public let packagename: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed agent cursor summary.
public struct InsightAgentCursor: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let support: String
    public let glide: Int
    public let reaction: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed Telegram channel summary.
public struct InsightTelegram: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let channels: Int
    public let allowed: Int
    public let updates: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed bot transfer bundle summary.
public struct InsightBotBundle: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let threads: Int
    public let files: Int
    public let words: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed sealed backup file summary.
public struct InsightBackupFile: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let frames: Int
    public let paths: Int
    public let safe: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed backup model summary.
public struct InsightBackups: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let candidates: Int
    public let picked: String
    public let blocked: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed bot screen summary.
public struct InsightBotScreens: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let screens: Int
    public let awake: Int
    public let watchers: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed cloud agent setup summary.
public struct InsightAgentSetup: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let state: String
    public let attempt: Int
    public let progress: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed agent input card summary.
public struct InsightAgentInput: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let kind: String
    public let fields: Int
    public let options: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed character library summary.
public struct InsightCharacters: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let count: Int
    public let room: Int
    public let agent: String
    public let file: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed update-restart resume summary.
public struct InsightUpdateResume: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let verdict: String
    public let queued: Int
    public let threads: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed app update summary.
public struct InsightAppUpdate: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let state: String
    public let percent: Int
    public let version: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed cloud export summary.
public struct InsightCloudExport: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let entries: Int
    public let method: Int
    public let crc: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed Mochi head geometry summary.
public struct InsightMochiGeometry: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let eyes: Int
    public let radius: Double
    public let points: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed device login summary.
public struct InsightDeviceLogin: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let state: String
    public let url: String
    public let code: String
    public let expires: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed apps directory summary.
public struct InsightAppsDir: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let listed: Int
    public let unlisted: Int
    public let reason: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed kept cloud pages summary.
public struct InsightCloudPages: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let pages: Int
    public let hash: String
    public let sealed: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed cloud file copies summary.
public struct InsightCloudFiles: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let copies: Int
    public let size: String
    public let budget: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed anonymous analytics summary.
public struct InsightAnalytics: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let queued: Int
    public let flush: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed launch credit summary.
public struct InsightCredit: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let state: String
    public let line: String
    public let models: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed mail plan summary.
public struct InsightMailPlan: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let phase: String
    public let status: String
    public let run: String
    public let file: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed Ogg/Opus framing summary.
public struct InsightOgg: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let packets: Int
    public let pages: Int
    public let samples: Int
    public let ms: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed cloud-computer cache summary.
public struct InsightCloudCache: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let keys: Int
    public let pruned: Int
    public let file: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed diff card summary.
public struct InsightDiffCard: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let file: String
    public let added: Int
    public let removed: Int
    public let lines: Int
    public let note: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed OAuth loopback return summary.
public struct InsightAuthReturn: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let port: Int
    public let path: String
    public let hosts: Int
    public let state: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed PCM/WAV audio summary.
public struct InsightPcmAudio: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let header: Int
    public let rate: Int
    public let duration: Int
    public let downmix: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed MCP bridge summary.
public struct InsightMcpBridge: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let keys: Int
    public let port: Int
    public let apps: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed connected app accounts summary.
public struct InsightAppAccounts: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let accounts: Int
    public let `default`: String
    public let text: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed live-view frame summary.
public struct InsightLiveFrames: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let tiers: Int
    public let start: Int
    public let skip: Int
    public let slow: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed calendar detail summary.
public struct InsightCalendarDetail: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let levels: Int
    public let bookings: Int
    public let day: String
    public let range: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed what's-new card summary.
public struct InsightWhatsNewView: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let items: Int
    public let stat: String
    public let button: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed forge card summary.
public struct InsightForgeCard: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let providers: Int
    public let section: String
    public let refresh: String
    public let title: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed integration card summary.
public struct InsightIntegrationCards: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let integrations: Int
    public let label: String
    public let color: String
    public let key: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed Flow dictation summary.
public struct InsightFlow: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let keys: Int
    public let id: String
    public let clock: String
    public let speaker: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed view and ticker rules summary.
public struct InsightViewRules: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let views: Int
    public let ticker: Bool
    public let tone_color: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed desktop Mochi frame summary.
public struct InsightDesktopFrames: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let draw: Double
    public let margin: Double
    public let awake: Double
    public let asleep: Double
    public let summary: [InsightSummaryRow]
}

/// A host-computed hub hero theme summary.
public struct InsightHubThemes: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let themes: Int
    public let cast: Int
    public let color: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed script font stack summary.
public struct InsightFonts: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let families: Int
    public let windows: Int
    public let linux: Int
    public let script: String
    public let font: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed upload canvas summary.
public struct InsightUploadCanvas: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let chips: Int
    public let button: String
    public let font: String
    public let right: Double
    public let summary: [InsightSummaryRow]
}

/// A host-computed plan pill summary.
public struct InsightPlanPills: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let pills: Int
    public let view: String
    public let mode: String
    public let color: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed mini Mochi summary.
public struct InsightMiniBots: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let minis: Int
    public let body: Double
    public let canvas: Int
    public let state: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed overview task ticker summary.
public struct InsightTicker: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let rows: Int
    public let queue: Int
    public let height: Double
    public let progress: Double
    public let summary: [InsightSummaryRow]
}

/// A host-computed weekly recap sent to the phone.
public struct InsightRecapPhone: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let week: String
    public let sessions: String
    public let agent: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed weekly recap share card summary.
public struct InsightShareCard: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let width: Int
    public let height: Int
    public let badges: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed hub frame gate summary.
public struct InsightFrames: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let viewport: String
    public let onscreen: Bool
    public let pixels: Double
    public let gate: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed built-in sound summary.
public struct InsightSounds: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let sounds: Int
    public let mochi: Int
    public let volume: Int
    public let file: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed subscription status summary.
public struct InsightSubscriptions: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let providers: Int
    public let on: Int
    public let ready: Int
    public let chip: String
    public let first: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed upload drop choreography summary.
public struct InsightUploadSeq: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let markers: Int
    public let drop: Double
    public let progress: Double
    public let phase: String
    public let follow: Double
    public let summary: [InsightSummaryRow]
}

/// A host-computed shortcut key combo summary.
public struct InsightKeyCombos: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let max: Int
    public let codes: Int
    public let combo: String
    public let mask: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed local calendar summary.
public struct InsightCalendar: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let bookings: Int
    public let grid: Int
    public let day: String
    public let next: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed per-pill colour summary.
public struct InsightPillColors: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let palette: Int
    public let colored: Int
    public let color: String
    public let nearest: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed Mochi greeting summary.
public struct InsightGreeting: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let markers: Int
    public let end: Double
    public let leave: Double
    public let diameter: Double
    public let bounds: Double
    public let collapse: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed Mochi wardrobe summary.
public struct InsightWardrobe: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let selections: Int
    public let outfits: Int
    public let selection: String
    public let season: String
    public let resolved: String
    public let label: String
    public let header: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed island agents summary.
public struct InsightIslandAgents: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let known: Int
    public let approvals: Int
    public let fallbacks: Int
    public let name: String
    public let color: String
    public let pill: String
    public let valid: String?
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed approval hooks summary.
public struct InsightHooks: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let hooks: Int
    public let tools: Int
    public let views: Int
    public let settled: Bool
    public let view: String
    public let step: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed island FSM summary.
public struct InsightFsm: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let states: Int
    public let homeDelay: Double
    public let petitDelay: Double
    public let state: String
    public let entered: String
    public let left: String
    public let due: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed settings search summary.
public struct InsightSettingsSearch: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let pages: Int
    public let kinds: Int
    public let hits: Int
    public let words: Int
    public let first: String
    public let hit: String
    public let label: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed update state summary.
public struct InsightUpdateState: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let phases: Int
    public let checks: Int
    public let offers: Int
    public let phase: String
    public let version: String
    public let progress: String
    public let header: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed phone chat summary.
public struct InsightPhoneChat: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let allowed: Int
    public let providers: Int
    public let max: Int
    public let id: String
    public let provider: String?
    public let model: String?
    public let usable: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed app state summary.
public struct InsightState: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let badges: Int
    public let sources: Int
    public let roles: Int
    public let maxDiffs: Int
    public let ttl: Int
    public let task: String
    public let kept: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed launch summary.
public struct InsightLaunch: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let projects: Int
    public let targets: Int
    public let name: String
    public let path: String
    public let absolute: Bool
    public let rows: Int
    public let height: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed file diff summary.
public struct InsightDiff: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let kinds: Int
    public let tools: Int
    public let path: String
    public let added: Int
    public let removed: Int
    public let step: String
    public let parsed: Int
    public let preview: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed plan usage summary.
public struct InsightPlan: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let titles: Int
    public let windows: Int
    public let claude: String
    public let codex: String
    public let color: String
    public let age: String
    public let reset: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed closed-island summary.
public struct InsightClosed: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let styles: Int
    public let height: Int
    public let minWidth: Int
    public let maxWidth: Int
    public let dot: String?
    public let claude: String
    public let music: String
    public let note: Bool
    public let width: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed animation summary.
public struct InsightAnim: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let eases: Int
    public let modes: Int
    public let closeMs: Int
    public let curve: String
    public let spring: String
    public let response: Double
    public let damping: Double
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed Spotify summary.
public struct InsightSpotify: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let playing: Bool
    public let position: String
    public let remaining: String
    public let progress: String
    public let volume: String
    public let track: String
    public let dance: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed Mochi desktop summary.
public struct InsightMochiDesktop: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let phases: Int
    public let panel: Int
    public let sleep: Int
    public let distance: Int
    public let gaze: String
    public let alert: Bool
    public let pointerMs: Int
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed what's-new summary.
public struct InsightWhatsNew: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let icons: Int
    public let stats: Int
    public let version: String
    public let title: String
    public let items: Int
    public let iconName: String
    public let laterMs: Int
    public let page: String
    public let hint: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed weekly recap summary.
public struct InsightRecap: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let hour: Int
    public let monday: String
    public let previous: String
    public let name: String
    public let seconds: Int
    public let duration: String
    public let range: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed island layout summary.
public struct InsightIslandLayout: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let modes: Int
    public let states: Int
    public let emotes: Int
    public let panel: String
    public let notch: String
    public let corner: Int
    public let glow: String
    public let opacity: Double
    public let project: String
    public let wash: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed shortcuts summary.
public struct InsightCoucouShortcuts: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let modifiers: Int
    public let keys: String
    public let normalized: String?
    public let recorded: String
    public let clashes: Int
    public let next: Int?
    public let pill: String?
    public let action: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed pill catalog summary.
public struct InsightPills: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let catalog: Int
    public let available: Int
    public let main: String
    public let declared: Int
    public let subtitle: String
    public let soon: Bool
    public let first: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed Mail pill summary.
public struct InsightCoucouMail: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let id: String
    public let filters: Int
    public let fields: Int
    public let name: String
    public let messageId: String
    public let rule: String
    public let reason: String
    public let line: String
    public let plans: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed WhatsApp summary.
public struct InsightWhatsapp: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let green: String
    public let states: Int
    public let errors: Int
    public let steps: Int
    public let initials: String
    public let duration: String
    public let preview: String
    public let ago: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed aurora background summary.
public struct InsightAurora: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let ground: String
    public let palette: Int
    public let pitch: Int
    public let rows: Int
    public let brightness: String
    public let fallsRight: Bool
    public let bayer: Int
    public let sample: String
    public let `var`: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed GitHub CI summary.
public struct InsightGithubCi: Decodable, Sendable {
    public let failing: Bool
    public let color: String
    public let value: String
}

/// A host-computed GitHub alert.
public struct InsightGithubAlert: Decodable, Sendable {
    public let kind: String
    public let text: String
    public let id: String
}

/// A host-computed GitHub pulse summary.
public struct InsightGithub: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let sections: Int
    public let prs: String
    public let ci: InsightGithubCi
    public let label: String
    public let repo: String
    public let url: String?
    public let day: String
    public let alert: InsightGithubAlert?
    public let summary: [InsightSummaryRow]
}

/// A host-computed mail summary.
public struct InsightMail: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let choice: String
    public let addresses: [String]
    public let valid: [String]
    public let level: String
    public let cap: Int
    public let auto: Bool
    public let errors: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed media summary.
public struct InsightMedia: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let moods: Int
    public let agentMoods: Int
    public let categories: [String]
    public let tool: Bool
    public let rating: String
    public let stickers: String
    public let after: Bool
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed reply policy summary.
public struct InsightReplyPolicy: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let verdict: String
    public let silent: Bool
    public let mustAnswer: Bool
    public let sentinel: Bool
    public let visible: String
    public let reason: String
    public let lead: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed notices summary.
public struct InsightNotices: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let kinds: Int
    public let quiet: Int
    public let agentOnly: Int
    public let text: String
    public let publish: Bool
    public let priority: Int
    public let handoff: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed tool labels summary.
public struct InsightToolLabels: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let key: String
    public let app: String?
    public let label: String?
    public let labelPt: String?
    public let humanized: String
    public let matched: Bool
    public let technical: Bool
    public let subject: String
    public let phrases: String
    public let line: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed context blocks summary.
public struct InsightContextBlocks: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let blocks: Int
    public let turns: Int
    public let found: Int
    public let noReply: Bool
    public let reaction: Bool
    public let folded: [String]
    public let conversation: String
    public let stable: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed work header summary.
public struct InsightWorkHeader: Decodable, Sendable {
    public let steps: String
    public let connectors: String?
    public let duration: String?
}

/// A host-computed work summary.
public struct InsightWork: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let steps: Int
    public let calls: Int
    public let folded: Int
    public let duration: String
    public let state: String
    public let apps: Int
    public let quiet: Bool
    public let header: InsightWorkHeader
    public let summary: [InsightSummaryRow]
}

/// A host-computed channel access summary.
public struct InsightChannelAccess: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let channels: Int
    public let summaryLine: String
    public let hasAdmins: Bool
    public let pairing: Bool
    public let approved: Int
    public let provider: String
    public let creator: String
    public let api: String
    public let complete: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed pane layout summary.
public struct InsightLayout: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let panes: Int
    public let groups: Int
    public let depth: Int
    public let orientation: String
    public let drop: String
    public let normalized: Bool
    public let active: String
    public let ids: [String]
    public let weights: [Double]
    public let summary: [InsightSummaryRow]
}

/// A host-computed composer draft stash summary.
public struct InsightDraftStash: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let key: String
    public let newKey: String
    public let stamp: Int
    public let entries: Int
    public let drafts: Int
    public let cleared: String
    public let merged: Bool
    public let title: String
    public let compacted: Int
    public let legacy: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed service launch summary.
public struct InsightService: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let taskName: String
    public let runKey: String
    public let unit: String
    public let modes: Int
    public let platforms: String
    public let parsed: [String]
    public let pathMac: String
    public let pathLinux: String
    public let drift: Bool
    public let quote: String
    public let running: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed plugin store summary.
public struct InsightPlugins: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let root: String
    public let staging: String
    public let settings: String
    public let validId: Bool
    public let reserved: Bool
    public let toolName: Bool
    public let relativePath: Bool
    public let manifestVersion: Int
    public let apiVersion: String
    public let compatible: Bool
    public let problem: String?
    public let staleLock: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed CSI terminal summary.
public struct InsightCsiTerm: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let prefix: String
    public let cursorHome: String
    public let eraseLine: String
    public let eraseScreen: String
    public let cursorStyle: String
    public let paramByte: Bool
    public let intermediateByte: Bool
    public let finalByte: Bool
    public let move: String
    public let eraseLines: String
    public let scroll: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed prompt action summary.
public struct InsightPromptActions: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let idCandidate: Bool
    public let busyRetryMs: Int
    public let retryIntervalMs: Int
    public let ttlMs: Int
    public let timeout: Bool
    public let notOwned: Bool
    public let surface: String?
    public let forwarded: Bool
    public let inFlight: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed bot store summary.
public struct InsightBotStore: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let id: String
    public let name: String
    public let folder: String
    public let deliverable: String
    public let valid: Bool
    public let errors: [String]
    public let schedules: Int
    public let fleet: Bool
    public let dangerous: Bool
    public let dangerousTools: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed model preferences summary.
public struct InsightModelPrefs: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let levels: [String]
    public let openaiLevels: [String]
    public let anthropicLevels: [String]
    public let modelDefault: String
    public let chat: String?
    public let adaptive: Bool
    public let label: String
    public let humanized: String
    public let openrouter: Bool
    public let prefs: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed router threshold.
public struct InsightRouterThreshold: Decodable, Sendable {
    public let name: String
    public let value: Double
}

/// A host-computed router summary.
public struct InsightRouter: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let thresholds: [InsightRouterThreshold]
    public let quietMs: Int
    public let addressee: Bool
    public let selected: [String]
    public let everyone: Bool
    public let answered: Bool
    public let scores: [String]
    public let social: String?
    public let strategy: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed command policy summary.
public struct InsightCmdPolicy: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let words: Int
    public let commands: Int
    public let verdict: String
    public let denied: Bool
    public let secretPath: Bool
    public let readOnly: Bool
    public let repo: String?
    public let pushes: Int
    public let inline: Bool
    public let denyKinds: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed mission counts summary.
public struct InsightMissionCounts: Decodable, Sendable {
    public let total: Int
    public let done: Int
    public let doing: Int
    public let waiting: Int
}

/// A host-computed mission waiting part.
public struct InsightMissionWaiting: Decodable, Sendable {
    public let key: String
    public let count: Int
}

/// A host-computed mission composer command.
public struct InsightMissionCommand: Decodable, Sendable {
    public let command: String
    public let arg: String
}

/// A host-computed mission pull request.
public struct InsightMissionPr: Decodable, Sendable {
    public let number: String
    public let url: String?
}

/// A host-computed missions summary.
public struct InsightMissions: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let cells: [String]
    public let counts: InsightMissionCounts
    public let open: Bool
    public let waiting: [InsightMissionWaiting]
    public let tick: Int
    public let command: InsightMissionCommand?
    public let pr: InsightMissionPr?
    public let span: String
    public let commands: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed no-AI card.
public struct InsightNoAiCard: Decodable, Sendable {
    public let agentId: String
    public let forUserId: String?
    public let intent: String
    public let provider: String?
    public let autoOpen: Bool?
    public let own: String?
    public let signedOut: Bool?
    public let planLine: String?
    public let model: String?
    public let why: String?
    public let missing: String?
    public let held: Bool?
}

/// A host-computed no-AI summary.
public struct InsightNoAi: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let card: InsightNoAiCard
    public let line: String
    public let state: String
    public let passes: Bool
    public let opens: Bool
    public let brain: String
    public let kind: String
    public let choices: Int
    public let firstChoice: String
    public let autoOpen: Bool?
    public let summary: [InsightSummaryRow]
}

/// A host-computed device portrait.
public struct InsightPortrait: Decodable, Sendable {
    public let kind: String
    public let state: String
}

/// A host-computed device stub in a connect stage.
public struct InsightDeviceStub: Decodable, Sendable {
    public let id: String?
    public let name: String?
}

/// A host-computed Android connect stage.
public struct InsightDeviceStage: Decodable, Sendable {
    public let kind: String
    public let phone: InsightDeviceStub?
}

/// A host-computed Android cable guide.
public struct InsightDeviceSteps: Decodable, Sendable {
    public let states: [String: String]
    public let now: String
    public let open: String
    public let byHand: [String]
}

/// A host-computed devices summary.
public struct InsightDevices: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let devices: Int
    public let phones: Int
    public let all: Int
    public let look: String
    public let portrait: InsightPortrait
    public let line: String
    public let rows: Int
    public let link: String
    public let stage: InsightDeviceStage
    public let steps: InsightDeviceSteps
    public let summary: [InsightSummaryRow]
}

/// A host-computed card summary inside the vault.
public struct InsightCardSummary: Decodable, Sendable {
    public let brand: String
    public let last4: String
    public let expMonth: Int
    public let expYear: Int
    public let name: String?
}

/// A host-computed parsed card expiry.
public struct InsightCardExpiry: Decodable, Sendable {
    public let expMonth: Int
    public let expYear: Int
}

/// A host-computed bot vault summary.
public struct InsightVault: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let authTypes: Int
    public let siteless: Bool
    public let variable: String
    public let problem: String?
    public let code: String?
    public let identifier: Bool
    public let otp: Bool
    public let card: InsightCardSummary
    public let title: String
    public let expiry: InsightCardExpiry?
    public let policy: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed tool replay summary.
public struct InsightToolReplay: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let calls: Int
    public let kept: Int
    public let budget: Int
    public let left: Int
    public let replay: Bool
    public let followUp: Bool
    public let credentialField: Bool
    public let secretTool: Bool
    public let outcome: String
    public let sample: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed secret cleanup summary.
public struct InsightSecretCleanup: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let reference: String
    public let kind: String
    public let prefix: String?
    public let known: Bool
    public let attemptMs: Int
    public let backupMs: Int
    public let storeMs: Int
    public let providerMs: Int
    public let retryDue: Int
    public let backupDue: Int
    public let expired: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed avatar color summary.
public struct InsightAvatar: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let color: String
    public let hex: String
    public let rgb: String
    public let eye: String
    public let ink: String
    public let bucket: String
    public let contrast: String
    public let invites: Int
    public let initials: String
    public let background: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed model provider summary.
public struct InsightProviders: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let providers: Int
    public let keys: Int
    public let models: Int
    public let usable: Int
    public let guess: String
    public let label: String
    public let site: String
    public let hasPlans: Bool
    public let billing: Bool
    public let privacy: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed coding plan summary.
public struct InsightPlans: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let plan: String
    public let providerPlan: String?
    public let models: Int
    public let choice: String
    public let freeHint: Bool
    public let keyPlan: Bool
    public let placeholder: String
    public let geminiPersonal: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed AI accounts summary.
public struct InsightAccounts: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let accounts: Int
    public let plans: Int
    public let state: String
    public let offersAgain: Bool
    public let title: String
    public let action: String
    public let actionIcon: String
    public let lendable: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed brain engine summary.
public struct InsightEngine: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let engine: String
    public let state: String
    public let off: Bool
    public let executor: String
    public let line: String
    public let modelBrain: Bool
    public let auto: Bool
    public let computers: [String]
    public let summary: [InsightSummaryRow]
}

/// A host-computed brain picker summary.
public struct InsightBrainPicker: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let description: String
    public let groups: [String]
    public let free: Int
    public let keywords: String
    public let auto: Bool
    public let connect: Bool
    public let label: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed approval rules summary.
public struct InsightApprovalRules: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let tool: String
    public let sqlRead: Bool
    public let target: String
    public let command: Bool
    public let maxActions: Int
    public let actions: Int
    public let rules: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed iteration bookkeeping summary.
public struct InsightIteration: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let used: Int
    public let max: Int
    public let warning: Bool
    public let warningText: String
    public let ghosts: Int
    public let tools: Int
    public let toolTail: Bool
    public let steerAfter: Int?
    public let restartLabel: String
    public let restartIcon: String
    public let refunded: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed recurrence rule summary.
public struct InsightRrule: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let freq: String
    public let interval: Int
    public let times: [String]
    public let weekdays: [String]
    public let cron: String?
    public let cronCompatible: Bool
    public let workdays: Bool
    public let error: String
    public let timezone: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed autofill classification summary.
public struct InsightAutofill: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let controls: Int
    public let otp: Int
    public let checkout: Int
    public let best: String
    public let tokens: Int
    public let paymentTokens: Int
    public let addressTokens: Int
    public let password: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed verification-on-stop summary.
public struct InsightVerify: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let paths: Int
    public let dirs: Int
    public let proseOnly: Bool
    public let enabled: Bool
    public let evidence: String
    public let nudge: Bool
    public let nudgeLabel: String
    public let maxPaths: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed context window pin summary.
public struct InsightContextPin: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let window: Int
    public let marker: String
    public let suffix: String
    public let pinned: Bool
    public let fallback: Bool
    public let pinnedSuffix: String
    public let advertised: Int?
    public let disagrees: Bool
    public let known: Bool
    public let ratio: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed markdown table summary.
public struct InsightMdTables: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let rows: Int
    public let cols: Int
    public let wide: Int
    public let narrow: Bool
    public let layout: String
    public let divider: String
    public let aligned: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed context budget summary.
public struct InsightContextSelect: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let estimate: Int
    public let available: Int
    public let fixed: Int
    public let window: Int
    public let output: Int
    public let fits: Bool
    public let tooSmall: Bool
    public let strategy: String
    public let cache: String
    public let cacheIcon: String
    public let kept: Int
    public let omitted: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed model-picker usage summary.
public struct InsightPicker: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let bar: String
    public let used: String
    public let left: String
    public let style: String
    public let resets: String
    public let featured: [String]
    public let gauges: Int
    public let levels: Int
    public let width: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed command palette summary.
public struct InsightPalette: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let command: String
    public let needle: String
    public let results: Int
    public let recentPages: Int
    public let commands: Int
    public let bots: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed keyboard shortcut summary.
public struct InsightShortcuts: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let modifier: String
    public let quote: String
    public let commandMenu: String?
    public let primary: Bool
    public let browserShift: Bool
    public let resolved: [InsightShortcutRow]
    public let summary: [InsightSummaryRow]
}

public struct InsightShortcutRow: Decodable, Sendable {
    public let command: String
    public let label: String
    public let icon: String
    public let tone: String
}

/// A host-computed ranked-search summary from the child-agent port.
public struct InsightSearchExtra: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let query: String
    public let terms: [String]
    public let total: Int
    public let returned: Int
    public let hasMore: Bool
    public let empty: Bool
    public let score: String
    public let totalLabel: String
    public let ops: Int
    public let sort: String
    public let matched: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed memory-context sanitisation summary.
public struct InsightMemoryCtx: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let fenced: Int
    public let notes: Int
    public let hidden: Int
    public let preview: String
    public let block: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed provider API error summary.
public struct InsightApiError: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let `class`: String
    public let classLabel: String
    public let status: String
    public let retryable: Bool
    public let streamParse: Bool
    public let network: Bool
    public let samples: Int
    public let preview: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed history commentary summary.
public struct InsightHistory: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let messages: Int
    public let commentary: Int
    public let finals: Int
    public let withheld: Int
    public let preview: String
    public let visible: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed idle review queue summary.
public struct InsightReview: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let mode: String
    public let modeIcon: String
    public let maxAge: Double
    public let settled: Bool
    public let live: Int
    public let queued: Int
    public let dispatchable: [String]
    public let pollMs: Int
    public let idle: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed automation blueprint summary.
public struct InsightBlueprint: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let template: String
    public let cron: String
    public let missing: [String]
    public let slots: Int
    public let schedule: String
    public let slash: String
    public let deeplink: String
    public let time: String?
    public let valid: Bool
    public let summary: [InsightSummaryRow]
}

/// A host-computed stream delivery summary.
public struct InsightStream: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let held: Int
    public let consumers: Int
    public let chunks: Int
    public let remaining: String
    public let writer: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed locale and plural summary.
public struct InsightI18n: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let code: String
    public let native: String
    public let english: String
    public let intl: String
    public let week: Int
    public let weekLabel: String
    public let script: String
    public let direction: String
    public let rtl: Bool
    public let plural: String
    public let pluralFrom: String
    public let categories: [String]
    public let locales: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed account quota summary.
public struct InsightQuota: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let icon: String
    public let usedPct: Int
    public let remaining: Int
    public let reset: String
    public let resetPhrase: String
    public let depleted: Bool
    public let low: Bool
    public let scope: String
    public let scopeIcon: String
    public let status: String
    public let windows: Int
    public let bpFull: Int
    public let summary: [InsightSummaryRow]
}

/// A host-computed appearance and colour token summary.
public struct InsightAppearance: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let preference: String
    public let appearance: String
    public let icon: String
    public let background: String
    public let text: String
    public let foreground: String
    public let accent: String
    public let radius: String
    public let bodySize: Int
    public let bodyLine: Int
    public let fontScale: Double
    public let maxScale: Double
    public let botColor: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed connection state summary.
public struct InsightConnState: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let selected: String
    public let state: String
    public let connected: Int
    public let channels: Int
    public let stale: Int
    public let backoff: Int
    public let icon: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed evaluation summary.
public struct InsightEval: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let score: Int
    public let verdict: String
    public let threshold: Int
    public let samples: Int
    public let grade: String
    public let icon: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed search summary.
public struct InsightSearch: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let query: String
    public let hits: Int
    public let filtered: Int
    public let score: Int
    public let empty: Bool
    public let icon: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed mailbox and database text summary.
public struct InsightMailText: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let address: String
    public let mailbox: String
    public let domain: String
    public let valid: Bool
    public let keys: Int
    public let addresses: Int
    public let rows: Int
    public let columns: Int
    public let cut: Bool
    public let maxBody: Int
    public let maxRows: Int
    public let maxValue: Int
    public let preview: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed notification and delivery summary.
public struct InsightNotify: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let state: String
    public let stateIcon: String
    public let marker: String
    public let diagnostic: Int
    public let freeform: Int
    public let delivered: Int
    public let failed: Int
    public let muted: Bool
    public let maxOutput: Int
    public let maxAttempts: Int
    public let floodDefault: Double
    public let floodCap: Double
    public let retryDelay: Double
    public let obligation: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed Markdown prose summary.
public struct InsightMarkdown: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let preview: String
    public let blocks: Int
    public let links: Int
    public let mentions: Int
    public let wide: Bool
    public let heading: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed locale clock and number summary.
public struct InsightLocalFmt: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let locale: String
    public let clock: String
    public let day: String
    public let weekday: String
    public let shortDate: String
    public let month: String
    public let relative: String
    public let timeAgo: String
    public let count: String
    public let tokens: String
    public let spend: String
    public let budget: String
    public let ordinal: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed text hygiene summary.
public struct InsightTextFmt: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let slug: String
    public let handle: String
    public let excerpt: String
    public let validEmails: Int
    public let invalidEmails: Int
    public let hidden: Int
    public let passwordLike: Int
    public let typoFix: String
    public let summary: [InsightSummaryRow]
}

/// Agentes-chat-style context budget summary.
public struct InsightAgentesChat: Decodable, Sendable {
    public let headline: String
    public let window: String
    public let windowIcon: String
    public let windowTone: String
    public let used: String
    public let percent: Int
    public let auto: String
    public let autoTone: String
    public let autoEfforts: [String]
    public let timeout: Int
    public let placeKept: Int
    public let groupWindow: Int
    public let summary: [InsightSummaryRow]
}

/// OpenBot-style run model summary.
public struct InsightOpenBot: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let engine: String
    public let model: String
    public let effort: String
    public let effortIcon: String
    public let effortTone: String
    public let route: String
    public let routeIcon: String
    public let plan: Bool
    public let thread: String
    public let responsesApi: Bool
    public let summary: [InsightSummaryRow]
}

/// OpenDots-style Learning and internal message summary.
public struct InsightOpenDots: Decodable, Sendable {
    public let headline: String
    public let container: String
    public let valid: Bool
    public let delivery: Bool
    public let deliveryError: String
    public let learningIcon: String
    public let learningTone: String
    public let internalCount: Int
    public let scheduledLabel: String
    public let voiceLabel: String
    public let summary: [InsightSummaryRow]

    private enum CodingKeys: String, CodingKey {
        case headline, container, valid, delivery, deliveryError, learningIcon, learningTone
        case internalCount = "internal"
        case scheduledLabel, voiceLabel, summary
    }
}

/// A host-computed context pruning summary.
public struct InsightContext: Decodable, Sendable {
    public let headline: String
    public let page: String
    public let screenshots: String
    public let pageKeep: Int
    public let screenshotKeep: Int
    public let staleMin: Int
    public let pageNote: String
    public let screenshotNote: String
    public let pruned: String
    public let tone: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed liveness and delivery summary.
public struct InsightLiveness: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let state: String
    public let icon: String
    public let active: Bool
    public let age: String
    public let generation: Int
    public let heartbeat: Int
    public let due: Bool
    public let outcome: String
    public let outcomeIcon: String
    public let outcomeTone: String
    public let summary: [InsightSummaryRow]
}

/// Voice dictation settings from host configuration.
public struct InsightDictation: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let engine: String
    public let engineIcon: String
    public let engineTone: String
    public let model: String
    public let language: String
    public let supported: Bool
    public let needsCommit: Bool
    public let commitMs: Int
    public let count: String
    public let summary: [InsightSummaryRow]
}

/// A host-computed public link access summary.
public struct InsightAccess: Decodable, Sendable {
    public let mode: String
    public let modeIcon: String
    public let modeTone: String
    public let canWrite: Bool
    public let form: Bool
    public let count: String
    public let collections: [InsightAccessCollection]
    public let invalid: [String]
    public let routing: String
    public let routingIcon: String
    public let routingTone: String
    public let liveName: String
    public let summary: [InsightSummaryRow]
}

public struct InsightAccessCollection: Decodable, Sendable {
    public let name: String
    public let valid: Bool
}

/// A host-computed transcript view of the last message.
public struct InsightBlocks: Decodable, Sendable {
    public let headline: String
    public let count: String
    public let said: Int
    public let work: Int
    public let workOnly: Bool
    public let quiet: Bool
    public let origin: String
    public let originIcon: String
    public let summary: [InsightSummaryRow]
    public let blocks: [InsightMessageBlock]
}

public struct InsightMessageBlock: Decodable, Sendable {
    public let kind: String
    public let text: String
    public let icon: String
    public let tone: String
    public let says: Bool
}

/// A host-computed directory summary for one bot.
public struct InsightDirectory: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let total: String
    public let ready: Int
    public let unread: Int
    public let busy: Int
    public let percent: Int
    public let bar: String
    public let directory: String
    public let email: String
    public let routable: Bool
    public let routeIcon: String
    public let routeTone: String
    public let reason: String
    public let summary: [InsightSummaryRow]
    public let integrations: [InsightDirectoryIntegration]
}

public struct InsightDirectoryIntegration: Decodable, Sendable {
    public let id: String
    public let name: String
    public let endpoint: Bool
    public let header: String
}

/// A host-computed prompt style summary for one bot.
public struct InsightPrompts: Decodable, Sendable {
    public let model: String
    public let context: String
    public let price: String
    public let valid: Bool
    public let checkIn: String
    public let zone: String
    public let clock: String
    public let watch: String
    public let length: String
    public let instruction: String
    public let summary: [InsightSummaryRow]
    public let lines: [String]
}

/// Helpers ported from the latest bdots source, shaped for display.
public struct InsightFresh: Decodable, Sendable {
    public let agent: String
    public let deployment: String
    public let language: String
    public let receipt: String
    public let profile: String
    public let summary: [InsightSummaryRow]
    public let titles: InsightFreshTitles
    public let resources: [InsightFreshResource]
}

public struct InsightFreshTitles: Decodable, Sendable {
    public let exec: String
    public let write: String
}

public struct InsightFreshResource: Decodable, Sendable {
    public let path: String
    public let kind: String
    public let script: Bool
    public let reference: Bool
    public let asset: Bool
}

/// A host-computed agent profile for one bot.
public struct InsightAgentProfile: Decodable, Sendable {
    public let headline: String
    public let label: String
    public let tone: String
    public let score: Int
    public let account: String
    public let accountIcon: String
    public let accountTone: String
    public let mode: String
    public let modeIcon: String
    public let modeTone: String
    public let fast: Bool
    public let fastIcon: String
    public let fastTone: String
    public let catalog: String
    public let summary: [InsightSummaryRow]
    public let lines: [InsightAgentLine]
}

public struct InsightAgentLine: Decodable, Sendable {
    public let id: String
    public let label: String
    public let detail: String
    public let icon: String
    public let tone: String
    public let set: Bool
    public let stateIcon: String
    public let stateTone: String
}

/// A host-computed summary of a bot's chat rhythm.
public struct InsightConversation: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let line: String
    public let total: String
    public let entries: Int
    public let dominant: String
    public let workHeavy: Bool
    public let userLed: Bool
    public let repliesPerMessage: Int
    public let stepsPerMessage: Int
    public let summary: [InsightSummaryRow]
    public let kinds: [InsightConversationKind]
}

public struct InsightConversationKind: Decodable, Sendable {
    public let kind: String
    public let label: String
    public let count: Int
    public let icon: String
    public let tone: String
    public let percent: Int
    public let bar: String
}

/// A host-computed summary of recent tool failures.
public struct InsightFailures: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let total: String
    public let refusals: Int
    public let rate: Int
    public let network: Int
    public let summary: [InsightSummaryRow]
    public let categories: [InsightFailureCategory]
    public let items: [InsightFailureItem]
}

public struct InsightFailureCategory: Decodable, Sendable {
    public let kind: String
    public let count: Int
    public let icon: String
    public let tone: String
    public let percent: Int
    public let bar: String
}

public struct InsightFailureItem: Decodable, Sendable {
    public let name: String
    public let kind: String
    public let reason: String
    public let age: String
    public let icon: String
    public let tone: String
}

/// A host-computed summary of approval cards waiting on the user.
public struct InsightApprovals: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let total: String
    public let waiting: Int
    public let urgent: Int
    public let oldest: String
    public let bar: String
    public let summary: [InsightSummaryRow]
    public let items: [InsightApprovalItem]
}

public struct InsightApprovalItem: Decodable, Sendable {
    public let id: String
    public let title: String
    public let detail: String
    public let age: String
    public let icon: String
    public let tone: String
    public let urgent: Bool
}

/// A host-computed summary of the time zones a bot's routines use.
public struct InsightTimezone: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let local: String
    public let primary: String
    public let zones: Int
    public let schedules: String
    public let multi: Bool
    public let remote: Bool
    public let summary: [InsightSummaryRow]
    public let all: [InsightZoneLine]
    public let remoteList: [InsightRemoteZone]
}

public struct InsightZoneLine: Decodable, Sendable {
    public let name: String
    public let label: String
    public let icon: String
    public let tone: String
    public let count: Int
    public let local: Bool
    public let percent: Int
    public let bar: String
}

public struct InsightRemoteZone: Decodable, Sendable {
    public let label: String
    public let count: Int
}

/// A host-computed executive digest for one bot.
public struct InsightDigest: Decodable, Sendable {
    public let headline: String
    public let oneLine: String
    public let label: String
    public let tone: String
    public let score: Int
    public let areas: String
    public let onTrack: Int
    public let attention: Int
    public let summary: [InsightSummaryRow]
    public let highlights: [InsightDigestStat]
    public let stats: [InsightDigestStat]
}

public struct InsightDigestStat: Decodable, Sendable {
    public let id: String
    public let label: String
    public let value: String
    public let icon: String
    public let tone: String
}

/// A host-computed, prioritised suggestion list for one bot.
public struct InsightAdvice: Decodable, Sendable {
    public let headline: String
    public let label: String
    public let tone: String
    public let score: Int
    public let total: String
    public let urgent: Int
    public let summary: [InsightSummaryRow]
    public let items: [InsightAdviceItem]
}

public struct InsightAdviceItem: Decodable, Sendable {
    public let id: String
    public let title: String
    public let detail: String
    public let icon: String
    public let tone: String
    public let priority: Int
    public let priorityLabel: String
    public let priorityIcon: String
    public let priorityTone: String
}

/// A host-computed session and sync state for one bot.
public struct InsightSession: Decodable, Sendable {
    public let headline: String
    public let label: String
    public let tone: String
    public let score: Int
    public let session: String
    public let sessionIcon: String
    public let sessionTone: String
    public let revision: String
    public let unread: String
    public let bar: String
    public let deleted: Bool
    public let summary: [InsightSummaryRow]
    public let lines: [InsightSessionLine]
}

public struct InsightSessionLine: Decodable, Sendable {
    public let id: String
    public let label: String
    public let detail: String
    public let icon: String
    public let tone: String
    public let ok: Bool
    public let stateIcon: String
    public let stateTone: String
}

/// A host-computed summary of one bot's work environment.
public struct InsightWorkspace: Decodable, Sendable {
    public let headline: String
    public let label: String
    public let tone: String
    public let score: Int
    public let folder: String
    public let folderIcon: String
    public let folderTone: String
    public let set: Int
    public let summary: [InsightSummaryRow]
    public let lines: [InsightWorkspaceLine]
}

public struct InsightWorkspaceLine: Decodable, Sendable {
    public let id: String
    public let label: String
    public let detail: String
    public let icon: String
    public let tone: String
    public let set: Bool
    public let stateIcon: String
    public let stateTone: String
}

/// A host-computed memory posture for one bot.
public struct InsightMemory: Decodable, Sendable {
    public let headline: String
    public let label: String
    public let tone: String
    public let score: Int
    public let shared: String
    public let sharedIcon: String
    public let sharedTone: String
    public let sharedDetail: String
    public let harness: Bool
    public let harnessIcon: String
    public let harnessTone: String
    public let skills: Int
    public let on: Int
    public let hasAny: Bool
    public let summary: [InsightSummaryRow]
    public let lines: [InsightMemoryLine]
}

public struct InsightMemoryLine: Decodable, Sendable {
    public let id: String
    public let title: String
    public let detail: String
    public let icon: String
    public let tone: String
    public let on: Bool
    public let stateIcon: String
    public let stateTone: String
}

/// A host-computed summary of one bot's model tuning.
public struct InsightTuning: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let count: String
    public let total: Int
    public let on: Int
    public let off: Int
    public let fast: Bool
    public let effort: String
    public let effortIcon: String
    public let reasoning: Bool
    public let summary: [InsightSummaryRow]
    public let options: [InsightTuningOption]
    public let enabled: [InsightTuningEnabled]
}

public struct InsightTuningOption: Decodable, Sendable {
    public let key: String
    public let title: String
    public let value: String
    public let icon: String
    public let tone: String
}

public struct InsightTuningEnabled: Decodable, Sendable {
    public let title: String
    public let value: String
    public let icon: String
}

/// A host-computed summary of one bot's connected accounts.
public struct InsightConnectors: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let total: Int
    public let distinct: Int
    public let duplicates: [String]
    public let chat: Bool
    public let mail: Bool
    public let code: Bool
    public let money: Bool
    public let summary: [InsightSummaryRow]
    public let categories: [InsightConnectorCategory]
    public let connectors: [InsightConnectorLine]
}

public struct InsightConnectorCategory: Decodable, Sendable {
    public let kind: String
    public let count: Int
    public let icon: String
    public let tone: String
    public let percent: Int
    public let bar: String
}

public struct InsightConnectorLine: Decodable, Sendable {
    public let name: String
    public let category: String
    public let icon: String
    public let tone: String
    public let detail: String
}

/// A host-computed roster identity for one bot.
public struct InsightIdentity: Decodable, Sendable {
    public let name: String
    public let headline: String
    public let tone: String
    public let band: String
    public let bandIcon: String
    public let bandTone: String
    public let section: String
    public let mode: String
    public let rank: Int
    public let color: String
    public let colorIcon: String
    public let shape: String
    public let look: String
    public let visible: Bool
    public let score: Int
    public let count: String
    public let summary: [InsightSummaryRow]
    public let traits: [InsightIdentityTrait]
}

public struct InsightIdentityTrait: Decodable, Sendable {
    public let id: String
    public let label: String
    public let detail: String
    public let icon: String
    public let tone: String
    public let on: Bool
    public let stateIcon: String
    public let stateTone: String
}

/// A host-computed resilience summary for one bot.
public struct InsightResilience: Decodable, Sendable {
    public let headline: String
    public let label: String
    public let tone: String
    public let score: Int
    public let bar: String
    public let chain: String
    public let total: Int
    public let hasChain: Bool
    public let hasOverride: Bool
    public let customCommands: Int
    public let selfFallbacks: Bool
    public let switches: [InsightSwitch]
    public let summary: [InsightSummaryRow]
    public let fallbacks: [InsightFallback]
}

public struct InsightSwitch: Decodable, Sendable {
    public let label: String
    public let on: Bool
}

public struct InsightFallback: Decodable, Sendable {
    public let backend: String
    public let model: String
    public let command: String
    public let label: String
    public let icon: String
    public let tone: String
}

/// A host-computed trust posture for one bot.
public struct InsightTrust: Decodable, Sendable {
    public let mode: String
    public let modeLabel: String
    public let modeIcon: String
    public let modeTone: String
    public let modeDetail: String
    public let score: Int
    public let tone: String
    public let label: String
    public let headline: String
    public let total: Int
    public let countLabel: String
    public let broad: Int
    public let command: Int
    public let hasDeny: Bool
    public let hasBroadAllow: Bool
    public let asksForEverything: Bool
    public let decisions: [InsightDecisionCount]
    public let summary: [InsightSummaryRow]
    public let rules: [InsightTrustRule]
}

public struct InsightDecisionCount: Decodable, Sendable {
    public let decision: String
    public let count: Int
}

public struct InsightTrustRule: Decodable, Sendable {
    public let pattern: String
    public let kind: String
    public let decision: String
    public let icon: String
    public let tone: String
    public let broad: Bool
}

/// A host-computed summary of one bot's skill library.
public struct InsightLibrary: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let count: String
    public let total: Int
    public let distinct: Int
    public let duplicates: [String]
    public let hasScript: Bool
    public let hasReference: Bool
    public let hasAsset: Bool
    public let summary: [InsightSummaryRow]
    public let kinds: [InsightLibraryKind]
    public let skills: [InsightLibrarySkill]
}

public struct InsightLibraryKind: Decodable, Sendable {
    public let kind: String
    public let count: Int
    public let icon: String
    public let tone: String
    public let percent: Int
    public let bar: String
}

public struct InsightLibrarySkill: Decodable, Sendable {
    public let name: String
    public let kind: String
    public let icon: String
    public let tone: String
    public let detail: String
}

/// A host-computed summary of one bot's routines.
public struct InsightRoutineSummary: Decodable, Sendable {
    public let count: String
    public let active: Int
    public let paused: Int
    public let scheduled: Int
    public let activePercent: Int
    public let bar: String
    public let next: String
    public let mix: String
    public let clock: Bool
    public let event: Bool
    public let allScheduled: Bool
    public let headline: String
    public let tone: String
    public let summary: [InsightSummaryRow]
    public let soonest: [InsightSoonestRoutine]
    public let pausedList: [InsightPausedRoutine]
}

public struct InsightSummaryRow: Decodable, Sendable {
    public let key: String
    public let value: String
}

public struct InsightSoonestRoutine: Decodable, Sendable {
    public let id: String
    public let name: String
    public let enabled: Bool
    public let trigger: String
    public let triggerIcon: String
    public let nextIn: String
    public let stateIcon: String
    public let stateTone: String
}

public struct InsightPausedRoutine: Decodable, Sendable {
    public let id: String
    public let name: String
}

/// A host-computed weekly summary for one bot.
public struct InsightWeek: Decodable, Sendable {
    public let headline: String
    public let tone: String
    public let verdict: String
    public let total: Int
    public let totalLabel: String
    public let average: Int
    public let peak: InsightPeak?
    public let quietDays: Int
    public let activeStreak: Int
    public let quietStreak: Int
    public let aboveAverage: Int
    public let change: Int
    public let perfectAttendance: Bool
    public let grew: Bool
    public let trend: InsightTrend
    public let top: [InsightDayBar]
    public let quiet: [InsightDayBar]
    public let days: [InsightDayCount]
}

public struct InsightPeak: Decodable, Sendable {
    public let label: String
    public let count: Int
}

public struct InsightTrend: Decodable, Sendable {
    public let kind: String
    public let label: String
    public let icon: String
    public let tone: String
}

public struct InsightDayBar: Decodable, Sendable {
    public let label: String
    public let count: Int
    public let bar: String
}

public struct InsightDayCount: Decodable, Sendable {
    public let key: String
    public let label: String
    public let count: Int
}

/// A host-computed capability profile for one bot.
public struct InsightProfile: Decodable, Sendable {
    public let headline: String
    public let enabled: Int
    public let total: Int
    public let missing: Int
    public let coverage: Int
    public let bar: String
    public let nextUp: [InsightNextUp]
    public let caps: [InsightCapability]
}

public struct InsightNextUp: Decodable, Sendable {
    public let title: String
    public let icon: String
}

public struct InsightCapability: Decodable, Identifiable, Sendable {
    public let id: String
    public let title: String
    public let detail: String
    public let icon: String
    public let tone: String
    public let enabled: Bool
    public let stateIcon: String
    public let stateTone: String
}

/// A host-computed configuration health report for one bot.
public struct InsightHealth: Decodable, Sendable {
    public let score: Int
    public let label: String
    public let tone: String
    public let headline: String
    public let blocking: Bool
    public let errors: Int
    public let warnings: Int
    public let counts: [InsightSeverityCount]
    public let checks: [InsightCheck]
}

public struct InsightSeverityCount: Decodable, Sendable {
    public let severity: String
    public let count: Int
}

public struct InsightCheck: Decodable, Identifiable, Sendable {
    public let id: String
    public let title: String
    public let detail: String
    public let severity: String
    public let tone: String
    public let icon: String
}

/// A host-computed activity timeline: steps folded into runs, a daily strip and a summary.
public struct InsightActivity: Decodable, Sendable {
    public let headline: String
    public let steps: Int
    public let errors: Int
    public let dominant: String
    public let span: String
    public let total: Int
    public let counts: [InsightCount]
    public let groups: [InsightGroup]
    public let items: [InsightStep]
    public let days: [InsightDay]
}

public struct InsightCount: Decodable, Sendable {
    public let kind: String
    public let count: Int
    public let percent: Int
}

public struct InsightGroup: Decodable, Identifiable, Sendable {
    public let kind: String
    public let label: String
    public let icon: String
    public let tone: String
    public let count: Int
    public var id: String { kind }
}

public struct InsightStep: Decodable, Sendable {
    public let text: String
    public let detail: String
    public let status: String
    public let icon: String
    public let tone: String
}

public struct InsightDay: Decodable, Identifiable, Sendable {
    public let day: String
    public let label: String
    public let count: Int
    public let width: Int
    public var id: String { day }
}

public struct InsightRoutine: Decodable, Identifiable, Sendable {
    public let id: String
    public let name: String
    public let enabled: Bool
    public let schedules: [String]
    public let nextIn: String?
    public let nextInMs: Int64?
}

public struct InsightUsage: Decodable, Sendable {
    public let used: Int64
    public let usedText: String
    public let limit: Int64?
    public let resetsAt: Int64?
}

public struct InsightSkills: Decodable, Sendable {
    public let total: Int
    public let resources: [String: Int]
}
