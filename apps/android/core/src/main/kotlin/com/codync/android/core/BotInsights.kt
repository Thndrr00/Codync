package com.codync.android.core

import kotlinx.serialization.Serializable

/** A read-only summary of one bot, computed by the host. */
@Serializable
data class BotInsights(
    val botId: String = "",
    val description: String = "",
    val model: String = "",
    val provider: String? = null,
    val recentWork: List<String> = emptyList(),
    val activity: InsightActivity = InsightActivity(),
    val health: InsightHealth = InsightHealth(),
    val profile: InsightProfile = InsightProfile(),
    val week: InsightWeek = InsightWeek(),
    val routineSummary: InsightRoutineSummary = InsightRoutineSummary(),
    val library: InsightLibrary = InsightLibrary(),
    val trust: InsightTrust = InsightTrust(),
    val resilience: InsightResilience = InsightResilience(),
    val identity: InsightIdentity = InsightIdentity(),
    val connectors: InsightConnectors = InsightConnectors(),
    val tuning: InsightTuning = InsightTuning(),
    val memory: InsightMemory = InsightMemory(),
    val workspace: InsightWorkspace = InsightWorkspace(),
    val session: InsightSession = InsightSession(),
    val advice: InsightAdvice = InsightAdvice(),
    val digest: InsightDigest = InsightDigest(),
    val timezone: InsightTimezone = InsightTimezone(),
    val approvals: InsightApprovals = InsightApprovals(),
    val failures: InsightFailures = InsightFailures(),
    val conversation: InsightConversation = InsightConversation(),
    val agent: InsightAgentProfile = InsightAgentProfile(),
    val fresh: InsightFresh = InsightFresh(),
    val prompts: InsightPrompts = InsightPrompts(),
    val directory: InsightDirectory = InsightDirectory(),
    val blocks: InsightBlocks = InsightBlocks(),
    val access: InsightAccess = InsightAccess(),
    val dictation: InsightDictation = InsightDictation(),
    val liveness: InsightLiveness = InsightLiveness(),
    val context: InsightContext = InsightContext(),
    val opendots: InsightOpenDots = InsightOpenDots(),
    val openbot: InsightOpenBot = InsightOpenBot(),
    val agenteschat: InsightAgentesChat = InsightAgentesChat(),
    val textfmt: InsightTextFmt = InsightTextFmt(),
    val localfmt: InsightLocalFmt = InsightLocalFmt(),
    val markdown: InsightMarkdown = InsightMarkdown(),
    val notify: InsightNotify = InsightNotify(),
    val mailtext: InsightMailText = InsightMailText(),
    val connstate: InsightConnState = InsightConnState(),
    val eval: InsightEval = InsightEval(),
    val search: InsightSearch = InsightSearch(),
    val appearance: InsightAppearance = InsightAppearance(),
    val quota: InsightQuota = InsightQuota(),
    val i18n: InsightI18n = InsightI18n(),
    val stream: InsightStream = InsightStream(),
    val blueprint: InsightBlueprint = InsightBlueprint(),
    val review: InsightReview = InsightReview(),
    val history: InsightHistory = InsightHistory(),
    val apierror: InsightApiError = InsightApiError(),
    val memoryctx: InsightMemoryCtx = InsightMemoryCtx(),
    val searchextra: InsightSearchExtra = InsightSearchExtra(),
    val evalextra: InsightEvalExtra = InsightEvalExtra(),
    val connextra: InsightConnExtra = InsightConnExtra(),
    val shortcuts: InsightShortcuts = InsightShortcuts(),
    val palette: InsightPalette = InsightPalette(),
    val picker: InsightPicker = InsightPicker(),
    val contextselect: InsightContextSelect = InsightContextSelect(),
    val mdtables: InsightMdTables = InsightMdTables(),
    val contextpin: InsightContextPin = InsightContextPin(),
    val verify: InsightVerify = InsightVerify(),
    val autofill: InsightAutofill = InsightAutofill(),
    val rrule: InsightRrule = InsightRrule(),
    val iteration: InsightIteration = InsightIteration(),
    val approvalrules: InsightApprovalRules = InsightApprovalRules(),
    val brainpicker: InsightBrainPicker = InsightBrainPicker(),
    val engine: InsightEngine = InsightEngine(),
    val accounts: InsightAccounts = InsightAccounts(),
    val plans: InsightPlans = InsightPlans(),
    val providers: InsightProviders = InsightProviders(),
    val avatar: InsightAvatar = InsightAvatar(),
    val secretcleanup: InsightSecretCleanup = InsightSecretCleanup(),
    val toolreplay: InsightToolReplay = InsightToolReplay(),
    val vault: InsightVault = InsightVault(),
    val devices: InsightDevices = InsightDevices(),
    val noai: InsightNoAi = InsightNoAi(),
    val missions: InsightMissions = InsightMissions(),
    val cmdpolicy: InsightCmdPolicy = InsightCmdPolicy(),
    val router: InsightRouter = InsightRouter(),
    val modelprefs: InsightModelPrefs = InsightModelPrefs(),
    val botstore: InsightBotStore = InsightBotStore(),
    val promptactions: InsightPromptActions = InsightPromptActions(),
    val csiterm: InsightCsiTerm = InsightCsiTerm(),
    val plugins: InsightPlugins = InsightPlugins(),
    val service: InsightService = InsightService(),
    val draftstash: InsightDraftStash = InsightDraftStash(),
    val layout: InsightLayout = InsightLayout(),
    val channelaccess: InsightChannelAccess = InsightChannelAccess(),
    val work: InsightWork = InsightWork(),
    val contextblocks: InsightContextBlocks = InsightContextBlocks(),
    val toollabels: InsightToolLabels = InsightToolLabels(),
    val mail: InsightMail = InsightMail(),
    val media: InsightMedia = InsightMedia(),
    val replypolicy: InsightReplyPolicy = InsightReplyPolicy(),
    val notices: InsightNotices = InsightNotices(),
    val github: InsightGithub = InsightGithub(),
    val aurora: InsightAurora = InsightAurora(),
    val whatsapp: InsightWhatsapp = InsightWhatsapp(),
    val coucoumail: InsightCoucouMail = InsightCoucouMail(),
    val pills: InsightPills = InsightPills(),
    val coucoushortcuts: InsightCoucouShortcuts = InsightCoucouShortcuts(),
    val islandlayout: InsightIslandLayout = InsightIslandLayout(),
    val recap: InsightRecap = InsightRecap(),
    val whatsnew: InsightWhatsNew = InsightWhatsNew(),
    val mochidesktop: InsightMochiDesktop = InsightMochiDesktop(),
    val spotify: InsightSpotify = InsightSpotify(),
    val anim: InsightAnim = InsightAnim(),
    val closed: InsightClosed = InsightClosed(),
    val plan: InsightPlan = InsightPlan(),
    val diff: InsightDiff = InsightDiff(),
    val launch: InsightLaunch = InsightLaunch(),
    val state: InsightState = InsightState(),
    val phonechat: InsightPhoneChat = InsightPhoneChat(),
    val updatestate: InsightUpdateState = InsightUpdateState(),
    val settingssearch: InsightSettingsSearch = InsightSettingsSearch(),
    val fsm: InsightFsm = InsightFsm(),
    val hooks: InsightHooks = InsightHooks(),
    val islandagents: InsightIslandAgents = InsightIslandAgents(),
    val wardrobe: InsightWardrobe = InsightWardrobe(),
    val greeting: InsightGreeting = InsightGreeting(),
    val pillcolors: InsightPillColors = InsightPillColors(),
    val calendar: InsightCalendar = InsightCalendar(),
    val keycombos: InsightKeyCombos = InsightKeyCombos(),
    val uploadseq: InsightUploadSeq = InsightUploadSeq(),
    val subscriptions: InsightSubscriptions = InsightSubscriptions(),
    val sounds: InsightSounds = InsightSounds(),
    val frames: InsightFrames = InsightFrames(),
    val sharecard: InsightShareCard = InsightShareCard(),
    val recapphone: InsightRecapPhone = InsightRecapPhone(),
    val ticker: InsightTicker = InsightTicker(),
    val minibots: InsightMiniBots = InsightMiniBots(),
    val planpills: InsightPlanPills = InsightPlanPills(),
    val uploadcanvas: InsightUploadCanvas = InsightUploadCanvas(),
    val fonts: InsightFonts = InsightFonts(),
    val hubthemes: InsightHubThemes = InsightHubThemes(),
    val desktopframes: InsightDesktopFrames = InsightDesktopFrames(),
    val viewrules: InsightViewRules = InsightViewRules(),
    val flow: InsightFlow = InsightFlow(),
    val integrationcards: InsightIntegrationCards = InsightIntegrationCards(),
    val forgecard: InsightForgeCard = InsightForgeCard(),
    val whatsnewview: InsightWhatsNewView = InsightWhatsNewView(),
    val calendardetail: InsightCalendarDetail = InsightCalendarDetail(),
    val liveframes: InsightLiveFrames = InsightLiveFrames(),
    val appaccounts: InsightAppAccounts = InsightAppAccounts(),
    val mcpbridge: InsightMcpBridge = InsightMcpBridge(),
    val pcmaudio: InsightPcmAudio = InsightPcmAudio(),
    val authreturn: InsightAuthReturn = InsightAuthReturn(),
    val diffcard: InsightDiffCard = InsightDiffCard(),
    val cloudcache: InsightCloudCache = InsightCloudCache(),
    val ogg: InsightOgg = InsightOgg(),
    val mailplan: InsightMailPlan = InsightMailPlan(),
    val credit: InsightCredit = InsightCredit(),
    val analytics: InsightAnalytics = InsightAnalytics(),
    val cloudfiles: InsightCloudFiles = InsightCloudFiles(),
    val cloudpages: InsightCloudPages = InsightCloudPages(),
    val appsdir: InsightAppsDir = InsightAppsDir(),
    val devicelogin: InsightDeviceLogin = InsightDeviceLogin(),
    val mochigeometry: InsightMochiGeometry = InsightMochiGeometry(),
    val cloudexport: InsightCloudExport = InsightCloudExport(),
    val appupdate: InsightAppUpdate = InsightAppUpdate(),
    val updateresume: InsightUpdateResume = InsightUpdateResume(),
    val characters: InsightCharacters = InsightCharacters(),
    val agentinput: InsightAgentInput = InsightAgentInput(),
    val agentsetup: InsightAgentSetup = InsightAgentSetup(),
    val botscreens: InsightBotScreens = InsightBotScreens(),
    val backups: InsightBackups = InsightBackups(),
    val backupfile: InsightBackupFile = InsightBackupFile(),
    val botbundle: InsightBotBundle = InsightBotBundle(),
    val telegramshared: InsightTelegram = InsightTelegram(),
    val agentcursor: InsightAgentCursor = InsightAgentCursor(),
    val acpregistry: InsightAcpRegistry = InsightAcpRegistry(),
    val skilllibrary: InsightSkillLibrary = InsightSkillLibrary(),
    val filestore: InsightFileStore = InsightFileStore(),
    val planlimits: InsightPlanLimits = InsightPlanLimits(),
    val loginscopes: InsightLoginScopes = InsightLoginScopes(),
    val osnotices: InsightOsNotices = InsightOsNotices(),
    val phonepush: InsightPhonePush = InsightPhonePush(),
    val usagelogs: InsightUsageLogs = InsightUsageLogs(),
    val usagedb: InsightUsageDb = InsightUsageDb(),
    val usagesources: InsightUsageSources = InsightUsageSources(),
    val chatgoals: InsightChatGoals = InsightChatGoals(),
    val handoffs: InsightHandoffs = InsightHandoffs(),
    val todaydigest: InsightTodayDigest = InsightTodayDigest(),
    val docmake: InsightDocMake = InsightDocMake(),
    val worknotes: InsightWorkNotes = InsightWorkNotes(),
    val docsheets: InsightDocSheets = InsightDocSheets(),
    val sidethreads: InsightSideThreads = InsightSideThreads(),
    val slidelayout: InsightSlideLayout = InsightSlideLayout(),
    val docblocks: InsightDocBlocks = InsightDocBlocks(),
    val voicetext: InsightVoiceText = InsightVoiceText(),
    val msgsearch: InsightMessageSearch = InsightMessageSearch(),
    val agentprofiles: InsightAgentProfiles = InsightAgentProfiles(),
    val teachsteps: InsightTeach = InsightTeach(),
    val freeday: InsightFreeDay = InsightFreeDay(),
    val tailnet: InsightTailnet = InsightTailnet(),
    val powerlid: InsightPowerLid = InsightPowerLid(),
    val inputsteps: InsightInputSteps = InsightInputSteps(),
    val mcpremote: InsightMcpRemote = InsightMcpRemote(),
    val composio: InsightComposio = InsightComposio(),
    val computerrules: InsightComputerRules = InsightComputerRules(),
    val storage: InsightStorage = InsightStorage(),
    val groups: InsightGroups = InsightGroups(),
    val focusedwindow: InsightFocusedWindow = InsightFocusedWindow(),
    val agentupdates: InsightAgentUpdates = InsightAgentUpdates(),
    val directapps: InsightDirectApps = InsightDirectApps(),
    val pairgrants: InsightPairGrants = InsightPairGrants(),
    val outsideapi: InsightOutsideApi = InsightOutsideApi(),
    val linkedcomputer: InsightLinkedComputer = InsightLinkedComputer(),
    val screencontrol: InsightScreenControl = InsightScreenControl(),
    val windowrows: InsightWindowRows = InsightWindowRows(),
    val memoryembed: InsightMemoryEmbed = InsightMemoryEmbed(),
    val modelcatalog: InsightModelCatalog = InsightModelCatalog(),
    val globaldefaults: InsightGlobalDefaults = InsightGlobalDefaults(),
    val dictationflow: InsightDictationFlow = InsightDictationFlow(),
    val voicefollow: InsightVoiceFollowup = InsightVoiceFollowup(),
    val releasepick: InsightReleasePick = InsightReleasePick(),
    val focusclock: InsightFocusClock = InsightFocusClock(),
    val dictationkeys: InsightDictationKeys = InsightDictationKeys(),
    val pillsessions: InsightPillSessions = InsightPillSessions(),
    val dictationstats: InsightDictationStats = InsightDictationStats(),
    val dictationlanes: InsightDictationLanes = InsightDictationLanes(),
    val echofilter: InsightEchoFilter = InsightEchoFilter(),
    val mailtriage: InsightMailTriage = InsightMailTriage(),
    val islandplacement: InsightIslandPlacement = InsightIslandPlacement(),
    val focusdisplay: InsightFocusDisplay = InsightFocusDisplay(),
    val voicepick: InsightVoicePick = InsightVoicePick(),
    val linkadmission: InsightLinkAdmission = InsightLinkAdmission(),
    val linkprotocol: InsightLinkProtocol = InsightLinkProtocol(),
    val sessionboard: InsightSessionBoard = InsightSessionBoard(),
    val turnend: InsightTurnEnd = InsightTurnEnd(),
    val wakephrase: InsightWakePhrase = InsightWakePhrase(),
    val energyvad: InsightEnergyVad = InsightEnergyVad(),
    val transcriptlog: InsightTranscriptLog = InsightTranscriptLog(),
    val entityresolve: InsightEntityResolve = InsightEntityResolve(),
    val voiceintents: InsightVoiceIntents = InsightVoiceIntents(),
    val captionbox: InsightCaptionBox = InsightCaptionBox(),
    val questionqueue: InsightQuestionQueue = InsightQuestionQueue(),
    val approvalqueue: InsightApprovalQueue = InsightApprovalQueue(),
    val shortcutspecs: InsightShortcutSpecs = InsightShortcutSpecs(),
    val workstreak: InsightWorkStreak = InsightWorkStreak(),
    val claudehost: InsightClaudeHost = InsightClaudeHost(),
    val launchscript: InsightLaunchScript = InsightLaunchScript(),
    val settingsfile: InsightSettingsFile = InsightSettingsFile(),
    val contributions: InsightContributions = InsightContributions(),
    val pulseevents: InsightPulseEvents = InsightPulseEvents(),
    val phoneinstructions: InsightPhoneInstructions = InsightPhoneInstructions(),
    val notebuilder: InsightNoteBuilder = InsightNoteBuilder(),
    val stripebalance: InsightStripeBalance = InsightStripeBalance(),
    val nowplayingbar: InsightNowPlayingBar = InsightNowPlayingBar(),
    val clipboardpaste: InsightClipboardPaste = InsightClipboardPaste(),
    val inboxsweep: InsightInboxSweep = InsightInboxSweep(),
    val cryptoquotes: InsightCryptoQuotes = InsightCryptoQuotes(),
    val portfolio: InsightPortfolio = InsightPortfolio(),
    val spotlightindex: InsightSpotlightIndex = InsightSpotlightIndex(),
    val turnarchive: InsightTurnArchive = InsightTurnArchive(),
    val agentbackdrop: InsightAgentBackdrop = InsightAgentBackdrop(),
    val servicedetail: InsightServiceDetail = InsightServiceDetail(),
    val servicesnapshot: InsightServiceSnapshot = InsightServiceSnapshot(),
    val phonenotify: InsightPhoneNotify = InsightPhoneNotify(),
    val liveactivity: InsightLiveActivity = InsightLiveActivity(),
    val notesummary: InsightNoteSummary = InsightNoteSummary(),
    val notecorrect: InsightNoteCorrect = InsightNoteCorrect(),
    val flowhistory: InsightFlowHistory = InsightFlowHistory(),
    val cleanup: InsightCleanup = InsightCleanup(),
    val insightbars: InsightChartBars = InsightChartBars(),
    val flowsettings: InsightFlowSettings = InsightFlowSettings(),
    val dictionary: InsightDictionary = InsightDictionary(),
    val mochitroupe: InsightMochiTroupe = InsightMochiTroupe(),
    val pillframe: InsightPillFrame = InsightPillFrame(),
    val modeldownload: InsightModelDownload = InsightModelDownload(),
    val flowlanguages: InsightFlowLanguages = InsightFlowLanguages(),
    val voicemail: InsightVoiceMail = InsightVoiceMail(),
    val voicetopics: InsightVoiceTopics = InsightVoiceTopics(),
    val voiceanswer: InsightVoiceAnswer = InsightVoiceAnswer(),
    val voicesettings: InsightVoiceSettings = InsightVoiceSettings(),
    val turnsnapshot: InsightTurnSnapshot = InsightTurnSnapshot(),
    val voiceparse: InsightVoiceParse = InsightVoiceParse(),
    val voiceweb: InsightVoiceWeb = InsightVoiceWeb(),
    val whatsappgateway: InsightWhatsappGateway = InsightWhatsappGateway(),
    val whatsapprest: InsightWhatsappRest = InsightWhatsappRest(),
    val hubpages: InsightHubPages = InsightHubPages(),
    val phoneactions: InsightPhoneActions = InsightPhoneActions(),
    val chatpull: InsightChatPull = InsightChatPull(),
    val applinks: InsightAppLinks = InsightAppLinks(),
    val typescale: InsightTypeScale = InsightTypeScale(),
    val picturezoom: InsightPictureZoom = InsightPictureZoom(),
    val humancheck: InsightHumanCheck = InsightHumanCheck(),
    val messagereceipts: InsightMessageReceipts = InsightMessageReceipts(),
    val chatlook: InsightChatLook = InsightChatLook(),
    val wallpaper: InsightWallpaper = InsightWallpaper(),
    val canvascamera: InsightCanvasCamera = InsightCanvasCamera(),
    val sheetcamera: InsightSheetCamera = InsightSheetCamera(),
    val serverplaces: InsightServerPlaces = InsightServerPlaces(),
    val conversations: InsightConversations = InsightConversations(),
    val skyfield: InsightSkyField = InsightSkyField(),
    val canvasboard: InsightCanvasBoard = InsightCanvasBoard(),
    val livetalk: InsightLiveTalk = InsightLiveTalk(),
    val fileview: InsightFileView = InsightFileView(),
    val slidedeck: InsightSlideDeck = InsightSlideDeck(),
    val calendarpager: InsightCalendarPager = InsightCalendarPager(),
    val connectorgallery: InsightConnectorGallery = InsightConnectorGallery(),
    val vaultshelf: InsightVaultShelf = InsightVaultShelf(),
    val routineboard: InsightRoutineBoard = InsightRoutineBoard(),
    val settingsboard: InsightSettingsBoard = InsightSettingsBoard(),
    val chatrows: InsightChatRows = InsightChatRows(),
    val yousky: InsightYouSky = InsightYouSky(),
    val dashboardboard: InsightDashboardBoard = InsightDashboardBoard(),
    val videocontrols: InsightVideoControls = InsightVideoControls(),
    val issueboard: InsightIssueBoard = InsightIssueBoard(),
    val voicegesture: InsightVoiceGesture = InsightVoiceGesture(),
    val codesessions: InsightCodeSessions = InsightCodeSessions(),
    val screenviewport: InsightScreenViewport = InsightScreenViewport(),
    val memberinvites: InsightMemberInvites = InsightMemberInvites(),
    val dockplaces: InsightDockPlaces = InsightDockPlaces(),
    val reminders: InsightReminders = InsightReminders(),
    val wiki: InsightWiki = InsightWiki(),
    val constellation: InsightConstellation = InsightConstellation(),
    val accountform: InsightAccountForm = InsightAccountForm(),
    val colorpick: InsightColorPick = InsightColorPick(),
    val agentedit: InsightAgentEdit = InsightAgentEdit(),
    val dashboardkinds: InsightDashboardKinds = InsightDashboardKinds(),
    val teamboard: InsightTeamBoard = InsightTeamBoard(),
    val sheetedit: InsightSheetEdit = InsightSheetEdit(),
    val devicenotices: InsightDeviceNotices = InsightDeviceNotices(),
    val presence: InsightPresence = InsightPresence(),
    val docedit: InsightDocEdit = InsightDocEdit(),
    val liveroom: InsightLiveRoom = InsightLiveRoom(),
    val liveroutes: InsightLiveRoutes = InsightLiveRoutes(),
    val toolreview: InsightToolReview = InsightToolReview(),
    val chatpeek: InsightChatPeek = InsightChatPeek(),
    val waitingnow: InsightWaitingNow = InsightWaitingNow(),
    val authinvites: InsightAuthInvites = InsightAuthInvites(),
    val chatsarrange: InsightChatsArrange = InsightChatsArrange(),
    val teamlines: InsightTeamLines = InsightTeamLines(),
    val signinsteps: InsightSignInSteps = InsightSignInSteps(),
    val pickersections: InsightPickerSections = InsightPickerSections(),
    val missiontrack: InsightMissionTrack = InsightMissionTrack(),
    val pixelstrips: InsightPixelStrips = InsightPixelStrips(),
    val importphone: InsightImportPhone = InsightImportPhone(),
    val taskmanager: InsightTaskManager = InsightTaskManager(),
    val approvalcard: InsightApprovalCard = InsightApprovalCard(),
    val artifacts: InsightArtifacts = InsightArtifacts(),
    val liveblocks: InsightLiveBlocks = InsightLiveBlocks(),
    val fencedblocks: InsightFencedBlocks = InsightFencedBlocks(),
    val billingplans: InsightBillingPlans = InsightBillingPlans(),
    val appshell: InsightAppShell = InsightAppShell(),
    val chatnotices: InsightChatNotices = InsightChatNotices(),
    val storagescopes: InsightStorageScopes = InsightStorageScopes(),
    val chatreach: InsightChatReach = InsightChatReach(),
    val chatcomposer: InsightChatComposer = InsightChatComposer(),
    val usagelimits: InsightUsageLimits = InsightUsageLimits(),
    val approvalwords: InsightApprovalWords = InsightApprovalWords(),
    val errorfacts: InsightErrorFacts = InsightErrorFacts(),
    val machinesetup: InsightMachineSetup = InsightMachineSetup(),
    val listslimits: InsightListsLimits = InsightListsLimits(),
    val auditrows: InsightAuditRows = InsightAuditRows(),
    val skilllinks: InsightSkillLinks = InsightSkillLinks(),
    val computerentry: InsightComputerEntry = InsightComputerEntry(),
    val clientvitals: InsightClientVitals = InsightClientVitals(),
    val accesslevels: InsightAccessLevels = InsightAccessLevels(),
    val appclients: InsightAppClients = InsightAppClients(),
    val agentwork: InsightAgentWork = InsightAgentWork(),
    val agentowners: InsightAgentOwners = InsightAgentOwners(),
    val approvalreview: InsightApprovalReview = InsightApprovalReview(),
    val machineoutages: InsightMachineOutages = InsightMachineOutages(),
    val routineview: InsightRoutineView = InsightRoutineView(),
    val deletion: InsightDeletion = InsightDeletion(),
    val computerqueue: InsightComputerQueue = InsightComputerQueue(),
    val agentbrain: InsightAgentBrain = InsightAgentBrain(),
    val longwork: InsightLongWork = InsightLongWork(),
    val righthand: InsightRightHand = InsightRightHand(),
    val onboarding: InsightOnboarding = InsightOnboarding(),
    val rolesmatrix: InsightRolesMatrix = InsightRolesMatrix(),
    val audience: InsightAudienceView = InsightAudienceView(),
    val timeline: InsightTimeline = InsightTimeline(),
    val threadranges: InsightThreadRanges = InsightThreadRanges(),
    val voicenotes: InsightVoiceNotes = InsightVoiceNotes(),
    val quotepassages: InsightQuotePassages = InsightQuotePassages(),
    val channelrefs: InsightChannelRefs = InsightChannelRefs(),
    val linkpills: InsightLinkPills = InsightLinkPills(),
    val msgmarks: InsightMessageMarks = InsightMessageMarks(),
    val consultations: InsightConsultations = InsightConsultations(),
    val chartspec: InsightChartSpec = InsightChartSpec(),
    val choicecards: InsightChoiceCards = InsightChoiceCards(),
    val recents: InsightRecents = InsightRecents(),
    val msglength: InsightMessageLength = InsightMessageLength(),
    val scopegroups: InsightScopeGroups = InsightScopeGroups(),
    val guards: InsightGuards = InsightGuards(),
    val tablecells: InsightTableCells = InsightTableCells(),
    val msrefs: InsightMessageRefs = InsightMessageRefs(),
    val retries: InsightRetries = InsightRetries(),
    val routines: List<InsightRoutine> = emptyList(),
    val usage: InsightUsage = InsightUsage(),
    val skills: InsightSkills = InsightSkills(),
)

/** A host-computed input recording summary. */
@Serializable
data class InsightInputSteps(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val steps: Long = 0, val typed: String = "", val count: Long = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed remote MCP connector summary. */
@Serializable
data class InsightMcpRemote(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val servers: Long = 0, val tools: Long = 0, val signedIn: Long = 0, val secure: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Composio connection summary. */
@Serializable
data class InsightComposio(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val signedIn: Boolean = false, val tools: Long = 0, val text: String = "",
    val failed: Boolean = false, val expiresAt: Long? = null,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed computer-use summary. */
@Serializable
data class InsightComputerRules(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val actions: Long = 0, val browsers: Long = 0, val app: String = "",
    val masked: String = "", val line: String = "", val wait: Long = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed storage summary. */
@Serializable
data class InsightStorage(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val spaces: Long = 0, val stale: Long = 0, val kept: Long = 0,
    val freed: String = "", val share: Long = 0, val sweep: String = "",
    val cleaned: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed group room summary. */
@Serializable
data class InsightGroups(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val members: Long = 0, val mentions: Long = 0, val answering: Long = 0,
    val lead: String = "", val paused: Boolean = false, val tile: Long = 0,
    val preview: String = "", val reply: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the window in front. */
@Serializable
data class InsightFocusedWindow(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val app: String = "", val title: String = "", val own: Boolean = false,
    val answer: Long = 0, val apps: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of agent CLI updates. */
@Serializable
data class InsightAgentUpdates(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val agents: Long = 0, val available: Long = 0,
    val current: String = "", val latest: String = "", val kind: String = "",
    val via: String = "", val source: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of apps on their own servers. */
@Serializable
data class InsightDirectApps(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val apps: Long = 0, val open: Long = 0, val tools: Long = 0, val ranked: Long = 0,
    val best: String = "", val owned: String = "", val slug: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the pairing grants taken. */
@Serializable
data class InsightPairGrants(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kept: Long = 0, val cap: Long = 0, val full: Long = 0,
    val left: String = "", val refused: Boolean = false, val soonest: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the API reached from outside. */
@Serializable
data class InsightOutsideApi(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val keys: Long = 0, val mcp: Boolean = false, val tailscale: Boolean = false,
    val isPublic: Boolean = false, val url: String = "", val hint: String = "",
    val hash: String = "", val idle: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the linked computer. */
@Serializable
data class InsightLinkedComputer(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val linked: Boolean = false, val name: String = "", val since: Long = 0,
    val allowed: Long = 0, val kind: String = "", val inside: Boolean = false,
    val max: Long = 0, val refused: Boolean = false,
    val inbox: String = "", val file: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of who has the live view's control. */
@Serializable
data class InsightScreenControl(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val held: Boolean = false, val mine: Boolean = false, val canTake: Boolean = false,
    val via: String = "", val left: Long = 0, val idle: Long = 0,
    val refused: Boolean = false, val text: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of what a bot has read of a window. */
@Serializable
data class InsightWindowRows(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val rows: Long = 0, val known: Long = 0, val changes: Long = 0, val max: Long = 0,
    val text: String = "", val line: String = "", val shown: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the memory's vectors. */
@Serializable
data class InsightMemoryEmbed(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val dims: Long = 0, val tokens: Long = 0, val mask: Long = 0,
    val similarity: Long = 0, val ranked: Long = 0, val preview: String = "",
    val kind: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of an agent's model catalog. */
@Serializable
data class InsightModelCatalog(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val models: Long = 0, val batches: Long = 0, val stale: Boolean = false,
    val defaultModel: String? = null, val route: String = "", val line: String = "",
    val version: String? = null, val own: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of what a bot takes from the settings. */
@Serializable
data class InsightGlobalDefaults(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val follows: Long = 0, val fields: Long = 0, val sameModel: Boolean = false,
    val mode: String = "", val provider: String = "", val kept: Long = 0,
    val dropped: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of what a dictation does to its words. */
@Serializable
data class InsightDictationFlow(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val words: Long = 0, val rate: Long = 0, val saved: Double = 0.0,
    val streak: Long = 0, val snippets: Long = 0, val short: String = "",
    val line: String = "", val text: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of relative voice follow-ups. */
@Serializable
data class InsightVoiceFollowup(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val last: String = "", val reversible: String? = null, val repeat: String? = null,
    val undo: String? = null, val leads: Long = 0, val remembered: Long = 0,
    val targets: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the release to offer. */
@Serializable
data class InsightReleasePick(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val version: String = "", val current: String = "", val newer: Boolean = false,
    val headlineText: String? = null, val size: Long = 0, val canReplace: Boolean = false,
    val announced: Boolean = false, val host: Boolean = false, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the work/rest countdown. */
@Serializable
data class InsightFocusClock(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val phase: String = "", val paused: Boolean = false, val clock: String = "--:--",
    val left: Long? = null, val work: Long = 0, val rest: Long = 0,
    val stretched: Boolean = false, val pausedClock: String = "--:--",
    val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the push-to-talk key. */
@Serializable
data class InsightDictationKeys(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val phase: String = "", val active: Boolean = false,
    val hold: Double = 0.0, val doubleTap: Double = 0.0,
    val locked: String = "", val down: String = "", val problem: String = "",
    val bands: Long = 0, val bins: Long = 0, val modifier: Long? = null,
    val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the sessions behind one card. */
@Serializable
data class InsightPillSessions(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val live: Long = 0, val working: Long = 0, val scope: String = "",
    val card: String = "", val owner: String? = null,
    val silence: Long = 0, val turnSilence: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of dictation statistics by period. */
@Serializable
data class InsightDictationStats(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val period: String = "", val label: String = "", val days: Long? = null,
    val words: Long = 0, val wordsText: String = "", val dictations: Long = 0,
    val saved: String = "", val apps: Long = 0, val topApp: String? = null,
    val topShare: Long? = null, val next: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of multi-language dictation. */
@Serializable
data class InsightDictationLanes(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val lanes: Long = 0, val automatic: Long = 0, val best: String? = null,
    val confidence: Double = 0.0, val chosen: Boolean = false, val text: String = "",
    val listen: Boolean = false, val joined: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of what came from the speakers. */
@Serializable
data class InsightEchoFilter(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kept: Long = 0, val removed: Long = 0, val lag: Long? = null,
    val gain: Double? = null, val frames: Long = 0, val margin: Double = 0.0,
    val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the mail triage. */
@Serializable
data class InsightMailTriage(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val action: String? = null, val reason: String? = null, val junk: String? = null,
    val banned: String? = null, val vip: String? = null, val needsText: Boolean = false,
    val query: List<Long> = emptyList(), val matched: Boolean = false, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of which system voice speaks. */
@Serializable
data class InsightVoicePick(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val voice: String? = null, val gender: String? = null, val quality: String = "",
    val count: Long = 0, val available: Boolean = false, val label: String? = null,
    val usable: Long = 0, val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of who may open a link. */
@Serializable
data class InsightLinkAdmission(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val slots: Long = 0, val free: Long = 0, val strangers: Long = 0,
    val strangersFree: Long = 0, val known: String = "", val pressure: String = "",
    val hurried: Boolean = false, val firstWait: String? = null, val perAddress: Long = 0,
    val refused: Boolean = false, val full: Boolean = false, val admitLine: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of how long to wait before trying again: reconnect steps, busy retries and the pacer. */
@Serializable
data class InsightRetries(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val steps: List<Long> = emptyList(), val delays: List<Long> = emptyList(),
    val hints: List<Long> = emptyList(), val reasons: Reasons = Reasons(),
    val kinds: List<String> = emptyList(), val retry: List<Boolean?> = emptyList(),
    val waits: List<Long> = emptyList(), val healthy: List<Boolean> = emptyList(),
    val pacer: Pacer = Pacer(), val line: String = "",
) {
    @Serializable
    data class Limits(
        val base: Long = 0, val cap: Long = 0, val healthy: Long = 0,
        val busy: Long = 0, val restart: Long = 0, val delayCap: Long = 0,
    )

    @Serializable
    data class Reasons(
        val reason: String = "", val from: Long? = null, val cap: Long? = null,
        val none: Long? = null, val missing: Long? = null,
    )

    @Serializable
    data class Pacer(
        val first: Boolean = false, val second: Boolean = false, val queued: Boolean = false,
        val released: Boolean = false, val after: Boolean = false, val unknown: Boolean = false,
    )
}

/** A host-computed summary of how one message points at another: permalinks, quotes and replies. */
@Serializable
data class InsightMessageRefs(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val paths: Paths = Paths(), val links: Links = Links(),
    val keys: List<String> = emptyList(), val excerpt: Excerpt = Excerpt(),
    val reply: Reply = Reply(), val media: List<String?> = emptyList(),
    val local: Local = Local(), val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(val excerpt: Long = 0)

    @Serializable
    data class Paths(
        val channel: String = "", val thread: String = "", val root: String = "",
        val file: String = "", val latest: String = "",
    )

    @Serializable
    data class FileRef(val artifact: String = "", val version: Long? = null)

    @Serializable
    data class Links(
        val channel: String? = null, val thread: String? = null, val message: String? = null,
        val remote: Boolean = false, val foreign: Boolean = false, val bad: Boolean = false,
        val file: FileRef? = null, val api: Long? = null,
    )

    @Serializable
    data class Excerpt(val short: String = "", val long: Long = 0)

    @Serializable
    data class Reply(
        val id: String = "", val thread: String? = null, val author: String = "",
        val authorId: String? = null, val name: String = "", val excerpt: String = "",
        val media: String? = null, val deleted: Boolean = false, val plain: String? = null,
        val bad: Boolean = false, val none: Boolean = false,
    )

    @Serializable
    data class Artifact(val id: String = "", val title: String = "")

    @Serializable
    data class Local(
        val excerpt: String = "", val media: String? = null,
        val artifacts: List<Artifact>? = null, val bareExcerpt: String = "",
        val bareMedia: String? = null, val none: Empty = Empty(),
    ) {
        @Serializable
        class Empty
    }

    @Serializable
    data class Checks(
        val origin: List<Boolean> = emptyList(), val version: List<Long?> = emptyList(),
        val param: List<String?> = emptyList(),
    )
}

/** A host-computed summary of a Markdown table: its columns, its cells, its link sites and its clipboard text. */
@Serializable
data class InsightTableCells(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val kinds: List<String> = emptyList(), val read: Cell = Cell(),
    val links: List<Boolean> = emptyList(), val numbers: List<Boolean> = emptyList(),
    val counts: List<Boolean> = emptyList(), val sites: Sites = Sites(),
    val previews: List<Boolean> = emptyList(), val tsv: String = "", val breaks: String = "",
    val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(val short: Long = 0, val preview: Long = 0, val previewed: Boolean = false)

    @Serializable
    data class Cell(val text: String = "", val link: Boolean = false)

    @Serializable
    data class Sites(
        val github: String? = null, val mobile: String? = null, val web: String? = null,
        val ftp: String? = null, val bad: String? = null, val name: String = "",
    )

    @Serializable
    data class Kinds(val link: Boolean = false, val nope: Boolean = false, val text: String = "")

    @Serializable
    data class Checks(val cells: List<Long> = emptyList(), val kinds: Kinds = Kinds(), val clean: String = "")
}

/** A host-computed summary of safe redirects and links, invitations, and where a sign-in leads. */
@Serializable
data class InsightGuards(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val redirects: Redirects = Redirects(),
    val proofs: Proofs = Proofs(), val headers: Headers = Headers(),
    val signin: Signin = Signin(), val workspaces: Workspaces = Workspaces(),
    val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(
        val proofChars: Long = 0, val access: String = "", val invitation: String = "",
        val mail: String = "", val mailParam: String = "",
    )

    @Serializable
    data class Redirects(
        val ok: String? = null, val plain: String? = null, val open: String? = null,
        val decoded: String? = null, val control: String? = null, val backslash: String? = null,
        val none: String? = null, val web: String? = null, val http: String? = null,
        val bad: String? = null, val empty: String? = null,
    )

    @Serializable
    data class Proofs(
        val mail: String? = null, val token: String? = null, val short: String? = null,
        val bad: String? = null, val none: String? = null,
    )

    @Serializable
    data class Headers(
        val early: List<List<String>> = emptyList(), val none: List<List<String>> = emptyList(),
        val state: String? = null, val stateNone: String? = null,
    )

    @Serializable
    data class SignIn(val kind: String = "", val value: String = "")

    @Serializable
    data class Signin(
        val path: String = "", val email: String = "", val invite: SignIn? = null,
        val connect: SignIn? = null, val create: SignIn? = null, val authorize: SignIn? = null,
        val none: SignIn? = null, val empty: SignIn? = null, val encoded: String = "",
    )

    @Serializable
    data class Landing(val kind: String = "", val orgId: String? = null, val token: String? = null)

    @Serializable
    data class Workspaces(
        val joining: String? = null, val setUp: String? = null, val landing: Landing = Landing(),
        val studying: Landing = Landing(), val alone: Landing = Landing(),
        val first: String? = null, val member: String? = null, val none: Boolean = false,
    )

    @Serializable
    data class Checks(
        val settingUp: List<Boolean> = emptyList(), val ready: List<String> = emptyList(),
        val unsafe: List<Boolean> = emptyList(),
    )
}

/** A host-computed summary of an agent's permissions: the scope groups, their rows and the profile's summary. */
@Serializable
data class InsightScopeGroups(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val keys: Keys = Keys(), val brands: List<String> = emptyList(),
    val groups: List<Group> = emptyList(), val custom: Custom = Custom(),
    val summary: Summary = Summary(), val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(val builtin: String = "", val access: List<String> = emptyList())

    @Serializable
    data class Keys(
        val grant: String = "", val builtin: String = "", val safe: String = "",
        val scope: String = "", val tool: String = "", val name: String = "", val description: String = "",
    )

    @Serializable
    data class Row(val key: String = "", val label: String = "", val sensitive: Boolean = false)

    @Serializable
    data class Group(
        val id: String = "", val name: String = "", val note: String = "",
        val scopes: List<Row> = emptyList(),
    )

    @Serializable
    data class Custom(val note: String = "", val plain: String = "", val scopes: List<String> = emptyList())

    @Serializable
    data class SummaryRow(val id: String = "", val granted: String = "", val gated: List<String> = emptyList())

    @Serializable
    data class Summary(
        val rows: List<SummaryRow> = emptyList(), val total: Long = 0,
        val granted: Long = 0, val connectors: Long = 0,
    )

    @Serializable
    data class Checks(
        val keys: List<String> = emptyList(), val plain: List<String> = emptyList(),
        val gated: List<String> = emptyList(), val group: Long = 0,
        val total: Long = 0, val connector: String? = null,
    )
}

/** A host-computed summary of how long a message may be, and how a long one shows. */
@Serializable
data class InsightMessageLength(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val sizes: Sizes = Sizes(), val joined: String = "",
    val plain: String = "", val formatted: String = "", val texts: Texts = Texts(),
    val refusal: Refusal? = null, val fixed: Fixed? = null, val other: Boolean = false,
    val long: LongMessage = LongMessage(), val shown: List<String> = emptyList(), val answers: Answers = Answers(),
    val line: String = "",
) {
    @Serializable
    data class Limits(val max: Long = 0, val near: Double = 0.0, val over: Long = 0, val shows: Long = 0)

    @Serializable
    data class Sizes(
        val counted: Long = 0, val tooLong: List<Boolean> = emptyList(),
        val ratio: List<Double> = emptyList(), val near: List<Boolean> = emptyList(),
    )

    @Serializable
    data class Text(val key: String = "", val length: String = "", val max: String = "")

    @Serializable
    data class Texts(val long: Text = Text(), val over: String = "")

    @Serializable
    data class Refusal(
        val key: String = "", val length: String? = null, val max: String? = null, val fix: String = "",
    )

    @Serializable
    data class Fixed(val length: String? = null, val fix: String = "")

    @Serializable
    data class LongMessage(val clipped: Long? = null, val whole: Boolean = false, val again: Boolean = false)

    @Serializable
    data class Answers(
        val afterMine: List<String> = emptyList(), val allMine: List<String> = emptyList(),
        val allTheirs: List<String> = emptyList(), val empty: Long = 0,
        val is: List<Boolean> = emptyList(),
    )
}

/** A host-computed summary of where I was lately: the places, their visits, and the DMs the sidebar lists. */
@Serializable
data class InsightRecents(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val places: List<Place> = emptyList(),
    val target: Target = Target(), val fallback: String = "", val visit: Visit = Visit(),
    val conversations: List<String> = emptyList(), val sidebar: Sidebar = Sidebar(),
    val list: DmList = DmList(), val line: String = "",
) {
    @Serializable
    data class Limits(val emptyDmMs: Long = 0, val toldMax: Long = 0)

    @Serializable
    data class Where(val key: String = "", val name: String? = null)

    @Serializable
    data class Place(
        val kind: String = "", val name: String = "", val `where`: Where = Where(),
        val did: String = "", val face: String? = null, val visit: String = "", val wereAt: String = "",
    )

    @Serializable
    data class Target(val to: String = "", val param: String = "", val path: String = "")

    @Serializable
    data class Bad(val none: Long = 0, val nope: Long = 0, val mixed: List<String> = emptyList())

    @Serializable
    data class Visit(
        val told: List<String> = emptyList(), val again: Boolean = false,
        val opened: Boolean = false, val stored: String = "", val bad: Bad = Bad(),
    )

    @Serializable
    data class Sidebar(
        val recent: List<String> = emptyList(), val kept: List<Boolean> = emptyList(),
        val activity: List<Long?> = emptyList(),
    )

    @Serializable
    data class DmList(
        val all: List<String> = emptyList(), val recent: List<String> = emptyList(),
        val at: List<Long?> = emptyList(),
    )
}

/** A host-computed summary of choice cards: letters, the draft, picks, Back and Next, the summary and the reply's rows. */
@Serializable
data class InsightChoiceCards(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val letters: List<String> = emptyList(), val keys: Keys = Keys(),
    val questions: List<Question> = emptyList(), val empty: Draft = Draft(), val first: First = First(),
    val second: Second = Second(), val moved: Moved = Moved(), val summary: List<SummaryRow> = emptyList(),
    val reply: Reply = Reply(), val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(val letterA: Long = 0, val answeredCode: String = "")

    @Serializable
    data class Keys(
        val b: Long? = null, val B: Long? = null, val d: Long? = null,
        val one: Long? = null, val two: Long? = null, val letter: Long? = null,
    )

    @Serializable
    data class Question(val question: String = "", val options: List<String> = emptyList(), val other: Long = 0)

    @Serializable
    data class Draft(
        val step: Long = 0, val picks: List<Long?> = emptyList(), val others: List<String?> = emptyList(),
    )

    @Serializable
    data class Send(val picks: List<Long> = emptyList(), val others: List<String?>? = null)

    @Serializable
    data class First(val step: Long = 0, val picks: List<Long?> = emptyList(), val send: Send? = null)

    @Serializable
    data class Second(
        val step: Long = 0, val picks: List<Long?> = emptyList(),
        val others: List<String?> = emptyList(), val send: Send? = null,
    )

    @Serializable
    data class Moved(val back: Long = 0, val blocked: Long = 0)

    @Serializable
    data class SummaryRow(
        val question: String = "", val letter: String = "", val label: String = "", val written: Boolean = false,
    )

    @Serializable
    data class ReplyRow(val question: String = "", val answer: String = "")

    @Serializable
    data class Reply(
        val line: String = "", val rows: List<ReplyRow>? = null,
        val broken: Boolean = false, val none: Boolean = false,
    )

    @Serializable
    data class Checks(
        val answered: List<Boolean> = emptyList(), val other: List<Long> = emptyList(),
        val open: List<Long?> = emptyList(),
    )
}

/** A host-computed summary of charts in messages: the spec, its segments, its values and its table. */
@Serializable
data class InsightChartSpec(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val spec: Chart = Chart(),
    val segments: List<List<Segment>> = emptyList(), val point: String = "",
    val values: List<String> = emptyList(), val shares: List<Double> = emptyList(),
    val table: Table = Table(), val number: NumberChart = NumberChart(),
    val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(val points: Long = 0, val series: Long = 0, val title: Long = 0, val label: Long = 0, val unit: Long = 0)

    @Serializable
    data class Series(val name: String = "", val values: List<Double> = emptyList())

    @Serializable
    data class Chart(
        val kind: String = "", val title: String = "", val unit: String? = null,
        val vertical: Boolean = false, val stacked: Boolean = false,
        val labels: List<String> = emptyList(), val series: List<Series> = emptyList(),
    )

    @Serializable
    data class Segment(
        val series: Long = 0, val value: Double = 0.0, val from: Double = 0.0,
        val to: Double = 0.0, val end: Boolean = false,
    )

    @Serializable
    data class Table(val header: List<String> = emptyList(), val rows: List<List<String>> = emptyList())

    @Serializable
    data class NumberChart(
        val kind: String = "", val value: Double? = null,
        val unit: String? = null, val delta: String? = null,
    )

    @Serializable
    data class Checks(
        val bad: Boolean = false, val pie: Boolean = false, val stacked: Boolean = false,
        val digits: List<Long> = emptyList(), val prefix: List<Boolean> = emptyList(),
    )
}

/** A host-computed summary of consultations between agents: the subject, the answer, the relay line and the times. */
@Serializable
data class InsightConsultations(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val relay: Relay = Relay(), val subject: String = "",
    val cut: String = "", val first: String = "", val consultations: List<Consultation> = emptyList(),
    val talk: Talk? = null, val preview: String = "", val times: Times = Times(),
    val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(val minutes: Long = 0, val subjectChars: Long = 0)

    @Serializable
    data class Relay(val line: String? = null, val text: String = "", val plain: String = "")

    @Serializable
    data class Consultation(
        val agent: String = "", val id: String = "", val status: String = "",
        val answered: Boolean = false, val question: String = "", val answer: String? = null,
    )

    @Serializable
    data class Talk(val question: String = "", val messages: List<String> = emptyList())

    @Serializable
    data class TimeWord(val key: String = "", val time: String = "")

    @Serializable
    data class Times(val live: TimeWord = TimeWord(), val took: TimeWord = TimeWord(), val minutes: String = "")

    @Serializable
    data class Checks(val parse: List<String> = emptyList(), val answered: List<String> = emptyList())
}

/** A host-computed summary of the marks over channels, DMs and messages: unread, seen, pins and reactions. */
@Serializable
data class InsightMessageMarks(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val totals: Totals = Totals(),
    val looks: List<Boolean> = emptyList(), val hidden: List<Boolean> = emptyList(),
    val threads: Threads = Threads(), val seen: Seen = Seen(), val reads: List<Read> = emptyList(),
    val pins: Pins = Pins(), val reactions: Reactions = Reactions(),
    val titles: Titles = Titles(), val line: String = "",
) {
    @Serializable
    data class Limits(val channelUnread: Long = 0, val badgeMax: Long = 0)

    @Serializable
    data class Totals(
        val dms: Long = 0, val mentions: Long = 0, val all: Long = 0,
        val badge: String = "", val big: String = "",
    )

    @Serializable
    data class Threads(val count: Long = 0, val waiting: Long = 0)

    @Serializable
    data class Seen(val id: String? = null, val readAt: Long = 0)

    @Serializable
    data class Read(val user: String = "", val at: Long = 0)

    @Serializable
    data class Pins(val thread: List<String> = emptyList(), val all: Long = 0)

    @Serializable
    data class Given(val reaction: String = "", val count: Long = 0, val mine: Boolean = false)

    @Serializable
    data class Taken(val reaction: String = "", val count: Long = 0)

    @Serializable
    data class Reactions(
        val total: Long = 0, val given: List<Given> = emptyList(), val taken: List<Taken> = emptyList(),
    )

    @Serializable
    data class Titles(
        val first: String = "", val prefix: String = "", val again: String = "",
        val own: String = "", val ownPrefix: String = "",
    )
}

/** A host-computed summary of link pills: a bare address of a known service read as its logo and a few words. */
@Serializable
data class InsightLinkPills(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val pull: Pill? = null, val repo: String? = null,
    val merge: Merge? = null, val issue: String? = null, val sheet: String? = null,
    val customer: String? = null, val plain: Boolean = false, val rewritten: Boolean = false,
    val title: String = "", val short: String = "", val decoded: String = "",
    val kinds: List<String> = emptyList(), val words: List<String> = emptyList(),
    val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(val services: Long = 0, val pages: Long = 0)

    @Serializable
    data class Pill(
        val service: String = "", val icon: String = "", val text: String = "", val label: String = "",
        val kind: String? = null, val name: String? = null, val ref: String? = null, val color: String? = null,
    )

    @Serializable
    data class Merge(val text: String = "", val kind: String? = null)

    @Serializable
    data class Checks(
        val parse: List<Boolean> = emptyList(), val rewrite: List<Boolean> = emptyList(),
        val page: List<Boolean> = emptyList(), val host: String = "",
    )
}

/** A host-computed summary of `#channel` references: where they are, which channel each means, and the picker's rules. */
@Serializable
data class InsightChannelRefs(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val parts: List<Part> = emptyList(),
    val names: List<String> = emptyList(), val query: Query = Query(),
    val written: Written = Written(), val options: List<String> = emptyList(),
    val ranks: List<Long> = emptyList(), val refs: List<Ref> = emptyList(),
    val stored: String? = null, val resolved: Resolved = Resolved(), val at: At? = null,
    val facts: List<Fact> = emptyList(), val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(val pick: Long = 0, val nameMax: Long = 0)

    @Serializable
    data class Part(val text: String = "", val name: String? = null)

    @Serializable
    data class Query(val start: Long = 0, val query: String = "")

    @Serializable
    data class Written(val text: String = "", val caret: Long = 0)

    @Serializable
    data class Ref(val name: String = "", val id: String = "")

    @Serializable
    data class Known(val id: String = "", val known: String? = null)

    @Serializable
    data class Unknown(val id: String = "", val known: Boolean = false)

    @Serializable
    data class Resolved(val stored: Known? = null, val byName: String? = null, val unknown: Unknown? = null)

    @Serializable
    data class At(val start: Long = 0, val name: String = "")

    @Serializable
    data class Fact(val key: String = "", val count: Long = 0)

    @Serializable
    data class Checks(val valid: List<Boolean> = emptyList(), val links: List<Boolean> = emptyList(), val start: Long = 0)
}

/** A host-computed summary of quoted passages in a draft: normalization, quote lines, insertion and their sources. */
@Serializable
data class InsightQuotePassages(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val passage: String = "", val lines: String = "",
    val inserted: Passage = Passage(), val insertedStart: Passage = Passage(),
    val lead: List<String> = emptyList(), val remember: Remember = Remember(),
    val posted: List<Posted> = emptyList(), val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(val maxQuotes: Long = 0, val chars: Long = 0, val remembered: Long = 0)

    @Serializable
    data class Passage(val text: String = "", val caret: Long = 0)

    @Serializable
    data class Remember(
        val drafts: Long = 0, val count: Long = 0, val sources: List<String> = emptyList(),
        val texts: List<String> = emptyList(), val ids: List<Long> = emptyList(),
    )

    @Serializable
    data class Posted(val text: String = "", val messageId: String? = null, val artifactId: String? = null)

    @Serializable
    data class Checks(val empty: Boolean = false, val cut: Long = 0, val kept: Long = 0, val kind: Kind = Kind()) {
        @Serializable
        data class Kind(val message: String = "", val file: Boolean = false, val unknown: Boolean = false)
    }
}

/** A host-computed summary of voice messages: the recording, its halves, its clock, its store and the microphone's asks. */
@Serializable
data class InsightVoiceNotes(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val voice: Voice = Voice(), val closed: Closed = Closed(),
    val gone: Gone = Gone(), val parts: Parts = Parts(), val listed: String = "",
    val word: Word = Word(), val plain: Word = Word(), val store: Store = Store(),
    val wave: List<Double> = emptyList(), val checks: Checks = Checks(), val line: String = "",
) {
    @Serializable
    data class Limits(
        val maxMs: Long = 0, val minMs: Long = 0, val countdownMs: Long = 0,
        val peaks: Long = 0, val speeds: List<Double> = emptyList(),
    )

    @Serializable
    data class Voice(
        val clip: String = "", val duration: Long = 0, val peaks: List<Double> = emptyList(),
        val expiresAt: String? = null, val noWords: Boolean = false, val text: String? = null,
        val clock: String = "", val expired: Boolean = false,
    )

    @Serializable
    data class Closed(val noWords: Boolean? = null, val length: Long? = null)

    @Serializable
    data class Gone(val expired: Boolean? = null, val length: Long? = null)

    @Serializable
    data class Parts(val typed: String = "", val words: String? = null)

    @Serializable
    data class Word(val key: String = "", val time: String? = null)

    @Serializable
    data class Store(val path: String = "", val url: String = "")

    @Serializable
    data class Checks(
        val slip: Boolean = false, val countsDown: Boolean = false, val overMax: Boolean = false,
        val next: List<Double> = emptyList(), val kept: Double = 0.0, val mic: List<Boolean> = emptyList(),
        val askOther: Boolean? = null, val askOwner: Boolean? = null,
        val askFresh: Boolean = false, val askReady: Boolean = false,
    )
}

/** A host-computed summary of a thread made from a range: the suggestion, the selection, and what the channel hides. */
@Serializable
data class InsightThreadRanges(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val suggested: Suggested? = null,
    val title: String = "", val span: String = "", val spanDays: String = "",
    val selection: Selection = Selection(), val picked: Chosen = Chosen(),
    val moved: Chosen = Chosen(), val stepped: Chosen = Chosen(),
    val runs: Runs = Runs(), val hidden: List<String> = emptyList(),
    val threads: Threads = Threads(), val context: Chosen? = null,
    val start: Start = Start(), val line: String = "",
) {
    @Serializable
    data class Limits(val gapMs: Long = 0, val max: Long = 0)

    @Serializable
    data class Suggested(val first: String = "", val last: String = "", val ids: List<String> = emptyList())

    @Serializable
    data class Selection(
        val ia: Long = 0, val ib: Long = 0, val count: Long = 0,
        val from: String? = null, val to: String? = null,
        val range: List<String> = emptyList(), val included: List<String> = emptyList(),
        val left: List<String> = emptyList(),
    )

    @Serializable
    data class Chosen(val a: String = "", val b: String = "", val excluded: List<String> = emptyList())

    @Serializable
    data class Runs(val heads: List<Run> = emptyList(), val hidden: List<String> = emptyList()) {
        @Serializable
        data class Run(val head: String = "", val rows: List<String> = emptyList())
    }

    @Serializable
    data class Threads(
        val chips: List<String> = emptyList(), val counts: List<Long> = emptyList(),
        val anchors: List<String?> = emptyList(), val conversations: List<Boolean> = emptyList(),
        val work: Long = 0, val byItself: List<Boolean> = emptyList(),
    )

    @Serializable
    data class Start(val title: String = "", val first: String = "", val last: String = "", val count: Long = 0)
}

/** A host-computed summary of a channel's timeline: order, day dividers, grouping and quoted replies. */
@Serializable
data class InsightTimeline(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val counts: Counts = Counts(), val keys: Keys = Keys(),
    val order: List<String> = emptyList(), val posted: Posted = Posted(),
    val keysOf: KeysOf = KeysOf(), val groupedWith: GroupedWith = GroupedWith(),
    val rows: List<Row> = emptyList(), val line: String = "",
) {
    @Serializable
    data class Limits(val placeKeptMs: Long = 0, val groupWindowMs: Long = 0)

    @Serializable
    data class Counts(
        val messages: Long = 0, val approvals: Long = 0, val runs: Long = 0,
        val rows: Long = 0, val days: Long = 0,
    )

    @Serializable
    data class Keys(val grouped: Long = 0, val quoted: Long = 0, val unshown: Long = 0, val pending: Long = 0)

    @Serializable
    data class Posted(val last: String? = null, val at: Long? = null, val landed: Boolean = false)

    @Serializable
    data class KeysOf(val plain: String = "", val optimistic: String = "")

    @Serializable
    data class GroupedWith(val same: Boolean = false, val later: Boolean = false, val other: Boolean = false)

    @Serializable
    data class Context(val messageId: String = "", val media: String? = null)

    @Serializable
    data class Row(
        val kind: String = "", val key: String = "", val iso: String? = null,
        val message: String? = null, val grouped: Boolean? = null, val context: Context? = null,
        val approval: String? = null, val run: String? = null,
    )
}

/** A host-computed summary of who an agent answers: its audience, who it admits, its DM and its consulting. */
@Serializable
data class InsightAudienceView(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val modes: List<String> = emptyList(), val audience: AudienceBundle = AudienceBundle(),
    val flags: FlagsBundle = FlagsBundle(), val admits: Admits = Admits(),
    val `with`: WithAudience = WithAudience(), val roles: Roles = Roles(), val org: Org = Org(),
    val call: Call = Call(), val hidden: List<String> = emptyList(), val widens: Widens = Widens(),
    val consultable: Consultable = Consultable(), val `private`: PrivateAgent = PrivateAgent(),
    val line: String = "", val summary: List<Summary> = emptyList(),
) {
    @Serializable
    data class Audience(
        val mode: String = "", val userIds: List<String> = emptyList(),
        val roleIds: List<String> = emptyList(), val consultable: Boolean = false,
    )

    @Serializable
    data class Flags(
        val canTalk: Boolean = false, val plan: Boolean? = null, val sees: Boolean = false,
        val opens: Boolean = false, val dm: Boolean = false, val write: Boolean = false,
        val starts: Boolean = false, val lists: Boolean = false,
    )

    @Serializable
    data class Admits(
        val owner: Boolean = false, val role: Boolean = false, val listed: Boolean = false,
        val roleListed: Boolean = false, val stranger: Boolean = false,
        val unknownRoles: Boolean = false, val everyone: Boolean = false,
    )

    @Serializable
    data class WithAudience(
        val person: Audience? = null, val fromEveryone: Audience? = null, val unknown: Audience? = null,
    )

    @Serializable
    data class Roles(val talks: List<Boolean> = emptyList(), val on: Audience = Audience(), val off: Audience = Audience())

    @Serializable
    data class Org(
        val mayAsk: Boolean = false, val mayAskClosed: Boolean = false, val mayAskNo: Boolean = false,
        val writes: List<Boolean> = emptyList(), val ownerWrites: Boolean = false,
        val all: Boolean = false, val notAll: Boolean = false,
    )

    @Serializable
    data class Call(val member: String? = null, val first: String? = null, val none: String? = null)

    @Serializable
    data class Widens(
        val more: Boolean = false, val same: Boolean = false,
        val ownerOnly: Boolean = false, val consult: Boolean = false,
    )

    @Serializable
    data class Consultable(
        val people: Boolean = false, val everyone: Boolean = false,
        val ownerPlan: Boolean = false, val ownerNoPlan: Boolean = false,
    )

    @Serializable
    data class Summary(val key: String = "", val value: String = "")

    @Serializable
    data class PrivateAgent(val mode: String? = null, val canTalk: Boolean? = null)

    @Serializable
    data class AudienceBundle(
        val everyone: Audience = Audience(), val people: Audience = Audience(),
        val owner: Audience = Audience(), val legacy: Audience = Audience(),
    )

    @Serializable
    data class FlagsBundle(val agent: Flags = Flags(), val closed: Flags = Flags())
}

/** A host-computed summary of a workspace's roles: grants, computer levels, rows, holders and channels. */
@Serializable
data class InsightRolesMatrix(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val limits: Limits = Limits(), val grants: Grants = Grants(), val computers: Computers = Computers(),
    val rows: Rows = Rows(), val state: States = States(), val holders: HolderChanges = HolderChanges(),
    val reach: Reach = Reach(), val dialog: Dialog = Dialog(), val channels: Channels = Channels(),
    val levels: Levels = Levels(), val summary: Summary = Summary(), val line: String = "",
) {
    @Serializable
    data class Limits(val max: Long = 0, val computersRow: String = "", val steps: Long = 0)

    @Serializable
    data class Grants(val admin: Long = 0, val computers: List<String> = emptyList(), val plain: List<String> = emptyList())

    @Serializable
    data class Computers(
        val level: String = "", val base: String = "", val dev: List<String> = emptyList(),
        val none: List<String> = emptyList(), val everyone: List<String> = emptyList(),
        val everyoneBase: String = "",
    )

    @Serializable
    data class Rows(
        val alone: List<String> = emptyList(), val withComputers: List<String> = emptyList(),
        val maxKey: Long = 0, val maxComputers: Long = 0, val levelKey: Long = 0,
        val levelComputers: Long = 0, val setKey: List<String> = emptyList(),
        val setComputers: List<String> = emptyList(), val clear: List<String> = emptyList(),
    )

    @Serializable
    data class RowState(
        val own: Long = 0, val everyone: Long = 0, val level: Long = 0, val fromEveryone: Boolean = false,
    )

    @Serializable
    data class States(
        val chat: RowState = RowState(), val agents: RowState = RowState(),
        val computers: RowState = RowState(), val everyone: RowState = RowState(),
    )

    @Serializable
    data class Holder(val id: String = "", val level: Long = 0)

    @Serializable
    data class Holders(val everyone: Long = 0, val roles: List<Holder> = emptyList())

    @Serializable
    data class HolderChanges(
        val after: List<String> = emptyList(), val everyone: List<String>? = null,
        val dev: List<String>? = null, val losing: List<String> = emptyList(),
        val gaining: List<String> = emptyList(),
    )

    @Serializable
    data class Reach(
        val rows: List<String> = emptyList(), val everyone: List<String> = emptyList(),
        val all: Boolean = false, val permissions: Long = 0, val channels: Long = 0, val agents: Long = 0,
    )

    @Serializable
    data class Dialog(
        val everyone: Holders = Holders(), val ticked: Holders = Holders(), val from: Holders = Holders(),
        val holders: List<String> = emptyList(), val all: List<String> = emptyList(), val but: List<String> = emptyList(),
    )

    @Serializable
    data class Channels(
        val `public`: String = "", val `private`: String = "", val roles: List<String> = emptyList(),
        val sees: List<Boolean> = emptyList(), val kind: String = "",
        val kindRoles: List<String> = emptyList(), val leavers: List<String> = emptyList(),
    )

    @Serializable
    data class Levels(
        val chat: String = "", val agents: String = "", val everyone: String = "",
        val manage: List<String> = emptyList(), val none: List<String> = emptyList(),
    )

    @Serializable
    data class Summary(val dev: List<String> = emptyList(), val admin: List<String> = emptyList(), val order: List<String> = emptyList())
}

/** A host-computed summary of a new workspace's onboarding: presets, steps, the rail and the phone's. */
@Serializable
data class InsightOnboarding(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val presets: List<Preset> = emptyList(), val steps: List<Step> = emptyList(),
    val index: Index = Index(), val count: Counts = Counts(), val rail: Rail = Rail(),
    val phone: Phones = Phones(), val first: First = First(), val landing: Landing = Landing(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Preset(
        val id: String = "", val color: String = "", val eyes: String = "", val accessory: String = "",
        val role: String? = null, val nameKey: String = "", val roleKey: String = "",
        val instructionsKey: String = "",
    )

    @Serializable
    data class Step(val id: String = "", val optional: Boolean = false)

    @Serializable
    data class Index(
        val workspace: Long? = null, val agents: Long? = null, val ai: Long? = null,
        val unknown: Long? = null, val optional: Boolean? = null,
    )

    @Serializable
    data class Counts(
        val who: List<Long>? = null, val name: List<Long>? = null, val agent: List<Long>? = null,
        val plan: List<Long>? = null, val ai: List<Long>? = null,
    )

    @Serializable
    data class RailState(
        val steps: List<String> = emptyList(), val at: String = "", val reached: Long = 0,
        val step: String = "", val waitsForPlan: Boolean = false, val hasPlanStep: Boolean = false,
        val planLater: Boolean = false, val thinks: Boolean = false, val aiLater: Boolean = false,
    )

    @Serializable
    data class Rail(
        val area: RailState = RailState(), val agent: RailState = RailState(), val plan: RailState = RailState(),
        val ai: RailState = RailState(), val celebrate: RailState = RailState(),
        val picked: RailState = RailState(), val armed: RailState = RailState(),
        val planLater: RailState = RailState(), val custom: RailState = RailState(),
    )

    @Serializable
    data class PhoneRail(val steps: List<String> = emptyList(), val at: String = "")

    @Serializable
    data class Phones(
        val name: PhoneRail = PhoneRail(), val business: PhoneRail = PhoneRail(),
        val team: PhoneRail = PhoneRail(), val plan: PhoneRail = PhoneRail(),
        val open: PhoneRail = PhoneRail(), val personal: PhoneRail = PhoneRail(),
    )

    @Serializable
    data class First(val routine: String? = null, val role: String? = null, val none: String? = null)

    @Serializable
    data class Landing(
        val paid: String = "", val done: String = "", val skipped: String = "", val personal: String = "",
    )
}

/** A host-computed summary of the workspace's right hand: memory groups, your AI, the scene and its greeting's cards. */
@Serializable
data class InsightRightHand(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val defaultName: String = "", val powers: List<Power> = emptyList(), val flags: Flags = Flags(),
    val memory: List<Group> = emptyList(), val fallback: Fallback = Fallback(),
    val mine: MineSet = MineSet(), val firstVisit: FirstVisit = FirstVisit(),
    val scene: List<String> = emptyList(), val sceneNone: List<String> = emptyList(),
    val plan: PlanFlags = PlanFlags(), val welcomes: Welcomes = Welcomes(),
    val teamSetup: TeamSetup = TeamSetup(), val cards: Cards = Cards(),
    val answered: List<Boolean> = emptyList(), val computer: Computer = Computer(),
    val audiences: Audiences = Audiences(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Group(val key: String = "", val channel: String? = null, val items: List<String> = emptyList())

    @Serializable
    data class Power(val id: String = "", val grants: List<String> = emptyList())

    @Serializable
    data class Flags(
        val rightHand: Boolean = false, val other: Boolean = false,
        val joins: List<Boolean> = emptyList(), val reaches: List<Boolean> = emptyList(),
        val nameStory: List<Boolean> = emptyList(),
    )

    @Serializable
    data class Fallback(
        val key: InsightRoutineView.Words = InsightRoutineView.Words(),
        val platform: InsightRoutineView.Words = InsightRoutineView.Words(),
        val plan: InsightRoutineView.Words = InsightRoutineView.Words(),
        val none: InsightRoutineView.Words = InsightRoutineView.Words(),
        val yours: InsightRoutineView.Words = InsightRoutineView.Words(),
        val noKey: InsightRoutineView.Words = InsightRoutineView.Words(),
    )

    @Serializable
    data class Mine(
        val kind: String = "", val brain: String? = null, val label: String? = null,
        val ownerId: String? = null, val provider: String? = null, val maker: String? = null,
    )

    @Serializable
    data class MineSet(
        val own: Mine? = null, val key: Mine? = null, val platform: Mine? = null,
        val plan: Mine? = null, val nobody: Mine? = null, val none: Mine? = null,
    )

    @Serializable
    data class FirstVisit(val never: Boolean? = null, val read: Boolean? = null, val unknown: Boolean? = null)

    @Serializable
    data class PlanFlags(val leads: Boolean = false, val noPay: Boolean = false, val notRightHand: Boolean = false)

    @Serializable
    data class Welcomes(val greeting: Boolean = false, val other: Boolean = false)

    @Serializable
    data class TeamSetup(val offers: Boolean = false, val open: Boolean = false, val held: Boolean = false)

    @Serializable
    data class Cards(
        val connect: List<String> = emptyList(), val connectAfterCard: List<String> = emptyList(),
        val style: List<String> = emptyList(), val styleWaiting: List<String> = emptyList(),
        val open: List<String> = emptyList(),
    )

    @Serializable
    data class Computer(
        val noHome: String? = null, val server: String? = null, val other: String? = null,
        val single: String = "", val yours: String = "",
    )

    @Serializable
    data class Audiences(val owner: String = "", val people: String = "", val everyone: String = "")
}

/** A host-computed summary of long work as every app draws it: lines, handed lines, statuses and ends. */
@Serializable
data class InsightLongWork(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val tones: List<String> = emptyList(), val duration: Durations = Durations(),
    val lines: Lines = Lines(), val question: Question = Question(),
    val next: InsightRoutineView.Words? = null, val nextNone: InsightRoutineView.Words? = null,
    val handed: Handed = Handed(), val rows: List<HandedRow> = emptyList(),
    val reports: List<String> = emptyList(), val flags: Flags = Flags(),
    val continuable: ContinuableSet = ContinuableSet(), val plan: Plan = Plan(),
    val status: Status = Status(), val talker: Talker = Talker(),
    val auto: InsightRoutineView.Words = InsightRoutineView.Words(),
    val blocked: Blocked = Blocked(), val ends: Ends = Ends(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Question(val text: String = "", val messageId: String? = null)

    @Serializable
    data class Line(
        val tone: String = "", val key: String = "", val values: Map<String, String> = emptyMap(),
        val update: String? = null, val question: Question? = null, val taskNumber: Long? = null,
        val stopRunId: String? = null, val resultMessageId: String? = null, val resultKey: String? = null,
        val threadId: String? = null, val next: InsightRoutineView.Words? = null,
        val pausedUntil: Long? = null,
    )

    @Serializable
    data class Durations(
        val minutes: InsightRoutineView.Words = InsightRoutineView.Words(),
        val hours: InsightRoutineView.Words = InsightRoutineView.Words(),
        val hoursMinutes: InsightRoutineView.Words = InsightRoutineView.Words(),
    )

    @Serializable
    data class Lines(
        val working: Line = Line(), val asking: Line = Line(), val done: Line = Line(),
        val failed: Line = Line(), val canceled: Line = Line(), val queued: Line = Line(),
        val paused: Line = Line(), val approval: Line = Line(),
    )

    @Serializable
    data class HandedLine(
        val tone: String = "", val stateKey: String = "",
        val facts: List<InsightRoutineView.Words> = emptyList(), val whyKey: String? = null,
        val stopRunId: String? = null, val resultMessageId: String? = null, val question: Question? = null,
    )

    @Serializable
    data class Handed(val working: HandedLine = HandedLine(), val done: HandedLine = HandedLine())

    @Serializable
    data class HandedRow(val kind: String = "", val works: List<Long> = emptyList(), val key: String? = null)

    @Serializable
    data class Flags(val waits: List<Boolean> = emptyList(), val over: List<Boolean> = emptyList())

    @Serializable
    data class Continuable(val go: Boolean = false, val continuedRunId: String? = null)

    @Serializable
    data class ContinuableSet(
        val provider: Continuable = Continuable(), val continued: Continuable = Continuable(),
        val other: Continuable = Continuable(), val none: Continuable = Continuable(),
    )

    @Serializable
    data class PlanProgress(val done: Long = 0, val total: Long = 0)

    @Serializable
    data class Plan(val progress: PlanProgress? = null, val none: PlanProgress? = null)

    @Serializable
    data class Status(
        val two: InsightRoutineView.Words = InsightRoutineView.Words(),
        val many: InsightRoutineView.Words = InsightRoutineView.Words(),
        val wait: InsightRoutineView.Words = InsightRoutineView.Words(),
    )

    @Serializable
    data class Talker(
        val budget: InsightRoutineView.Words = InsightRoutineView.Words(),
        val turn: InsightRoutineView.Words = InsightRoutineView.Words(),
    )

    @Serializable
    data class Blocked(
        val failed: InsightRoutineView.Words? = null, val paused: InsightRoutineView.Words? = null,
        val unknown: InsightRoutineView.Words? = null, val none: InsightRoutineView.Words? = null,
    )

    @Serializable
    data class Ends(
        val failedWhy: String = "", val failed: String = "",
        val canceledBy: String = "", val canceled: String = "",
    )
}

/** A host-computed summary of an agent's "who thinks" and autonomy, its setup results, and a private agent's facts. */
@Serializable
data class InsightAgentBrain(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val defaultAutonomy: String = "", val setup: SetupSet = SetupSet(),
    val results: Results = Results(), val autonomy: Autonomy = Autonomy(),
    val start: Starts = Starts(), val facts: Facts = Facts(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Setup(
        val brain: String = "", val machineId: String = "", val account: String? = null,
        val model: String? = null, val effort: String? = null, val speed: String? = null,
        val contextTokens: Long? = null, val onlyOwner: Boolean = false, val autonomy: String? = null,
    )

    @Serializable
    data class StartAccount(
        val id: String = "", val kind: String = "", val label: String = "", val named: Boolean = false,
        val email: String? = null, val plan: String? = null, val mine: Boolean = false,
        val keyHint: String? = null, val provider: String = "",
    )

    @Serializable
    data class StartInput(
        val brain: String = "", val account: String? = null, val model: String? = null,
        val effort: String? = null, val contextTokens: Long? = null,
    )

    @Serializable
    data class Start(
        val brain: String = "", val model: String? = null, val key: String? = null,
        val contextTokens: Long? = null, val machineId: String? = null, val computer: String? = null,
        val account: StartAccount? = null, val input: StartInput? = null, val autonomy: String? = null,
    )

    @Serializable
    data class Fact(val key: String = "", val text: String? = null, val keyValue: String? = null)

    @Serializable
    data class Outcome(val done: Long = 0, val autonomyOnly: Long = 0, val missed: Long = 0)

    @Serializable
    data class WordsSet(
        val same: InsightRoutineView.Words = InsightRoutineView.Words(),
        val now: InsightRoutineView.Words = InsightRoutineView.Words(),
        val keeps: InsightRoutineView.Words = InsightRoutineView.Words(),
        val keepsOwn: InsightRoutineView.Words = InsightRoutineView.Words(),
        val notAllowed: InsightRoutineView.Words = InsightRoutineView.Words(),
        val notAllowedNobody: InsightRoutineView.Words = InsightRoutineView.Words(),
        val admins: InsightRoutineView.Words = InsightRoutineView.Words(),
        val ownerOf: InsightRoutineView.Words = InsightRoutineView.Words(),
        val single: InsightRoutineView.Words = InsightRoutineView.Words(),
        val otherComputer: InsightRoutineView.Words = InsightRoutineView.Words(),
        val missing: InsightRoutineView.Words = InsightRoutineView.Words(),
        val failed: InsightRoutineView.Words = InsightRoutineView.Words(),
    )

    @Serializable
    data class Results(
        val changes: List<Boolean> = emptyList(), val sorted: List<String> = emptyList(),
        val takers: List<String> = emptyList(), val outcome: Outcome = Outcome(),
        val words: WordsSet = WordsSet(),
    )

    @Serializable
    data class Autonomy(val name: String = "", val words: InsightRoutineView.Words = InsightRoutineView.Words())

    @Serializable
    data class SetupSet(val computer: Setup? = null, val noSpeed: Setup? = null, val model: Setup? = null)

    @Serializable
    data class Starts(
        val model: Start? = null, val computer: Start? = null,
        val notOwner: Start? = null, val noRoom: Start? = null,
    )

    @Serializable
    data class Created(val named: String = "", val anonymous: String = "")

    @Serializable
    data class Locked(
        val owner: InsightRoutineView.Words = InsightRoutineView.Words(),
        val nobody: InsightRoutineView.Words = InsightRoutineView.Words(),
    )

    @Serializable
    data class Facts(
        val sees: List<Boolean> = emptyList(), val title: String = "",
        val list: List<Fact> = emptyList(), val quiet: List<Fact> = emptyList(),
        val created: Created = Created(), val locked: Locked = Locked(),
    )
}

/** A host-computed summary of a shared computer's line: estimates, rows, purposes, waits and the fan-out strip. */
@Serializable
data class InsightComputerQueue(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val eta: Eta = Eta(), val nth: Nth = Nth(), val queue: Stats = Stats(),
    val fill: List<Fill> = emptyList(), val keys: Keys = Keys(),
    val allStarted: Long? = null, val oneInLine: Long? = null, val purpose: Purpose = Purpose(),
    val `where`: WhereSet = WhereSet(), val left: Left = Left(), val start: Start = Start(),
    val wait: Wait = Wait(), val waitingFor: WaitingFor = WaitingFor(), val waits: Waits = Waits(),
    val away: Away = Away(), val fan: Fan = Fan(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Eta(val soon: Long = 0, val past: Long = 0)

    @Serializable
    data class Nth(val one: String = "", val two: String = "", val other: String = "")

    @Serializable
    data class Stats(
        val working: Long = 0, val waiting: Long = 0, val mine: Long = 0,
        val full: Boolean = false, val allStarted: Long? = null,
    )

    @Serializable
    data class Fill(val kind: String = "", val count: Long = 0)

    @Serializable
    data class Keys(
        val button: String = "", val idle: String = "", val status: String = "", val free: String = "",
    )

    @Serializable
    data class Purpose(
        val you: InsightRoutineView.Words = InsightRoutineView.Words(),
        val person: InsightRoutineView.Words = InsightRoutineView.Words(),
        val someone: InsightRoutineView.Words = InsightRoutineView.Words(),
        val agent: InsightRoutineView.Words = InsightRoutineView.Words(),
        val routine: InsightRoutineView.Words = InsightRoutineView.Words(),
    )

    @Serializable
    data class Where(val key: String = "", val name: String? = null, val text: String? = null)

    @Serializable
    data class WhereSet(
        val channel: Where = Where(), val thread: Where = Where(), val dm: Where = Where(),
        val mine: Where = Where(), val agents: Where = Where(), val hidden: Where = Where(),
    )

    @Serializable
    data class Left(
        val left: InsightRoutineView.Words? = null, val overdue: InsightRoutineView.Words? = null,
        val none: InsightRoutineView.Words? = null,
    )

    @Serializable
    data class Start(
        val `in`: InsightRoutineView.Words? = null, val after: InsightRoutineView.Words? = null,
        val none: InsightRoutineView.Words? = null,
    )

    @Serializable
    data class Wait(
        val after: InsightRoutineView.Words = InsightRoutineView.Words(),
        val head: InsightRoutineView.Words = InsightRoutineView.Words(),
    )

    @Serializable
    data class Waiting(val agentId: String = "", val runId: String = "", val position: Long = 0)

    @Serializable
    data class WaitingFor(val run: Waiting? = null, val channel: Waiting? = null, val none: Waiting? = null)

    @Serializable
    data class WaitItem(val key: String = "", val runId: String? = null)

    @Serializable
    data class Waits(val count: Long = 0, val items: List<WaitItem> = emptyList())

    @Serializable
    data class Away(val away: Long = 0, val past: Long = 0)

    @Serializable
    data class FanStates(val handled: String? = null, val passed: String? = null, val none: String? = null)

    @Serializable
    data class FanOut(
        val called: Long = 0, val answered: Long = 0, val working: Long = 0,
        val inLine: Long = 0, val failed: Long = 0, val order: List<String> = emptyList(),
    )

    @Serializable
    data class FanShows(val agent: Boolean = false, val human: Boolean = false, val none: Boolean = false)

    @Serializable
    data class FanChips(
        val nth: InsightRoutineView.Words = InsightRoutineView.Words(),
        val answered: InsightRoutineView.Words = InsightRoutineView.Words(),
    )

    @Serializable
    data class Fan(
        val states: FanStates = FanStates(), val out: FanOut? = null,
        val shows: FanShows = FanShows(), val chips: FanChips = FanChips(),
    )
}

/** A host-computed summary of deleting a workspace or an account: dates, sections, proofs and notes. */
@Serializable
data class InsightDeletion(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val days: Long = 0, val codeLength: Long = 0, val openSections: List<String> = emptyList(),
    val workspaces: Workspaces = Workspaces(), val deletion: Dates = Dates(),
    val settings: Settings = Settings(), val account: Account = Account(), val proof: Proof = Proof(),
    val stays: Stays = Stays(), val ways: Ways = Ways(), val notes: List<Note> = emptyList(),
    val note: NotePair = NotePair(), val closes: Closes = Closes(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Note(val id: String = "", val key: String = "", val date: Long? = null, val made: Long? = null)

    @Serializable
    data class ProofSend(val input: Map<String, String> = emptyMap(), val ready: Boolean = false)

    @Serializable
    data class CodeProof(val input: Map<String, String> = emptyMap(), val ready: Boolean = false, val short: Boolean = false)

    @Serializable
    data class Ready(val ready: Boolean = false)

    @Serializable
    data class OutOfReach(val none: Boolean = false, val one: Boolean = false)

    @Serializable
    data class Other(val count: Long = 0, val order: List<String> = emptyList())

    @Serializable
    data class Deletable(val count: Long = 0, val ids: List<String> = emptyList())

    @Serializable
    data class States(val open: String = "", val suspended: String = "", val deleting: String = "")

    @Serializable
    data class Workspaces(
        val opens: List<Boolean> = emptyList(), val outOfReach: OutOfReach = OutOfReach(),
        val other: Other = Other(), val deletable: Deletable = Deletable(), val states: States = States(),
    )

    @Serializable
    data class Dates(
        val due: Long = 0, val restorable: List<Boolean> = emptyList(),
        val banner: String = "", val late: String = "",
        val byYou: String? = null, val by: String? = null, val none: String? = null,
    )

    @Serializable
    data class Settings(
        val `open`: Boolean = false, val closed: Boolean = false, val frozen: Boolean = false,
        val kept: Boolean = false, val active: Boolean = false,
    )

    @Serializable
    data class Account(val text: String = "", val late: String = "", val none: String = "")

    @Serializable
    data class Proof(
        val email: String = "", val mac: String = "", val add: String = "",
        val password: String = "", val unknown: String = "", val code: CodeProof = CodeProof(),
        val passwordSend: ProofSend = ProofSend(), val macSend: Ready = Ready(), val addSend: Ready = Ready(),
    )

    @Serializable
    data class Stays(val key: String = "", val other: String = "")

    @Serializable
    data class Way(val people: String = "", val delete: String = "")

    @Serializable
    data class Ways(val onboarding: Way = Way(), val org: Way = Way())

    @Serializable
    data class NotePair(val deleting: String = "", val label: String = "")

    @Serializable
    data class Closes(val `with`: String = "", val empty: String = "", val unknown: String = "")
}

/** A host-computed summary of how a routine is drawn: runs, outcomes, pauses, the week and how often it runs. */
@Serializable
data class InsightRoutineView(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val busyRunsPerDay: Long = 0, val runCodes: List<String> = emptyList(),
    val states: States = States(), val pixels: Pixels = Pixels(), val outcomes: Outcomes = Outcomes(),
    val notification: Notification = Notification(), val target: Target = Target(),
    val fix: Fix = Fix(), val refetch: Refetch = Refetch(), val block: Block = Block(),
    val health: Health = Health(), val usage: UsageBundle = UsageBundle(),
    val perDay: PerDay = PerDay(), val busy: Busy = Busy(), val webhooks: Webhooks = Webhooks(),
    val cron: CronBundle = CronBundle(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Words(
        val key: String = "", val values: Map<String, String> = emptyMap(),
        val fallback: String? = null,
    )

    @Serializable
    data class Pixel(val status: String = "", val at: Long = 0, val weight: Long? = null)

    @Serializable
    data class Usage(val runs: Long = 0, val tokens: Long? = null, val costUsd: Double? = null)

    @Serializable
    data class Cron(
        val freq: String = "", val interval: Long = 0, val times: List<String> = emptyList(),
        val byWeekday: List<String> = emptyList(), val byMonth: List<Long> = emptyList(),
        val byMonthDay: List<Long> = emptyList(), val timezone: String = "",
    )

    @Serializable
    data class Stop(val usage: String = "", val running: String = "")

    @Serializable
    data class States(
        val atWork: List<Boolean> = emptyList(), val stoppable: List<Boolean> = emptyList(),
        val stop: Stop = Stop(), val continueOffered: List<Boolean> = emptyList(),
    )

    @Serializable
    data class Statuses(val reported: String? = null, val waiting: String? = null, val missed: String? = null)

    @Serializable
    data class Pixels(
        val count: Long = 0, val first: Pixel? = null, val last: Pixel? = null,
        val statuses: Statuses = Statuses(),
    )

    @Serializable
    data class Outcomes(
        val waiting: Words = Words(), val queued: Words = Words(), val stopped: Words = Words(),
        val provider: Words = Words(), val unknown: Words = Words(), val reported: Words = Words(),
        val atWork: Words = Words(), val atWorkNone: Words = Words(),
    )

    @Serializable
    data class Notification(
        val failed: Words? = null, val paused: Words? = null,
        val silentPause: Words? = null, val other: Words? = null,
    )

    @Serializable
    data class Target(val channel: String? = null, val dm: String? = null)

    @Serializable
    data class Fix(
        val add: String? = null, val noChannel: String? = null, val take: String? = null,
        val resume: String? = null, val archived: String? = null, val active: String? = null,
    )

    @Serializable
    data class Refetch(val soon: Long? = null, val past: Long? = null, val none: Long? = null)

    @Serializable
    data class Block(
        val forbidden: String? = null, val extraOff: String? = null,
        val extraUsed: String? = null, val allowed: String? = null,
    )

    @Serializable
    data class Health(val week: List<Words> = emptyList(), val empty: List<Words>? = null)

    @Serializable
    data class UsageBundle(
        val plan: Usage? = null, val api: Usage? = null,
        val hidden: Usage? = null, val none: Usage? = null,
    )

    @Serializable
    data class PerDay(val hourly: Long = 0, val daily: Long = 0, val cron: Long = 0, val once: Long = 0)

    @Serializable
    data class Busy(
        val named: Words? = null, val any: Words? = null, val quiet: Words? = null,
        val cloud: Words? = null, val none: Words? = null,
    )

    @Serializable
    data class Webhooks(
        val sentry: String? = null, val github: String? = null,
        val deploy: String? = null, val none: String? = null,
    )

    @Serializable
    data class CronBundle(
        val daily: Cron? = null, val weekly: Cron? = null, val monthly: Cron? = null,
        val yearly: Cron? = null, val hourly: Cron? = null, val none: Cron? = null,
    )
}

/** A host-computed summary of waiting for a computer that went offline: counts, notices, targets and cards. */
@Serializable
data class InsightMachineOutages(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val offlineCodes: List<String> = emptyList(), val moveErrors: List<String> = emptyList(),
    val brains: Map<String, String> = emptyMap(), val names: Names = Names(),
    val notice: Notice = Notice(), val counts: Counts = Counts(), val phrases: Phrases = Phrases(),
    val visible: Visible = Visible(), val waiting: Waiting = Waiting(),
    val needed: List<String> = emptyList(), val targets: Targets = Targets(),
    val keys: Keys = Keys(), val move: Move = Move(), val cards: Cards = Cards(),
    val waits: Waits = Waits(), val notices: Notices = Notices(), val meta: Meta? = null,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class NameParts(val first: String = "", val second: String? = null, val more: Long = 0)

    @Serializable
    data class Names(val first: NameParts = NameParts(), val none: NameParts = NameParts())

    @Serializable
    data class Notice(
        val machineId: String = "", val computer: String = "", val platform: String = "",
        val first: String = "", val second: String? = null, val more: Long = 0,
        val agentIds: List<String> = emptyList(), val tasks: Long = 0,
    )

    @Serializable
    data class Counts(val total: Long = 0, val tasks: Long = 0, val serverTasks: Long = 0, val idle: Long = 0)

    @Serializable
    data class Phrase(val kind: String = "", val count: Long = 0)

    @Serializable
    data class Phrases(
        val routines: Phrase? = null, val conversations: Phrase? = null,
        val tasks: Phrase? = null, val none: Phrase? = null,
    )

    @Serializable
    data class Visible(val count: Long = 0, val first: String? = null)

    @Serializable
    data class Waiting(val count: Long = 0, val agents: List<String> = emptyList())

    @Serializable
    data class Target(
        val key: String = "", val machineId: String = "", val name: String = "",
        val platform: String = "", val managed: Boolean = false, val online: Boolean = false,
        val brains: List<String> = emptyList(), val enabled: Boolean = false,
        val reason: String? = null, val missing: String? = null,
    )

    @Serializable
    data class Targets(
        val count: Long = 0, val enabled: Long = 0, val keys: List<String> = emptyList(),
        val first: Target? = null, val offline: Target? = null, val missing: Target? = null,
    )

    @Serializable
    data class Keys(val `default`: String? = null, val picked: String? = null, val kept: String? = null)

    @Serializable
    data class MoveCounts(
        val moved: Long = 0, val skipped: Long = 0, val resumed: Long = 0,
        val stillWaiting: Long = 0, val tone: String = "",
    )

    @Serializable
    data class Move(val mixed: MoveCounts = MoveCounts(), val clean: MoveCounts = MoveCounts())

    @Serializable
    data class Card(
        val kind: String = "", val machineId: String? = null, val computer: String? = null,
        val waiting: Boolean? = null, val maintenance: Boolean? = null,
    )

    @Serializable
    data class Cards(
        val waiting: Card = Card(), val moved: Card = Card(), val maintenance: Card = Card(),
        val back: Card = Card(), val unknown: Card = Card(),
    )

    @Serializable
    data class Waits(val offline: Boolean = false, val busy: Boolean = false, val none: Boolean = false)

    @Serializable
    data class Notices(val hidden: List<String> = emptyList(), val offline: Boolean = false, val busy: Boolean = false)

    @Serializable
    data class Meta(val brain: String = "", val code: String? = null, val machineId: String? = null)
}

/** A host-computed summary of what an approval would do, and a request as its review reads it. */
@Serializable
data class InsightApprovalReview(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val sqlPrefix: String = "", val productionKeys: List<String> = emptyList(),
    val actions: List<String> = emptyList(), val traits: List<String> = emptyList(),
    val kinds: Kinds = Kinds(), val sql: Sql = Sql(), val always: Always = Always(),
    val phase: Phase = Phase(), val ended: Ended = Ended(), val email: Mail = Mail(),
    val draft: Mail = Mail(), val text: Text = Text(), val target: Target = Target(),
    val place: String? = null, val card: Card = Card(), val detail: Detail = Detail(),
    val change: Change = Change(), val warning: WarningLine = WarningLine(),
    val steps: Steps = Steps(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Case(
        val action: String = "", val risk: String = "", val traits: List<String> = emptyList(),
        val effect: String? = null, val undo: String? = null,
        val warning: String? = null, val tone: String? = null,
    )

    @Serializable
    data class Kinds(
        val merge: Case = Case(), val deploy: Case = Case(), val delete: Case = Case(),
        val send: Case = Case(), val draft: Case = Case(), val read: Case = Case(),
        val widget: Case = Case(),
    )

    @Serializable
    data class Sql(val target: String? = null, val none: String? = null)

    @Serializable
    data class Always(val offered: Boolean = false, val decided: Boolean = false, val undeclared: Boolean = false)

    @Serializable
    data class Phase(
        val asking: String? = null, val scheduled: String? = null, val ran: String? = null,
        val lapsed: String? = null, val unapproved: String? = null,
        val canceled: String? = null, val none: String? = null,
    )

    @Serializable
    data class Ended(
        val pending: Long? = null, val decided: Long? = null, val expired: Long? = null,
        val lapsed: Long? = null, val canceled: Long? = null,
    )

    @Serializable
    data class Mail(val key: String = "", val to: String = "", val more: Long = 0)

    @Serializable
    data class Text(val key: String? = null, val text: String? = null)

    @Serializable
    data class Target(val repo: String? = null, val channel: String? = null, val none: String? = null)

    @Serializable
    data class Card(val marked: String? = null, val named: String? = null, val builtin: String? = null)

    @Serializable
    data class Detail(val connector: String = "", val email: String = "", val values: String = "")

    @Serializable
    data class Change(
        val kind: String? = null, val key: String? = null,
        val text: String? = null, val none: Change? = null,
    )

    @Serializable
    data class WarningLine(val warning: String? = null, val tone: String? = null)

    @Serializable
    data class Steps(val before: Long = 0, val after: Long = 0)
}

/** A host-computed summary of who answers for an agent, and many agents changed at once. */
@Serializable
data class InsightAgentOwners(
    val headline: String = "", val tone: String = "", val icon: String = "", val prefix: String = "",
    val owner: Owners = Owners(), val flags: Flags = Flags(), val values: Values = Values(),
    val patch: Patches = Patches(), val roleOf: RoleOf = RoleOf(), val roles: Roles = Roles(),
    val names: Names = Names(), val split: Split = Split(), val sectors: Sectors = Sectors(),
    val setups: Setups = Setups(), val inputs: Inputs = Inputs(), val outcome: Outcome = Outcome(),
    val said: Said = Said(), val toasts: Toasts = Toasts(), val back: Back = Back(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Kind(val kind: String = "", val id: String? = null)

    @Serializable
    data class Patch(val userId: String? = null, val roleId: String? = null)

    @Serializable
    data class Input(val ownerUserId: String? = null, val ownerRoleId: String? = null)

    @Serializable
    data class Owners(
        val role: Kind = Kind(), val person: Kind = Kind(),
        val none: Kind = Kind(), val empty: Kind = Kind(),
    )

    @Serializable
    data class Flags(
        val hasRole: Boolean = false, val hasEmpty: Boolean = false,
        val ownsAs: Boolean = false, val ownsOther: Boolean = false,
        val ownsMe: Boolean = false, val ownsName: Boolean = false, val ownsNoMe: Boolean = false,
    )

    @Serializable
    data class Values(val role: String = "", val person: String = "", val none: String = "")

    @Serializable
    data class Patches(val role: Patch = Patch(), val person: Patch = Patch(), val none: Patch = Patch())

    @Serializable
    data class RoleOf(val role: String? = null, val person: String? = null)

    @Serializable
    data class Roles(val kept: Long = 0, val ids: List<String> = emptyList())

    @Serializable
    data class Names(val role: String? = null, val person: String? = null, val none: String? = null)

    @Serializable
    data class Split(val can: Long = 0, val cannot: Long = 0)

    @Serializable
    data class Sectors(
        val count: Long = 0, val order: List<String> = emptyList(), val firstGroup: String? = null,
        val firstIndex: Long? = null, val ungrouped: Long = 0,
    )

    @Serializable
    data class Setups(val before: Long = 0, val groups: Long = 0, val firstCount: Long = 0)

    @Serializable
    data class Inputs(val role: Input = Input(), val person: Input = Input(), val none: Input = Input())

    @Serializable
    data class Outcome(val done: Long = 0, val partial: Long = 0, val failed: Long = 0, val strictFailed: Long = 0)

    @Serializable
    data class Said(
        val setKey: String = "", val noneKey: String = "", val count: Long = 0,
        val owner: String? = null, val onApi: Long? = null,
    )

    @Serializable
    data class Toasts(val clean: Long = 0, val split: Long = 0, val first: String = "", val hasError: Boolean = false)

    @Serializable
    data class Back(val type: String = "", val changes: Long = 0, val setups: Long = 0)
}

/** A host-computed summary of an agent's work in the lists and a thread's chip: states, lines and returns. */
@Serializable
data class InsightAgentWork(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val tickMs: Long = 0, val returnDayAfterMs: Long = 0, val returnsShown: Long = 0,
    val tones: Tones = Tones(), val states: List<String> = emptyList(), val line: Lines = Lines(),
    val times: Times = Times(), val text: String = "", val detail: Detail = Detail(),
    val handoff: Handoff = Handoff(), val live: Live? = null, val grammar: Grammar = Grammar(),
    val thread: Thread = Thread(), val returns: Returns = Returns(), val lineText: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Note(
        val key: String = "", val channel: String? = null, val name: String? = null,
        val context: String? = null, val at: Long? = null,
    )

    @Serializable
    data class Line(
        val text: String = "", val short: String = "", val time: String? = null,
        val tone: String = "", val place: Note? = null, val at: Long? = null,
    )

    @Serializable
    data class Tones(val working: String = "", val you: String = "", val neutral: String = "")

    @Serializable
    data class Lines(
        val working: Line = Line(), val elsewhere: Line? = null, val you: Line? = null,
        val queued: Line? = null, val later: Line? = null, val outage: Line? = null,
        val handing: Line? = null, val routine: Line? = null, val `private`: Line? = null,
        val none: Line? = null,
    )

    @Serializable
    data class Times(
        val minutes: String? = null, val hours: String? = null,
        val long: String? = null, val fresh: String? = null,
    )

    @Serializable
    data class Detail(
        val approval: Note? = null, val answer: Note? = null, val later: Note? = null,
        val routine: Note? = null, val `private`: Note? = null, val queued: Note? = null,
    )

    @Serializable
    data class Handoff(
        val same: String? = null, val other: String? = null,
        val working: String? = null, val none: String? = null,
    )

    @Serializable
    data class Live(val state: String = "", val channel: String? = null, val count: Long = 0)

    @Serializable
    data class Grammar(
        val ada: Boolean = false, val theo: Boolean = false,
        val iris: Boolean = false, val beatriz: Boolean = false,
    )

    @Serializable
    data class Thread(
        val needsYou: String? = null, val working: String? = null, val waiting: String? = null,
        val live: String? = null, val later: String? = null, val none: String? = null,
        val word: String = "", val tone: String = "",
    )

    @Serializable
    data class Returns(
        val here: Long = 0, val other: Long = 0, val faces: List<String> = emptyList(),
        val when: String = "", val whenLabel: String = "", val near: String = "",
        val today: String = "", val clock: String? = null, val clockNear: String? = null,
        val todayClock: String? = null, val held: String = "", val heldElse: String = "",
        val short: String = "", val at: String = "",
    )
}

/** A host-computed summary of the apps that can connect to this server: their cards, commands, links and configs. */
@Serializable
data class InsightAppClients(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val serverName: String = "", val tokenPlaceholder: String = "",
    val groups: List<String> = emptyList(), val clients: Clients = Clients(),
    val commands: Commands = Commands(), val links: Links = Links(), val files: Files = Files(),
    val configs: Configs = Configs(), val grokBot: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Clients(
        val total: Long = 0, val chat: Long = 0, val code: Long = 0, val other: Long = 0,
        val last: String = "", val chatNames: List<String> = emptyList(),
        val codeNames: List<String> = emptyList(),
    )

    @Serializable
    data class Commands(
        val claudeCode: String = "", val codex: String = "", val gemini: String = "",
        val cline: String = "", val copilotCli: String = "", val openclaw: String = "",
    )

    @Serializable
    data class Links(val cursor: String = "", val vscode: String = "", val goose: String = "")

    @Serializable
    data class Files(
        val codex: String = "", val goose: String = "",
        val hermes: String = "", val `continue`: String = "",
    )

    @Serializable
    data class Configs(
        val cursor: String = "", val vscode: String = "", val gemini: String = "",
        val devin: String = "", val jetbrains: String = "", val copilotIdes: String = "",
        val visualStudio: String = "", val zed: String = "", val warp: String = "",
        val opencode: String = "",
    )
}

/** A host-computed summary of one access model for everything an agent can use: resources, levels and the PUT body. */
@Serializable
data class InsightAccessLevels(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val levelList: List<String> = emptyList(), val areas: List<String> = emptyList(),
    val notInAll: List<String> = emptyList(), val filesOnly: String = "",
    val words: Words = Words(), val areasOf: AreasOf = AreasOf(), val resources: Resources = Resources(),
    val levels: Levels = Levels(), val shared: Shared = Shared(), val next: Next = Next(),
    val tools: Tools = Tools(), val asks: Asks = Asks(), val input: Input = Input(),
    val changed: Changed = Changed(), val classes: Classes = Classes(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Words(
        val sandboxRead: String = "", val driveRead: String = "",
        val write: String = "", val none: String = "",
    )

    @Serializable
    data class AreasOf(
        val drive: String = "", val memory: String = "",
        val artifacts: String = "", val none: String = "",
    )

    @Serializable
    data class Resources(
        val count: Long = 0, val connectors: Long = 0, val builtins: Long = 0,
        val first: String = "", val skillsLevel: String = "",
        val sandboxWhole: Boolean = false, val driveWhole: Boolean = false,
    )

    @Serializable
    data class Levels(
        val github: String = "", val drive: String = "", val calendar: String = "",
        val skills: String = "", val sandbox: String = "", val unknown: String = "",
    )

    @Serializable
    data class Shared(val same: String? = null, val differ: String? = null, val none: String? = null)

    @Serializable
    data class Next(
        val none: String = "", val read: String = "", val write: String = "",
        val custom: String = "", val offList: String = "",
    )

    @Serializable
    data class Tools(val read: Long = 0, val write: Long = 0, val custom: Long = 0, val none: Long = 0)

    @Serializable
    data class Asks(val read: Long = 0, val write: Long = 0)

    @Serializable
    data class Input(
        val scopes: Long = 0, val allow: Long = 0, val deny: Long = 0,
        val connectors: Long = 0, val all: Boolean = false,
    )

    @Serializable
    data class Changed(val all: Boolean = false, val scopes: Long = 0, val allow: Long = 0, val connectors: Long = 0)

    @Serializable
    data class Classes(val sensitive: String = "", val read: String = "", val write: String = "")
}

/** A host-computed summary of how fast an app runs where people use it: lag, heap, first rows and a launch's phases. */
@Serializable
data class InsightClientVitals(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val probeMs: Long = 0, val lagsKept: Long = 0, val suspendedMs: Long = 0,
    val returnWindowMs: Long = 0, val firstRowsWaitMs: Long = 0, val startupWindowMs: Long = 0,
    val platforms: List<String> = emptyList(), val lag: Lag = Lag(),
    val report: Report = Report(), val probe: Probe = Probe(), val marks: Marks = Marks(),
    val wait: Wait = Wait(), val presence: Presence = Presence(), val startup: Startup = Startup(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Lag(val p95: Long? = null, val max: Long? = null, val none: Long? = null)

    @Serializable
    data class Report(
        val heap: Long? = null, val noHeap: Long? = null, val noneHeap: Long? = null,
        val reconnects: Long? = null, val noReconnects: Long? = null, val reads: Long = 0,
    )

    @Serializable
    data class Probe(
        val counted: Long = 0, val due: Long = 0,
        val suspended: Long = 0, val suspendedDue: Long = 0,
    )

    @Serializable
    data class Marks(
        val inView: Long? = null, val kept: Long? = null, val launched: Long? = null,
        val rows: Long? = null, val rowsKept: Long? = null,
        val since: Long? = null, val sinceNone: Long? = null,
    )

    @Serializable
    data class Wait(
        val ready: Boolean = false, val early: Boolean = false, val pending: Boolean = false,
        val startup: Boolean = false, val waited: Boolean = false, val notWaited: Boolean = false,
        val windowOver: Boolean = false, val noWindow: Boolean = false,
        val skips: Boolean = false, val keeps: Boolean = false,
    )

    @Serializable
    data class Presence(
        val front: String = "", val parsed: String = "", val unknown: String = "",
        val probeFront: Boolean = false, val probeAway: Boolean = false,
        val returns: Boolean = false, val same: Boolean = false,
        val kept: String = "", val moved: String = "",
    )

    @Serializable
    data class Startup(
        val measured: List<String> = emptyList(), val empty: List<String> = emptyList(),
        val warm: Boolean? = null, val snapshotHit: Boolean? = null,
        val requests: Long? = null, val bundleMs: Long? = null, val readyMs: Long? = null,
    )
}

/** A host-computed summary of an agent's computer as one entry and one dialog: states, causes and stages. */
@Serializable
data class InsightComputerEntry(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val workspaceKind: String = "", val phases: List<String> = emptyList(),
    val entry: Map<String, String> = emptyMap(), val eta: Long? = null,
    val cause: String = "", val browserOff: String = "",
    val asksMe: Boolean = false, val asksOther: Boolean = false,
    val buttons: Buttons = Buttons(), val kinds: Kinds = Kinds(),
    val portraits: Portraits = Portraits(), val setup: Setup = Setup(),
    val surface: Surface = Surface(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Buttons(val help: String = "", val choose: String = "", val open: String = "")

    @Serializable
    data class Kinds(
        val cloud: String = "", val managed: String = "", val mac: String = "",
        val windows: String = "", val linux: String = "",
    )

    @Serializable
    data class Portraits(
        val held: String = "", val preparing: String = "",
        val offline: String = "", val online: String = "",
    )

    @Serializable
    data class Setup(val pending: Boolean = false, val ready: Boolean = false)

    @Serializable
    data class Surface(
        val held: String = "", val preparing: String = "", val driving: String = "",
        val offline: String = "", val available: String = "", val page: String = "",
    )
}

/** A host-computed summary of skills brought from a link: picks, hidden repositories, updates and their views. */
@Serializable
data class InsightSkillLinks(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val filesShown: Long = 0, val toasts: List<List<String>> = emptyList(),
    val picks: Picks = Picks(), val link: Link = Link(), val hidden: Hidden? = null,
    val missing: Missing? = null, val repos: Repos = Repos(), val update: Update = Update(),
    val views: List<View> = emptyList(), val changes: List<String> = emptyList(),
    val give: List<Long> = emptyList(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Picks(
        val one: List<String> = emptyList(), val all: List<String> = emptyList(),
        val off: List<String> = emptyList(), val count: Long = 0,
    )

    @Serializable
    data class Link(val repo: String = "", val owner: String = "", val none: String = "")

    @Serializable
    data class Hidden(
        val repo: String = "", val connection: String = "", val app: Boolean = false,
        val connect: Boolean = false, val askAccess: Boolean = false,
    )

    @Serializable
    data class Missing(val repo: String = "")

    @Serializable
    data class Repos(val all: Long = 0, val loja: List<String> = emptyList(), val none: List<String> = emptyList())

    @Serializable
    data class Kept(val edited: Boolean = false)

    @Serializable
    data class Update(
        val relights: Boolean = false, val other: Boolean = false,
        val waiting: String? = null, val kept: Kept? = null,
    )

    @Serializable
    data class Text(val body: String = "", val description: String = "")

    @Serializable
    data class View(val id: String = "", val before: Text = Text(), val after: Text = Text())
}

/** A host-computed summary of an audit row read as the apps draw it. */
@Serializable
data class InsightAuditRows(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val actions: Actions = Actions(), val shows: List<String> = emptyList(), val hidden: String = "",
    val row: Row = Row(), val behind: Beings = Beings(), val outcomes: Outcomes = Outcomes(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Actions(
        val tool: String = "", val read: String = "",
        val replied: String = "", val disclosed: String = "",
    )

    @Serializable
    data class Row(
        val `operator`: Boolean = false, val disclosed: Boolean = false,
        val said: String? = null, val quietSaid: String? = null, val hint: String? = null,
        val `where`: String? = null, val dm: String? = null, val routine: String? = null,
    )

    @Serializable
    data class Behind(val kind: String = "", val name: String? = null)

    @Serializable
    data class Beings(val routine: Behind? = null, val person: Behind? = null, val none: Behind? = null)

    @Serializable
    data class Outcome(val mood: String = "", val mark: String = "", val key: String = "")

    @Serializable
    data class Outcomes(
        val refused: Outcome? = null, val approved: Outcome? = null, val decided: Outcome? = null,
        val none: Outcome? = null, val reason: String = "", val reasonOther: String = "",
    )
}

/** A host-computed summary of context and field limits, lists split by owner, and retries of a busy read. */
@Serializable
data class InsightListsLimits(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val context: Context = Context(), val fields: Fields = Fields(), val owners: Owners = Owners(),
    val retry: Retry = Retry(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Auto(val claude: Long? = null, val codex: Long? = null, val agent: Long? = null)

    @Serializable
    data class IsLimit(val yes: Boolean = false, val no: Boolean = false)

    @Serializable
    data class Context(
        val limits: List<Long> = emptyList(), val sizes: List<String> = emptyList(),
        val under400: List<Long> = emptyList(), val under100: List<Long> = emptyList(),
        val within: Long = 0, val withinNone: Long = 0, val auto: Auto = Auto(),
        val choicesWindow: List<Long> = emptyList(), val choicesPlan: List<Long> = emptyList(),
        val choicesNone: List<Long> = emptyList(), val isLimit: IsLimit = IsLimit(),
    )

    @Serializable
    data class Fields(val instructions: Long? = null, val memory: Long? = null, val unknown: Long? = null)

    @Serializable
    data class Scope(val team: String = "", val mine: String = "", val theirs: String = "", val empty: String = "")

    @Serializable
    data class Split(
        val team: List<String> = emptyList(), val mine: List<String> = emptyList(),
        val others: List<String> = emptyList(),
    )

    @Serializable
    data class Tabs(val one: Boolean = false, val many: Boolean = false, val personal: Boolean = false)

    @Serializable
    data class Tab(
        val hidden: String = "", val picked: String = "", val manager: String = "",
        val member: String = "", val empty: String = "",
    )

    @Serializable
    data class Owners(val scope: Scope = Scope(), val split: Split = Split(), val tabs: Tabs = Tabs(), val tab: Tab = Tab())

    @Serializable
    data class Retry(
        val busy: Boolean = false, val busyOut: Boolean = false, val proxy: Boolean = false,
        val proxyOut: Boolean = false, val offline: Boolean = false, val refused: Boolean = false,
        val otherwise: Boolean = false, val delayBusy: Long = 0, val delayProxy: Long = 0,
        val delayCapped: Long = 0,
    )
}

/** A host-computed summary of connected computers: device codes, commands, folders, disks and pauses. */
@Serializable
data class InsightMachineSetup(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val codes: Codes = Codes(), val location: Location = Location(), val commands: Commands = Commands(),
    val limits: Limits = Limits(), val folders: Folders = Folders(),
    val storage: Storage? = null, val noStorage: Storage? = null,
    val paused: Paused = Paused(), val until: Until = Until(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Codes(val normalized: String = "", val formatted: String = "", val shortCode: String = "")

    @Serializable
    data class Location(
        val `object`: String? = null, val text: String? = null,
        val none: String? = null, val absent: String? = null,
    )

    @Serializable
    data class Commands(
        val pair: String = "", val install: String = "", val allow: String = "",
        val allowPlain: String = "", val quoted: String = "", val plain: String = "",
    )

    @Serializable
    data class Limits(
        val mac: Boolean = false, val windows: Boolean = false, val linux: Boolean = false,
        val tools: List<String> = emptyList(), val brain: String = "", val codex: String = "",
    )

    @Serializable
    data class Folders(
        val name: String = "", val root: String = "",
        val ofAgent: List<String> = emptyList(), val other: List<String> = emptyList(),
    )

    @Serializable
    data class StoragePart(
        val key: String = "", val gb: Double = 0.0, val light: String = "", val dark: String = "",
    )

    @Serializable
    data class Storage(
        val sizeGb: Double = 0.0, val usedGb: Double = 0.0, val freeGb: Double = 0.0,
        val full: Boolean = false, val parts: List<StoragePart> = emptyList(),
    )

    @Serializable
    data class Paused(
        val now: Boolean = false, val later: Boolean = false, val manual: Boolean = false,
        val off: Boolean = false, val none: Boolean = false,
    )

    @Serializable
    data class Until(val hour: Long? = null, val tomorrow: Long? = null, val manual: Long? = null)
}

/** A host-computed summary of a failure read by what the apps can do about it. */
@Serializable
data class InsightErrorFacts(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val unreachable: List<Long> = emptyList(), val continueErrors: List<String> = emptyList(),
    val fixScreen: List<List<String>> = emptyList(), val proxy: Proxy = Proxy(),
    val code: Code = Code(), val flagged: Flagged = Flagged(), val canContinue: CanContinue = CanContinue(),
    val email: Email = Email(), val send: Send = Send(), val voice: Voice = Voice(),
    val answer: Answer = Answer(), val session: Session = Session(), val textOnly: TextOnly = TextOnly(),
    val fix: Fix = Fix(), val words: Words = Words(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Proxy(val unreachable: Boolean = false, val refused: Boolean = false)

    @Serializable
    data class Code(val unreachable: String? = null, val none: String? = null)

    @Serializable
    data class Flagged(val fraud: String? = null, val other: String? = null, val ended: String? = null)

    @Serializable
    data class CanContinue(val busy: Boolean = false, val other: Boolean = false)

    @Serializable
    data class Email(
        val address: String? = null, val code: String? = null, val wait: String? = null,
        val other: String? = null, val none: String? = null,
    )

    @Serializable
    data class Send(
        val kept: String? = null, val offline: String? = null, val edit: Boolean = false,
        val waits: Boolean = false, val waitsProxy: Boolean = false, val fails: Boolean = false,
    )

    @Serializable
    data class Voice(val retry: Boolean = false, val limit: Boolean = false, val refused: Boolean = false)

    @Serializable
    data class Answer(val offline: Boolean = false, val proxy: Boolean = false, val refused: Boolean = false)

    @Serializable
    data class Session(val ended: Boolean = false, val gone: Boolean = false)

    @Serializable
    data class TextOnly(val yes: String? = null, val no: String? = null)

    @Serializable
    data class Fix(
        val model: String? = null, val modelOther: String? = null, val account: String? = null,
        val key: String? = null, val keyOther: String? = null, val none: String? = null,
    )

    @Serializable
    data class Words(
        val reason: String? = null, val code: String? = null,
        val dotted: String? = null, val none: String? = null,
    )
}

/** A host-computed summary of an approval's own details: reads, a letter, values, who decides and how it ended. */
@Serializable
data class InsightApprovalWords(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val reads: Reads = Reads(), val letter: Letter? = null, val noLetter: Letter? = null,
    val values: List<List<String>> = emptyList(), val long: Long = 0, val vault: Vault = Vault(),
    val split: Split = Split(), val owner: Owners = Owners(), val waits: Waits = Waits(),
    val deciding: Deciding = Deciding(), val requester: Requester = Requester(),
    val outcome: Outcome = Outcome(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Letter(
        val subject: String = "", val body: String = "", val to: String = "",
        val reply: Boolean = false, val toKey: String = "",
    )

    @Serializable
    data class Owner(val userId: String? = null, val roleId: String? = null)

    @Serializable
    data class Reads(val scope: Boolean = false, val write: Boolean = false)

    @Serializable
    data class Vault(val key: String? = null, val app: String? = null, val empty: String? = null)

    @Serializable
    data class Split(val apps: List<String> = emptyList(), val keys: List<String> = emptyList())

    @Serializable
    data class Owners(val own: Owner = Owner(), val agent: Owner = Owner(), val none: Owner = Owner())

    @Serializable
    data class Waits(val asked: String? = null, val owner: String? = null, val group: String? = null)

    @Serializable
    data class Deciding(
        val plain: List<String> = emptyList(), val profile: List<String> = emptyList(),
        val permission: List<String> = emptyList(),
    )

    @Serializable
    data class Requester(val yes: Boolean = false, val no: Boolean = false)

    @Serializable
    data class Outcome(
        val covering: String = "", val mine: String = "", val superseded: String = "",
        val expired: String = "", val plain: String = "",
    )
}

/** A host-computed summary of usage pauses near a plan or budget limit, and a workspace's own limits. */
@Serializable
data class InsightUsageLimits(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val constants: Constants = Constants(), val pause: Pause? = null, val made: Pause? = null,
    val canContinue: CanContinue = CanContinue(), val wait: Wait? = null, val old: Wait? = null,
    val fix: Fix = Fix(), val accept: Accept = Accept(), val closed: ClosedNote = ClosedNote(),
    val plan: PlanNote = PlanNote(), val members: Members = Members(), val refusal: Refusal = Refusal(),
    val storage: Storage = Storage(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Pause(
        val kind: String = "", val state: String = "", val runId: String? = null,
        val agentId: String = "", val forUserId: String? = null, val source: String = "",
        val percent: Long = 0, val window: String? = null, val plan: String = "",
        val resetsAt: String? = null, val continuedByUserId: String? = null,
        val continuedAt: String? = null,
    )

    @Serializable
    data class Closed(
        val reason: String = "", val whoName: String? = null,
        val askers: List<String> = emptyList(), val at: Long = 0,
    )

    @Serializable
    data class Wait(
        val runId: String = "", val count: Long = 0, val canceled: Boolean = false,
        val ended: Boolean = false, val closed: Closed? = null, val continuedByUserId: String? = null,
    )

    @Serializable
    data class Level(val used: Long = 0, val limit: Long = 0, val level: String = "")

    @Serializable
    data class Constants(val answerAnyway: Long = 0, val storageNear: Double = 0.0, val platformCap: String = "")

    @Serializable
    data class CanContinue(val admin: Boolean = false, val forMe: Boolean = false, val owner: Boolean = false, val other: Boolean = false)

    @Serializable
    data class Fix(
        val budget: String? = null, val budgetOwner: String? = null, val model: String? = null,
        val modelOther: String? = null, val plan: String? = null, val none: String? = null,
    )

    @Serializable
    data class Accept(val recent: Boolean = false, val old: Boolean = false)

    @Serializable
    data class ClosedNote(
        val key: String = "", val admin: Boolean = false, val asker: Boolean = false,
        val other: Boolean = false, val owner: Boolean = false,
    )

    @Serializable
    data class PlanNote(val limit: Boolean = false, val other: Boolean = false, val none: Boolean = false)

    @Serializable
    data class Members(
        val full: List<Long>? = null, val room: List<Long>? = null,
        val key: String = "", val one: String = "",
    )

    @Serializable
    data class Refusal(
        val members: String? = null, val tooLong: String? = null, val storage: String? = null,
        val daily: String? = null, val other: String? = null, val missing: String? = null,
    )

    @Serializable
    data class Storage(val level: Level? = null, val own: Level? = null)
}

/** A host-computed summary of the composer: channel references, drafts kept on the device and folds of long messages. */
@Serializable
data class InsightChatComposer(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val pickLimit: Long = 0, val draftTtl: Long = 0, val maxDrafts: Long = 0,
    val talkLines: TalkLines = TalkLines(), val parts: List<Part> = emptyList(),
    val refs: Map<String, String> = emptyMap(),
    val resolved: Resolved? = null, val renamed: Resolved? = null, val unknown: Resolved? = null,
    val options: List<Channel> = emptyList(), val query: Query? = null, val queryNone: Query? = null,
    val inserted: Inserted = Inserted(), val drafts: Drafts = Drafts(), val talks: Talks = Talks(),
    val fold: Fold? = null, val short: Fold? = null, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Channel(val id: String = "", val name: String = "", val isMember: Boolean = false)

    @Serializable
    data class Part(val text: String = "", val name: String? = null)

    @Serializable
    data class Resolved(val id: String = "", val known: Channel? = null)

    @Serializable
    data class Draft(val text: String = "", val at: Long = 0)

    @Serializable
    data class Query(val start: Long = 0, val query: String = "")

    @Serializable
    data class Inserted(val text: String = "", val caret: Long = 0)

    @Serializable
    data class Drafts(
        val key: String = "", val thread: String = "", val refreshed: Draft? = null,
        val blanked: List<String> = emptyList(), val read: List<String> = emptyList(),
    )

    @Serializable
    data class Talks(
        val answers: Boolean = false, val opens: Boolean = false, val selfTalk: Boolean = false,
        val person: Boolean = false, val joined: Boolean = false, val plain: Boolean = false,
    )

    @Serializable
    data class Fold(val lead: String = "", val more: Long = 0)

    @Serializable
    data class TalkLines(val web: Long = 0, val phone: Long = 0)
}

/** A host-computed summary of the chat timeline's small decisions and why a message didn't wake an agent it named. */
@Serializable
data class InsightChatReach(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val window: Long = 0, val bottomPx: Double = 0.0,
    val topics: List<String> = emptyList(), val usage: ChatUsage? = null,
    val noUsage: Map<String, String>? = null, val motion: Motion = Motion(),
    val runs: Runs = Runs(), val bottom: Bottom = Bottom(), val screen: Screen = Screen(),
    val keys: Keys = Keys(), val topicsOf: Topics = Topics(),
    val suggestions: List<String> = emptyList(), val reach: List<ReachEntry> = emptyList(),
    val handoffs: List<String> = emptyList(), val byAccess: List<Boolean> = emptyList(),
    val warnings: List<String> = emptyList(), val own: List<String> = emptyList(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class ChatUsage(
        val model: String = "", val input: Long = 0, val output: Long = 0,
        val line: Line = Line(),
    ) {
        @Serializable
        data class Line(val model: String = "", val tokens: Long = 0)
    }

    @Serializable
    data class ReachEntry(
        val agentId: String = "", val handle: String = "", val reason: String = "",
        val consultationId: String? = null, val outside: Boolean = false,
        val keptPrivate: Boolean = false, val noAi: Boolean = false,
        val routinePost: Boolean = false, val userId: String? = null,
        val key: String = "", val opens: Boolean = false,
    )

    @Serializable
    data class Motion(val fresh: Boolean = false, val old: Boolean = false, val loaded: Boolean = false)

    @Serializable
    data class Runs(
        val solo: String = "", val start: String = "", val mid: String = "",
        val end: String = "", val cut: String = "",
    )

    @Serializable
    data class Bottom(val near: Boolean = false, val far: Boolean = false)

    @Serializable
    data class Screen(val above: Boolean = false, val not: Boolean = false)

    @Serializable
    data class Keys(
        val up: Boolean = false, val page: Boolean = false, val space: Boolean = false,
        val plainSpace: Boolean = false, val down: Boolean = false,
    )

    @Serializable
    data class Topics(
        val dev: String = "", val support: String = "", val marketing: String = "",
        val data: String = "", val product: String = "", val general: String = "",
        val none: String = "",
    )
}

/** A host-computed summary of the workspace's storage services and the scope grants agents may be given. */
@Serializable
data class InsightStorageScopes(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val providers: List<String> = emptyList(), val regions: Long = 0,
    val fields: Fields = Fields(), val inputs: Inputs = Inputs(), val missing: Missing = Missing(),
    val region: String = "", val none: String = "", val form: Form = Form(),
    val policy: String = "", val brand: String = "", val key: String = "", val scopeKey: String = "",
    val groups: List<Group> = emptyList(), val summary: Summary = Summary(),
    val custom: List<ScopeRowView> = emptyList(), val line: String = "",
    val summaryLine: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class S3Input(
        val provider: String = "", val endpoint: String = "", val region: String = "",
        val bucket: String = "", val prefix: String? = null, val pathStyle: Boolean = false,
        val accessKeyId: String? = null, val secretAccessKey: String? = null,
    )

    @Serializable
    data class ScopeRowView(val key: String = "", val label: String = "", val sensitive: Boolean = false)

    @Serializable
    data class Group(
        val id: String = "", val name: String = "", val note: String = "",
        val scopes: List<ScopeRowView> = emptyList(),
    )

    @Serializable
    data class SummaryRow(
        val id: String = "", val name: String = "", val granted: String = "",
        val gated: List<String> = emptyList(),
    )

    @Serializable
    data class Summary(
        val rows: List<SummaryRow> = emptyList(), val total: Long = 0,
        val granted: Long = 0, val connectors: Long = 0,
    )

    @Serializable
    data class Fields(val r2: List<String>? = null, val other: List<String>? = null)

    @Serializable
    data class Inputs(
        val r2: S3Input = S3Input(), val b2: S3Input = S3Input(),
        val s3: S3Input = S3Input(), val other: S3Input = S3Input(),
    )

    @Serializable
    data class Missing(
        val r2: List<String> = emptyList(), val saved: List<String> = emptyList(),
        val s3: List<String> = emptyList(),
    )

    @Serializable
    data class Form(
        val endpoint: String = "", val prefix: String = "",
        val keys: String = "", val empty: String = "",
    )
}

/** A host-computed summary of the events an agent's conversation got: notice cards, joins, reports and stopped runs. */
@Serializable
data class InsightChatNotices(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kinds: List<String> = emptyList(), val agentOnly: List<String> = emptyList(),
    val notice: Notice? = null, val talker: Notice? = null,
    val quiet: Boolean = false, val event: Boolean = false, val returnLine: Boolean = false,
    val talkerReply: Boolean = false, val waited: Boolean = false,
    val routine: String? = null, val handle: String? = null, val skipped: List<String>? = null,
    val join: Join? = null, val github: GitHub = GitHub(),
    val settled: List<String> = emptyList(), val answered: List<String> = emptyList(),
    val answeredNotice: Boolean = false, val report: String? = null, val stopped: Stopped? = null,
    val stopper: Stoppers = Stoppers(), val names: Names = Names(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Notice(
        val kind: String = "", val text: String = "", val from: String? = null,
        val refs: Map<String, String> = emptyMap(),
    )

    @Serializable
    data class Member(val kind: String = "", val id: String = "")

    @Serializable
    data class Join(
        val kind: String = "", val members: List<Member> = emptyList(),
        val byUserId: String? = null,
    )

    @Serializable
    data class Stopped(
        val runId: String = "", val byUserId: String = "", val byName: String = "",
        val byAgentId: String? = null, val byAgentName: String = "", val label: String = "",
        val was: String = "", val reason: String? = null,
    )

    @Serializable
    data class Stopper(val kind: String = "", val agentId: String? = null, val userId: String? = null)

    @Serializable
    data class GitHub(val comment: String = "", val merged: String = "", val review: String = "", val other: String = "")

    @Serializable
    data class Stoppers(
        val agent: Stopper? = null, val you: Stopper? = null,
        val person: Stopper? = null, val none: Stopper? = null,
    )

    @Serializable
    data class Names(val agent: String? = null, val person: String? = null, val you: String? = null)
}

/** A host-computed summary of the app as a person sees it: its icon choices and the screens a card opens. */
@Serializable
data class InsightAppShell(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val icons: List<String> = emptyList(), val defaultIcon: String = "", val phoneIcon: String = "",
    val made: Made = Made(), val madeId: String = "",
    val parsed: MadeIcon? = null, val leaningAccessory: MadeIcon? = null,
    val facingAccessory: Boolean = false, val bad: Bad = Bad(), val names: Names = Names(),
    val pages: List<Page> = emptyList(), val page: Page? = null, val missing: Page? = null,
    val app: Checks = Checks(), val paths: Paths = Paths(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class MadeIcon(val sky: String = "", val color: String = "", val look: String = "", val pose: String = "")

    @Serializable
    data class Page(
        val id: String = "", val web: String = "", val phone: String? = null,
        val may: String? = null, val label: String = "",
    )

    @Serializable
    data class Made(
        val skies: List<String> = emptyList(), val expressions: List<String> = emptyList(),
        val poses: List<String> = emptyList(), val faces: List<String> = emptyList(),
        val accessories: List<String> = emptyList(), val looks: List<String> = emptyList(),
        @kotlinx.serialization.SerialName("default") val primary: MadeIcon = MadeIcon(),
        val count: Long = 0, val first: MadeIcon? = null, val last: MadeIcon? = null,
    )

    @Serializable
    data class Bad(
        val prefix: MadeIcon? = null, val sky: MadeIcon? = null,
        val look: MadeIcon? = null, val extra: MadeIcon? = null,
    )

    @Serializable
    data class Names(val night: String = "", val phone: String = "")

    @Serializable
    data class Checks(val yes: Boolean = false, val no: Boolean = false)

    @Serializable
    data class Paths(
        val agent: String? = null, val channel: String? = null, val missingAgent: String? = null,
        val plain: String? = null, val none: String? = null,
    )
}

/** A host-computed summary of a workspace's standing and plan: holds, the paid return, the offer and its discount. */
@Serializable
data class InsightBillingPlans(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val holds: List<String> = emptyList(), val periods: List<String> = emptyList(),
    val standing: Standing = Standing(), val move: List<String> = emptyList(),
    val paid: Paid = Paid(), val line: Lines = Lines(), val room: Rooms = Rooms(),
    val computer: Computer = Computer(), val held: Held = Held(),
    val offer: Offer? = null, val alone: Offer? = null, val discount: Discount? = null,
    val none: Offer? = null, val lineText: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Line(val key: String = "", val plan: String? = null)

    @Serializable
    data class Room(val key: String = "", val people: Long? = null, val files: String? = null)

    @Serializable
    data class Offer(val key: String = "", val name: String = "", val price: String? = null, val people: Long? = null)

    @Serializable
    data class Discount(val percent: Long = 0, val months: Long = 0, val price: String = "")

    @Serializable
    data class Standing(
        val active: Boolean = false, val none: Boolean = false, val held: Boolean = false,
        val payment: String? = null, val unknown: String? = null, val activeHold: String? = null,
    )

    @Serializable
    data class Paid(val isPaid: Boolean = false, val plan: String? = null, val period: String? = null, val notPaid: Boolean = false)

    @Serializable
    data class Lines(val on: Line = Line(), val month: Line = Line(), val year: Line = Line(), val plan: Line = Line())

    @Serializable
    data class Rooms(val both: Room? = null, val own: Room? = null, val none: Room? = null, val people: Room? = null)

    @Serializable
    data class Computer(val on: String = "", val startingTold: String = "", val starting: String = "")

    @Serializable
    data class Held(
        val turnedOn: Boolean = false, val after: List<String> = emptyList(),
        val silently: Boolean = false, val none: List<String> = emptyList(),
        val firstLook: Boolean = false,
    )
}

/** A host-computed summary of a message's fenced blocks: a chart's data and a code block's language and tokens. */
@Serializable
data class InsightFencedBlocks(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val maxPoints: Long = 0, val maxSeries: Long = 0,
    val chart: Chart = Chart(), val bars: List<List<BarSegment>> = emptyList(),
    val point: String = "", val shares: List<Double> = emptyList(),
    val table: Table = Table(), val value: Values = Values(), val number: Kpi = Kpi(),
    val code: Code = Code(), val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Series(val name: String = "", val values: List<Double> = emptyList())

    @Serializable
    data class Chart(
        val kind: String = "", val title: String = "", val labels: List<String> = emptyList(),
        val series: List<Series> = emptyList(), val unit: String? = null,
        val stacked: Boolean = false, val vertical: Boolean = false,
    )

    @Serializable
    data class BarSegment(
        val series: Long = 0, val value: Double = 0.0, val from: Double = 0.0,
        val to: Double = 0.0, val end: Boolean = false,
    )

    @Serializable
    data class Table(val header: List<String> = emptyList(), val rows: List<List<String>> = emptyList())

    @Serializable
    data class Token(val kind: String = "", val text: String = "")

    @Serializable
    data class Values(val percent: String = "", val money: String = "", val ms: String = "", val plain: String = "")

    @Serializable
    data class Kpi(val value: Double? = null, val delta: String? = null, val unit: String? = null)

    @Serializable
    data class Code(
        val label: String = "", val unknown: String = "", val path: String = "",
        val noPath: String = "", val json: String = "", val isJson: Boolean = false,
        val lines: List<List<Token>> = emptyList(), val diff: List<Token> = emptyList(),
        val removed: List<Token> = emptyList(), val plain: List<List<Token>> = emptyList(),
    )
}

/** A host-computed summary of live blocks: what a page may say, a poll, the shared state and reconnect waits. */
@Serializable
data class InsightLiveBlocks(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val viewport: String = "", val settle: Long = 0,
    val events: Events = Events(), val poll: Polls = Polls(), val state: Shared = Shared(),
    val backoff: Backoff = Backoff(), val boot: Boot = Boot(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Event(
        val type: String = "", val height: Long? = null, val used: Boolean? = null,
        val name: String? = null, val options: List<String>? = null, val text: String? = null,
        val label: String? = null, val ready: Boolean? = null, val hint: String? = null,
        val message: String? = null,
    )

    @Serializable
    data class Events(
        val ready: Event? = null, val height: Event? = null, val draft: Event? = null,
        val draw: Event? = null, val foreign: Event? = null,
        val notJson: Boolean = false, val drawUnused: Boolean = false,
    )

    @Serializable
    data class Tally(val option: Long = 0, val label: String = "", val voters: List<String> = emptyList(), val share: Double = 0.0)

    @Serializable
    data class Polls(
        val options: List<String> = emptyList(), val tallies: List<Tally> = emptyList(),
        val answered: Long = 0, val open: Boolean = false, val closed: Boolean = false,
        val toggled: List<Long> = emptyList(), val multiple: List<Long> = emptyList(),
        val removed: List<Long> = emptyList(),
    )

    @Serializable
    data class Shared(val changesKeys: List<String> = emptyList(), val pageKeys: List<String> = emptyList())

    @Serializable
    data class Backoff(
        val step0: Long = 0, val step4: Long = 0, val capped: Long = 0, val delay: Long = 0,
        val hinted: Long = 0, val reason: String = "", val parsed: Long? = null,
        val none: Long? = null, val healthy: Long = 0,
    )

    @Serializable
    data class Boot(val script: String = "", val escaped: Boolean = false)
}

/** A host-computed summary of artifact kinds, patches, tables and file names. */
@Serializable
data class InsightArtifacts(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kinds: List<String> = emptyList(), val cards: List<String> = emptyList(),
    val icons: List<Icon> = emptyList(), val shown: Shown = Shown(), val text: Texts = Texts(),
    val shownFiles: ShownFiles = ShownFiles(), val refs: List<Ref> = emptyList(),
    val patch: Patch = Patch(), val csv: String = "", val sorted: List<String> = emptyList(),
    val descending: List<String> = emptyList(), val names: Names = Names(), val start: String = "",
    val preview: List<String> = emptyList(), val delimited: List<List<String>> = emptyList(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Ref(val id: String = "", val kind: String = "", val version: Long? = null, val deleted: Boolean = false)

    @Serializable
    data class PatchLine(val kind: String = "", val text: String = "", val old: Long? = null, val new: Long? = null)

    @Serializable
    data class SideCell(val n: Long = 0, val text: String = "", val kind: String = "")

    @Serializable
    data class SideRow(val hunk: String? = null, val left: SideCell? = null, val right: SideCell? = null)

    @Serializable
    data class Patch(
        val counts: Counts = Counts(), val lines: List<PatchLine> = emptyList(),
        val side: List<SideRow> = emptyList(),
    ) {
        @Serializable
        data class Counts(val added: Long = 0, val removed: Long = 0)
    }

    @Serializable
    data class Texts(val document: String? = null, val file: String? = null, val table: String? = null)

    @Serializable
    data class Shown(val files: Long = 0, val videos: Long = 0)

    @Serializable
    data class ShownFiles(val five: Long = 0, val six: Long = 0, val seven: Long = 0)

    @Serializable
    data class Names(val document: String = "", val table: String = "", val file: String = "", val empty: String = "")

    @Serializable
    data class Icon(val kind: String = "", val icon: String = "")
}

/** A host-computed summary of one approval card: its requests, the line, the runs and the phases. */
@Serializable
data class InsightApprovalCard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val reasonMax: Long = 0, val timing: Timing = Timing(), val card: List<String> = emptyList(),
    val scope: Scope = Scope(), val byAgent: List<AgentGroup> = emptyList(),
    val deadline: Long? = null, val cards: List<List<String>> = emptyList(),
    val line: List<Place> = emptyList(), val ownWords: OwnWords = OwnWords(),
    val always: List<String> = emptyList(), val alwaysAlso: List<String> = emptyList(),
    val runs: List<List<String>> = emptyList(), val runKeys: List<String> = emptyList(),
    val digest: Digest = Digest(), val phases: Phases = Phases(), val ahead: Ahead = Ahead(),
    val statuses: Statuses = Statuses(), val escaped: Escaped = Escaped(), val words: Words = Words(),
    val lineText: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Place(
        val id: String = "", val position: Long = 0, val count: Long = 0,
        val waitsOn: String? = null, val waitsOnAt: Long? = null, val freeSince: Long? = null,
    )

    @Serializable
    data class DigestRow(
        val id: String = "", val title: String = "", val agentId: String = "",
        val count: Long = 0, val detail: String = "",
    )

    @Serializable
    data class Timing(val running: Long = 0, val stale: Long = 0, val digestRows: Long = 0)

    @Serializable
    data class Scope(val ids: List<String> = emptyList(), val waiting: Long = 0, val blocked: Long = 0)

    @Serializable
    data class AgentGroup(val agentId: String = "", val ids: List<String> = emptyList())

    @Serializable
    data class OwnWords(val why: String? = null, val origin: String? = null)

    @Serializable
    data class Digest(
        val routine: List<String> = emptyList(), val rows: List<DigestRow> = emptyList(),
        val hidden: Long = 0, val folds: Boolean = false,
    )

    @Serializable
    data class Phases(
        val waiting: String = "", val queued: String = "", val running: String = "",
        val ahead: String = "", val late: String = "", val cancelled: String = "",
    )

    @Serializable
    data class Ahead(
        val asking: String? = null, val scheduled: String? = null,
        val lapsed: String? = null, val unapproved: String? = null,
    )

    @Serializable
    data class Statuses(val done: String? = null, val queued: String? = null, val waiting: String? = null)

    @Serializable
    data class Escaped(val late: String = "", val open: String = "")

    @Serializable
    data class Words(val third: String? = null)
}

/** A host-computed summary of the phone's task manager: rows, sections, an agent's tasks and their badge. */
@Serializable
data class InsightTaskManager(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val states: List<String> = emptyList(), val rowStates: List<String> = emptyList(),
    val sections: List<String> = emptyList(), val rows: List<Row> = emptyList(),
    val grouped: Grouped = Grouped(), val agent: Agent = Agent(), val badge: Badge = Badge(),
    val busy: List<String> = emptyList(), val hrefs: Hrefs = Hrefs(), val words: Words = Words(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Row(val id: String = "", val state: String = "", val section: String = "", val held: Boolean = false)

    @Serializable
    data class Grouped(
        val you: List<String> = emptyList(), val working: List<String> = emptyList(),
        val later: List<String> = emptyList(),
    )

    @Serializable
    data class AgentRow(val id: String = "", val here: Boolean = false)

    @Serializable
    data class Agent(
        val rows: List<AgentRow> = emptyList(), val working: Long = 0, val waiting: Long = 0,
        val you: Long = 0, val stoppable: List<String> = emptyList(),
    )

    @Serializable
    data class Badge(val count: Long = 0, val mark: String = "", val waiting: Long? = null, val room: Double = 0.0)

    @Serializable
    data class Hrefs(
        val chat: String? = null, val handoff: String? = null, val background: String? = null,
        val agentTasks: String = "", val plain: String = "",
    )

    @Serializable
    data class Words(
        val routine: Line = Line(), val person: Line = Line(), val agent: Line = Line(),
        val asked: String? = null, val mine: String? = null,
    ) {
        @Serializable
        data class Line(val who: String? = null, val place: String? = null)
    }
}

/** A host-computed summary of the phone's agent import: the picks, the plan and where the person lands. */
@Serializable
data class InsightImportPhone(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kinds: List<String> = emptyList(),
    val consts: Consts = Consts(), val picks: Picks = Picks(),
    val agents: List<Agent> = emptyList(), val groups: List<Group> = emptyList(),
    val caps: Caps = Caps(), val secrets: Secrets = Secrets(),
    val arrived: List<String> = emptyList(), val landing: Landings = Landings(),
    val counts: Counts = Counts(), val paste: Paste = Paste(), val hrefs: Hrefs = Hrefs(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Agent(
        val id: String = "", val name: String = "", val role: String = "",
        val handle: String? = null, val wanted: String? = null, val status: String = "",
        val reason: String? = null, val asks: String? = null,
        val free: Boolean = false, val on: Boolean = false,
    )

    @Serializable
    data class Group(
        val kind: String = "", val coming: Long = 0, val total: Long = 0,
        val free: List<String> = emptyList(), val on: Boolean = false,
    )

    @Serializable
    data class Landing(val href: String = "", val how: String = "")

    @Serializable
    data class Consts(val maxBytes: Long = 0, val textMaxBytes: Long = 0)

    @Serializable
    data class Picks(val read: List<Boolean> = emptyList(), val archive: Boolean = false, val archives: Boolean = false)

    @Serializable
    data class Caps(val pasted: Long = 0, val manifest: Long = 0, val plain: Long = 0)

    @Serializable
    data class Secrets(val env: Boolean = false, val ssh: Boolean = false, val key: Boolean = false, val note: Boolean = false)

    @Serializable
    data class Landings(val single: Landing? = null, val many: Landing? = null, val left: Landing? = null)

    @Serializable
    data class Counts(val done: Long = 0, val total: Long = 0, val partial: Boolean = false, val capped: Long = 0)

    @Serializable
    data class Paste(val link: String? = null, val text: String? = null, val blank: String? = null)

    @Serializable
    data class Hrefs(val connection: String? = null, val file: String? = null, val model: String? = null)
}

/** A host-computed summary of an agent's trail and month in pixels. */
@Serializable
data class InsightPixelStrips(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val consts: Consts = Consts(), val gradients: List<Gradient> = emptyList(),
    val tones: Tones = Tones(), val strip: Strip = Strip(), val month: Month = Month(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Consts(val trailCell: Double = 0.0, val stripRows: Long = 0, val monthCell: Double = 0.0, val monthRows: Long = 0)

    @Serializable
    data class Gradient(val name: String = "", val top: String = "", val bottom: String = "")

    @Serializable
    data class Tones(
        val rose: List<String> = emptyList(), val roseDeep: List<String> = emptyList(),
        val sky: List<String> = emptyList(), val spriteSky: String = "", val spriteRose: String = "",
    )

    @Serializable
    data class CellRun(val color: String = "", val cells: List<List<Long>> = emptyList())

    @Serializable
    data class Strip(
        val width: Long = 0, val runs: List<CellRun> = emptyList(), val cells: Long = 0,
        val mark: List<CellRun> = emptyList(), val markCells: Long = 0,
    )

    @Serializable
    data class Now(val days: Long = 0, val today: Long = 0)

    @Serializable
    data class Month(
        val now: Now = Now(), val width: Long = 0,
        val runs: List<CellRun> = emptyList(), val cells: Long = 0,
    )
}

/** A host-computed summary of a mission's plan track, waits and sessions. */
@Serializable
data class InsightMissionTrack(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val cells: List<String> = emptyList(), val openStates: List<String> = emptyList(),
    val track: Track = Track(), val progress: Progress = Progress(),
    val mission: Mission = Mission(), val sessions: Sessions = Sessions(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Track(
        val items: List<String> = emptyList(), val counted: List<String> = emptyList(),
        val single: String? = null, val dropped: String? = null,
    )

    @Serializable
    data class Progress(val items: List<Long> = emptyList(), val counted: List<Long> = emptyList())

    @Serializable
    data class Cards(val reviews: List<String> = emptyList(), val decisions: List<String> = emptyList())

    @Serializable
    data class Computer(val on: String = "", val cloud: String = "", val off: String = "")

    @Serializable
    data class Mission(
        val active: Boolean = false, val done: Boolean = false, val waiting: Long = 0, val noAct: Long = 0,
        val cards: Cards = Cards(), val taken: List<String> = emptyList(),
        val recommended: String? = null, val notRecommended: String? = null,
        val rows: List<String> = emptyList(), val computer: Computer = Computer(),
    )

    @Serializable
    data class Sessions(
        val live: List<String> = emptyList(), val minutes: Long? = null,
        val hours: Long? = null, val noHours: Long? = null,
    )
}

/** A host-computed summary of the app's picker options, levels and Connectors links. */
@Serializable
data class InsightPickerSections(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val searchFrom: Long = 0, val liveUpTo: Long = 0, val connectors: String = "",
    val levels: List<String> = emptyList(), val levelIcons: List<LevelIcon> = emptyList(),
    val options: List<Option> = emptyList(), val sections: List<Section> = emptyList(),
    val text: TextPair = TextPair(), val filter: Filter = Filter(), val toggle: Toggle = Toggle(),
    val levelsInfo: LevelsInfo = LevelsInfo(), val hrefs: Hrefs = Hrefs(), val picks: Picks = Picks(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class LevelIcon(val level: String = "", val icon: String = "")

    @Serializable
    data class Option(
        val key: String = "", val label: String = "", val sub: String? = null,
        val section: String? = null, val depth: Long? = null,
        val disabled: Boolean = false, val value: String? = null,
    )

    @Serializable
    data class Section(val key: String = "", val title: String? = null, val keys: List<String> = emptyList())

    @Serializable
    data class TextPair(val a: String = "", val b: String = "")

    @Serializable
    data class Filter(
        val ada: List<String> = emptyList(), val keyword: List<String> = emptyList(),
        val none: Long = 0, val visible: Long = 0, val visibleQuery: List<String> = emptyList(),
    )

    @Serializable
    data class Toggle(val on: List<String> = emptyList(), val off: List<String> = emptyList(), val picked: Boolean = false, val unpicked: Boolean = false)

    @Serializable
    data class LevelsInfo(
        val read: String? = null, val unknown: String? = null,
        val noneIcon: String = "", val readIcon: String = "", val writeIcon: String = "",
    )

    @Serializable
    data class Hrefs(val root: String = "", val category: String = "")

    @Serializable
    data class Picks(val index: Long? = null, val missing: Long? = null, val keys: List<String> = emptyList())
}

/** A host-computed summary of sign-in steps, arrival and thread work. */
@Serializable
data class InsightSignInSteps(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val steps: List<String> = emptyList(), val paths: List<PathPair> = emptyList(),
    val starts: List<String> = emptyList(), val step: StepInfo = StepInfo(),
    val href: Href = Href(), val plain: Href = Href(), val depth: Depth = Depth(),
    val ids: Ids = Ids(), val flow: Flow = Flow(), val arrive: Arrive = Arrive(),
    val setup: Setup = Setup(), val threads: Threads = Threads(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class PathPair(val step: String = "", val path: String = "")

    @Serializable
    data class StepInfo(val password: String? = null, val unknown: String? = null, val path: String = "")

    @Serializable
    data class Href(val pathname: String = "", val params: Map<String, String> = emptyMap())

    @Serializable
    data class Depth(val two: Long = 0, val zero: Long = 0, val word: Long = 0, val none: Long = 0, val array: Long = 0)

    @Serializable
    data class Ids(val one: String = "", val two: String = "", val zero: String = "")

    @Serializable
    data class Flow(
        val start: String = "", val access: String? = null, val email: String = "",
        val password: Boolean? = null, val providers: List<String>? = null,
    )

    @Serializable
    data class Arrive(val general: String? = null, val none: String? = null)

    @Serializable
    data class Setup(
        val solo: List<String> = emptyList(), val people: List<String> = emptyList(),
        val shared: List<String> = emptyList(),
    )

    @Serializable
    data class Threads(
        val working: List<String> = emptyList(), val ask: Boolean = false, val noneAsk: Boolean = false,
        val prompt: String = "", val one: String = "", val none: String = "",
    )
}

/** A host-computed summary of Agentes' waiting, working and free lines. */
@Serializable
data class InsightTeamLines(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val sections: List<String> = emptyList(), val kinds: List<String> = emptyList(),
    val waiting: List<Line> = emptyList(), val working: List<Line> = emptyList(),
    val free: List<Line> = emptyList(), val freeNoOffline: List<String> = emptyList(),
    val busy: Busy = Busy(), val ago: AgoInfo = AgoInfo(), val spend: SpendInfo = SpendInfo(),
    val canUse: List<CanUse> = emptyList(), val canUseAll: Long = 0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Work(val key: String = "", val kind: String = "", val what: String? = null, val since: Long = 0)

    @Serializable
    data class Approval(val id: String = "", val title: String = "", val createdAt: Long = 0)

    @Serializable
    data class Line(
        val agentId: String = "", val agentName: String = "", val work: Work? = null,
        val approval: Approval? = null, val waitingCount: Long = 0, val at: Long? = null,
        val preview: String? = null, val computer: String? = null, val state: String = "",
    )

    @Serializable
    data class Busy(val agents: List<String> = emptyList(), val channels: List<String> = emptyList())

    @Serializable
    data class AgoInfo(
        val now: String = "", val minutes: String = "", val hours: String = "",
        val days: String = "", val units: List<String> = emptyList(),
    )

    @Serializable
    data class Spend(
        val kind: String = "", val spentUsd: Double? = null, val budgetUsd: Double? = null,
        val percent: Double? = null, val fraction: Double = 0.0,
    )

    @Serializable
    data class SpendInfo(val money: Spend = Spend(), val percent: Spend = Spend(), val noBudget: Spend = Spend())

    @Serializable
    data class CanUse(val key: String = "", val label: String = "", val app: Boolean = false)
}

/** A host-computed summary of Conversas' arranged parts and split handoff. */
@Serializable
data class InsightChatsArrange(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val parts: List<String> = emptyList(), val last: String = "", val default: Layout = Layout(),
    val parsed: Parsed = Parsed(), val shows: Shows = Shows(), val chats: Chats = Chats(),
    val handoffs: Handoffs = Handoffs(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Layout(
        val order: List<String> = emptyList(), val hidden: List<String> = emptyList(), val field: Boolean = false,
    )

    @Serializable
    data class Parsed(
        val layout: Layout = Layout(), val bad: Layout = Layout(), val moved: Layout = Layout(),
        val shownAgain: Layout = Layout(), val onlyHidden: Layout = Layout(),
        val serialized: String? = null, val defaultSerialized: String? = null, val isDefault: Boolean = false,
    )

    @Serializable
    data class Shows(val recent: Boolean = false, val widgets: Boolean = false, val other: Boolean = false)

    @Serializable
    data class ChatTarget(val channelId: String = "", val threadId: String? = null)

    @Serializable
    data class Chats(
        val first: ChatTarget? = null, val pushed: ChatTarget? = null, val same: Boolean = false,
        val key: String? = null, val href: ChatTarget? = null, val handoff: ChatTarget? = null,
        val handoffOff: ChatTarget? = null, val pushedOff: ChatTarget? = null,
    )

    @Serializable
    data class Handoff(val kind: String = "", val chat: ChatTarget = ChatTarget())

    @Serializable
    data class Handoffs(val toPush: Handoff? = null, val toSplit: Handoff? = null, val none: String? = null)
}

/** A host-computed summary of invitation links and the join ask. */
@Serializable
data class InsightAuthInvites(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val steps: List<String> = emptyList(), val tokens: Tokens = Tokens(),
    val signUp: SignUp = SignUp(), val invites: Invites = Invites(), val purpose: Purposes = Purposes(),
    val bold: List<Bold> = emptyList(), val whereTo: Where = Where(), val ask: Ask = Ask(),
    val asked: AskedInfo = AskedInfo(), val answers: Answers = Answers(),
    val resumes: Resumes = Resumes(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Tokens(val good: Boolean = false, val short: Boolean = false, val spaced: Boolean = false)

    @Serializable
    data class Target(val kind: String = "", val email: String? = null, val access: String? = null)

    @Serializable
    data class SignUp(
        val pendingSignUp: Target? = null, val signedIn: Target? = null,
        val signedOut: Target? = null, val noAccess: Target? = null,
    )

    @Serializable
    data class Stored(val token: String = "", val kind: String = "", val mail: String? = null)

    @Serializable
    data class After(val kind: String = "", val token: String? = null, val mail: String? = null, val path: String? = null)

    @Serializable
    data class Purpose(val key: String = "", val org: String = "")

    @Serializable
    data class Purposes(
        val link: Purpose? = null, val join: Purpose? = null,
        val closed: String? = null, val none: String? = null,
    )

    @Serializable
    data class Bold(val text: String = "", val bold: Boolean = false)

    @Serializable
    data class Where(val own: String = "", val cloud: String = "", val already: String = "")

    @Serializable
    data class Ask(
        val email: List<Long> = emptyList(), val you: List<Long> = emptyList(),
        val actionEmail: String? = null, val actionYou: String? = null,
    )

    @Serializable
    data class ReadAsked(
        val token: String = "", val key: String = "", val name: String = "",
        val email: String = "", val org: String = "", val server: String = "",
    )

    @Serializable
    data class AskedInfo(val stored: String = "", val read: ReadAsked? = null, val bad: String? = null)

    @Serializable
    data class Answer(val state: String = "", val orgId: String? = null, val reason: String? = null)

    @Serializable
    data class Answers(
        val joined: Answer? = null, val pending: Answer? = null,
        val denied: Answer? = null, val ended: Answer? = null,
    )

    @Serializable
    data class Resumes(val signIn: Boolean = false, val other: Boolean = false)

    @Serializable
    data class Invites(
        val email: Stored? = null, val link: Stored? = null, val none: Stored? = null,
        val bad: Stored? = null, val afterEmail: After? = null, val afterLink: After? = null,
    )
}

/** A host-computed summary of what waits on you and what just finished. */
@Serializable
data class InsightWaitingNow(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kinds: List<String> = emptyList(), val icons: List<Icon> = emptyList(),
    val items: List<Item> = emptyList(), val count: Long = 0, val stack: Stack = Stack(),
    val words: Words = Words(), val threads: List<String> = emptyList(),
    val ended: List<String> = emptyList(), val finished: List<Finished> = emptyList(),
    val inbox: List<Finished> = emptyList(), val latest: Finished? = null,
    val dismissed: String? = null, val kept: Long = 0, val greeting: Greeting = Greeting(),
    val fresh: Long = 0, val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Icon(val kind: String = "", val icon: String = "")

    @Serializable
    data class Item(
        val key: String = "", val kind: String = "", val agentId: String? = null,
        val title: String = "", val createdAt: Long? = null, val expiresAt: Long? = null,
        val weight: Long = 0, val href: String? = null,
        val threadId: String? = null, val missionId: String? = null,
    )

    @Serializable
    data class Stack(
        val first: Item? = null, val rest: Long = 0,
        val stacked: Boolean = false, val faces: List<String> = emptyList(),
    )

    @Serializable
    data class Words(val approvalVerb: String = "", val questionChip: String = "", val missionIcon: String = "")

    @Serializable
    data class Finished(
        val key: String = "", val agentId: String = "", val kind: String = "",
        val what: String? = null, val at: Long = 0, val href: String? = null,
    )

    @Serializable
    data class Greeting(val kind: String = "", val finished: Finished? = null, val working: Long? = null)
}

/** A host-computed summary of the agent and team peeking past a conversation's end. */
@Serializable
data class InsightChatPeek(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val consts: Consts = Consts(), val field: Field = Field(), val pull: Pull = Pull(),
    val arms: Arms = Arms(), val poses: Poses = Poses(), val who: Who = Who(),
    val team: Team = Team(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Consts(
        val size: Double = 0.0, val at: Double = 0.0, val rearm: Double = 0.0, val rise: Double = 0.0,
        val step: Double = 0.0, val gap: Double = 0.0, val overEnd: Double = 0.0,
        val max: Long = 0, val toolbarTop: Double = 0.0,
    )

    @Serializable
    data class Field(val left: Double = 0.0, val right: Double = 0.0, val flatLeft: Double = 0.0, val flatRight: Double = 0.0)

    @Serializable
    data class Pull(
        val past: Double = 0.0, val above: Double = 0.0, val rest: Boolean = false, val moving: Boolean = false,
        val dragging: Double = 0.0, val released: Double = 0.0, val movingKeyboard: Double = 0.0,
    )

    @Serializable
    data class Arms(val at: Boolean = false, val before: Boolean = false, val held: Boolean = false, val loose: Boolean = false)

    @Serializable
    data class Pose(val y: Double = 0.0, val opacity: Double = 0.0)

    @Serializable
    data class Poses(val up: Pose = Pose(), val half: Pose = Pose(), val down: Pose = Pose(), val reduced: Pose = Pose())

    @Serializable
    data class Who(val dm: String? = null, val last: String? = null, val peopleOnly: String? = null)

    @Serializable
    data class TeamFace(val id: String = "", val rank: Long = 0)

    @Serializable
    data class Span(val left: Double = 0.0, val right: Double = 0.0, val faces: Long = 0)

    @Serializable
    data class Team(
        val peekers: List<String> = emptyList(), val row: List<TeamFace> = emptyList(),
        val width5: Double = 0.0, val width1: Double = 0.0, val width0: Double = 0.0,
        val floor: Double = 0.0, val floorToolbar: Double = 0.0,
        val wide: Span = Span(), val narrow: Span = Span(),
        val middle: Pose = Pose(), val outer: Pose = Pose(), val reduced: Pose = Pose(),
    )
}

/** A host-computed summary of the connector tool review's steps and choices. */
@Serializable
data class InsightToolReview(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val steps: Steps = Steps(), val targets: Targets = Targets(), val levels: Levels = Levels(),
    val tools: List<Tool> = emptyList(), val pending: Long = 0, val state: State = State(),
    val subjects: List<Subject> = emptyList(), val subjectsAll: Long = 0,
    val waiting: Waiting = Waiting(), val href: Href = Href(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Key(val step: String = "", val key: String = "")

    @Serializable
    data class Steps(
        val catalog: List<String> = emptyList(), val address: List<String> = emptyList(),
        val keys: List<Key> = emptyList(), val new: String = "", val existing: String = "",
        val connectAdmin: String = "", val connectViewer: String = "",
        val reviewAdmin: String = "", val reviewViewer: String = "",
        val key: String = "", val unknown: String = "",
    )

    @Serializable
    data class Targets(val server: String = "", val catalog: String = "", val loading: String = "", val none: String = "")

    @Serializable
    data class Levels(
        val read: List<String> = emptyList(), val sensitive: List<String> = emptyList(),
        val usual: List<String> = emptyList(), val sensitiveChoices: List<String> = emptyList(),
        val fewer: List<String> = emptyList(),
    )

    @Serializable
    data class Tool(
        val name: String = "", val label: String = "", val subject: String = "",
        val level: String = "", val suggested: String = "", val sensitive: Boolean = false,
        val pending: Boolean = false, val levels: List<String>? = null,
    )

    @Serializable
    data class State(
        val empty: Long = 0, val chosen: String = "", val waitingBefore: Boolean = false,
        val waitingAfter: Boolean = false, val confirmedLevel: String? = null,
        val accepted: List<String> = emptyList(), val again: Long = 0, val levelsKept: Long = 0,
    )

    @Serializable
    data class Hit(val name: String = "", val tech: Boolean = false)

    @Serializable
    data class Subject(
        val subject: String = "", val label: String = "",
        val tools: List<String> = emptyList(), val hits: List<Hit> = emptyList(),
    )

    @Serializable
    data class Waiting(val all: List<Hit> = emptyList(), val technical: List<Hit> = emptyList())

    @Serializable
    data class Href(val pathname: String = "", val params: Map<String, String> = emptyMap())
}

/** A host-computed summary of where live files and slides open. */
@Serializable
data class InsightLiveRoutes(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val screens: List<Screen> = emptyList(), val made: List<String> = emptyList(),
    val icons: List<Icon> = emptyList(), val symbols: List<Symbol> = emptyList(),
    val slideScreens: List<SlideScreen> = emptyList(), val tools: List<Tool> = emptyList(),
    val kind: Kind = Kind(), val routes: Routes = Routes(), val marks: Marks = Marks(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Screen(val kind: String = "", val screen: String = "")

    @Serializable
    data class Icon(val kind: String = "", val icon: String = "")

    @Serializable
    data class Symbol(val kind: String = "", val symbol: String = "")

    @Serializable
    data class SlideScreen(val key: String = "", val screen: String = "")

    @Serializable
    data class Tool(val tool: String = "", val symbol: String = "")

    @Serializable
    data class Kind(val slides: String? = null, val unknown: String? = null, val opens: Boolean = false, val closed: Boolean = false)

    @Serializable
    data class Route(val pathname: String = "", val params: Map<String, String> = emptyMap())

    @Serializable
    data class Routes(
        val live: Route = Route(), val anchored: Route = Route(), val here: Route = Route(),
        val slide: Route = Route(), val showAt: Route = Route(), val showFollow: Route = Route(),
        val text: Route = Route(), val shape: Route = Route(), val layoutAt: Route = Route(),
        val layoutSlide: Route = Route(),
    )

    @Serializable
    data class Marks(
        val talkImage: String = "", val talkVideo: String = "", val talkPdf: String = "",
        val talkSlides: String = "", val tool: String = "", val unknownTool: String? = null,
        val screen: String = "", val icon: String = "", val symbol: String = "",
    )
}

/** A host-computed summary of a live file's status, people and office names. */
@Serializable
data class InsightLiveRoom(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val statuses: Statuses = Statuses(), val words: List<String> = emptyList(),
    val closed: Closed = Closed(), val kinds: List<String> = emptyList(),
    val activity: Activity = Activity(), val range: Range = Range(),
    val wheres: Wheres = Wheres(), val here: Here = Here(), val office: Office = Office(),
    val officeKinds: List<String> = emptyList(), val dots: Dots = Dots(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Statuses(
        val opening: String = "", val offlineLoading: String = "", val saved: String = "",
        val saving: String = "", val offline: String = "", val kept: String = "", val readOnly: String = "",
    )

    @Serializable
    data class Closed(
        val open: String? = null, val signedOut: String? = null,
        val broken: String? = null, val missing: String? = null,
    )

    @Serializable
    data class Activity(val full: String = "", val short: String = "")

    @Serializable
    data class Range(val one: String? = null, val many: String? = null, val none: String? = null)

    @Serializable
    data class Where(
        val kind: String = "", val key: String? = null, val label: String? = null,
        val editing: Boolean? = null, val n: Long? = null, val count: Long? = null,
    )

    @Serializable
    data class Wheres(
        val activity: Where = Where(), val range: Where = Where(), val slide: Where = Where(),
        val shapes: Where = Where(), val editing: Where = Where(), val viewing: Where = Where(),
    )

    @Serializable
    data class Peer(val name: String = "", val own: Boolean = false, val editing: Boolean = false)

    @Serializable
    data class Group(val key: String = "", val peers: List<Peer> = emptyList())

    @Serializable
    data class Here(
        val shown: List<Peer> = emptyList(), val more: Long = 0,
        val groups: List<Group> = emptyList(), val room: Long = 0,
    )

    @Serializable
    data class Office(
        val sheets: String = "", val ods: String = "", val csv: String = "",
        val deck: String = "", val word: String = "", val bad: String = "",
    )

    @Serializable
    data class Rgba(val r: Double = 0.0, val g: Double = 0.0, val b: Double = 0.0, val a: Double = 0.0)

    @Serializable
    data class Dots(
        val shader: Long = 0, val red: Rgba = Rgba(), val short: Rgba = Rgba(),
        val alpha: Rgba = Rgba(), val plain: Rgba = Rgba(), val bad: Rgba = Rgba(),
    )
}

/** A host-computed summary of a live document's text changes, marks and block styles. */
@Serializable
data class InsightDocEdit(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val styles: List<String> = emptyList(), val runs: Runs = Runs(), val diff: Diff = Diff(),
    val blocks: Blocks = Blocks(), val ask: Ask = Ask(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Mark(val name: String = "", val kind: String = "")

    @Serializable
    data class Runs(
        val text: String = "", val slice: String = "", val bold: Boolean = false,
        val marks: List<Mark> = emptyList(), val hasBold: Boolean = false, val hasItalic: Boolean = false,
        val added: List<Mark> = emptyList(), val removed: List<String> = emptyList(), val hashed: String = "",
    )

    @Serializable
    data class TextDiff(val at: Long = 0, val remove: Long = 0, val insert: String = "")

    @Serializable
    data class Diff(
        val append: TextDiff? = null, val middle: TextDiff? = null, val same: Long? = null,
        val caretBefore: Long? = null, val caretInside: Long? = null, val caretAfter: Long? = null,
    )

    @Serializable
    data class Block(
        val id: String? = null, val style: String? = null,
        val editable: Boolean = false, val text: String = "",
    )

    @Serializable
    data class Numbered(val id: String = "", val number: Long = 0)

    @Serializable
    data class Blocks(
        val list: List<Block> = emptyList(), val picture: Block = Block(), val quote: Block = Block(),
        val heading: Block = Block(), val code: Block = Block(), val bullet: Block = Block(),
        val unquote: Block = Block(), val numbers: List<Numbered> = emptyList(),
    )

    @Serializable
    data class Selection(val label: String = "", val block: String = "", val text: String? = null)

    @Serializable
    data class Ask(val selection: Selection? = null, val whole: String? = null, val nobody: String? = null)
}

/** A host-computed summary of availability, written lines and agent faces. */
@Serializable
data class InsightPresence(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val availability: List<Choice> = emptyList(), val readBack: List<String> = emptyList(),
    val suggestions: List<Suggestion> = emptyList(), val until: Until = Until(),
    val draft: Draft = Draft(), val suggestion: Boolean = false, val other: Boolean = false,
    val text: LineText = LineText(), val faces: Faces = Faces(), val why: Why = Why(),
    val lines: Lines = Lines(), val live: Live = Live(), val words: Words = Words(),
    val notices: Notices = Notices(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Choice(val choice: String = "", val presence: String = "")

    @Serializable
    data class Suggestion(val key: String = "", val emoji: String = "", val until: String = "", val availability: String = "")

    @Serializable
    data class Until(
        val never: Long? = null, val m30: Long? = null, val h1: Long? = null,
        val h2: Long? = null, val h4: Long? = null, val today: Long? = null, val week: Long? = null,
    )

    @Serializable
    data class Draft(val availability: String = "", val emoji: String? = null, val text: String = "", val until: String? = null)

    @Serializable
    data class LineText(val emoji: String = "", val plain: String = "")

    @Serializable
    data class Faces(
        val busy: String = "", val held: String = "", val out: String = "", val waiting: String = "",
        val working: String = "", val free: String = "", val runKeeps: String = "",
        val noAi: String = "", val noAiFlag: Boolean = false,
    )

    @Serializable
    data class Why(
        val out: String? = null, val offline: String? = null, val noAi: String? = null,
        val work: String? = null, val off: Boolean = false,
    )

    @Serializable
    data class Lines(val work: String? = null, val line: String? = null, val why: String? = null, val none: String? = null)

    @Serializable
    data class Live(val future: Boolean = false, val past: Boolean = false, val never: Boolean = false)

    @Serializable
    data class Words(val online: String = "", val idle: String = "", val waiting: String = "")

    @Serializable
    data class Notices(val outOfOffice: Boolean = false, val budget: Boolean = false, val other: Boolean = false)
}

/** A host-computed summary of device notices, waits and setup steps. */
@Serializable
data class InsightDeviceNotices(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val notices: Notices = Notices(), val waits: Waits = Waits(),
    val hrefs: Hrefs = Hrefs(), val devices: Devices = Devices(),
    val stages: Stages = Stages(), val steps: List<String> = emptyList(),
    val connect: Connect = Connect(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Notice(
        val kind: String = "", val requestId: String? = null, val phoneId: String? = null,
        val machineId: String? = null, val device: String = "", val forUserId: String? = null,
        val doing: String? = null, val tool: String? = null, val path: String? = null,
    )

    @Serializable
    data class Wait(
        val runId: String? = null, val device: String = "", val host: String? = null,
        val reason: String? = null, val lastSeenAt: String? = null, val over: Boolean = false,
    )

    @Serializable
    data class Notices(
        val join: Notice? = null, val tool: Notice? = null, val folder: Notice? = null,
        val none: Notice? = null, val known: Boolean = false, val other: Boolean = false,
    )

    @Serializable
    data class Waits(val waiting: Wait? = null, val back: Wait? = null, val other: Wait? = null)

    @Serializable
    data class Hrefs(val phone: String = "", val machine: String = "", val bad: String = "")

    @Serializable
    data class Devices(
        val foundPhone: String? = null, val foundComputer: String? = null,
        val hosts: List<String> = emptyList(), val hand: String? = null,
        val only: String? = null, val up: Boolean = false, val down: Boolean = false,
    )

    @Serializable
    data class Stages(val android: List<String> = emptyList(), val iphone: List<Long> = emptyList())

    @Serializable
    data class Connect(
        val app: String? = null, val server: String? = null,
        val other: String? = null, val none: String? = null,
    )
}

/** A host-computed summary of typing into a spreadsheet, its addresses and its lines. */
@Serializable
data class InsightSheetEdit(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val problems: Map<String, Problem> = emptyMap(), val reference: Reference = Reference(),
    val insert: Insert = Insert(), val keys: List<String> = emptyList(),
    val labels: Labels = Labels(), val quotes: Quotes = Quotes(),
    val merges: Merges = Merges(), val segments: List<Double> = emptyList(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Problem(val key: String = "", val params: Map<String, String> = emptyMap())

    @Serializable
    data class Reference(
        val afterParen: Boolean = false, val afterPlus: Boolean = false,
        val afterCell: Boolean = false, val notFormula: Boolean = false,
    )

    @Serializable
    data class Insert(val text: String = "", val caret: Long = 0, val swapped: String = "", val swappedCaret: Long = 0)

    @Serializable
    data class Labels(
        val A: String = "", val Z: String = "", val AA: String = "", val AAA: String = "",
        val bad: String = "", val index: Long? = null, val indexBad: Long? = null,
        val cell: String = "", val cellFar: String = "", val box: String = "",
        val column: String = "", val row: String = "",
    )

    @Serializable
    data class Quotes(
        val plain: String = "", val spaced: String = "", val apostrophe: String = "",
        val cell: String = "", val r1c1: String = "",
    )

    @Serializable
    data class GridBox(val r1: Long = 0, val c1: Long = 0, val r2: Long = 0, val c2: Long = 0)

    @Serializable
    data class Merges(
        val at: GridBox? = null, val none: GridBox? = null,
        val span: GridBox = GridBox(), val grown: GridBox = GridBox(),
    )
}

/** A host-computed summary of the team's sections, org chart and map. */
@Serializable
data class InsightTeamBoard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val views: List<String> = emptyList(), val sections: List<Section> = emptyList(),
    val chart: List<Column> = emptyList(), val map: List<Column> = emptyList(),
    val rows: List<Row> = emptyList(), val lines: Lines = Lines(),
    val rightHand: RightHand = RightHand(), val columns: List<PersonColumn> = emptyList(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Section(
        val key: String = "", val title: String? = null, val lead: String? = null,
        val backup: String? = null, val agents: List<String> = emptyList(),
    )

    @Serializable
    data class Column(val key: String = "", val title: String? = null, val agents: List<String> = emptyList())

    @Serializable
    data class Row(val name: String = "", val depth: Long = 0)

    @Serializable
    data class Lines(val top: Boolean = false, val middle: Boolean = false, val last: Boolean = false, val gone: Boolean = false)

    @Serializable
    data class RightHand(val views: Long = 0, val none: String = "")

    @Serializable
    data class PersonColumn(val person: String? = null, val role: String? = null, val agents: List<String> = emptyList())
}

/** A host-computed summary of the newer widget kinds' drawing. */
@Serializable
data class InsightDashboardKinds(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val note: Note = Note(), val snap: Snap = Snap(),
    val mosaic: List<MosaicRun> = emptyList(), val rank: List<Double> = emptyList(),
    val funnel: List<FunnelStep> = emptyList(), val parts: List<Part> = emptyList(),
    val densities: Densities = Densities(), val grid: Grid = Grid(),
    val narrow: Narrow = Narrow(), val fit: Long = 0,
    val ticks: Ticks = Ticks(), val sizes: Sizes = Sizes(),
    val parsed: Parsed = Parsed(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Note(val text: String = "", val none: String = "")

    @Serializable
    data class Snap(val tall: Double = 0.0, val short: Double = 0.0, val none: Double = 0.0)

    @Serializable
    data class MosaicRun(
        val wide: String? = null, val left: List<String>? = null, val right: List<String>? = null,
    )

    @Serializable
    data class FunnelStep(
        val label: String = "", val value: Double = 0.0, val kept: Double = 0.0,
        val lost: Double = 0.0, val went: Long? = null,
    )

    @Serializable
    data class Part(val label: String = "", val value: Double = 0.0, val share: Double = 0.0, val pct: Long = 0)

    @Serializable
    data class Densities(val parts: List<Double> = emptyList(), val days: List<Double> = emptyList())

    @Serializable
    data class Cell(
        val week: Long = 0, val day: Long = 0, val level: Long = 0,
        val value: Long = 0, val today: Boolean = false,
    )

    @Serializable
    data class MonthMark(val week: Long = 0, val month: Long = 0)

    @Serializable
    data class Grid(
        val weeks: Long = 0, val cells: List<Cell> = emptyList(), val months: List<MonthMark> = emptyList(),
    )

    @Serializable
    data class Narrow(val weeks: Long = 0, val cells: Long = 0)

    @Serializable
    data class Ticks(val ok: String = "", val slow: String = "", val down: String = "")

    @Serializable
    data class Sizes(
        val two: Long = 0, val three: Long = 0, val four: Long = 0,
        val half: Long = 0, val wide: Long = 0,
    )

    @Serializable
    data class Parsed(val day: Long? = null, val bad: Long? = null)
}

/** A host-computed summary of an agent's look, fields and save. */
@Serializable
data class InsightAgentEdit(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val colors: List<String> = emptyList(), val eyes: List<String> = emptyList(),
    val accessories: List<String> = emptyList(), val looks: Looks = Looks(),
    val fields: Fields = Fields(), val changes: Changes? = null,
    val handles: Handles = Handles(), val steps: Steps = Steps(),
    val depth: Long = 0, val importMarks: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Look(val color: String = "", val eyes: String = "", val accessory: String = "")

    @Serializable
    data class Looks(
        val fallback: Look = Look(), val preset: Look = Look(),
        val custom: String? = null, val bad: String? = null, val same: Boolean = false,
        val shuffled: Look = Look(),
    )

    @Serializable
    data class Fields(
        val admin: List<String> = emptyList(), val owner: List<String> = emptyList(),
        val viewer: List<String> = emptyList(),
    )

    @Serializable
    data class Changes(
        val name: String? = null, val handle: String? = null, val role: String? = null,
        val instructions: String? = null, val look: Look? = null, val consultable: Boolean? = null,
    )

    @Serializable
    data class Handles(
        val ok: String? = null, val empty: String? = null,
        val format: String? = null, val taken: String? = null,
    )

    @Serializable
    data class Position(val step: Long = 0, val total: Long = 0)

    @Serializable
    data class Steps(
        val blocked: List<Boolean> = emptyList(), val first: String? = null,
        val ready: String? = null, val next: String? = null, val reviewNext: String? = null,
        val position: Position? = null, val backwards: Position? = null, val href: String = "",
    )
}

/** A host-computed summary of the custom color sheet's math. */
@Serializable
data class InsightColorPick(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val colors: Colors = Colors(), val parsed: Parsed = Parsed(),
    val mix: Mix = Mix(), val luminance: Luminance = Luminance(),
    val tiles: Tiles = Tiles(), val roundTrip: RoundTrip = RoundTrip(),
    val steps: Steps = Steps(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Hsv(val h: Double = 0.0, val s: Double = 0.0, val v: Double = 0.0)

    @Serializable
    data class Hsl(val h: Double = 0.0, val s: Double = 0.0, val l: Double = 0.0)

    @Serializable
    data class Color(
        val hex: String = "", val hsv: Hsv = Hsv(),
        val hsl: Hsl? = null, val luminance: Double? = null,
    )

    @Serializable
    data class Colors(
        val red: Color = Color(), val green: Color = Color(),
        val blue: Color = Color(), val gray: Color = Color(),
    )

    @Serializable
    data class Parsed(val sharp: String? = null, val bare: String? = null, val bad: String? = null)

    @Serializable
    data class Mix(val half: String = "", val quarter: String = "")

    @Serializable
    data class Luminance(val white: Double = 0.0, val black: Double = 0.0, val red: Double = 0.0)

    @Serializable
    data class Tones(val top: String = "", val bottom: String = "")

    @Serializable
    data class Tiles(
        val red: Tones = Tones(), val blue: Tones = Tones(), val white: Tones = Tones(),
        val redReadable: Boolean = false, val whiteReadable: Boolean = false,
    )

    @Serializable
    data class RoundTrip(val red: String = "", val green: String = "")

    @Serializable
    data class Steps(val bottom: Double = 0.0, val top: Double = 0.0, val step: Double = 0.0)
}

/** A host-computed summary of the account form and where the app starts. */
@Serializable
data class InsightAccountForm(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val handles: Handles = Handles(), val problems: Problems = Problems(),
    val changes: Changes = Changes(), val errors: Errors = Errors(),
    val photos: Photos = Photos(), val issues: Long = 0,
    val places: Map<String, String> = emptyMap(), val withPlace: String = "",
    val channel: String? = null, val start: Start = Start(),
    val conversations: List<String> = emptyList(), val workspaces: Workspaces = Workspaces(),
    val referrals: Referrals = Referrals(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Handles(
        val normalized: String = "", val valid: Boolean = false,
        val short: Boolean = false, val long: Boolean = false, val spaced: Boolean = false,
    )

    @Serializable
    data class Problems(val ok: String? = null, val empty: String? = null, val bad: String? = null)

    @Serializable
    data class Changes(
        val name: String? = null, val handle: String? = null,
        val timezone: String? = null, val timezoneChanged: Boolean = false,
    )

    @Serializable
    data class Errors(
        val invalid: String? = null, val taken: String? = null,
        val agent: String? = null, val other: String? = null,
    )

    @Serializable
    data class Photos(
        val jpeg: String = "", val png: String = "", val webp: String = "",
        val typed: String = "", val fallback: String = "", val max: Long = 0,
    )

    @Serializable
    data class Start(
        val channel: String? = null, val last: String? = null,
        val newest: String? = null, val home: String? = null,
    )

    @Serializable
    data class Workspaces(val others: Long = 0, val servers: Long = 0)

    @Serializable
    data class Referrals(val yes: Boolean = false, val empty: Boolean = false, val none: Boolean = false)
}

/** A host-computed summary of the team's memory and wiki skies. */
@Serializable
data class InsightConstellation(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val memory: StarMap = StarMap(), val wiki: StarMap = StarMap(),
    val pages: StarMap = StarMap(), val mostLinked: String? = null,
    val links: Map<String, Long> = emptyMap(), val outOf: List<String> = emptyList(),
    val strongest: Strongest = Strongest(), val fit: List<Fitted> = emptyList(),
    val around: Around = Around(), val named: List<String> = emptyList(),
    val world: World = World(), val pixels: List<Point> = emptyList(),
    val ring: List<Point> = emptyList(), val frame: Frame = Frame(),
    val sprites: Sprites = Sprites(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Star(
        val id: String = "", val kind: String = "", val title: String = "",
        val agentId: String? = null, val folder: String? = null, val weight: Long = 0,
    )

    @Serializable
    data class Link(val from: String = "", val to: String = "", val recent: Boolean = false)

    @Serializable
    data class StarMap(
        val stars: List<Star> = emptyList(), val links: List<Link> = emptyList(),
    )

    @Serializable
    data class Strongest(val stars: Long = 0, val links: Long = 0)

    @Serializable
    data class Fitted(val id: String = "", val x: Double = 0.0, val y: Double = 0.0)

    @Serializable
    data class Around(val stars: Long = 0, val links: Long = 0)

    @Serializable
    data class World(val one: Long = 0, val hundred: Long = 0)

    @Serializable
    data class Point(val x: Double = 0.0, val y: Double = 0.0)

    @Serializable
    data class Frame(val zoom: Double = 0.0, val center: Point = Point())

    @Serializable
    data class Sprites(val star: Long = 0, val memory: Long = 0, val agent: Long = 0)
}

/** A host-computed summary of the wiki home, search and page runs. */
@Serializable
data class InsightWiki(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val home: Home = Home(), val folder: FolderScreen = FolderScreen(),
    val search: List<String> = emptyList(), val suggest: List<String> = emptyList(),
    val runs: List<Run> = emptyList(), val token: Token = Token(),
    val slug: Slug = Slug(), val folders: List<String> = emptyList(),
    val recents: Map<String, List<String>> = emptyMap(),
    val continueWith: List<String> = emptyList(),
    val withoutTitle: String = "", val count: Long = 0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class FolderRef(val name: String = "", val path: String = "", val count: Long = 0)

    @Serializable
    data class Home(
        val pinned: List<String> = emptyList(), val recent: List<String> = emptyList(),
        val folders: List<FolderRef> = emptyList(), val pages: List<String> = emptyList(),
    )

    @Serializable
    data class FolderScreen(
        val folders: List<FolderRef> = emptyList(), val pages: List<String> = emptyList(),
    )

    @Serializable
    data class Run(
        val kind: String = "", val text: String? = null,
        val title: String? = null, val label: String? = null,
    )

    @Serializable
    data class Token(val title: String = "", val label: String = "")

    @Serializable
    data class Slug(
        val ok: Boolean = false, val bad: Boolean = false,
        val decoded: String? = null, val refused: String? = null,
    )
}

/** A host-computed summary of the quick reminder times and the ISO time the server expects. */
@Serializable
data class InsightReminders(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val presets: List<Preset> = emptyList(), val offered: List<Boolean> = emptyList(),
    val step: Step = Step(), val stepBack: Step = Step(),
    val days: List<Long> = emptyList(), val firstDay: Long = 0,
    val default: DefaultPick = DefaultPick(), val tomorrow: Long = 0,
    val checks: Checks = Checks(), val iso: String = "", val clock: String = "",
    val errors: List<String> = emptyList(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Preset(val preset: String = "", val at: Long = 0, val day: Long = 0)

    @Serializable
    data class Step(val hour: Long = 0, val minute: Long = 0)

    @Serializable
    data class DefaultPick(val offset: Long = 0, val time: Step = Step())

    @Serializable
    data class Checks(val ok: String = "", val past: String = "", val tooFar: String = "")
}

/** A host-computed summary of where the app's links go from the bottom toolbar. */
@Serializable
data class InsightDockPlaces(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val dock: List<String> = emptyList(), val menu: List<String> = emptyList(),
    val sheets: List<String> = emptyList(), val hrefs: List<LinkPair> = emptyList(),
    val labels: List<Named> = emptyList(), val titles: List<Named> = emptyList(),
    val section: SectionRef = SectionRef(), val path: String = "",
    val withPath: String = "", val objectPath: String = "",
    val conversation: Conversation? = null, val objectConversation: Conversation? = null,
    val route: Conversation? = null, val places: Places = Places(),
    val same: Boolean = false, val roots: List<String> = emptyList(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class LinkPair(val section: String = "", val href: String = "")

    @Serializable
    data class Named(val section: String = "", val key: String = "")

    @Serializable
    data class SectionRef(
        val sheet: String = "", val preview: String = "",
        val route: String = "", val groups: List<String> = emptyList(),
    )

    @Serializable
    data class Conversation(val channelId: String = "", val threadId: String? = null)

    @Serializable
    data class Place(
        val kind: String = "", val path: String? = null,
        val push: Boolean? = null, val section: String? = null,
    )

    @Serializable
    data class Places(
        val here: Place = Place(), val another: Place = Place(),
        val docked: Place = Place(), val tab: Place = Place(),
        val grouped: Boolean = false, val inside: Place = Place(),
    )
}

/** A host-computed summary of members and their invitations on the phone. */
@Serializable
data class InsightMemberInvites(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val ordered: List<String> = emptyList(), val focused: List<String> = emptyList(),
    val actions: Actions = Actions(), val inviters: List<String> = emptyList(),
    val pending: Long = 0, val listed: List<Long> = emptyList(),
    val roles: List<String> = emptyList(), val ownerRoles: List<String> = emptyList(),
    val words: List<String> = emptyList(), val noEmail: List<String> = emptyList(),
    val addresses: List<Address> = emptyList(), val states: List<String> = emptyList(),
    val left: Long = 0, val link: String? = null, val agent: Boolean = false,
    val typed: List<String> = emptyList(), val typedKeep: List<String> = emptyList(),
    val channels: Channels = Channels(), val refusal: String? = null,
    val refusals: List<List<String>> = emptyList(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Actions(
        val mine: List<String> = emptyList(), val other: List<String> = emptyList(),
        val none: List<String> = emptyList(),
    )

    @Serializable
    data class Address(val email: String = "", val valid: Boolean = false)

    @Serializable
    data class Channels(val general: String? = null, val others: List<String> = emptyList())
}

/** A host-computed summary of the camera over the agent's screen. */
@Serializable
data class InsightScreenViewport(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val desk: Desk = Desk(), val fit: Double = 0.0, val control: Double = 0.0,
    val bound: Bound = Bound(), val look: Spot = Spot(), val zoom: Spot = Spot(),
    val desktop: Spot = Spot(), val gain: Gain = Gain(), val drag: Dragged = Dragged(),
    val edge: Edge = Edge(), val follow: Spot = Spot(), val kept: Kept = Kept(),
    val press: Press = Press(), val tap: TapAct = TapAct(), val release: Release = Release(),
    val wheel: Double = 0.0, val tapMs: Long = 0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Desk(val w: Double = 0.0, val h: Double = 0.0)

    @Serializable
    data class Spot(val x: Double = 0.0, val y: Double = 0.0)

    @Serializable
    data class Bound(val left: Spot = Spot(), val far: Spot = Spot())

    @Serializable
    data class Gain(val aim: Double = 0.0, val travel: Double = 0.0)

    @Serializable
    data class Dragged(val camera: Spot = Spot(), val left: Double = 0.0)

    @Serializable
    data class Edge(val at: Boolean = false, val inside: Boolean = false)

    @Serializable
    data class Kept(val s: Double = 0.0, val camera: Spot = Spot())

    @Serializable
    data class Press(val touch: String = "", val pressed: Boolean = false, val act: String? = null)

    @Serializable
    data class TapAct(val tapAt: Long? = null, val act: String? = null)

    @Serializable
    data class Release(val touch: String = "", val act: String? = null)
}

/** A host-computed summary of code sessions on the phone. */
@Serializable
data class InsightCodeSessions(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val groups: List<Group> = emptyList(), val state: State = State(),
    val stats: Stats = Stats(), val letters: List<String> = emptyList(),
    val split: SplitPaths = SplitPaths(), val folders: Folders = Folders(),
    val branch: String = "", val local: Local = Local(), val hrefs: Hrefs = Hrefs(),
    val list: String = "", val new: String = "", val `where`: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Group(val repo: String = "", val local: Boolean = false, val sessions: Long = 0, val newest: String = "")

    @Serializable
    data class State(val waiting: String = "", val pr: Long? = null, val waits: Boolean = false)

    @Serializable
    data class Stats(val words: String? = null, val none: String? = null)

    @Serializable
    data class Path(val name: String = "", val dir: String = "")

    @Serializable
    data class SplitPaths(val named: Path = Path(), val plain: Path = Path())

    @Serializable
    data class FolderEntry(val name: String = "", val path: String = "", val count: Long = 0)

    @Serializable
    data class Listing(val folders: List<FolderEntry> = emptyList(), val files: List<String> = emptyList())

    @Serializable
    data class Folders(val top: Listing = Listing(), val src: Listing = Listing())

    @Serializable
    data class Local(val yes: Boolean = false, val no: Boolean = false, val empty: Boolean = false)

    @Serializable
    data class Hrefs(
        val chat: String = "", val code: String = "", val people: String = "",
        val terminal: String = "", val folder: String = "", val file: String = "",
        val base: String = "", val uncommitted: String = "", val commit: String = "",
    )
}

/** A host-computed summary of voice messages' gestures and wave. */
@Serializable
data class InsightVoiceGesture(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val prepare: Prepare = Prepare(), val levels: Levels = Levels(),
    val peaks: List<Double> = emptyList(), val played: Played = Played(),
    val handle: Handle = Handle(), val room: Room = Room(), val wave: Wave = Wave(),
    val slide: Slide = Slide(), val clock: Clock = Clock(), val speed: Speed = Speed(),
    val retry: List<Long> = emptyList(), val verdict: Verdict = Verdict(),
    val fields: List<Field> = emptyList(), val handles: Handles = Handles(),
    val limits: Limits = Limits(), val speeds: List<Double> = emptyList(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Prepare(val ios: Boolean = false, val android: Boolean = false, val ready: Boolean = false)

    @Serializable
    data class Levels(val silence: Double = 0.0, val loud: Double = 0.0, val none: Double = 0.0)

    @Serializable
    data class Played(val count: Long = 0, val start: Double = 0.0)

    @Serializable
    data class Handle(val start: Double = 0.0, val end: Double = 0.0)

    @Serializable
    data class Room(val left: Double = 0.0, val width: Double = 0.0)

    @Serializable
    data class Wave(val start: Double = 0.0, val middle: Double = 0.0, val end: Double = 0.0)

    @Serializable
    data class Slide(val cancel: String? = null, val lock: String? = null, val none: String? = null)

    @Serializable
    data class Clock(val near: Long? = null, val far: Long? = null, val over: Long? = null)

    @Serializable
    data class Speed(val next: Double = 0.0, val last: Double = 0.0, val kept: Double = 0.0)

    @Serializable
    data class Verdict(val ok: String = "", val slow: String = "", val gone: String = "")

    @Serializable
    data class Field(val key: String = "", val value: String = "")

    @Serializable
    data class Handles(val cell: Double = 0.0, val pitch: Double = 0.0, val handle: Double = 0.0)

    @Serializable
    data class Limits(val max: Long = 0, val countdown: Long = 0, val min: Long = 0)
}

/** A host-computed summary of tasks (issues) on the phone. */
@Serializable
data class InsightIssueBoard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val states: List<State> = emptyList(), val title: String = "",
    val filters: List<String> = emptyList(), val passes: Passes = Passes(),
    val sections: List<Section> = emptyList(), val tasks: List<Task> = emptyList(),
    val order: List<String> = emptyList(), val choices: List<Choice> = emptyList(),
    val criteria: List<Long>? = null, val pr: String? = null, val step: String? = null,
    val minutes: Long = 0, val late: Boolean = false, val due: Due = Due(),
    val number: Long? = null, val badNumber: Long? = null,
    val stages: List<String> = emptyList(), val dueChoices: List<String> = emptyList(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class State(val id: String = "", val state: String = "", val row: String? = null)

    @Serializable
    data class Passes(
        val open: Boolean = false, val mine: Boolean = false,
        val agents: Boolean = false, val done: Boolean = false,
    )

    @Serializable
    data class Group(val column: String? = null, val items: List<Long> = emptyList())

    @Serializable
    data class Section(
        val stage: String = "", val count: Long = 0,
        val showColumns: Boolean = false, val groups: List<Group> = emptyList(),
    )

    @Serializable
    data class Task(val key: String = "", val items: Long = 0)

    @Serializable
    data class Choice(val stage: String = "", val columns: Long = 0)

    @Serializable
    data class Due(
        val today: String? = null, val tomorrow: String? = null,
        val friday: String? = null, val nextWeek: String? = null,
    )
}

/** A host-computed summary of the video player's rules on the phone. */
@Serializable
data class InsightVideoControls(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val taps: List<Tap> = emptyList(), val rest: Boolean = false, val restsHeld: Boolean = false,
    val resumes: String = "", val first: String = "", val time: String = "",
    val short: String = "", val steady: String = "", val parts: Parts = Parts(),
    val unit: Unit = Unit(), val track: Track = Track(), val knob: Double = 0.0,
    val moment: Double = 0.0, val fraction: Double = 0.0, val scrub: Scrub = Scrub(),
    val step: Step = Step(), val resume: Resume = Resume(), val second: Second = Second(),
    val rests: Rests = Rests(), val knobSize: Double = 0.0, val stepSize: Double = 0.0,
    val every: Double = 0.0, val slack: Double = 0.0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Tap(val phase: String = "", val shown: Boolean = false, val tap: String = "")

    @Serializable
    data class Parts(
        val viewer: List<Boolean> = emptyList(),
        val tile: List<Boolean> = emptyList(),
        val narrow: List<Boolean> = emptyList(),
    )

    @Serializable
    data class Unit(val half: Double = 0.0, val high: Double = 0.0, val bad: Double = 0.0)

    @Serializable
    data class Track(val start: Double = 0.0, val half: Double = 0.0, val short: Double = 0.0)

    @Serializable
    data class Scrub(val soon: Boolean = false, val later: Boolean = false, val same: Boolean = false)

    @Serializable
    data class Step(val forward: Double = 0.0, val back: Double = 0.0)

    @Serializable
    data class Resume(val middle: Double = 0.0, val nearEnd: Double = 0.0, val ended: Double = 0.0)

    @Serializable
    data class Second(val whole: Long = 0, val changed: Long? = null, val same: Long? = null)

    @Serializable
    data class Rests(val bar: Long = 0, val ended: Long = 0, val scrub: Long = 0)
}

/** A host-computed summary of dashboards and widgets on the phone. */
@Serializable
data class InsightDashboardBoard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val notices: List<String> = emptyList(), val rowSizes: List<Long> = emptyList(),
    val order: List<String> = emptyList(), val moved: List<String> = emptyList(),
    val place: Place = Place(), val changed: Boolean = false, val menu: List<String> = emptyList(),
    val thumb: Thumb? = null, val dither: Long = 0, val pixels: List<Long> = emptyList(),
    val numbers: List<String> = emptyList(), val units: List<String> = emptyList(),
    val tip: String = "", val bars: Bars = Bars(), val narrow: Bars = Bars(),
    val goal: Double = 0.0, val home: String? = null, val key: String = "",
    val phase: String = "", val action: String = "", val title: String? = null,
    val agents: Long = 0, val searchFrom: Long = 0, val phases: List<String> = emptyList(),
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Place(val at: Long = 0, val count: Long = 0)

    @Serializable
    data class Thumb(
        val x: Double = 0.0, val y: Double = 0.0,
        val w: Double = 0.0, val h: Double = 0.0, val agent: String = "",
    )

    @Serializable
    data class Bars(val every: Long = 0, val values: Boolean = false)
}

/** A host-computed summary of the swipe to You through the workspace's sky. */
@Serializable
data class InsightYouSky(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val reach: Double = 0.0, val armed: Armed = Armed(), val opens: Opens = Opens(),
    val push: Boolean = false, val dens: Dens = Dens(), val progress: Double = 0.0,
    val forming: Forming = Forming(), val noise: Double = 0.0, val cell: Double = 0.0,
    val pulling: Band = Band(), val opening: Band = Band(), val reduced: Reduced = Reduced(),
    val height: Double = 0.0, val shift: Double = 0.0, val geometry: Geometry = Geometry(),
    val field: Field = Field(), val start: Double = 0.0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Armed(val at: Boolean = false, val under: Boolean = false)

    @Serializable
    data class Opens(val armed: Boolean = false, val short: Boolean = false, val flick: Boolean = false)

    @Serializable
    data class Dens(val first: Double = 0.0, val full: Double = 0.0)

    @Serializable
    data class Forming(val logo: Double = 0.0, val photo: Double = 0.0, val armed: Double = 0.0)

    @Serializable
    data class Band(
        val reach: Double = 0.0, val dens: Double = 0.0, val logo: Double = 0.0,
        val photo: Double = 0.0, val markOn: Double = 0.0, val markX: Double = 0.0,
    )

    @Serializable
    data class Reduced(val reach: Double = 0.0, val dens: Double = 0.0, val opacity: Double = 0.0)

    @Serializable
    data class Geometry(
        val frame: List<Double> = emptyList(), val logo: List<Double> = emptyList(),
        val cut: List<Double> = emptyList(), val photo: List<Double> = emptyList(),
        val cells: Double = 0.0,
    )

    @Serializable
    data class Field(val solid: Double = 0.0, val past: Double = 0.0, val clearing: Double = 0.0)
}

/** A host-computed summary of a conversation's rows, sizes, reactions and pins. */
@Serializable
data class InsightChatRows(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val insets: Insets = Insets(), val text: Sizes = Sizes(),
    val grouped: Boolean = false, val apart: Boolean = false, val key: String = "",
    val alone: Boolean = false, val plain: Boolean = false,
    val pills: List<Pill> = emptyList(), val emoji: String = "", val name: String = "",
    val pins: List<Pin> = emptyList(), val target: Target = Target(), val slash: Slash? = null,
    val title: String = "", val widths: List<Double> = emptyList(),
    val hidden: List<Boolean> = emptyList(), val mark: List<String> = emptyList(),
    val window: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Insets(
        val left: Double = 0.0, val bubbles: List<Double> = emptyList(),
        val quiet: Double = 0.0, val bare: Double = 0.0,
    )

    @Serializable
    data class Sizes(
        val name: List<Double> = emptyList(), val time: List<Double> = emptyList(),
        val code: List<Double> = emptyList(), val cell: List<Double> = emptyList(),
    )

    @Serializable
    data class Pill(
        val reaction: String = "", val emoji: String = "", val people: Long = 0,
        val agents: Long = 0, val mine: Boolean = false,
    )

    @Serializable
    data class Pin(
        val id: String = "", val thread: String? = null,
        val pinned: Long = 0, val created: Long = 0,
    )

    @Serializable
    data class Target(val kind: String = "", val id: String = "", val thread: String? = null)

    @Serializable
    data class Slash(val command: String = "", val arg: String = "")
}

/** A host-computed summary of the workspace's settings list on the phone. */
@Serializable
data class InsightSettingsBoard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val sections: List<String> = emptyList(), val groups: List<Group> = emptyList(),
    val count: Long = 0, val access: Access = Access(), val row: Row = Row(),
    val personal: Personal = Personal(), val values: List<ValueRow> = emptyList(),
    val missing: List<String> = emptyList(), val idea: String = "", val leave: Leave = Leave(),
    val name: String = "", val text: String = "", val groupsCount: Long = 0,
    val sectionsCount: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Group(val group: String = "", val label: String = "", val sections: List<String> = emptyList())

    @Serializable
    data class Access(val general: Boolean = false, val members: Boolean = false)

    @Serializable
    data class Row(
        val group: String? = null, val icon: String? = null,
        val href: String? = null, val short: String? = null,
    )

    @Serializable
    data class Personal(
        val short: List<String> = emptyList(), val shared: List<String> = emptyList(),
        val host: String? = null, val main: List<String> = emptyList(),
        val advanced: List<String> = emptyList(), val ai: List<String> = emptyList(),
    )

    @Serializable
    data class ValueRow(val key: String = "", val value: String = "")

    @Serializable
    data class Leave(val kind: String? = null, val value: String? = null)
}

/** A host-computed summary of the routines board on the phone. */
@Serializable
data class InsightRoutineBoard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val counts: Counts = Counts(), val filters: List<String> = emptyList(),
    val title: String = "", val every: Long? = null, val event: Boolean = false,
    val finished: Boolean = false, val trouble: String? = null,
    val groups: List<Group> = emptyList(), val icons: Icons = Icons(),
    val next: Next = Next(), val caption: Caption = Caption(),
    val lanes: List<String> = emptyList(), val range: Span = Span(),
    val future: List<Long> = emptyList(), val ticks: List<Tick> = emptyList(),
    val runSlots: Long = 0, val back: Long = 0, val ahead: Long = 0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Counts(val all: Long = 0, val active: Long = 0, val paused: Long = 0, val event: Long = 0)

    @Serializable
    data class Group(val agent: String = "", val routines: List<String> = emptyList())

    @Serializable
    data class Icons(
        val target: String = "",
        @kotlinx.serialization.SerialName("when") val whenText: String = "",
        val reminder: String = "",
    )

    @Serializable
    data class Next(
        val kind: String = "", val at: Long? = null, val week: Long? = null,
        val minutes: Long? = null, val h: Long? = null, val m: Long? = null,
    )

    @Serializable
    data class Caption(val kind: String = "", val count: Long = 0, val total: Long = 0)

    @Serializable
    data class Span(val from: Long = 0, val to: Long = 0)

    @Serializable
    data class Tick(val at: Long = 0, val day: Boolean = false, val pos: Double = 0.0)
}

/** A host-computed summary of the Vault's tabs, rows and access on the phone. */
@Serializable
data class InsightVaultShelf(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val counts: Counts = Counts(), val tab: String = "", val line: String = "",
    val search: String = "", val listed: Long = 0, val kinds: List<String> = emptyList(),
    val icons: List<Icon> = emptyList(), val access: Access = Access(),
    val toggled: List<String> = emptyList(), val on: Boolean = false, val same: Boolean = false,
    val problem: String? = null, val keyName: String = "", val reserved: String? = null,
    val title: String = "", val website: String? = null, val insecure: String? = null,
    val contactTitle: String = "", val formProblem: String? = null, val editProblem: String? = null,
    val code: Code = Code(), val caps: Caps = Caps(), val limits: Limits = Limits(),
    val lineKey: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Counts(val team: Long = 0, val personal: Long = 0, val connections: Long = 0)

    @Serializable
    data class Icon(val kind: String = "", val icon: String = "")

    @Serializable
    data class Access(
        val everyone: Boolean = false, val agents: List<String> = emptyList(),
        val personalEveryone: Boolean = false,
    )

    @Serializable
    data class Code(val length: Long? = null, val complete: Boolean = false, val short: Boolean = false)

    @Serializable
    data class Caps(val roles: Long = 0, val people: Long = 0, val agents: Long = 0)

    @Serializable
    data class Limits(val title: Long = 0, val keyName: Long = 0)
}

/** A host-computed summary of the connectors gallery on the phone. */
@Serializable
data class InsightConnectorGallery(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val shelves: List<Shelf> = emptyList(), val suggestions: List<String> = emptyList(),
    val tiles: List<Tile> = emptyList(), val found: String? = null,
    val actions: List<String> = emptyList(), val how: How = How(),
    val state: String? = null, val answer: Answer = Answer(), val installation: Long? = null,
    val marks: Marks = Marks(), val hasMark: Boolean = false, val brand: String = "",
    val tones: List<String> = emptyList(), val monogram: String = "", val https: Boolean = false,
    val facts: Facts = Facts(), val related: Long = 0, val category: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Shelf(val key: String = "", val count: Long = 0)

    @Serializable
    data class Tile(
        val id: String = "", val connected: Boolean = false,
        val opens: Boolean = false, val locked: Boolean = false,
    )

    @Serializable
    data class How(val slack: String = "", val githubApp: String = "")

    @Serializable
    data class Answer(
        val kind: String? = null, val state: String? = null, val code: String? = null,
        val installation: Long? = null, val problem: String? = null,
    )

    @Serializable
    data class Marks(
        val icon: String? = null, val own: String? = null,
        val server: String? = null, val none: String? = null,
    )

    @Serializable
    data class Facts(
        val tools: Long? = null, val asks: Long = 0,
        val how: String = "", val host: String? = null,
    )
}

/** A host-computed summary of the phone's calendar paging. */
@Serializable
data class InsightCalendarPager(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val today: String = "", val weekday: Long = 0, val weekStart: String = "",
    val monthStart: String = "", val nextMonth: String = "",
    val strip: Strip = Strip(), val pager: Pager = Pager(),
    val week: List<String> = emptyList(), val weeks: List<WeekRow> = emptyList(),
    val range: Span = Span(), val parsed: String? = null,
    val over: Boolean = false, val on: Boolean = false, val allDay: Boolean = false,
    val series: Boolean = false, val once: Boolean = false, val others: Long = 0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Strip(val len: Long = 0, val first: String = "", val last: String = "")

    @Serializable
    data class Pager(val len: Long = 0, val now: String = "")

    @Serializable
    data class WeekRow(val cells: List<String?> = emptyList())

    @Serializable
    data class Span(val from: String = "", val to: String = "")
}

/** A host-computed summary of a presentation's slide on the phone. */
@Serializable
data class InsightSlideDeck(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val deck: Deck = Deck(), val scale: Double = 0.0, val height: Double = 0.0,
    val fit: Fit = Fit(), val frame: Frame = Frame(), val slop: Slop = Slop(),
    val numbers: List<Long?> = emptyList(), val paragraphs: List<Paragraph> = emptyList(),
    val look: Look = Look(), val editor: String = "", val texts: List<String> = emptyList(),
    val key: String = "", val move: Long? = null, val start: Long = 0,
    val placeholder: String? = null, val part: String = "", val heldText: Boolean = false,
    val gap: Double = 0.0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Deck(val w: Double = 0.0, val h: Double = 0.0)

    @Serializable
    data class Fit(
        val w: Double = 0.0, val h: Double = 0.0,
        val left: Double = 0.0, val top: Double = 0.0,
    )

    @Serializable
    data class Frame(
        val left: Double = 0.0, val top: Double = 0.0,
        val width: Double = 0.0, val height: Double = 0.0, val rot: Double = 0.0,
    )

    @Serializable
    data class Slop(
        val top: Double = 0.0, val bottom: Double = 0.0,
        val left: Double = 0.0, val right: Double = 0.0,
    )

    @Serializable
    data class Paragraph(
        val marker: String? = null, val markerAt: Double = 0.0,
        val indent: Double = 0.0, val align: String? = null,
    )

    @Serializable
    data class Look(
        val weight: String? = null, val style: String? = null,
        val decoration: String? = null, val color: String? = null,
    )
}

/** A host-computed summary of a file's card, viewer link and PDF preview. */
@Serializable
data class InsightFileView(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val document: Document = Document(), val picture: Picture = Picture(),
    val pdf: Pdf = Pdf(), val clock: String = "", val still: Double = 0.0,
    val video: Box = Box(), val image: Box = Box(), val maxPicture: Double = 0.0,
    val tile: Tile = Tile(), val safe: String = "",
    val download: Url = Url(), val outside: Url = Url(),
    val list: String = "", val decoded: List<Decoded> = emptyList(),
    val media: String? = null, val chunks: Long = 0, val pdfMax: Long = 0,
    val localPdf: Boolean = false, val path: String = "", val step: Long? = null,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Document(
        val name: String = "", val view: String = "", val type: String = "",
        val ext: String = "", val size: Long? = null,
    )

    @Serializable
    data class Picture(
        val name: String = "", val view: String = "", val type: String = "",
        val ext: String = "", val mime: String = "",
    )

    @Serializable
    data class Pdf(
        val name: String = "", val view: String = "", val type: String = "",
        val previewable: Boolean = false,
    )

    @Serializable
    data class Box(val w: Double = 0.0, val h: Double = 0.0)

    @Serializable
    data class Tile(val width: Long = 0, val key: String = "")

    @Serializable
    data class Url(val uri: String = "", val needsSession: Boolean = false)

    @Serializable
    data class Decoded(val id: String = "", val version: Long? = null, val view: String? = null)
}

/** A host-computed summary of a live file's own conversation. */
@Serializable
data class InsightLiveTalk(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kind: String? = null, val sheet: Sheet? = null, val line: Line = Line(),
    val last: String = "", val ask: String = "", val agent: String? = null,
    val canvasPins: Long = 0, val pins: Long = 0, val open: Long = 0, val old: Long = 0,
    val anchor: Point = Point(), val under: Long? = null, val point: Point = Point(),
    val draft: Draft? = null, val page: Long = 0, val sending: Long = 0,
    val quote: Quote = Quote(), val key: String = "", val draftPin: String = "",
    val pinSize: PinSize = PinSize(), val lineKey: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Sheet(val sheet: String = "", val range: String = "")

    @Serializable
    data class Line(
        val state: String = "", val agent: String? = null,
        val text: String? = null, val count: Long = 0,
    )

    @Serializable
    data class Point(val x: Double = 0.0, val y: Double = 0.0)

    @Serializable
    data class Draft(val id: String = "", val n: Long = 0)

    @Serializable
    data class QuoteMark(
        val x: Double = 0.0, val y: Double = 0.0,
        val w: Double? = null, val h: Double? = null,
    )

    @Serializable
    data class Quote(
        val label: String = "", val mark: QuoteMark? = null,
        val time: Double? = null, val page: Long? = null, val version: Long? = null,
    )

    @Serializable
    data class PinSize(val w: Double = 0.0, val h: Double = 0.0)
}

/** A host-computed summary of the canvas board's finger targets, strokes and crops. */
@Serializable
data class InsightCanvasBoard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val distance: Double = 0.0, val target: Double = 0.0, val frameName: Double = 0.0,
    val note: Note = Note(), val newNote: Size = Size(), val newText: Size = Size(),
    val picture: Size = Size(), val pen: Pen = Pen(), val inks: Long = 0,
    val pending: String = "", val failure: String = "", val retryable: Boolean = false,
    val stretchable: Stretchable = Stretchable(), val ratio: Ratio = Ratio(),
    val ink: Ink = Ink(), val stroke: Stroke = Stroke(), val cropped: Cropped = Cropped(),
    val head: List<Double> = emptyList(), val minCrop: Double = 0.0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Note(
        val text: Double = 0.0, val pad: Double = 0.0,
        val colors: List<String> = emptyList(),
    )

    @Serializable
    data class Size(val w: Double = 0.0, val h: Double = 0.0)

    @Serializable
    data class Pen(val color: String = "", val width: Double = 0.0, val marker: Boolean = false)

    @Serializable
    data class Stretchable(
        val note: Boolean = false, val locked: Boolean = false, val arrow: Boolean = false,
    )

    @Serializable
    data class Ratio(val image: Boolean = false, val note: Boolean = false)

    @Serializable
    data class Ink(val black: Boolean = false, val white: Boolean = false)

    @Serializable
    data class Crop(
        val x: Double = 0.0, val y: Double = 0.0,
        val w: Double = 0.0, val h: Double = 0.0,
    )

    @Serializable
    data class Cropped(
        val crop: Crop = Crop(), val x: Double = 0.0, val y: Double = 0.0,
        val w: Double = 0.0, val h: Double = 0.0,
    )

    @Serializable
    data class Stroke(
        val x: Double = 0.0, val y: Double = 0.0, val w: Double = 0.0, val h: Double = 0.0,
        val points: List<Double> = emptyList(),
    )
}

/** A host-computed summary of the app's pixel drawings. */
@Serializable
data class InsightSkyField(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val bayer: Double = 0.0, val sky: Double = 0.0, val fuse: Double = 0.0,
    val bar: Double = 0.0, val track: Double = 0.0, val sweep: Double = 0.0,
    val pill: Double = 0.0, val pillWork: Double = 0.0, val horizon: Double = 0.0,
    val sprite: Sprite = Sprite(), val blink: Boolean = false,
    val grid: Grid = Grid(), val cell: Cell = Cell(),
    val webTone: Long = 0, val shaderTone: Long = 0,
    val rgba: List<Double> = emptyList(), val palette: Palette = Palette(),
    val states: List<Long> = emptyList(), val maxPlanItems: Long = 0,
    val sprites: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Sprite(val x: Double = 0.0, val y: Double = 0.0, val ghost: Boolean = false)

    @Serializable
    data class Grid(val w: Double = 0.0, val h: Double = 0.0)

    @Serializable
    data class Cell(
        val x: Double = 0.0, val y: Double = 0.0,
        val u: Double = 0.0, val v: Double = 0.0,
    )

    @Serializable
    data class Palette(val pal: List<Double> = emptyList(), val last: Long = 0)
}

/** A host-computed summary of Conversas' one list. */
@Serializable
data class InsightConversations(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val rows: Long = 0, val unread: Long = 0, val badge: Badge = Badge(),
    val count: Long = 0, val recent: Long = 0, val threads: Long = 0,
    val favorite: String? = null, val favoritesFirst: String? = null,
    val quietGeneral: Boolean = false, val quietRemoved: Long = 0,
    val rightHand: String? = null, val rest: Long = 0,
    val collapsed: List<String> = emptyList(), val toggled: List<String> = emptyList(),
    val sections: List<Section> = emptyList(), val mission: String? = null,
    val lines: Lines = Lines(), val listed: Boolean = false, val title: String = "",
    val latest: Long = 0, val questions: Long = 0, val waiting: Long = 0,
    val trouble: Trouble = Trouble(), val closed: Long = 0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Badge(val count: Long = 0, val mention: Boolean = false)

    @Serializable
    data class Section(val key: String = "", val rows: Long = 0)

    @Serializable
    data class Progress(val done: Long = 0, val total: Long = 0)

    @Serializable
    data class Lines(
        val kind: String = "",
        @kotlinx.serialization.SerialName("where") val whereText: String? = null,
        val state: String? = null, val progress: Progress? = null, val badge: Long = 0,
    )

    @Serializable
    data class Trouble(val kind: String = "", val problem: String? = null)
}

/** A host-computed summary of the servers this phone is signed in to. */
@Serializable
data class InsightServerPlaces(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val place: String = "", val server: String = "", val host: String = "",
    val slug: String = "", val prefix: String = "",
    val signedIn: List<String> = emptyList(),
    val accounts: List<Account> = emptyList(),
    val name: String = "", val cookie: String = "", val otherCookie: String = "",
    val plan: Plan = Plan(), val pushed: Pushed = Pushed(),
    val twin: String? = null, val shared: List<String> = emptyList(),
    val after: String? = null, val returnTo: String? = null, val slot: String? = null,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Account(
        val place: String = "", val id: String = "",
        val name: String = "", val email: String = "",
    )

    @Serializable
    data class Plan(
        val moves: Boolean = false, val signOut: Boolean = false, val token: String? = null,
    )

    @Serializable
    data class Pushed(val kind: String = "", val place: String? = null)
}

/** A host-computed summary of a spreadsheet's camera. */
@Serializable
data class InsightSheetCamera(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val x: Double = 0.0, val y: Double = 0.0, val zoom: Double = 0.0,
    val visible: Box = Box(), val pane: Point = Point(), val rows: Long = 0,
    val cols: Long = 0, val minZoom: Double = 0.0, val maxZoom: Double = 0.0,
    val headerH: Double = 0.0, val rowHeader: Double = 0.0, val frozen: Point = Point(),
    val drawn: Box = Box(), val cell: Cell = Cell(), val revealed: Point = Point(),
    val clamped: Point = Point(), val zoomed: Placed = Placed(), val edge: Double = 0.0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Box(val r1: Long = 0, val c1: Long = 0, val r2: Long = 0, val c2: Long = 0)

    @Serializable
    data class Point(val x: Double = 0.0, val y: Double = 0.0)

    @Serializable
    data class Cell(val row: Long = 0, val col: Long = 0)

    @Serializable
    data class Placed(val x: Double = 0.0, val y: Double = 0.0, val s: Double = 0.0)
}

/** A host-computed summary of the camera over a canvas. */
@Serializable
data class InsightCanvasCamera(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val x: Double = 0.0, val y: Double = 0.0, val zoom: Double = 0.0,
    val view: View = View(), val center: Point = Point(), val dots: Double = 0.0,
    val minZoom: Double = 0.0, val maxZoom: Double = 0.0, val fitPad: Double = 0.0,
    val dotStep: Double = 0.0, val world: Point = Point(), val zoomed: Placed = Placed(),
    val panned: Point = Point(), val fitted: Placed = Placed(), val peer: Peer = Peer(),
    val alpha: Double = 0.0, val same: Boolean = false, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class View(val w: Double = 0.0, val h: Double = 0.0)

    @Serializable
    data class Point(val x: Double = 0.0, val y: Double = 0.0)

    @Serializable
    data class Placed(val x: Double = 0.0, val y: Double = 0.0, val s: Double = 0.0)

    @Serializable
    data class Peer(
        val x: Double = 0.0, val y: Double = 0.0,
        val w: Double = 0.0, val h: Double = 0.0, val zoom: Double = 0.0,
    )
}

/** A host-computed summary of a conversation's background. */
@Serializable
data class InsightWallpaper(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kind: String = "", val color: String? = null, val label: String = "",
    val resolved: String? = null, val photo: String? = null, val dim: Double = 0.0,
    val own: Boolean = false, val kinds: List<String> = emptyList(),
    val hues: List<String> = emptyList(), val neutrals: List<String> = emptyList(),
    val sky: List<String> = emptyList(), val drawings: List<String> = emptyList(),
    val autoSky: String? = null, val fallbackAuto: String? = null, val photoPath: String = "",
    val photoDim: Double? = null, val badPath: Boolean = false, val same: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(), val line: String = "",
)

/** A host-computed summary of how a conversation looks. */
@Serializable
data class InsightChatLook(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val style: String = "", val chatTone: String = "", val dm: Boolean = false,
    val right: Boolean = false, val faces: Boolean = false, val text: String = "",
    val words: Double = 0.0, val lineHeight: Double = 0.0,
    val styles: List<String> = emptyList(), val tones: List<String> = emptyList(),
    val sizes: List<String> = emptyList(), val defaults: List<Default> = emptyList(),
    val personal: String = "", val phone: String = "", val dmDefault: DmDefault = DmDefault(),
    val chosenLook: List<String> = emptyList(), val chosenText: List<Double> = emptyList(),
    val rhythm: List<Double> = emptyList(), val summary: List<InsightSummaryRow> = emptyList(),
    val line: String = "",
) {
    @Serializable
    data class Default(val key: String = "", val value: String = "")

    @Serializable
    data class DmDefault(val style: String = "", val faces: Boolean = false)
}

/** A host-computed summary of the agents' receipt of a message. */
@Serializable
data class InsightMessageReceipts(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val seen: List<String> = emptyList(), val status: String? = null,
    val agents: List<String> = emptyList(), val done: Boolean = false,
    val referenced: List<String> = emptyList(), val mentionNeeded: Boolean = false,
    val picking: Boolean = false, val ticks: String = "", val phases: List<String> = emptyList(),
    val phaseLabels: List<PhaseLabel> = emptyList(), val picked: String = "",
    val outage: String = "", val handled: List<String> = emptyList(),
    val lateSeen: List<String> = emptyList(), val steer: String = "",
    val expected: List<String> = emptyList(), val nobody: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class PhaseLabel(val phase: String = "", val label: String = "")
}

/** A host-computed summary of the bot check before public forms. */
@Serializable
data class InsightHumanCheck(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val event: String? = null, val token: String? = null, val code: String? = null,
    val asking: Boolean = false, val broken: Boolean = false, val stays: Boolean = false,
    val actions: List<String> = emptyList(), val themes: List<String> = emptyList(),
    val events: List<String> = emptyList(), val origins: List<String> = emptyList(),
    val refusal: Boolean = false, val header: List<String>? = null, val pageUrl: String = "",
    val box: Box = Box(), val narrowBox: Double = 0.0, val lookalike: Boolean = false,
    val userPart: Boolean = false, val brokenLine: String = "", val tokenLine: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Box(val narrow: Boolean = false, val width: Double = 0.0, val height: Double = 0.0)
}

/** A host-computed summary of the picture viewer's zoom and pull. */
@Serializable
data class InsightPictureZoom(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val scale: Double = 0.0, val doubleTap: Double = 0.0, val max: Double = 0.0,
    val roomX: Double = 0.0, val roomY: Double = 0.0, val fitted: Size = Size(),
    val rect: Rect = Rect(), val placed: Placed = Placed(), val zoomAtMiddle: Double = 0.0,
    val tap: Tap = Tap(), val rubber: Double = 0.0, val clamped: Double = 0.0,
    val resisted: Double = 0.0, val closes: Boolean = false, val slowClose: Boolean = false,
    val direction: Long = 0, val progress: Double = 0.0, val pulled: Placed = Placed(),
    val line: String = "",
) {
    @Serializable
    data class Size(val width: Double = 0.0, val height: Double = 0.0)

    @Serializable
    data class Rect(
        val x: Double = 0.0, val y: Double = 0.0,
        val width: Double = 0.0, val height: Double = 0.0,
    )

    @Serializable
    data class Placed(val x: Double = 0.0, val y: Double = 0.0, val scale: Double = 0.0)

    @Serializable
    data class Tap(val x: Double = 0.0, val y: Double = 0.0)
}

/** A host-computed summary of the phone's native type scale. */
@Serializable
data class InsightTypeScale(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val os: String = "", val style: String = "", val size: Double? = null,
    val lineHeight: Double? = null, val weight: String? = null, val tracking: Double? = null,
    val variant: String = "", val variantSize: Double? = null, val variantWeight: String? = null,
    val styles: List<String> = emptyList(), val variants: List<String> = emptyList(),
    val oses: List<String> = emptyList(), val chromeMax: Double = 0.0,
    val androidWeight: String? = null, val androidTracking: Double? = null,
    val labelAndroid: LabelAndroid? = null, val scaleLarge: Double = 0.0,
    val scaled: List<Double> = emptyList(), val count: Count = Count(),
    val badge: Double = 0.0, val readingMiddle: Double = 0.0, val capsMiddle: Double = 0.0,
    val lead: List<Double> = emptyList(), val line: String? = null,
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Count(val size: Double = 0.0, val line: Double = 0.0, val weight: String = "")

    @Serializable
    data class LabelAndroid(val size: Double = 0.0, val weight: String = "")
}

/** A host-computed summary of where a web address opens in the app. */
@Serializable
data class InsightAppLinks(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val url: String = "", val href: String? = null, val web: String? = null,
    val app: Boolean = false, val sections: Long = 0, val webOnly: List<String> = emptyList(),
    val general: String? = null, val devices: String? = null, val thread: String? = null,
    val drive: String? = null, val other: String? = null, val own: String? = null,
    val chat: String = "", val safe: String = "", val summary: List<InsightSummaryRow> = emptyList(),
    val line: String? = null,
)

/** A host-computed summary of the pull that shows a conversation's times. */
@Serializable
data class InsightChatPull(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val pull: Double = 0.0, val reveal: Double = 0.0, val reached: Boolean = false,
    val opacity: Double = 0.0, val shift: Double = 0.0, val settle: String = "",
    val ms: Double = 0.0, val revealAt: Double = 0.0, val rubber: Double = 0.0,
    val finger20: Double = 0.0, val finger100: Double = 0.0, val half: Half = Half(),
    val giveWay: Double = 0.0, val rowMine: Double = 0.0, val rowOther: Double = 0.0,
    val pan: Boolean = false, val noPan: Boolean = false, val reducedMs: Double = 0.0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Half(val opacity: Double = 0.0, val shift: Double = 0.0)
}

/** A host-computed summary of what a tap on a phone banner decides. */
@Serializable
data class InsightPhoneActions(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kind: String = "", val fingerprint: String = "", val pill: String = "",
    val approval: Boolean = false, val decision: String = "", val unlock: Boolean = false,
    val reply: String? = null, val kinds: List<String> = emptyList(),
    val denyDecision: String = "", val reviewDecision: String = "", val answered: Boolean = false,
    val approvalAction: Boolean = false, val pickAction: Boolean = false, val picked: String? = null,
    val typed: String? = null, val questionLine: String = "", val present: Boolean = false,
    val alreadyShown: Boolean = false, val denial: String = "", val replyAction: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the pages of the hub. */
@Serializable
data class InsightHubPages(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val page: String = "", val title: String = "", val group: String = "",
    val known: Boolean = false, val settings: String = "", val index: Long? = null,
    val next: String = "", val previous: String = "", val pages: List<String> = emptyList(),
    val flow: List<String> = emptyList(), val notch: List<String> = emptyList(),
    val mail: List<String> = emptyList(), val settingsPages: List<SettingsPage> = emptyList(),
    val icons: List<IconPage> = emptyList(), val unknownSection: String = "",
    val flowLine: String = "", val dictationNext: String = "", val mailPrevious: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class SettingsPage(val page: String = "", val key: String = "")

    @Serializable
    data class IconPage(val page: String = "", val icon: String = "")
}

/** A host-computed summary of what the WhatsApp gateways answer to their calls. */
@Serializable
data class InsightWhatsappRest(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val device: String? = null, val link: String? = null, val me: String? = null,
    val chats: Long = 0, val version: String? = null, val assets: Long? = null,
    val links: List<String> = emptyList(), val qrPath: QR? = null,
    val launch: List<String> = emptyList(), val errorCode: String? = null,
    val zip: String? = null, val checksum: String? = null, val binary: String = "",
    val allowed: Boolean = false, val stored: List<String> = emptyList(),
    val openwa: OpenWA = OpenWA(), val line: Long = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class QR(val path: String = "", val seconds: Long = 0)

    @Serializable
    data class OpenWA(val link: String = "")
}

/** A host-computed summary of what the WhatsApp gateways send. */
@Serializable
data class InsightWhatsappGateway(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kind: String = "", val name: String = "", val url: String = "", val header: String = "",
    val received: Boolean = false, val chat: String? = null, val sender: String? = null,
    val media: String? = null, val fromMe: Boolean? = null, val mentions: Boolean? = null,
    val kinds: List<String> = emptyList(), val signature: String = "", val verified: Boolean = false,
    val wrongSecret: Boolean = false, val openwaMedia: String? = null, val document: String? = null,
    val group: Boolean = false, val same: Boolean = false, val line: String? = null,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of a web search, a question and the text read aloud. */
@Serializable
data class InsightVoiceWeb(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val web: Boolean = false, val query: String? = null, val question: Boolean = false,
    val request: Boolean = false, val app: String? = null, val webWords: Long = 0,
    val verbs: Long = 0, val questionRaw: Boolean = false, val requestRaw: Boolean = false,
    val appRaw: String? = null, val spoken: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of what a spoken command loses before it is understood. */
@Serializable
data class InsightVoiceParse(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val words: Long = 0, val cleaned: List<String> = emptyList(), val line: String = "",
    val volume: Long? = null, val parts: List<String> = emptyList(),
    val interjections: List<String> = emptyList(), val infinitives: List<Infinitive> = emptyList(),
    val imperative: String = "", val articles: String = "", val conjunctions: List<String> = emptyList(),
    val volumeOf: Long? = null, val overVolume: Long? = null, val split: List<String> = emptyList(),
    val instead: List<String> = emptyList(), val cleanedAgain: List<String> = emptyList(),
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Infinitive(val infinitive: String = "", val imperative: String = "")
}

/** A host-computed summary of what a finished turn records. */
@Serializable
data class InsightTurnSnapshot(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val record: String = "", val prompt: String = "", val files: Long = 0,
    val new: Long = 0, val added: Long = 0, val removed: Long = 0,
    val lines: Long = 0, val largest: String? = null, val failed: Long = 0,
    val records: List<String> = emptyList(), val kinds: List<String> = emptyList(),
    val turnPill: String? = null, val servicePill: String? = null, val name: String = "",
    val share: Double = 0.0, val actionLine: String = "", val filesLine: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the voice preferences and permissions. */
@Serializable
data class InsightVoiceSettings(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val language: String = "", val locale: String = "", val french: Boolean = false,
    val listen: String = "", val engine: String = "", val gender: String = "",
    val rate: Double = 0.0, val pitch: Double = 0.0, val mic: String = "",
    val speech: String = "", val allowed: Boolean = false, val keys: List<Key> = emptyList(),
    val engines: List<String> = emptyList(), val answers: List<String> = emptyList(),
    val listens: List<String> = emptyList(), val frenchLocale: String = "",
    val unknownLanguage: String = "", val unknownListen: String = "", val malePitch: Double = 0.0,
    val clampedRate: Double = 0.0, val speakDefault: Boolean = false,
    val weatherReady: Boolean = false, val pitchKey: String = "", val micLabel: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Key(val name: String = "", val key: String = "")
}

/** A host-computed summary of the spoken answer to a question. */
@Serializable
data class InsightVoiceAnswer(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val topic: String = "", val service: String = "", val configured: Boolean = false,
    val french: Boolean = false, val sessions: Long = 0, val services: List<Service> = emptyList(),
    val stripe: String = "", val github: String = "", val agents: String = "",
    val weather: String = "", val notConnected: String = "", val stateText: String = "",
    val weatherText: String = "", val plural: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Service(val topic: String = "", val name: String = "")
}

/** A host-computed summary of the topic of a spoken question. */
@Serializable
data class InsightVoiceTopics(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val question: Boolean = false, val action: Boolean = false, val topic: String? = null,
    val label: String = "", val known: Boolean = false, val weather: Boolean = false,
    @kotlinx.serialization.SerialName("when") val whenText: String = "",
    val plan: Boolean = false, val planKind: String = "",
    val service: Boolean = false, val topics: List<String> = emptyList(),
    val labels: List<Label> = emptyList(), val weatherTopic: String? = null,
    val weatherWhen: String = "", val commandTopic: String? = null, val commandLine: String = "",
    val codexPlan: String? = null, val sentMail: String? = null, val music: String? = null,
    val pills: String? = null, val namedOnly: String? = null, val isService: Boolean = false,
    val planKindOf: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Label(val topic: String = "", val label: String = "")
}

/** A host-computed summary of a spoken mail request. */
@Serializable
data class InsightVoiceMail(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val recipient: String = "", val file: String? = null, val folder: String? = null,
    val subject: String? = null, val body: String? = null, val instruction: String? = null,
    val guided: Boolean = false, val attach: Boolean = false, val addressed: String = "",
    val email: String? = null, val spelled: Boolean = false, val folderOf: String? = null,
    val subjectAnswer: String = "", val recipientAnswer: String = "", val repeated: String = "",
    val candidates: List<String> = emptyList(), val french: Boolean = false,
    val simple: String = "", val attachment: String? = null,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the languages a dictation can be pasted in. */
@Serializable
data class InsightFlowLanguages(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val chosen: String = "", val known: Boolean = false, val languages: Long = 0,
    val variants: Long = 0, val hints: Long = 0, val chosenHint: String? = null,
    val family: String? = null, val asSpoken: String = "", val englishName: String = "",
    val base: String = "", val subtag: String? = null, val variant: Boolean = false,
    val same: Boolean = false, val englishFamily: Long = 0, val sortedFirst: String? = null,
    val unknown: String? = null, val none: String = "", val hintTr: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the speech model's download row. */
@Serializable
data class InsightModelDownload(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val state: String = "", val known: Boolean = false, val label: String = "",
    val action: String = "", val ready: Boolean = false, val needs: Boolean = false,
    val percent: String? = null, val error: String? = null, val languages: Long = 0,
    val model: String = "", val states: List<String> = emptyList(),
    val labels: List<Label> = emptyList(), val actions: List<Action> = emptyList(),
    val failedLine: String = "", val unknownState: String = "", val readyLabel: String = "",
    val fallback: String = "", val fallbackApple: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
    val failedSummary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Label(val state: String = "", val label: String = "")

    @Serializable
    data class Action(val state: String = "", val action: String = "")
}

/** A host-computed summary of the pill's shape and its dots. */
@Serializable
data class InsightPillFrame(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val phase: String = "", val active: Boolean = false, val edge: String = "",
    val vertical: Boolean = false, val width: Double = 0.0, val height: Double = 0.0,
    val panelWidth: Double = 0.0, val panelHeight: Double = 0.0, val bars: Long = 0,
    val announcement: String? = null, val phases: List<String> = emptyList(),
    val edges: List<String> = emptyList(), val resting: List<Double> = emptyList(),
    val open: List<Double> = emptyList(), val barsLength: Double = 0.0,
    val barTop: Double = 0.0, val messageWidth: Double = 0.0, val quoteWidth: Double = 0.0,
    val thinking: Double = 0.0, val frame: List<Double> = emptyList(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the walkers of the Mochi troupe. */
@Serializable
data class InsightMochiTroupe(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val walkers: Long = 0, val roaming: Long = 0, val line: String = "",
    val order: List<Long> = emptyList(), val smallest: Double? = null,
    val largest: Double? = null, val hello: Boolean = false,
    val range: List<Double> = emptyList(), val speed: List<Double> = emptyList(),
    val rest: List<Double> = emptyList(), val stepMax: Double = 0.0,
    val meet: Double = 0.0, val helloEvery: Double = 0.0,
    val pokeShare: Double = 0.0, val liftShare: Double = 0.0,
    val drawX: Double = 0.0, val shadow: Double = 0.0, val moved: Double = 0.0,
    val poked: Boolean = false, val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the words, replacements and snippets of the dictionary. */
@Serializable
data class InsightDictionary(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val words: Long = 0, val replacements: Long = 0, val snippets: Long = 0,
    val useful: Boolean = false, val latestWord: String? = null,
    val lastReplacement: String? = null, val lastSnippet: String? = null,
    val files: Files = Files(), val duplicate: List<String>? = null,
    val added: List<String>? = null, val replaced: List<Replacement>? = null,
    val found: String? = null, val preview: String = "", val snippetLine: String = "",
    val usefulAtZero: Boolean = false, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Files(
        val folder: String = "", val words: String = "", val history: String = "",
        val stats: String = "", val snippets: String = "", val styles: String = "",
    )

    @Serializable
    data class Replacement(val from: String = "", val to: String = "")
}

/** A host-computed summary of the dictation settings and the per-app styles. */
@Serializable
data class InsightFlowSettings(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val engine: String = "", val known: Boolean = false, val style: String = "",
    val days: Long = 0, val kept: Boolean = false, val forever: Boolean = false,
    val history: String = "", val apps: Long = 0, val styles: String = "",
    val engines: List<String> = emptyList(), val keys: Keys = Keys(),
    val fallbackEngine: String = "", val fallbackStyle: String = "",
    val mail: String = "", val unknownApp: String = "", val mailLine: String = "",
    val neverLabel: String = "", val foreverLabel: String = "", val cutoff: Long? = null,
    val keptToday: Boolean = false, val translate: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Keys(
        val engine: String = "", val history: String = "", val cleanup: String = "",
        val prompt: String = "", val translate: String = "", val style: String = "",
    )
}

/** A host-computed summary of the words-per-day bars of the statistics chart. */
@Serializable
data class InsightChartBars(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val days: Long = 0, val wide: Boolean = false, val spacing: Double = 0.0,
    val labelEvery: Long = 0, val labels: List<String> = emptyList(),
    val heights: List<Double> = emptyList(), val peak: Long? = null, val quiet: Long = 0,
    val apps: List<App> = emptyList(), val hasApps: Boolean = false,
    val weekWide: Boolean = false, val weekTone: String = "", val weekLabel: String = "",
    val dayNumber: String = "", val firstHeight: Double = 0.0, val appsLine: String = "",
    val top: Long = 0, val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class App(val name: String = "", val words: Long = 0, val share: Long = 0)
}

/** A host-computed summary of whether a dictation's clean-up is believable. */
@Serializable
data class InsightCleanup(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val said: Long = 0, val cleaned: Long = 0, val growth: Double = 0.0,
    val believed: Boolean = false, val transform: Boolean = false,
    val sections: List<String> = emptyList(), val model: String = "",
    val timeout: Double = 0.0, val toolStart: Double = 0.0,
    val unwrapped: String = "", val tagged: String = "", val tone2: String = "",
    val app: String? = null, val wordLine: String? = null, val fillerOnly: Boolean = false,
    val cleanSystem: String = "", val promptSystem: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the dictation history grouped by day. */
@Serializable
data class InsightFlowHistory(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val days: Long = 0, val entries: Long = 0, val today: Long = 0,
    val titles: List<String> = emptyList(), val todayTitle: String = "",
    val yesterdayTitle: String = "", val olderTitle: String = "", val found: Long = 0,
    val firstLine: String = "", val words: Long = 0, val dayKey: String = "", val apart: Long = 0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of fixing the speech recognition in a transcript. */
@Serializable
data class InsightNoteCorrect(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val lines: Long = 0, val fixed: Long = 0, val batches: Long = 0, val names: Long = 0,
    val fixable: Long = 0, val plausible: Boolean = false, val rewrite: Boolean = false,
    val distance: Long = 0, val terms: List<String> = emptyList(), val raw: String? = null,
    val named: Boolean = false, val given: Boolean = false, val batch: Long = 0,
    val tokens: Long = 0, val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of who writes a call's summary. */
@Serializable
data class InsightNoteSummary(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val engine: String = "", val label: String = "", val known: Boolean = false,
    val writes: Boolean = false, val words: Long = 0, val parts: Long = 0, val split: Boolean = false,
    val engines: List<String> = emptyList(), val labels: List<Label> = emptyList(),
    val fallback: String = "", val person: String = "", val limit: Long = 0, val tokens: Long = 0,
    val partSize: Long = 0, val shape: Shape = Shape(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Label(val engine: String = "", val label: String = "")

    @Serializable
    data class Limits(val titleWords: Long = 0, val keyPoints: Long = 0)

    @Serializable
    data class Todo(val text: String = "", val owner: String? = null, val due: String? = null)

    @Serializable
    data class Shape(
        val title: String = "", val summary: String = "",
        @kotlinx.serialization.SerialName("key_points") val keyPoints: List<String> = emptyList(),
        val todos: List<Todo> = emptyList(), val limits: Limits = Limits(),
    )
}

/** A host-computed summary of the Live Activity on the Lock Screen. */
@Serializable
data class InsightLiveActivity(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val toneName: String = "", val colour: String = "", val compact: String = "",
    val active: Boolean = false, val bar: List<Boolean> = emptyList(), val approval: Boolean = false,
    val timer: Boolean = false, val others: Long = 0, val waitingCompact: String = "",
    val approvalWaiting: Boolean = false, val maxSteps: Long = 0, val steps: Long = 0,
    val doneText: String = "", val questionText: String = "", val quietText: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the phone's notifications for the Mac. */
@Serializable
data class InsightPhoneNotify(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val quiet: Boolean = false, val announced: Long = 0, val silenced: Long = 0, val waiting: Long = 0,
    val notifyDone: Boolean = false, val mochiSounds: Boolean = false, val fresh: Long = 0,
    val quietFrom: Long = 0, val quietTo: Long = 0, val question: String? = null,
    val answeredInApp: String? = null, val pick: String = "", val picked: Long? = null,
    val event: String? = null, @kotlinx.serialization.SerialName("repeat") val repeatResult: String? = null, val kept: List<String> = emptyList(),
    val approval: String = "", val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of what the phone shows for one service. */
@Serializable
data class InsightServiceSnapshot(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val connected: Long = 0, val services: Long = 0, val warnings: Long = 0,
    val rows: List<Row> = emptyList(), val writes: Long = 0, val deleted: List<String> = emptyList(),
    val record: String = "", val pill: String? = null, val phone: Boolean = false,
    val session: Boolean = false, val notConnected: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Row(
        val pill: String = "", val connected: Boolean = false, val tone: String? = null, val line: String = "",
    )
}

/** A host-computed summary of a service seen up close on the phone. */
@Serializable
data class InsightServiceDetail(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val toneName: String = "", val label: String = "", val colour: String = "",
    val face: String = "", val known: Boolean = false, val sections: Long = 0,
    val confirmFirst: Long = 0, val result: Boolean? = null, val record: String = "",
    val pill: String? = null, val offered: Boolean = false, val wrongTarget: Boolean = false,
    val confirm: String? = null, val plainRuns: String? = null, val resultLine: String = "",
    val bannerFor: Long = 0, val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the glow behind a session. */
@Serializable
data class InsightAgentBackdrop(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val glow: String = "", val dull: Boolean = false, val points: List<Point> = emptyList(),
    val drifting: Long = 0, val frameMs: Long = 0, val whiteGlow: String = "",
    val redGlow: String = "", val badGlow: String = "", val center: List<Double> = emptyList(),
    val drift: Double = 0.0, val wrapped: Double = 0.0, val alphas: List<Double> = emptyList(),
    val grid: Long = 0, val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Point(val x: Double = 0.0, val y: Double = 0.0)
}

/** A host-computed summary of the turns a phone saw and today's tally. */
@Serializable
data class InsightTurnArchive(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val turns: Long = 0, val files: Long = 0, val added: Long = 0, val removed: Long = 0,
    val sessions: Long = 0, val kept: Long = 0, val pastFirst: Long? = null, val lines: String = "",
    val todayMidnight: Long = 0, val hasContent: Boolean = false, val emptyTurn: Boolean = false,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of searching turns and indexing them for Spotlight. */
@Serializable
data class InsightSpotlightIndex(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val records: Long = 0, val expired: Long = 0, val enabled: Boolean = false,
    val domain: String = "", val id: String = "", val pill: String? = null, val title: String = "",
    val keywords: List<String> = emptyList(), val snippet: String = "", val short: String = "",
    val description: String = "", val expiryDays: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of balances from exchange accounts and wallets. */
@Serializable
data class InsightPortfolio(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val total: String = "", val holdings: Long = 0, val exchanges: Long = 0,
    val allocations: List<Share> = emptyList(), val largest: Share? = null,
    val formatBig: String = "", val formatDust: String = "", val amountSmall: String = "",
    val coinbaseKey: String = "", val coinbaseSecret: String = "", val okxPassphrase: Boolean = false,
    val prefix: String = "", val ethChains: Long = 0, val btcChains: Long = 0, val change: String = "",
    val exchangesList: List<String> = emptyList(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Share(val symbol: String = "", val share: Double = 0.0)
}

/** A host-computed summary of coin prices and their 24 h change. */
@Serializable
data class InsightCryptoQuotes(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val coins: Long = 0, val up: Long = 0, val rows: List<Row> = emptyList(),
    val pairUsd: String = "", val pairEur: String = "", val ticker: List<Double>? = null,
    val candles: List<Double> = emptyList(), val parsed: List<String> = emptyList(),
    val alert: Double = 0.0, val big: String = "", val small: String = "", val change: String = "",
    val exchange: List<String> = emptyList(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Row(
        val symbol: String = "", val price: String = "", val change: String = "",
        val direction: String = "", val spark: Long = 0,
    )
}

/** A host-computed summary of sweeping the inbox of dropped files. */
@Serializable
data class InsightInboxSweep(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val entries: Long = 0, val kept: Long = 0, val removing: Long = 0, val hidden: Long = 0,
    val keepDays: Long = 0, val keepMs: Long = 0, val hiddenSwept: Boolean = false,
    val staleAfter: Boolean = false, val freshStamp: Boolean = false, val animationMs: Long = 0,
    val progressAt: Long = 0, val growAt: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of dropping a file on a session and typing its path. */
@Serializable
data class InsightClipboardPaste(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val files: Long = 0, val target: String? = null, val outcome: String = "",
    val playsSound: Boolean = false, val refusal: String? = null, val text: String = "",
    val refusedOutcome: String = "", val refusedWhy: String? = null, val noFiles: String? = null,
    val noTarget: String? = null, val restores: Boolean = false, val keepsTheirs: Boolean = false,
    val restoreMs: Long = 0, val waitMs: Long = 0, val maxFiles: Long = 0,
    val truncated: Boolean = false, val closes: Boolean = false, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the now-playing bar and its drag. */
@Serializable
data class InsightNowPlayingBar(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val fraction: Double = 0.0, val elapsed: String = "", val left: String = "",
    val dragging: Boolean = false, val canSeek: Boolean = false, val height: Double = 0.0,
    val knob: Boolean = false, val volume: Long = 0, val glyph: String = "",
    val dragFraction: Double = 0.0, val dragElapsed: String = "", val seekHalf: Double = 0.0,
    val atHalf: Double = 0.0, val idleHeight: Double = 0.0, val activeHeight: Double = 0.0,
    val volumeAt: Long = 0, val long: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of a payment account's balance and charges. */
@Serializable
data class InsightStripeBalance(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val primary: String? = null, val currencies: Long = 0, val charges: Long = 0,
    val firstCharge: String? = null, val firstStatus: String? = null, val secretKey: String = "",
    val publishableKey: String = "", val usable: Boolean = false, val error401: String = "",
    val error403: String = "", val symbol: String = "", val noSymbol: String = "",
    val keep: Long = 0, val poll: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of a noted call's transcript. */
@Serializable
data class InsightNoteBuilder(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val speakers: Long = 0, val lines: Long = 0, val mine: Long = 0, val others: Long = 0,
    val shares: List<Share> = emptyList(), val solid: List<String> = emptyList(),
    val merged: List<String> = emptyList(), val echoRemoved: Boolean = false,
    val pauseSeconds: Double = 0.0, val maxLineSeconds: Double = 0.0, val meId: String = "",
    val speakersNamed: List<String> = emptyList(), val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Share(val speaker: String = "", val share: Double = 0.0)
}

/** A host-computed summary of running a phone-written instruction on the Mac. */
@Serializable
data class InsightPhoneInstructions(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val executable: String? = null, val expired: Boolean = false, val refusal: String? = null,
    val poll: Long = 0, val arguments: List<String> = emptyList(), val pushes: Boolean = false,
    val fastPoll: Long = 0, val slowPoll: Long = 0, val maxAge: Long = 0, val canRun: Boolean = false,
    val noClaude: String? = null, val tooOld: String? = null, val popped: String? = null,
    val plain: String? = null, val folder: String? = null, val resume: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of what changed between two GitHub polls. */
@Serializable
data class InsightPulseEvents(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val mine: Long = 0, val review: Long = 0, val branches: Long = 0,
    val pending: Boolean = false, val stale: Boolean = false,
    val events: List<Event> = emptyList(), val alert: Alert? = null,
    val kinds: List<String> = emptyList(), val ciFailure: String = "", val ciPending: String = "",
    val reviewApproved: String = "", val failureWord: String = "", val pendingWord: String = "",
    val pollSeconds: Long = 0, val firstPoll: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Event(val kind: String = "", val subject: String = "")

    @Serializable
    data class Alert(val kind: String = "", val text: String = "", val id: String = "")
}

/** A host-computed summary of a GitHub contribution calendar. */
@Serializable
data class InsightContributions(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val total: Long = 0, val weeks: Long = 0, val days: Long = 0, val active: Long = 0,
    val quiet: Long = 0, val longestRun: Long = 0, val counted: Long = 0,
    val busiest: Busiest? = null, val levels: List<Long> = emptyList(),
    val monthDays: Long = 0, val yearWeeks: Long = 0, val firstLevel: String = "",
    val topLevel: String = "", val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class Busiest(val date: String = "", val count: Long = 0)
}

/** A host-computed summary of rewriting a settings file the app does not own. */
@Serializable
data class InsightSettingsFile(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val file: String = "", val safe: Boolean = false, val hooks: Long = 0, val event: String = "",
    val backup: String = "", val temp: String = "", val mode: Long = 0,
    val absent: Boolean = false, val blank: Boolean = false, val badHooks: Boolean = false,
    val shownWins: Boolean = false, val staleWins: Boolean = false, val backupTaken: String = "",
    val keptMode: Long = 0, val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of how a new Claude Code session is started. */
@Serializable
data class InsightLaunchScript(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val terminal: String = "", val canLaunch: Boolean = false, val way: String = "",
    val opensFile: Boolean = false, val warpOpens: Boolean = false,
    val kittyArgv: List<String>? = null, val ghosttyArgv: List<String>? = null,
    val prompt: String = "", val hasPrompt: Boolean = false, val dropped: Long = 0,
    val drop: String = "", val script: String = "", val quoted: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of where a Claude session runs. */
@Serializable
data class InsightClaudeHost(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val host: String? = null, val name: String = "", val pill: String = "",
    val terminal: Boolean = false, val cards: Boolean = false, val hooks: Long = 0,
    val hooksPresent: Boolean = false, val fromProgram: String? = null, val programBundle: String? = null,
    val editorName: String = "", val editorPill: String = "", val terminalNames: Long = 0,
    val warpId: String? = null, val hookLine: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of a work stretch and the review ask. */
@Serializable
data class InsightWorkStreak(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val going: Boolean = false, val worked: Long? = null, val tiredness: Double = 0.0,
    val mood: String = "", val untilSleepy: Long? = null, val breakGap: Long = 0,
    val sleepyAfter: Long = 0, val verySleepyAfter: Long = 0, val moments: Long = 0,
    val needed: Long = 0, val phoneNeeded: Long = 0, val shouldAsk: Boolean = false,
    val asked: String? = null, val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the macOS keyboard shortcuts and their defaults. */
@Serializable
data class InsightShortcutSpecs(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val actionCount: Long = 0, val display: String? = null, val carbon: Long? = null,
    val keyCode: Long? = null, val flags: Long? = null, val island: String? = null,
    val islandEnabled: Boolean = false, val clashes: List<String> = emptyList(),
    val nonAppStore: List<String> = emptyList(), val enabled: Long = 0,
    val islandKey: String = "", val chatKey: String = "", val keyName: String = "",
    val hasModifier: Boolean? = null, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the permission requests waiting for a decision. */
@Serializable
data class InsightApprovalQueue(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val count: Long = 0, val head: String? = null, val pill: String? = null, val tool: String? = null,
    val position: Long? = null, val mixed: Boolean = false, val full: Boolean = false,
    val free: Long = 0, val max: Long = 0, val timeout: Long = 0, val left: Long? = null,
    val expired: Long = 0, val toolResolved: Long = 0, val sessionResolved: Long = 0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the questions waiting for an answer. */
@Serializable
data class InsightQuestionQueue(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val count: Long = 0, val head: String? = null, val pill: String? = null, val record: String? = null,
    val slot: Long? = null, val full: Boolean = false, val free: Long = 0, val max: Long = 0,
    val claudeCount: Long = 0, val secondSlot: Long? = null, val secondRecord: String? = null,
    val cursorRecord: String? = null, val timeout: Long = 0, val left: Long? = null,
    val timedOut: Long = 0, val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the caption capsule under the island. */
@Serializable
data class InsightCaptionBox(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val width: Double = 0.0, val height: Double = 0.0, val textWidth: Double = 0.0,
    val full: Double = 0.0, val twoLine: Double = 0.0, val body: Double = 0.0,
    val more: Boolean = false, val expanded: Boolean = false, val scrolls: Boolean = false,
    val chevron: Long = 0, val heard: String = "", val listening: String = "",
    val hidesIn: Long = 0, val hangsAt: Double = 0.0, val maxBody: Double = 0.0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of what a spoken command becomes. */
@Serializable
data class InsightVoiceIntents(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kind: String = "", val label: String = "", val intentCount: Long = 0,
    val complete: Boolean = false, val reversible: Boolean = false, val inverse: String? = null,
    val missing: String? = null, val musicTargets: List<String> = emptyList(),
    val replace: String = "", val replaceComplete: Boolean = false, val list: String = "",
    val listCount: Long = 0, val pauseComplete: Boolean = false, val playBare: Boolean = false,
    val question: String? = null, val result: String = "", val mail: String = "",
    val nextMail: String? = null, val askAgain: Boolean = false, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of turning a spoken name into a pill. */
@Serializable
data class InsightEntityResolve(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val query: String = "", val normalised: String = "", val id: String? = null, val by: String = "",
    val aliasWord: String = "", val fuzzy: String? = null, val fuzzyDistance: Long? = null,
    val ambiguous: String = "", val aliasCount: Long = 0, val isAlias: Boolean = false,
    val near: Boolean = false, val exact: String? = null,
    val nearMatches: List<NearMatch> = emptyList(), val distance: Long = 0, val tolerance: Long = 0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
) {
    @Serializable
    data class NearMatch(val id: String = "", val distance: Long = 0)
}

/** A host-computed summary of the last things the microphone heard. */
@Serializable
data class InsightTranscriptLog(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val count: Long = 0, val kept: Long = 0, val newest: String? = null, val origin: String? = null,
    val label: String? = null, val common: String? = null, val origins: List<String> = emptyList(),
    val parserCount: Long? = null, val lastParser: String? = null, val age: String = "",
    val short: String = "", val worth: Boolean = false, val text: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of when speech starts and ends on the microphone. */
@Serializable
data class InsightEnergyVad(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val rate: Double = 0.0, val active: Boolean = false, val calibrating: Boolean = false,
    val noise: Double = 0.0, val power: String = "", val ratio: Double = 0.0,
    val calibLimit: Long = 0, val silenceLimit: Long = 0, val activeLimit: Long = 0,
    val silenceMs: Long = 0, val calibMs: Long = 0, val slowerCalib: Long = 0,
    val rise: Double = 0.0, val fall: Double = 0.0, val quietLine: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of finding the wake phrase in a transcript. */
@Serializable
data class InsightWakePhrase(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val matched: Boolean = false, val command: String = "", val end: Long = 0,
    val normalised: String = "", val aliases: Long = 0, val patterns: Long = 0,
    val heads: List<String> = emptyList(), val wakeWord: Boolean = false, val head: Boolean = false,
    val repeats: Long = 0, val start: Long? = null, val bare: String = "", val missing: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of when a spoken command is taken as finished. */
@Serializable
data class InsightTurnEnd(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val silence: Long = 0, val label: String = "", val extending: Boolean = false,
    val words: Long = 0, val needsRoom: Boolean = false, val answer: Long = 0, val ceiling: Long = 0,
    val left: Long = 0, val over: Boolean = false, val ends: Boolean = false, val closer: String? = null,
    val endLine: String = "", val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of what several sessions behind one pill show. */
@Serializable
data class InsightSessionBoard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val sessions: Long = 0, val waiting: Long = 0, val shown: String? = null, val rank: String? = null,
    val lists: Boolean = false, val best: String? = null, val hold: Boolean = false,
    val popOut: Boolean = false, val foldsAt: Long? = null, val places: List<String> = emptyList(),
    val steps: Long = 0, val maxSteps: Long = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of the phone link's pairing side. */
@Serializable
data class InsightLinkProtocol(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val version: Long = 0, val port: Long = 0, val service: String = "",
    val fingerprint: String? = null, val instance: String = "", val tokenOk: Boolean = false,
    val tokenLength: Long = 0, val link: String = "", val local: Boolean = false,
    val localV6: Boolean = false, val color: Boolean = false,
    val project: String? = null, val steps: List<String> = emptyList(), val maxLine: Long = 0,
    val sessionsMax: Long = 0, val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of where the island lives. */
@Serializable
data class InsightIslandPlacement(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val placement: String = "", val corner: Boolean = false, val pills: Long = 0,
    val originX: Double = 0.0, val originY: Double = 0.0,
    val snap: String? = null, val tile: Double = 0.0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed summary of what the focus timer says. */
@Serializable
data class InsightFocusDisplay(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val phase: String = "", val paused: Boolean = false, val pill: String = "",
    val banner: String? = null, val stale: String? = null, val percent: Long = 0,
    val pausedLine: String = "", val polling: Boolean = false, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed power summary. */
@Serializable
data class InsightPowerLid(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val state: String = "", val battery: Int? = null, val rule: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed tailnet summary. */
@Serializable
data class InsightTailnet(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val hosts: Int = 0, val tailnet: Int = 0, val lan: Int = 0, val dns: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed free day summary. */
@Serializable
data class InsightFreeDay(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val state: String = "", val bots: Int = 0, val left: Long = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed teach mode summary. */
@Serializable
data class InsightTeach(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val steps: Int = 0, val shots: Int = 0, val place: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed agent profile summary. */
@Serializable
data class InsightAgentProfiles(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val profiles: Int = 0, val claude: Int = 0, val codex: Int = 0, val slug: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed chat search summary. */
@Serializable
data class InsightMessageSearch(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val hits: Int = 0, val words: Int = 0, val snippet: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed voice text summary. */
@Serializable
data class InsightVoiceText(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val words: Int = 0, val seconds: Long = 0, val spoken: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed document block summary. */
@Serializable
data class InsightDocBlocks(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val blocks: Int = 0, val charts: Int = 0, val images: Int = 0, val fixed: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed slide layout summary. */
@Serializable
data class InsightSlideLayout(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val slides: Int = 0, val visuals: Int = 0, val kind: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed side thread summary. */
@Serializable
data class InsightSideThreads(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val threads: Int = 0, val live: Int = 0, val rollUp: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed document sheet summary. */
@Serializable
data class InsightDocSheets(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val sheets: Int = 0, val rows: Int = 0, val name: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed work note summary. */
@Serializable
data class InsightWorkNotes(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val sent: Long = 0, val left: Long = 0, val note: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed bot document summary. */
@Serializable
data class InsightDocMake(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val made: Int = 0, val images: Int = 0, val name: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed morning digest summary. */
@Serializable
data class InsightTodayDigest(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val needs: Int = 0, val done: Int = 0, val day: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed bot hand-off summary. */
@Serializable
data class InsightHandoffs(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val hops: Int = 0, val bots: Int = 0, val paused: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed chat goal summary. */
@Serializable
data class InsightChatGoals(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val goals: Int = 0, val active: Int = 0, val percent: Int = 0, val status: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed usage sources summary. */
@Serializable
data class InsightUsageSources(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val sources: Int = 0, val logs: Int = 0, val databases: Int = 0, val dir: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed usage database summary. */
@Serializable
data class InsightUsageDb(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val rows: Int = 0, val databases: Int = 0, val skipped: Int = 0, val database: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed usage log summary. */
@Serializable
data class InsightUsageLogs(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val models: Int = 0, val tokens: Long = 0, val cost: Double = 0.0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed phone push summary. */
@Serializable
data class InsightPhonePush(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val devices: Int = 0, val queue: Int = 0, val collapse: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed OS notification summary. */
@Serializable
data class InsightOsNotices(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val access: String = "", val channel: String = "", val seq: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed login scope summary. */
@Serializable
data class InsightLoginScopes(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val members: Int = 0, val mode: String = "", val line: String = "", val scope: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed plan limits summary. */
@Serializable
data class InsightPlanLimits(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val windows: Int = 0, val agents: Int = 0, val state: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed skill library summary. */
@Serializable
data class InsightSkillLibrary(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val skills: Int = 0, val taught: Int = 0, val slug: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed file store summary. */
@Serializable
data class InsightFileStore(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val files: Int = 0, val pages: Int = 0, val name: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed ACP registry summary. */
@Serializable
data class InsightAcpRegistry(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kind: String = "", val agents: Int = 0, val builtins: Int = 0, val packagename: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed agent cursor summary. */
@Serializable
data class InsightAgentCursor(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val support: String = "", val glide: Int = 0, val reaction: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Telegram channel summary. */
@Serializable
data class InsightTelegram(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val channels: Int = 0, val allowed: Int = 0, val updates: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed bot transfer bundle summary. */
@Serializable
data class InsightBotBundle(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val threads: Int = 0, val files: Int = 0, val words: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed sealed backup file summary. */
@Serializable
data class InsightBackupFile(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val frames: Int = 0, val paths: Int = 0, val safe: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed backup model summary. */
@Serializable
data class InsightBackups(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val candidates: Int = 0, val picked: String = "", val blocked: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed bot screen summary. */
@Serializable
data class InsightBotScreens(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val screens: Int = 0, val awake: Int = 0, val watchers: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed cloud agent setup summary. */
@Serializable
data class InsightAgentSetup(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val state: String = "", val attempt: Int = 0, val progress: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed agent input card summary. */
@Serializable
data class InsightAgentInput(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kind: String = "", val fields: Int = 0, val options: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed character library summary. */
@Serializable
data class InsightCharacters(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val count: Int = 0, val room: Int = 0, val agent: String = "", val file: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed update-restart resume summary. */
@Serializable
data class InsightUpdateResume(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val verdict: String = "", val queued: Int = 0, val threads: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed app update summary. */
@Serializable
data class InsightAppUpdate(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val state: String = "", val percent: Int = 0, val version: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed cloud export summary. */
@Serializable
data class InsightCloudExport(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val entries: Int = 0, val method: Int = 0, val crc: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Mochi head geometry summary. */
@Serializable
data class InsightMochiGeometry(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val eyes: Int = 0, val radius: Double = 0.0, val points: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed device login summary. */
@Serializable
data class InsightDeviceLogin(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val state: String = "", val url: String = "", val code: String = "", val expires: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed apps directory summary. */
@Serializable
data class InsightAppsDir(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val listed: Int = 0, val unlisted: Int = 0, val reason: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed kept cloud pages summary. */
@Serializable
data class InsightCloudPages(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val pages: Int = 0, val hash: String = "", val sealed: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed cloud file copies summary. */
@Serializable
data class InsightCloudFiles(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val copies: Int = 0, val size: String = "", val budget: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed anonymous analytics summary. */
@Serializable
data class InsightAnalytics(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val queued: Int = 0, val flush: Int = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed launch credit summary. */
@Serializable
data class InsightCredit(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val state: String = "", val line: String = "", val models: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed mail plan summary. */
@Serializable
data class InsightMailPlan(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val phase: String = "", val status: String = "", val run: String = "",
    val file: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Ogg/Opus framing summary. */
@Serializable
data class InsightOgg(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val packets: Int = 0, val pages: Int = 0, val samples: Int = 0, val ms: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed cloud-computer cache summary. */
@Serializable
data class InsightCloudCache(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val keys: Int = 0, val pruned: Int = 0, val file: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed diff card summary. */
@Serializable
data class InsightDiffCard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val file: String = "", val added: Int = 0, val removed: Int = 0,
    val lines: Int = 0, val note: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed OAuth loopback return summary. */
@Serializable
data class InsightAuthReturn(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val port: Int = 0, val path: String = "/", val hosts: Int = 0, val state: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed PCM/WAV audio summary. */
@Serializable
data class InsightPcmAudio(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val header: Int = 0, val rate: Int = 0, val duration: Int = 0, val downmix: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed MCP bridge summary. */
@Serializable
data class InsightMcpBridge(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val keys: Int = 0, val port: Int = 0, val apps: String = "",
    val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed connected app accounts summary. */
@Serializable
data class InsightAppAccounts(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val accounts: Int = 0, val default: String = "", val text: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed live-view frame summary. */
@Serializable
data class InsightLiveFrames(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val tiers: Int = 0, val start: Int = 0, val skip: Int = 0, val slow: Int = 0,
    val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed calendar detail summary. */
@Serializable
data class InsightCalendarDetail(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val levels: Int = 0, val bookings: Int = 0, val day: String = "",
    val range: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed what's-new card summary. */
@Serializable
data class InsightWhatsNewView(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val items: Int = 0, val stat: String = "", val button: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed forge card summary. */
@Serializable
data class InsightForgeCard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val providers: Int = 0, val section: String = "", val refresh: String = "",
    val title: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed integration card summary. */
@Serializable
data class InsightIntegrationCards(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val integrations: Int = 0, val label: String = "", val color: String = "",
    val key: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Flow dictation summary. */
@Serializable
data class InsightFlow(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val keys: Int = 0, val id: String = "", val clock: String = "",
    val speaker: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed view and ticker rules summary. */
@Serializable
data class InsightViewRules(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val views: Int = 0, val ticker: Boolean = false, val tone_color: String = "",
    val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed desktop Mochi frame summary. */
@Serializable
data class InsightDesktopFrames(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val draw: Double = 0.0, val margin: Double = 0.0,
    val awake: Double = 0.0, val asleep: Double = 0.0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed hub hero theme summary. */
@Serializable
data class InsightHubThemes(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val themes: Int = 0, val cast: Int = 0, val color: String = "",
    val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed script font stack summary. */
@Serializable
data class InsightFonts(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val families: Int = 0, val windows: Int = 0, val linux: Int = 0,
    val script: String = "", val font: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed upload canvas summary. */
@Serializable
data class InsightUploadCanvas(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val chips: Int = 0, val button: String = "", val font: String = "",
    val right: Double = 0.0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed plan pill summary. */
@Serializable
data class InsightPlanPills(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val pills: Int = 0, val view: String = "", val mode: String = "",
    val color: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed mini Mochi summary. */
@Serializable
data class InsightMiniBots(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val minis: Int = 0, val body: Double = 0.0, val canvas: Int = 0,
    val state: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed overview task ticker summary. */
@Serializable
data class InsightTicker(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val rows: Int = 0, val queue: Int = 0, val height: Double = 0.0,
    val progress: Double = 0.0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed weekly recap sent to the phone. */
@Serializable
data class InsightRecapPhone(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val week: String = "", val sessions: String = "", val agent: String = "",
    val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed weekly recap share card summary. */
@Serializable
data class InsightShareCard(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val width: Int = 0, val height: Int = 0, val badges: Int = 0,
    val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed hub frame gate summary. */
@Serializable
data class InsightFrames(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val viewport: String = "", val onscreen: Boolean = false, val pixels: Double = 0.0,
    val gate: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed built-in sound summary. */
@Serializable
data class InsightSounds(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val sounds: Int = 0, val mochi: Int = 0, val volume: Int = 0,
    val file: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed subscription status summary. */
@Serializable
data class InsightSubscriptions(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val providers: Int = 0, val on: Int = 0, val ready: Int = 0,
    val chip: String = "", val first: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed upload drop choreography summary. */
@Serializable
data class InsightUploadSeq(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val markers: Int = 0, val drop: Double = 0.0, val progress: Double = 0.0,
    val phase: String = "", val follow: Double = 0.0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed shortcut key combo summary. */
@Serializable
data class InsightKeyCombos(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val max: Int = 0, val codes: Int = 0, val combo: String = "",
    val mask: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed local calendar summary. */
@Serializable
data class InsightCalendar(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val bookings: Int = 0, val grid: Int = 0, val day: String = "",
    val next: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed per-pill colour summary. */
@Serializable
data class InsightPillColors(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val palette: Int = 0, val colored: Int = 0, val color: String = "",
    val nearest: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Mochi greeting summary. */
@Serializable
data class InsightGreeting(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val markers: Int = 0, val end: Double = 0.0, val leave: Double = 0.0,
    val diameter: Double = 0.0, val bounds: Double = 0.0, val collapse: Double = 0.0,
    val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Mochi wardrobe summary. */
@Serializable
data class InsightWardrobe(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val selections: Int = 0, val outfits: Int = 0, val selection: String = "",
    val season: String = "", val resolved: String = "", val label: String = "",
    val header: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed island agents summary. */
@Serializable
data class InsightIslandAgents(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val known: Int = 0, val approvals: Int = 0, val fallbacks: Int = 0,
    val name: String = "", val color: String = "", val pill: String = "",
    val valid: String? = null, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed approval hooks summary. */
@Serializable
data class InsightHooks(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val hooks: Int = 0, val tools: Int = 0, val views: Int = 0,
    val settled: Boolean = false, val view: String = "", val step: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed island FSM summary. */
@Serializable
data class InsightFsm(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val states: Int = 0, val homeDelay: Double = 0.0, val petitDelay: Double = 0.0,
    val state: String = "", val entered: String = "", val left: String = "",
    val due: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed settings search summary. */
@Serializable
data class InsightSettingsSearch(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val pages: Int = 0, val kinds: Int = 0, val hits: Int = 0,
    val words: Int = 0, val first: String = "", val hit: String = "",
    val label: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed update state summary. */
@Serializable
data class InsightUpdateState(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val phases: Int = 0, val checks: Int = 0, val offers: Int = 0,
    val phase: String = "", val version: String = "", val progress: String = "",
    val header: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed phone chat summary. */
@Serializable
data class InsightPhoneChat(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val allowed: Int = 0, val providers: Int = 0, val max: Int = 0,
    val id: String = "", val provider: String? = null, val model: String? = null,
    val usable: Int = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed app state summary. */
@Serializable
data class InsightState(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val badges: Int = 0, val sources: Int = 0, val roles: Int = 0,
    val maxDiffs: Int = 0, val ttl: Int = 0, val task: String = "",
    val kept: Boolean = false, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed launch summary. */
@Serializable
data class InsightLaunch(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val projects: Int = 0, val targets: Int = 0, val name: String = "",
    val path: String = "", val absolute: Boolean = false, val rows: Int = 0,
    val height: Int = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed file diff summary. */
@Serializable
data class InsightDiff(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kinds: Int = 0, val tools: Int = 0, val path: String = "",
    val added: Int = 0, val removed: Int = 0, val step: String = "",
    val parsed: Int = 0, val preview: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed plan usage summary. */
@Serializable
data class InsightPlan(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val titles: Int = 0, val windows: Int = 0, val claude: String = "",
    val codex: String = "", val color: String = "", val age: String = "",
    val reset: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed closed-island summary. */
@Serializable
data class InsightClosed(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val styles: Int = 0, val height: Int = 0, val minWidth: Int = 0, val maxWidth: Int = 0,
    val dot: String? = null, val claude: String = "", val music: String = "",
    val note: Boolean = false, val width: Int = 0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed animation summary. */
@Serializable
data class InsightAnim(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val eases: Int = 0, val modes: Int = 0, val closeMs: Int = 0,
    val curve: String = "", val spring: String = "", val response: Double = 0.0,
    val damping: Double = 0.0, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Spotify summary. */
@Serializable
data class InsightSpotify(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val playing: Boolean = false, val position: String = "", val remaining: String = "",
    val progress: String = "", val volume: String = "", val track: String = "",
    val dance: Boolean = false, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Mochi desktop summary. */
@Serializable
data class InsightMochiDesktop(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val phases: Int = 0, val panel: Int = 0, val sleep: Int = 0, val distance: Int = 0,
    val gaze: String = "", val alert: Boolean = false, val pointerMs: Int = 0,
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed what's-new summary. */
@Serializable
data class InsightWhatsNew(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val icons: Int = 0, val stats: Int = 0, val version: String = "",
    val title: String = "", val items: Int = 0, val iconName: String = "",
    val laterMs: Int = 0, val page: String = "", val hint: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed weekly recap summary. */
@Serializable
data class InsightRecap(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val hour: Int = 0, val monday: String = "", val previous: String = "",
    val name: String = "", val seconds: Int = 0, val duration: String = "",
    val range: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed island layout summary. */
@Serializable
data class InsightIslandLayout(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val modes: Int = 0, val states: Int = 0, val emotes: Int = 0,
    val panel: String = "", val notch: String = "", val corner: Int = 0,
    val glow: String = "", val opacity: Double = 0.0, val project: String = "",
    val wash: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed shortcuts summary. */
@Serializable
data class InsightCoucouShortcuts(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val modifiers: Int = 0, val keys: String = "", val normalized: String? = null,
    val recorded: String = "", val clashes: Int = 0, val next: Int? = null,
    val pill: String? = null, val action: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed pill catalog summary. */
@Serializable
data class InsightPills(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val catalog: Int = 0, val available: Int = 0, val main: String = "",
    val declared: Int = 0, val subtitle: String = "", val soon: Boolean = false,
    val first: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Mail pill summary. */
@Serializable
data class InsightCoucouMail(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val id: String = "", val filters: Int = 0, val fields: Int = 0,
    val name: String = "", val messageId: String = "", val rule: String = "",
    val reason: String = "", val line: String = "", val plans: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed WhatsApp summary. */
@Serializable
data class InsightWhatsapp(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val green: String = "", val states: Int = 0, val errors: Int = 0, val steps: Int = 0,
    val initials: String = "", val duration: String = "", val preview: String = "",
    val ago: String = "", val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed aurora background summary. */
@Serializable
data class InsightAurora(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val ground: String = "", val palette: Int = 0, val pitch: Int = 0,
    val rows: Int = 0, val brightness: String = "", val fallsRight: Boolean = false,
    val bayer: Int = 0, val sample: String = "", val fieldVar: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed GitHub CI summary. */
@Serializable
data class InsightGithubCi(val failing: Boolean = false, val color: String = "", val value: String = "")

/** A host-computed GitHub alert. */
@Serializable
data class InsightGithubAlert(val kind: String = "", val text: String = "", val id: String = "")

/** A host-computed GitHub pulse summary. */
@Serializable
data class InsightGithub(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val sections: Int = 0, val prs: String = "", val ci: InsightGithubCi = InsightGithubCi(),
    val label: String = "", val repo: String = "", val url: String? = null,
    val day: String = "", val alert: InsightGithubAlert? = null,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed mail summary. */
@Serializable
data class InsightMail(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val choice: String = "", val addresses: List<String> = emptyList(), val valid: List<String> = emptyList(),
    val level: String = "", val cap: Int = 0, val auto: Boolean = false, val errors: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed media summary. */
@Serializable
data class InsightMedia(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val moods: Int = 0, val agentMoods: Int = 0, val categories: List<String> = emptyList(),
    val tool: Boolean = false, val rating: String = "", val stickers: String = "",
    val after: Boolean = false, val line: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed reply policy summary. */
@Serializable
data class InsightReplyPolicy(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val verdict: String = "", val silent: Boolean = false, val mustAnswer: Boolean = false,
    val sentinel: Boolean = false, val visible: String = "", val reason: String = "",
    val lead: Int = 0, val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed notices summary. */
@Serializable
data class InsightNotices(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val kinds: Int = 0, val quiet: Int = 0, val agentOnly: Int = 0, val text: String = "",
    val publish: Boolean = false, val priority: Int = 0, val handoff: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed tool labels summary. */
@Serializable
data class InsightToolLabels(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val key: String = "", val app: String? = null, val label: String? = null,
    val labelPt: String? = null, val humanized: String = "", val matched: Boolean = false,
    val technical: Boolean = false, val subject: String = "", val phrases: String = "",
    val line: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed context blocks summary. */
@Serializable
data class InsightContextBlocks(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val blocks: Int = 0, val turns: Int = 0, val found: Int = 0,
    val noReply: Boolean = false, val reaction: Boolean = false,
    val folded: List<String> = emptyList(), val conversation: String = "",
    val stable: Boolean = false, val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed work header summary. */
@Serializable
data class InsightWorkHeader(
    val steps: String = "", val connectors: String? = null, val duration: String? = null,
)

/** A host-computed work summary. */
@Serializable
data class InsightWork(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val steps: Int = 0, val calls: Int = 0, val folded: Int = 0,
    val duration: String = "", val state: String = "", val apps: Int = 0,
    val quiet: Boolean = false, val header: InsightWorkHeader = InsightWorkHeader(),
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed channel access summary. */
@Serializable
data class InsightChannelAccess(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val channels: Int = 0, val summaryLine: String = "", val hasAdmins: Boolean = false,
    val pairing: Boolean = false, val approved: Int = 0, val provider: String = "",
    val creator: String = "", val api: String = "", val complete: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed pane layout summary. */
@Serializable
data class InsightLayout(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val panes: Int = 0, val groups: Int = 0, val depth: Int = 0,
    val orientation: String = "", val drop: String = "", val normalized: Boolean = false,
    val active: String = "", val ids: List<String> = emptyList(),
    val weights: List<Double> = emptyList(), val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed composer draft stash summary. */
@Serializable
data class InsightDraftStash(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val key: String = "", val newKey: String = "", val stamp: Int = 0,
    val entries: Int = 0, val drafts: Int = 0, val cleared: String = "",
    val merged: Boolean = false, val title: String = "", val compacted: Int = 0,
    val legacy: Boolean = false, val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed service launch summary. */
@Serializable
data class InsightService(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val taskName: String = "", val runKey: String = "", val unit: String = "",
    val modes: Int = 0, val platforms: String = "", val parsed: List<String> = emptyList(),
    val pathMac: String = "", val pathLinux: String = "", val drift: Boolean = false,
    val quote: String = "", val running: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed plugin store summary. */
@Serializable
data class InsightPlugins(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val root: String = "", val staging: String = "", val settings: String = "",
    val validId: Boolean = false, val reserved: Boolean = false, val toolName: Boolean = false,
    val relativePath: Boolean = false, val manifestVersion: Int = 0, val apiVersion: String = "",
    val compatible: Boolean = false, val problem: String? = null, val staleLock: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed CSI terminal summary. */
@Serializable
data class InsightCsiTerm(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val prefix: String = "", val cursorHome: String = "", val eraseLine: String = "",
    val eraseScreen: String = "", val cursorStyle: String = "", val paramByte: Boolean = false,
    val intermediateByte: Boolean = false, val finalByte: Boolean = false,
    val move: String = "", val eraseLines: String = "", val scroll: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed prompt action summary. */
@Serializable
data class InsightPromptActions(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val idCandidate: Boolean = false, val busyRetryMs: Int = 0, val retryIntervalMs: Int = 0,
    val ttlMs: Int = 0, val timeout: Boolean = false, val notOwned: Boolean = false,
    val surface: String? = null, val forwarded: Boolean = false, val inFlight: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed bot store summary. */
@Serializable
data class InsightBotStore(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val id: String = "", val name: String = "", val folder: String = "",
    val deliverable: String = "", val valid: Boolean = false, val errors: List<String> = emptyList(),
    val schedules: Int = 0, val fleet: Boolean = false, val dangerous: Boolean = false,
    val dangerousTools: Int = 0, val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed model preferences summary. */
@Serializable
data class InsightModelPrefs(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val levels: List<String> = emptyList(), val openaiLevels: List<String> = emptyList(),
    val anthropicLevels: List<String> = emptyList(), val modelDefault: String = "",
    val chat: String? = null, val adaptive: Boolean = false, val label: String = "",
    val humanized: String = "", val openrouter: Boolean = false, val prefs: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed router threshold. */
@Serializable
data class InsightRouterThreshold(val name: String = "", val value: Double = 0.0)

/** A host-computed router summary. */
@Serializable
data class InsightRouter(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val thresholds: List<InsightRouterThreshold> = emptyList(), val quietMs: Int = 0,
    val addressee: Boolean = false, val selected: List<String> = emptyList(),
    val everyone: Boolean = false, val answered: Boolean = false,
    val scores: List<String> = emptyList(), val social: String? = null,
    val strategy: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed command policy summary. */
@Serializable
data class InsightCmdPolicy(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val words: Int = 0, val commands: Int = 0, val verdict: String = "",
    val denied: Boolean = false, val secretPath: Boolean = false, val readOnly: Boolean = false,
    val repo: String? = null, val pushes: Int = 0, val inline: Boolean = false,
    val denyKinds: Int = 0, val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed mission counts summary. */
@Serializable
data class InsightMissionCounts(
    val total: Int = 0, val done: Int = 0, val doing: Int = 0, val waiting: Int = 0,
)

/** A host-computed mission waiting part. */
@Serializable
data class InsightMissionWaiting(val key: String = "", val count: Int = 0)

/** A host-computed mission composer command. */
@Serializable
data class InsightMissionCommand(val command: String = "", val arg: String = "")

/** A host-computed mission pull request. */
@Serializable
data class InsightMissionPr(val number: String = "", val url: String? = null)

/** A host-computed missions summary. */
@Serializable
data class InsightMissions(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val cells: List<String> = emptyList(), val counts: InsightMissionCounts = InsightMissionCounts(),
    val open: Boolean = false, val waiting: List<InsightMissionWaiting> = emptyList(),
    val tick: Int = 0, val command: InsightMissionCommand? = null, val pr: InsightMissionPr? = null,
    val span: String = "", val commands: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed no-AI card. */
@Serializable
data class InsightNoAiCard(
    val agentId: String = "", val forUserId: String? = null, val intent: String = "",
    val provider: String? = null, val autoOpen: Boolean? = null, val own: String? = null,
    val signedOut: Boolean? = null, val planLine: String? = null, val model: String? = null,
    val why: String? = null, val missing: String? = null, val held: Boolean? = null,
)

/** A host-computed no-AI summary. */
@Serializable
data class InsightNoAi(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val card: InsightNoAiCard = InsightNoAiCard(), val line: String = "",
    val state: String = "", val passes: Boolean = false, val opens: Boolean = false,
    val brain: String = "", val kind: String = "", val choices: Int = 0,
    val firstChoice: String = "", val autoOpen: Boolean? = null,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed device portrait. */
@Serializable
data class InsightPortrait(val kind: String = "", val state: String = "")

/** A host-computed device stub in a connect stage. */
@Serializable
data class InsightDeviceStub(val id: String? = null, val name: String? = null)

/** A host-computed Android connect stage. */
@Serializable
data class InsightDeviceStage(val kind: String = "", val phone: InsightDeviceStub? = null)

/** A host-computed Android cable guide. */
@Serializable
data class InsightDeviceSteps(
    val states: Map<String, String> = emptyMap(), val now: String = "",
    val open: String = "", val byHand: List<String> = emptyList(),
)

/** A host-computed devices summary. */
@Serializable
data class InsightDevices(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val devices: Int = 0, val phones: Int = 0, val all: Int = 0, val look: String = "",
    val portrait: InsightPortrait = InsightPortrait(), val line: String = "",
    val rows: Int = 0, val link: String = "", val stage: InsightDeviceStage = InsightDeviceStage(),
    val steps: InsightDeviceSteps = InsightDeviceSteps(),
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed card summary inside the vault. */
@Serializable
data class InsightCardSummary(
    val brand: String = "", val last4: String = "", val expMonth: Int = 0,
    val expYear: Int = 0, val name: String? = null,
)

/** A host-computed parsed card expiry. */
@Serializable
data class InsightCardExpiry(val expMonth: Int = 0, val expYear: Int = 0)

/** A host-computed bot vault summary. */
@Serializable
data class InsightVault(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val authTypes: Int = 0, val siteless: Boolean = false, val variable: String = "",
    val problem: String? = null, val code: String? = null, val identifier: Boolean = false,
    val otp: Boolean = false, val card: InsightCardSummary = InsightCardSummary(),
    val title: String = "", val expiry: InsightCardExpiry? = null, val policy: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed tool replay summary. */
@Serializable
data class InsightToolReplay(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val calls: Int = 0, val kept: Int = 0, val budget: Int = 0, val left: Int = 0,
    val replay: Boolean = false, val followUp: Boolean = false,
    val credentialField: Boolean = false, val secretTool: Boolean = false,
    val outcome: String = "", val sample: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed secret cleanup summary. */
@Serializable
data class InsightSecretCleanup(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val reference: String = "", val kind: String = "", val prefix: String? = null,
    val known: Boolean = false, val attemptMs: Int = 0, val backupMs: Int = 0,
    val storeMs: Int = 0, val providerMs: Int = 0, val retryDue: Int = 0,
    val backupDue: Int = 0, val expired: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed avatar color summary. */
@Serializable
data class InsightAvatar(
    val headline: String = "", val tone: String = "", val color: String = "",
    val hex: String = "", val rgb: String = "", val eye: String = "",
    val ink: String = "", val bucket: String = "", val contrast: String = "",
    val invites: Int = 0, val initials: String = "", val background: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed model provider summary. */
@Serializable
data class InsightProviders(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val providers: Int = 0, val keys: Int = 0, val models: Int = 0, val usable: Int = 0,
    val guess: String = "", val label: String = "", val site: String = "",
    val hasPlans: Boolean = false, val billing: Boolean = false, val privacy: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed coding plan summary. */
@Serializable
data class InsightPlans(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val plan: String = "", val providerPlan: String? = null, val models: Int = 0,
    val choice: String = "", val freeHint: Boolean = false, val keyPlan: Boolean = false,
    val placeholder: String = "", val geminiPersonal: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed AI accounts summary. */
@Serializable
data class InsightAccounts(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val accounts: Int = 0, val plans: Int = 0, val state: String = "",
    val offersAgain: Boolean = false, val title: String = "", val action: String = "",
    val actionIcon: String = "", val lendable: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed brain engine summary. */
@Serializable
data class InsightEngine(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val engine: String = "", val state: String = "", val off: Boolean = false,
    val executor: String = "", val line: String = "", val modelBrain: Boolean = false,
    val auto: Boolean = false, val computers: List<String> = emptyList(),
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed brain picker summary. */
@Serializable
data class InsightBrainPicker(
    val headline: String = "", val tone: String = "", val description: String = "",
    val groups: List<String> = emptyList(), val free: Int = 0, val keywords: String = "",
    val auto: Boolean = false, val connect: Boolean = false, val label: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed approval rules summary. */
@Serializable
data class InsightApprovalRules(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val tool: String = "", val sqlRead: Boolean = false, val target: String = "",
    val command: Boolean = false, val maxActions: Int = 0, val actions: Int = 0,
    val rules: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed iteration bookkeeping summary. */
@Serializable
data class InsightIteration(
    val headline: String = "", val tone: String = "", val used: Int = 0, val max: Int = 0,
    val warning: Boolean = false, val warningText: String = "", val ghosts: Int = 0,
    val tools: Int = 0, val toolTail: Boolean = false, val steerAfter: Int? = null,
    val restartLabel: String = "", val restartIcon: String = "", val refunded: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed recurrence rule summary. */
@Serializable
data class InsightRrule(
    val headline: String = "", val tone: String = "", val freq: String = "",
    val interval: Int = 0, val times: List<String> = emptyList(), val weekdays: List<String> = emptyList(),
    val cron: String? = null, val cronCompatible: Boolean = false, val workdays: Boolean = false,
    val error: String = "", val timezone: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed autofill classification summary. */
@Serializable
data class InsightAutofill(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val controls: Int = 0, val otp: Int = 0, val checkout: Int = 0, val best: String = "",
    val tokens: Int = 0, val paymentTokens: Int = 0, val addressTokens: Int = 0,
    val password: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed verification-on-stop summary. */
@Serializable
data class InsightVerify(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val paths: Int = 0, val dirs: Int = 0, val proseOnly: Boolean = false,
    val enabled: Boolean = false, val evidence: String = "", val nudge: Boolean = false,
    val nudgeLabel: String = "", val maxPaths: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed context window pin summary. */
@Serializable
data class InsightContextPin(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val window: Int = 0, val marker: String = "", val suffix: String = "",
    val pinned: Boolean = false, val fallback: Boolean = false, val pinnedSuffix: String = "",
    val advertised: Int? = null, val disagrees: Boolean = false, val known: Boolean = false,
    val ratio: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed markdown table summary. */
@Serializable
data class InsightMdTables(
    val headline: String = "", val tone: String = "", val rows: Int = 0,
    val cols: Int = 0, val wide: Int = 0, val narrow: Boolean = false,
    val layout: String = "", val divider: String = "", val aligned: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed context budget summary. */
@Serializable
data class InsightContextSelect(
    val headline: String = "", val tone: String = "", val estimate: Int = 0,
    val available: Int = 0, val fixed: Int = 0, val window: Int = 0, val output: Int = 0,
    val fits: Boolean = false, val tooSmall: Boolean = false, val strategy: String = "",
    val cache: String = "", val cacheIcon: String = "", val kept: Int = 0,
    val omitted: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed model-picker usage summary. */
@Serializable
data class InsightPicker(
    val headline: String = "", val tone: String = "", val bar: String = "",
    val used: String = "", val left: String = "", val style: String = "",
    val resets: String = "", val featured: List<String> = emptyList(),
    val gauges: Int = 0, val levels: Int = 0, val width: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed command palette summary. */
@Serializable
data class InsightPalette(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val command: String = "", val needle: String = "", val results: Int = 0,
    val recentPages: Int = 0, val commands: Int = 0, val bots: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed keyboard shortcut summary. */
@Serializable
data class InsightShortcuts(
    val headline: String = "", val tone: String = "", val modifier: String = "",
    val quote: String = "", val commandMenu: String? = null, val primary: Boolean = false,
    val browserShift: Boolean = false, val resolved: List<InsightShortcutRow> = emptyList(),
    val summary: List<InsightSummaryRow> = emptyList(),
)

@Serializable
data class InsightShortcutRow(
    val command: String = "", val label: String = "", val icon: String = "", val tone: String = "",
)

/** A host-computed eval metrics summary from the child-agent port. */
@Serializable
data class InsightEvalExtra(
    val headline: String = "", val tone: String = "", val lines: Int = 0,
    val code: Int = 0, val median: Int = 0, val p90: Int = 0,
    val over1k: Int = 0, val over2k: Int = 0, val skip: Boolean = false,
    val module: String = "", val verdicts: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed connection summary from the child-agent port. */
@Serializable
data class InsightConnExtra(
    val headline: String = "", val tone: String = "",
    val channels: List<String> = emptyList(), val providers: List<String> = emptyList(),
    val selected: Int = 0, val rows: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed ranked-search summary from the child-agent port. */
@Serializable
data class InsightSearchExtra(
    val headline: String = "", val tone: String = "", val query: String = "",
    val terms: List<String> = emptyList(), val total: Int = 0, val returned: Int = 0,
    val hasMore: Boolean = false, val empty: Boolean = false, val score: String = "",
    val totalLabel: String = "", val ops: Int = 0, val sort: String = "",
    val matched: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed memory-context sanitisation summary. */
@Serializable
data class InsightMemoryCtx(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val fenced: Int = 0, val notes: Int = 0, val hidden: Int = 0,
    val preview: String = "", val block: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed provider API error summary. */
@Serializable
data class InsightApiError(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val `class`: String = "", val classLabel: String = "",
    val status: String = "", val retryable: Boolean = false,
    val streamParse: Boolean = false, val network: Boolean = false,
    val samples: Int = 0, val preview: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed history commentary summary. */
@Serializable
data class InsightHistory(
    val headline: String = "", val tone: String = "", val messages: Int = 0,
    val commentary: Int = 0, val finals: Int = 0, val withheld: Int = 0,
    val preview: String = "", val visible: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed idle review queue summary. */
@Serializable
data class InsightReview(
    val headline: String = "", val tone: String = "", val mode: String = "",
    val modeIcon: String = "", val maxAge: Double = 0.0, val settled: Boolean = false,
    val live: Int = 0, val queued: Int = 0, val dispatchable: List<String> = emptyList(),
    val pollMs: Int = 0, val idle: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed automation blueprint summary. */
@Serializable
data class InsightBlueprint(
    val headline: String = "", val tone: String = "", val template: String = "",
    val cron: String = "", val missing: List<String> = emptyList(), val slots: Int = 0,
    val schedule: String = "", val slash: String = "", val deeplink: String = "",
    val time: String? = null, val valid: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed stream delivery summary. */
@Serializable
data class InsightStream(
    val headline: String = "", val tone: String = "", val held: Int = 0,
    val consumers: Int = 0, val chunks: Int = 0, val remaining: String = "",
    val writer: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed locale and plural summary. */
@Serializable
data class InsightI18n(
    val headline: String = "", val tone: String = "", val code: String = "",
    val native: String = "", val english: String = "", val intl: String = "",
    val week: Int = 0, val weekLabel: String = "", val script: String = "",
    val direction: String = "", val rtl: Boolean = false, val plural: String = "",
    val pluralFrom: String = "", val categories: List<String> = emptyList(),
    val locales: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed account quota summary. */
@Serializable
data class InsightQuota(
    val headline: String = "", val tone: String = "", val icon: String = "",
    val usedPct: Int = 0, val remaining: Int = 0, val reset: String = "",
    val resetPhrase: String = "", val depleted: Boolean = false, val low: Boolean = false,
    val scope: String = "", val scopeIcon: String = "", val status: String = "",
    val windows: Int = 0, val bpFull: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed appearance and colour token summary. */
@Serializable
data class InsightAppearance(
    val headline: String = "", val tone: String = "", val preference: String = "",
    val appearance: String = "", val icon: String = "", val background: String = "",
    val text: String = "", val foreground: String = "", val accent: String = "",
    val radius: String = "", val bodySize: Int = 0, val bodyLine: Int = 0,
    val fontScale: Double = 0.0, val maxScale: Double = 0.0, val botColor: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed connection state summary. */
@Serializable
data class InsightConnState(
    val headline: String = "", val tone: String = "", val selected: String = "",
    val state: String = "", val connected: Int = 0, val channels: Int = 0,
    val stale: Int = 0, val backoff: Int = 0, val icon: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed evaluation summary. */
@Serializable
data class InsightEval(
    val headline: String = "", val tone: String = "", val score: Int = 0,
    val verdict: String = "", val threshold: Int = 0, val samples: Int = 0,
    val grade: String = "", val icon: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed search summary. */
@Serializable
data class InsightSearch(
    val headline: String = "", val tone: String = "", val query: String = "",
    val hits: Int = 0, val filtered: Int = 0, val score: Int = 0,
    val empty: Boolean = false, val icon: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed mailbox and database text summary. */
@Serializable
data class InsightMailText(
    val headline: String = "", val tone: String = "", val address: String = "",
    val mailbox: String = "", val domain: String = "", val valid: Boolean = false,
    val keys: Int = 0, val addresses: Int = 0, val rows: Int = 0, val columns: Int = 0,
    val cut: Boolean = false, val maxBody: Int = 0, val maxRows: Int = 0, val maxValue: Int = 0,
    val preview: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed notification and delivery summary. */
@Serializable
data class InsightNotify(
    val headline: String = "", val tone: String = "", val state: String = "",
    val stateIcon: String = "", val marker: String = "",
    val diagnostic: Int = 0, val freeform: Int = 0, val delivered: Int = 0,
    val failed: Int = 0, val muted: Boolean = false,
    val maxOutput: Int = 0, val maxAttempts: Int = 0,
    val floodDefault: Double = 0.0, val floodCap: Double = 0.0, val retryDelay: Double = 0.0,
    val obligation: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed Markdown prose summary. */
@Serializable
data class InsightMarkdown(
    val headline: String = "", val tone: String = "", val preview: String = "",
    val blocks: Int = 0, val links: Int = 0, val mentions: Int = 0,
    val wide: Boolean = false, val heading: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed locale clock and number summary. */
@Serializable
data class InsightLocalFmt(
    val headline: String = "", val tone: String = "", val locale: String = "",
    val clock: String = "", val day: String = "", val weekday: String = "",
    val shortDate: String = "", val month: String = "", val relative: String = "",
    val timeAgo: String = "", val count: String = "", val tokens: String = "",
    val spend: String = "", val budget: String = "", val ordinal: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed text hygiene summary. */
@Serializable
data class InsightTextFmt(
    val headline: String = "", val tone: String = "", val slug: String = "",
    val handle: String = "", val excerpt: String = "",
    val validEmails: Int = 0, val invalidEmails: Int = 0, val hidden: Int = 0,
    val passwordLike: Int = 0, val typoFix: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** Agentes-chat-style context budget summary. */
@Serializable
data class InsightAgentesChat(
    val headline: String = "", val window: String = "", val windowIcon: String = "",
    val windowTone: String = "", val used: String = "", val percent: Int = 0,
    val auto: String = "", val autoTone: String = "", val autoEfforts: List<String> = emptyList(),
    val timeout: Int = 0, val placeKept: Int = 0, val groupWindow: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** OpenBot-style run model summary. */
@Serializable
data class InsightOpenBot(
    val headline: String = "", val tone: String = "", val engine: String = "",
    val model: String = "", val effort: String = "", val effortIcon: String = "",
    val effortTone: String = "", val route: String = "", val routeIcon: String = "",
    val plan: Boolean = false, val thread: String = "", val responsesApi: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** OpenDots-style Learning and internal message summary. */
@Serializable
data class InsightOpenDots(
    val headline: String = "", val container: String = "", val valid: Boolean = false,
    val delivery: Boolean = false, val deliveryError: String = "",
    val learningIcon: String = "", val learningTone: String = "", val internal: Int = 0,
    val scheduledLabel: String = "", val voiceLabel: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed context pruning summary. */
@Serializable
data class InsightContext(
    val headline: String = "", val page: String = "", val screenshots: String = "",
    val pageKeep: Int = 0, val screenshotKeep: Int = 0, val staleMin: Int = 0,
    val pageNote: String = "", val screenshotNote: String = "",
    val pruned: String = "", val tone: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed liveness and delivery summary. */
@Serializable
data class InsightLiveness(
    val headline: String = "", val tone: String = "", val state: String = "",
    val icon: String = "", val active: Boolean = false, val age: String = "",
    val generation: Int = 0, val heartbeat: Int = 0, val due: Boolean = false,
    val outcome: String = "", val outcomeIcon: String = "", val outcomeTone: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** Voice dictation settings from host configuration. */
@Serializable
data class InsightDictation(
    val headline: String = "", val tone: String = "",
    val engine: String = "", val engineIcon: String = "", val engineTone: String = "",
    val model: String = "", val language: String = "", val supported: Boolean = false,
    val needsCommit: Boolean = false, val commitMs: Int = 0, val count: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
)

/** A host-computed public link access summary. */
@Serializable
data class InsightAccess(
    val mode: String = "", val modeIcon: String = "", val modeTone: String = "",
    val canWrite: Boolean = false, val form: Boolean = false, val count: String = "",
    val collections: List<InsightAccessCollection> = emptyList(),
    val invalid: List<String> = emptyList(),
    val routing: String = "", val routingIcon: String = "", val routingTone: String = "",
    val liveName: String = "", val summary: List<InsightSummaryRow> = emptyList(),
)

@Serializable data class InsightAccessCollection(val name: String = "", val valid: Boolean = false)

/** A host-computed transcript view of the last message. */
@Serializable
data class InsightBlocks(
    val headline: String = "", val count: String = "", val said: Int = 0,
    val work: Int = 0, val workOnly: Boolean = false, val quiet: Boolean = false,
    val origin: String = "", val originIcon: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
    val blocks: List<InsightMessageBlock> = emptyList(),
)

@Serializable data class InsightMessageBlock(
    val kind: String = "", val text: String = "", val icon: String = "",
    val tone: String = "", val says: Boolean = false,
)

/** A host-computed directory summary for one bot. */
@Serializable
data class InsightDirectory(
    val headline: String = "", val tone: String = "", val total: String = "",
    val ready: Int = 0, val unread: Int = 0, val busy: Int = 0,
    val percent: Int = 0, val bar: String = "", val directory: String = "",
    val email: String = "", val routable: Boolean = false,
    val routeIcon: String = "", val routeTone: String = "", val reason: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
    val integrations: List<InsightDirectoryIntegration> = emptyList(),
)

@Serializable data class InsightDirectoryIntegration(
    val id: String = "", val name: String = "", val endpoint: Boolean = false, val header: String = "",
)

/** A host-computed prompt style summary for one bot. */
@Serializable
data class InsightPrompts(
    val model: String = "", val context: String = "", val price: String = "",
    val valid: Boolean = false, val checkIn: String = "", val zone: String = "",
    val clock: String = "", val watch: String = "", val length: String = "",
    val instruction: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
    val lines: List<String> = emptyList(),
)

/** Helpers ported from the latest bdots source, shaped for display. */
@Serializable
data class InsightFresh(
    val agent: String = "",
    val deployment: String = "",
    val language: String = "",
    val receipt: String = "",
    val profile: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
    val titles: InsightFreshTitles = InsightFreshTitles(),
    val resources: List<InsightFreshResource> = emptyList(),
)

@Serializable data class InsightFreshTitles(val exec: String = "", val write: String = "")
@Serializable data class InsightFreshResource(
    val path: String = "", val kind: String = "",
    val script: Boolean = false, val reference: Boolean = false, val asset: Boolean = false,
)

/** A host-computed agent profile for one bot. */
@Serializable
data class InsightAgentProfile(
    val headline: String = "",
    val label: String = "",
    val tone: String = "",
    val score: Int = 0,
    val account: String = "",
    val accountIcon: String = "",
    val accountTone: String = "",
    val mode: String = "",
    val modeIcon: String = "",
    val modeTone: String = "",
    val fast: Boolean = false,
    val fastIcon: String = "",
    val fastTone: String = "",
    val catalog: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
    val lines: List<InsightAgentLine> = emptyList(),
)

@Serializable data class InsightAgentLine(
    val id: String = "", val label: String = "", val detail: String = "",
    val icon: String = "", val tone: String = "", val set: Boolean = false,
    val stateIcon: String = "", val stateTone: String = "",
)

/** A host-computed summary of a bot's chat rhythm. */
@Serializable
data class InsightConversation(
    val headline: String = "",
    val tone: String = "",
    val line: String = "",
    val total: String = "",
    val entries: Int = 0,
    val dominant: String = "",
    val workHeavy: Boolean = false,
    val userLed: Boolean = false,
    val repliesPerMessage: Int = 0,
    val stepsPerMessage: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
    val kinds: List<InsightConversationKind> = emptyList(),
)

@Serializable data class InsightConversationKind(
    val kind: String = "", val label: String = "", val count: Int = 0,
    val icon: String = "", val tone: String = "", val percent: Int = 0, val bar: String = "",
)

/** A host-computed summary of recent tool failures. */
@Serializable
data class InsightFailures(
    val headline: String = "",
    val tone: String = "",
    val total: String = "",
    val refusals: Int = 0,
    val rate: Int = 0,
    val network: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
    val categories: List<InsightFailureCategory> = emptyList(),
    val items: List<InsightFailureItem> = emptyList(),
)

@Serializable data class InsightFailureCategory(
    val kind: String = "", val count: Int = 0, val icon: String = "",
    val tone: String = "", val percent: Int = 0, val bar: String = "",
)
@Serializable data class InsightFailureItem(
    val name: String = "", val kind: String = "", val reason: String = "",
    val age: String = "", val icon: String = "", val tone: String = "",
)

/** A host-computed summary of approval cards waiting on the user. */
@Serializable
data class InsightApprovals(
    val headline: String = "",
    val tone: String = "",
    val total: String = "",
    val waiting: Int = 0,
    val urgent: Int = 0,
    val oldest: String = "",
    val bar: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
    val items: List<InsightApprovalItem> = emptyList(),
)

@Serializable data class InsightApprovalItem(
    val id: String = "", val title: String = "", val detail: String = "",
    val age: String = "", val icon: String = "", val tone: String = "", val urgent: Boolean = false,
)

/** A host-computed summary of the time zones a bot's routines use. */
@Serializable
data class InsightTimezone(
    val headline: String = "",
    val tone: String = "",
    val local: String = "",
    val primary: String = "",
    val zones: Int = 0,
    val schedules: String = "",
    val multi: Boolean = false,
    val remote: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
    val all: List<InsightZoneLine> = emptyList(),
    val remoteList: List<InsightRemoteZone> = emptyList(),
)

@Serializable data class InsightZoneLine(
    val name: String = "", val label: String = "", val icon: String = "",
    val tone: String = "", val count: Int = 0, val local: Boolean = false,
    val percent: Int = 0, val bar: String = "",
)
@Serializable data class InsightRemoteZone(val label: String = "", val count: Int = 0)

/** A host-computed executive digest for one bot. */
@Serializable
data class InsightDigest(
    val headline: String = "",
    val oneLine: String = "",
    val label: String = "",
    val tone: String = "",
    val score: Int = 0,
    val areas: String = "",
    val onTrack: Int = 0,
    val attention: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
    val highlights: List<InsightDigestStat> = emptyList(),
    val stats: List<InsightDigestStat> = emptyList(),
)

@Serializable data class InsightDigestStat(
    val id: String = "", val label: String = "", val value: String = "",
    val icon: String = "", val tone: String = "",
)

/** A host-computed, prioritised suggestion list for one bot. */
@Serializable
data class InsightAdvice(
    val headline: String = "",
    val label: String = "",
    val tone: String = "",
    val score: Int = 0,
    val total: String = "",
    val urgent: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
    val items: List<InsightAdviceItem> = emptyList(),
)

@Serializable data class InsightAdviceItem(
    val id: String = "", val title: String = "", val detail: String = "",
    val icon: String = "", val tone: String = "", val priority: Int = 0,
    val priorityLabel: String = "", val priorityIcon: String = "", val priorityTone: String = "",
)

/** A host-computed session and sync state for one bot. */
@Serializable
data class InsightSession(
    val headline: String = "",
    val label: String = "",
    val tone: String = "",
    val score: Int = 0,
    val session: String = "",
    val sessionIcon: String = "",
    val sessionTone: String = "",
    val revision: String = "",
    val unread: String = "",
    val bar: String = "",
    val deleted: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
    val lines: List<InsightSessionLine> = emptyList(),
)

@Serializable data class InsightSessionLine(
    val id: String = "", val label: String = "", val detail: String = "",
    val icon: String = "", val tone: String = "", val ok: Boolean = false,
    val stateIcon: String = "", val stateTone: String = "",
)

/** A host-computed summary of one bot's work environment. */
@Serializable
data class InsightWorkspace(
    val headline: String = "",
    val label: String = "",
    val tone: String = "",
    val score: Int = 0,
    val folder: String = "",
    val folderIcon: String = "",
    val folderTone: String = "",
    val set: Int = 0,
    val summary: List<InsightSummaryRow> = emptyList(),
    val lines: List<InsightWorkspaceLine> = emptyList(),
)

@Serializable data class InsightWorkspaceLine(
    val id: String = "", val label: String = "", val detail: String = "",
    val icon: String = "", val tone: String = "", val set: Boolean = false,
    val stateIcon: String = "", val stateTone: String = "",
)

/** A host-computed memory posture for one bot. */
@Serializable
data class InsightMemory(
    val headline: String = "",
    val label: String = "",
    val tone: String = "",
    val score: Int = 0,
    val shared: String = "",
    val sharedIcon: String = "",
    val sharedTone: String = "",
    val sharedDetail: String = "",
    val harness: Boolean = false,
    val harnessIcon: String = "",
    val harnessTone: String = "",
    val skills: Int = 0,
    val on: Int = 0,
    val hasAny: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
    val lines: List<InsightMemoryLine> = emptyList(),
)

@Serializable data class InsightMemoryLine(
    val id: String = "", val title: String = "", val detail: String = "",
    val icon: String = "", val tone: String = "", val on: Boolean = false,
    val stateIcon: String = "", val stateTone: String = "",
)

/** A host-computed summary of one bot's model tuning. */
@Serializable
data class InsightTuning(
    val headline: String = "",
    val tone: String = "",
    val count: String = "",
    val total: Int = 0,
    val on: Int = 0,
    val off: Int = 0,
    val fast: Boolean = false,
    val effort: String = "",
    val effortIcon: String = "",
    val reasoning: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
    val options: List<InsightTuningOption> = emptyList(),
    val enabled: List<InsightTuningEnabled> = emptyList(),
)

@Serializable data class InsightTuningOption(
    val key: String = "", val title: String = "", val value: String = "",
    val icon: String = "", val tone: String = "",
)
@Serializable data class InsightTuningEnabled(val title: String = "", val value: String = "", val icon: String = "")

/** A host-computed summary of one bot's connected accounts. */
@Serializable
data class InsightConnectors(
    val headline: String = "",
    val tone: String = "",
    val total: Int = 0,
    val distinct: Int = 0,
    val duplicates: List<String> = emptyList(),
    val chat: Boolean = false,
    val mail: Boolean = false,
    val code: Boolean = false,
    val money: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
    val categories: List<InsightConnectorCategory> = emptyList(),
    val connectors: List<InsightConnectorLine> = emptyList(),
)

@Serializable data class InsightConnectorCategory(
    val kind: String = "", val count: Int = 0, val icon: String = "",
    val tone: String = "", val percent: Int = 0, val bar: String = "",
)
@Serializable data class InsightConnectorLine(
    val name: String = "", val category: String = "", val icon: String = "",
    val tone: String = "", val detail: String = "",
)

/** A host-computed roster identity for one bot. */
@Serializable
data class InsightIdentity(
    val name: String = "",
    val headline: String = "",
    val tone: String = "",
    val band: String = "",
    val bandIcon: String = "",
    val bandTone: String = "",
    val section: String = "",
    val mode: String = "",
    val rank: Int = 0,
    val color: String = "",
    val colorIcon: String = "",
    val shape: String = "",
    val look: String = "",
    val visible: Boolean = false,
    val score: Int = 0,
    val count: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
    val traits: List<InsightIdentityTrait> = emptyList(),
)

@Serializable data class InsightIdentityTrait(
    val id: String = "", val label: String = "", val detail: String = "",
    val icon: String = "", val tone: String = "", val on: Boolean = false,
    val stateIcon: String = "", val stateTone: String = "",
)

/** A host-computed resilience summary for one bot. */
@Serializable
data class InsightResilience(
    val headline: String = "",
    val label: String = "",
    val tone: String = "",
    val score: Int = 0,
    val bar: String = "",
    val chain: String = "",
    val total: Int = 0,
    val hasChain: Boolean = false,
    val hasOverride: Boolean = false,
    val customCommands: Int = 0,
    val selfFallbacks: Boolean = false,
    val switches: List<InsightSwitch> = emptyList(),
    val summary: List<InsightSummaryRow> = emptyList(),
    val fallbacks: List<InsightFallback> = emptyList(),
)

@Serializable data class InsightSwitch(val label: String = "", val on: Boolean = false)
@Serializable data class InsightFallback(
    val backend: String = "", val model: String = "", val command: String = "",
    val label: String = "", val icon: String = "", val tone: String = "",
)

/** A host-computed trust posture for one bot. */
@Serializable
data class InsightTrust(
    val mode: String = "",
    val modeLabel: String = "",
    val modeIcon: String = "",
    val modeTone: String = "",
    val modeDetail: String = "",
    val score: Int = 0,
    val tone: String = "",
    val label: String = "",
    val headline: String = "",
    val total: Int = 0,
    val countLabel: String = "",
    val broad: Int = 0,
    val command: Int = 0,
    val hasDeny: Boolean = false,
    val hasBroadAllow: Boolean = false,
    val asksForEverything: Boolean = false,
    val decisions: List<InsightDecisionCount> = emptyList(),
    val summary: List<InsightSummaryRow> = emptyList(),
    val rules: List<InsightTrustRule> = emptyList(),
)

@Serializable data class InsightDecisionCount(val decision: String = "", val count: Int = 0)
@Serializable data class InsightTrustRule(
    val pattern: String = "", val kind: String = "", val decision: String = "",
    val icon: String = "", val tone: String = "", val broad: Boolean = false,
)

/** A host-computed summary of one bot's skill library. */
@Serializable
data class InsightLibrary(
    val headline: String = "",
    val tone: String = "",
    val count: String = "",
    val total: Int = 0,
    val distinct: Int = 0,
    val duplicates: List<String> = emptyList(),
    val hasScript: Boolean = false,
    val hasReference: Boolean = false,
    val hasAsset: Boolean = false,
    val summary: List<InsightSummaryRow> = emptyList(),
    val kinds: List<InsightLibraryKind> = emptyList(),
    val skills: List<InsightLibrarySkill> = emptyList(),
)

@Serializable data class InsightLibraryKind(
    val kind: String = "", val count: Int = 0, val icon: String = "",
    val tone: String = "", val percent: Int = 0, val bar: String = "",
)
@Serializable data class InsightLibrarySkill(
    val name: String = "", val kind: String = "", val icon: String = "",
    val tone: String = "", val detail: String = "",
)

/** A host-computed summary of one bot's routines. */
@Serializable
data class InsightRoutineSummary(
    val count: String = "",
    val active: Int = 0,
    val paused: Int = 0,
    val scheduled: Int = 0,
    val activePercent: Int = 0,
    val bar: String = "",
    val next: String = "",
    val mix: String = "",
    val clock: Boolean = false,
    val event: Boolean = false,
    val allScheduled: Boolean = false,
    val headline: String = "",
    val tone: String = "",
    val summary: List<InsightSummaryRow> = emptyList(),
    val soonest: List<InsightSoonestRoutine> = emptyList(),
    val pausedList: List<InsightPausedRoutine> = emptyList(),
)

@Serializable data class InsightSummaryRow(val key: String = "", val value: String = "")
@Serializable data class InsightSoonestRoutine(
    val id: String = "", val name: String = "", val enabled: Boolean = false,
    val trigger: String = "", val triggerIcon: String = "", val nextIn: String = "",
    val stateIcon: String = "", val stateTone: String = "",
)
@Serializable data class InsightPausedRoutine(val id: String = "", val name: String = "")

/** A host-computed weekly summary for one bot. */
@Serializable
data class InsightWeek(
    val headline: String = "",
    val tone: String = "",
    val verdict: String = "",
    val total: Int = 0,
    val totalLabel: String = "",
    val average: Int = 0,
    val peak: InsightPeak? = null,
    val quietDays: Int = 0,
    val activeStreak: Int = 0,
    val quietStreak: Int = 0,
    val aboveAverage: Int = 0,
    val change: Int = 0,
    val perfectAttendance: Boolean = false,
    val grew: Boolean = false,
    val trend: InsightTrend = InsightTrend(),
    val top: List<InsightDayBar> = emptyList(),
    val quiet: List<InsightDayBar> = emptyList(),
    val days: List<InsightDayCount> = emptyList(),
)

@Serializable data class InsightPeak(val label: String = "", val count: Int = 0)
@Serializable data class InsightTrend(val kind: String = "", val label: String = "", val icon: String = "", val tone: String = "")
@Serializable data class InsightDayBar(val label: String = "", val count: Int = 0, val bar: String = "")
@Serializable data class InsightDayCount(val key: String = "", val label: String = "", val count: Int = 0)

/** A host-computed capability profile for one bot. */
@Serializable
data class InsightProfile(
    val headline: String = "",
    val enabled: Int = 0,
    val total: Int = 0,
    val missing: Int = 0,
    val coverage: Int = 0,
    val bar: String = "",
    val nextUp: List<InsightNextUp> = emptyList(),
    val caps: List<InsightCapability> = emptyList(),
)

@Serializable data class InsightNextUp(val title: String = "", val icon: String = "")
@Serializable data class InsightCapability(
    val id: String = "", val title: String = "", val detail: String = "",
    val icon: String = "", val tone: String = "", val enabled: Boolean = false,
    val stateIcon: String = "", val stateTone: String = "",
)

/** A host-computed configuration health report for one bot. */
@Serializable
data class InsightHealth(
    val score: Int = 0,
    val label: String = "",
    val tone: String = "",
    val headline: String = "",
    val blocking: Boolean = false,
    val errors: Int = 0,
    val warnings: Int = 0,
    val counts: List<InsightSeverityCount> = emptyList(),
    val checks: List<InsightCheck> = emptyList(),
)

@Serializable data class InsightSeverityCount(val severity: String = "", val count: Int = 0)
@Serializable data class InsightCheck(
    val id: String = "", val title: String = "", val detail: String = "",
    val severity: String = "", val tone: String = "", val icon: String = "",
)

/** A host-computed activity timeline: folded runs, a daily strip and a summary. */
@Serializable
data class InsightActivity(
    val headline: String = "",
    val steps: Int = 0,
    val errors: Int = 0,
    val dominant: String = "",
    val span: String = "",
    val total: Int = 0,
    val counts: List<InsightCount> = emptyList(),
    val groups: List<InsightGroup> = emptyList(),
    val items: List<InsightStep> = emptyList(),
    val days: List<InsightDay> = emptyList(),
)

@Serializable data class InsightCount(val kind: String = "", val count: Int = 0, val percent: Int = 0)
@Serializable data class InsightGroup(val kind: String = "", val label: String = "", val icon: String = "", val tone: String = "", val count: Int = 0)
@Serializable data class InsightStep(val text: String = "", val detail: String = "", val status: String = "", val icon: String = "", val tone: String = "")
@Serializable data class InsightDay(val day: String = "", val label: String = "", val count: Int = 0, val width: Int = 0)

@Serializable
data class InsightRoutine(
    val id: String = "",
    val name: String = "",
    val enabled: Boolean = true,
    val schedules: List<String> = emptyList(),
    val nextIn: String? = null,
    val nextInMs: Long? = null,
)

@Serializable
data class InsightUsage(
    val used: Long = 0L,
    val usedText: String = "",
    val limit: Long? = null,
    val resetsAt: Long? = null,
)

@Serializable
data class InsightSkills(
    val total: Int = 0,
    val resources: Map<String, Int> = emptyMap(),
)
