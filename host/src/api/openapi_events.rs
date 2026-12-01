//! The event stream, conversation search and event webhook part of `GET /api/openapi.json`.
//!
//! Kept beside the design and artifact document ([`super::openapi::OPENAPI`]) and merged into
//! it once, so each contract stays a readable JSON file of its own.

use serde_json::Value;
use std::sync::LazyLock;

/// Paths, `OpenAPI` 3.1 `webhooks`, methods and schemas added to the base document.
const EVENTS: &str = r##"{
  "methods": ["searchMessages", "eventWebhooks", "setEventWebhook", "callEntries", "setCallNotes", "problemReportPreview", "submitProblemReport", "problemReports", "retryProblemReport"],
  "requests": ["SearchMessagesRequest", "SetEventWebhookRequest", "CallEntriesRequest", "SetCallNotesRequest", "ProblemReportPreviewRequest", "SubmitProblemReportRequest", "RetryProblemReportRequest"],
  "responses": ["SearchMessagesResponse", "EventWebhookStatus", "CallEntriesResponse", "SetCallNotesResponse", "ProblemReportPreview", "ProblemReportResponse", "ProblemReportsResponse"],
  "table": "\n| `searchMessages` | `SearchMessagesRequest` | `SearchMessagesResponse` |\n| `eventWebhooks` | `EmptyRequest` | `EventWebhookStatus` |\n| `setEventWebhook` | `SetEventWebhookRequest` | `EventWebhookStatus` |\n| `callEntries` | `CallEntriesRequest` | `CallEntriesResponse` |\n| `setCallNotes` | `SetCallNotesRequest` | `SetCallNotesResponse` |\n| `problemReportPreview` | `ProblemReportPreviewRequest` | `ProblemReportPreview` |\n| `submitProblemReport` | `SubmitProblemReportRequest` | `ProblemReportResponse` |\n| `problemReports` | `EmptyRequest` | `ProblemReportsResponse` |\n| `retryProblemReport` | `RetryProblemReportRequest` | `ProblemReportResponse` |",
  "paths": {
    "/events": {
      "get": {
        "summary": "Catch-up and live host events",
        "description": "Server-sent events. Each `data:` line is one JSON event with a `type` and, for mutations, a global `rev`. The first event is `hello` (its `rev` is a watermark, not an applied event); then every event after `since` in rev order, then live ones. On `resync` drop local state and reconnect from 0. Upsert by id and never skip an event you can't decode.",
        "parameters": [
          {
            "name": "since",
            "in": "query",
            "required": false,
            "description": "The highest `rev` already applied; 0 for everything.",
            "schema": { "type": "integer", "minimum": 0 }
          }
        ],
        "responses": {
          "200": {
            "description": "An endless `text/event-stream`.",
            "content": { "text/event-stream": { "schema": { "type": "string" } } }
          },
          "401": { "$ref": "#/components/responses/Unauthorized" }
        }
      }
    }
  },
  "webhooks": {
    "hostEvent": {
      "post": {
        "summary": "A host event, as metadata only",
        "description": "Sent to the address saved with `setEventWebhook` for the selected event kinds. The body never carries message text, file paths or credentials: read the entity through the API with its id. `X-Codync-Signature` is `sha256=` and the hex HMAC-SHA256 of the raw body with the signing secret. Delivery is best effort and live only (three attempts, five-second timeout, no redirects); reconcile with `/events?since=<rev>`. Reject an `id` you already processed.",
        "parameters": [
          {
            "name": "X-Codync-Signature",
            "in": "header",
            "required": true,
            "schema": { "type": "string", "pattern": "^sha256=[a-f0-9]{64}$" }
          }
        ],
        "requestBody": {
          "required": true,
          "content": { "application/json": { "schema": { "$ref": "#/components/schemas/WebhookEvent" } } }
        },
        "responses": { "200": { "description": "Any 2xx accepts the event; 4xx other than 408 and 429 stops the retries." } }
      }
    }
  },
  "schemas": {
    "EventKind": { "type": "string", "enum": ["bot", "entry", "artifact"] },
    "WebhookEvent": {
      "type": "object",
      "required": ["version", "id", "event", "at", "rev", "entityId", "botId"],
      "properties": {
        "version": { "const": 1 },
        "id": { "type": "string", "description": "Unique per delivery attempt group; use it to drop duplicates." },
        "event": { "$ref": "#/components/schemas/EventKind" },
        "at": { "type": "integer", "description": "Milliseconds since the Unix epoch." },
        "rev": { "type": "integer" },
        "entityId": { "type": "string" },
        "botId": { "type": ["string", "null"] }
      },
      "additionalProperties": false
    },
    "EventDelivery": {
      "type": "object",
      "required": ["id", "at", "event", "rev", "attempts", "state", "httpStatus"],
      "properties": {
        "id": { "type": "string" },
        "at": { "type": "integer" },
        "event": { "$ref": "#/components/schemas/EventKind" },
        "rev": { "type": "integer" },
        "attempts": { "type": "integer", "minimum": 1, "maximum": 3 },
        "state": { "type": "string", "enum": ["delivered", "failed"] },
        "httpStatus": { "type": ["integer", "null"] }
      },
      "additionalProperties": false
    },
    "EventWebhookStatus": {
      "type": "object",
      "required": ["url", "events", "secret", "lastDelivery"],
      "properties": {
        "url": { "type": ["string", "null"] },
        "events": { "type": "array", "items": { "$ref": "#/components/schemas/EventKind" } },
        "secret": { "type": "boolean", "description": "Whether a signing secret is saved; the secret itself is never returned." },
        "lastDelivery": { "oneOf": [{ "$ref": "#/components/schemas/EventDelivery" }, { "type": "null" }] }
      },
      "additionalProperties": false
    },
    "SetEventWebhookRequest": {
      "type": "object",
      "required": ["url"],
      "description": "An empty `url` removes the webhook and its secret. Only this computer may call it.",
      "properties": {
        "url": { "type": "string", "description": "HTTPS, or plain HTTP on this computer." },
        "events": { "type": "array", "minItems": 1, "items": { "$ref": "#/components/schemas/EventKind" } },
        "secret": { "type": "string", "minLength": 32, "maxLength": 256, "description": "Required the first time; kept in the encrypted vault." }
      },
      "additionalProperties": false
    },
    "CallEntriesRequest": {
      "type": "object",
      "required": ["botId", "callId"],
      "properties": {
        "botId": { "type": "string" },
        "callId": { "type": "string", "maxLength": 64, "pattern": "^[A-Za-z0-9-]+$" }
      },
      "additionalProperties": false
    },
    "CallEntriesResponse": {
      "type": "object",
      "required": ["entries"],
      "properties": {
        "entries": { "type": "array", "items": { "type": "object", "additionalProperties": true }, "description": "The newest 500 entries the call carried, each entry once." }
      },
      "additionalProperties": false
    },
    "SetCallNotesRequest": {
      "type": "object",
      "required": ["botId", "entryId", "notes"],
      "description": "The user's own notes on a call's line. An empty `notes` removes them. At most 4,000 characters.",
      "properties": {
        "botId": { "type": "string" },
        "entryId": { "type": "string" },
        "notes": { "type": "string", "maxLength": 4000 }
      },
      "additionalProperties": false
    },
    "SetCallNotesResponse": {
      "type": "object",
      "required": ["entry"],
      "properties": { "entry": { "type": "object", "additionalProperties": true } },
      "additionalProperties": false
    },
    "ProblemReportPreviewRequest": {
      "type": "object",
      "properties": {
        "kind": { "type": "string", "enum": ["problem", "crash"] },
        "description": { "type": "string", "maxLength": 4000 },
        "includeErrors": { "type": "boolean", "default": true },
        "includeLog": { "type": "boolean", "default": false },
        "screenshot": { "type": "string", "contentEncoding": "base64", "maxLength": 1400000 },
        "botId": { "type": "string" },
        "entryId": { "type": "string" },
        "platform": { "type": "string", "enum": ["ios", "android", "macos", "linux", "windows", "other"] },
        "appVersion": { "type": "string" }
      },
      "additionalProperties": false
    },
    "ProblemReportPreview": {
      "type": "object",
      "required": ["versions", "platform", "correlation", "diagnostics", "errors"],
      "properties": {
        "versions": {
          "type": "object",
          "required": ["host", "app"],
          "properties": { "host": { "type": "string" }, "app": { "type": "string" } },
          "additionalProperties": false
        },
        "platform": { "type": "string" },
        "correlation": { "type": "object", "description": "Bot, entry, turn, agent and session identifiers; never message text.", "additionalProperties": true },
        "diagnostics": { "type": "object", "description": "The support snapshot, with the host log only when `includeLog` is true.", "additionalProperties": true },
        "errors": { "type": "array", "items": { "type": "object", "additionalProperties": true }, "description": "Recent $exception payloads: types and frames, never messages." }
      },
      "additionalProperties": false
    },
    "SubmitProblemReportRequest": {
      "type": "object",
      "required": ["consent", "description"],
      "description": "The same fields as `ProblemReportPreviewRequest`, plus `consent: true`. The report is saved before its first delivery; a failed delivery keeps it and retries.",
      "properties": {
        "consent": { "const": true },
        "kind": { "type": "string", "enum": ["problem", "crash"] },
        "description": { "type": "string", "minLength": 3, "maxLength": 4000 },
        "includeErrors": { "type": "boolean", "default": true },
        "includeLog": { "type": "boolean", "default": false },
        "screenshot": { "type": "string", "contentEncoding": "base64", "maxLength": 1400000 },
        "botId": { "type": "string" },
        "entryId": { "type": "string" },
        "platform": { "type": "string" },
        "appVersion": { "type": "string" }
      },
      "additionalProperties": false
    },
    "RetryProblemReportRequest": {
      "type": "object",
      "required": ["id"],
      "description": "Tries a failed report again now, with the exact content the person previewed.",
      "properties": { "id": { "type": "string", "format": "uuid" } },
      "additionalProperties": false
    },
    "ProblemReport": {
      "type": "object",
      "required": ["id", "at", "state", "kind", "description"],
      "properties": {
        "id": { "type": "string", "format": "uuid" },
        "at": { "type": "integer" },
        "state": { "type": "string", "enum": ["sending", "sent", "failed"] },
        "attempts": { "type": "integer", "minimum": 0, "maximum": 6 },
        "nextAttemptAt": { "type": ["integer", "null"], "description": "When the next automatic retry runs; null when none is scheduled." },
        "lastError": { "type": ["string", "null"] },
        "deliveredAt": { "type": ["integer", "null"] },
        "kind": { "type": "string", "enum": ["problem", "crash"] },
        "description": { "type": "string" },
        "appVersion": { "type": "string" },
        "hostVersion": { "type": "string" },
        "platform": { "type": "string" },
        "correlation": { "type": "object", "additionalProperties": true },
        "screenshot": { "oneOf": [{ "type": "object", "properties": { "format": { "type": "string" }, "bytes": { "type": "integer" } }, "required": ["format", "bytes"], "additionalProperties": false }, { "type": "null" }] }
      },
      "additionalProperties": false
    },
    "ProblemReportResponse": {
      "type": "object",
      "required": ["report"],
      "properties": { "report": { "$ref": "#/components/schemas/ProblemReport" } },
      "additionalProperties": false
    },
    "ProblemReportsResponse": {
      "type": "object",
      "required": ["reports"],
      "properties": { "reports": { "type": "array", "items": { "$ref": "#/components/schemas/ProblemReport" } } },
      "additionalProperties": false
    },
    "SearchMessagesRequest": {
      "type": "object",
      "required": ["query", "botIds"],
      "properties": {
        "query": { "type": "string" },
        "botIds": { "type": "array", "minItems": 1, "items": { "type": "string" } },
        "scope": { "type": "string", "enum": ["all", "main", "threads"] },
        "beforeSeq": { "type": "integer" },
        "limit": { "type": "integer", "minimum": 1, "maximum": 50 }
      },
      "additionalProperties": false
    },
    "SearchMessagesResponse": {
      "type": "object",
      "required": ["results", "next"],
      "properties": {
        "results": {
          "type": "array",
          "items": {
            "type": "object",
            "required": ["id", "botId", "threadId", "seq", "text", "createdAt"],
            "properties": {
              "id": { "type": "string" },
              "botId": { "type": "string" },
              "threadId": { "type": ["string", "null"] },
              "seq": { "type": "integer" },
              "text": { "type": "string", "description": "An excerpt around the first match, including call transcripts." },
              "createdAt": { "type": "integer" }
            },
            "additionalProperties": false
          }
        },
        "next": { "type": ["integer", "null"], "description": "Pass as `beforeSeq` for the next page." }
      },
      "additionalProperties": false
    }
  }
}"##;

/// Every method `POST /api/<method>` answers on this host, from the route tables and the dispatch
/// arms (a method this build doesn't answer is simply absent). The table in the base document
/// gives the detailed schemas; this list is the complete set of names.
const METHODS: &str = r##"[
  "accessRequests",
  "accountAuthenticate",
  "addArtifactComment",
  "addChannelNote",
  "addCommentReply",
  "addLottie",
  "addMember",
  "addTelegramBot",
  "agentAuth",
  "agentAuthenticate",
  "agentCall",
  "agentEnv",
  "agentGear",
  "agentModels",
  "agentSetup",
  "agentSignOut",
  "answerQuestions",
  "appRequest",
  "approvePlugin",
  "approveSkillProposal",
  "artifactAudit",
  "artifactComments",
  "artifactFetch",
  "artifactLinks",
  "artifactMetrics",
  "artifactQr",
  "artifactSpec",
  "artifactVersions",
  "assets",
  "audioProvider",
  "auditLog",
  "authorizeMcpCall",
  "backupLibrary",
  "backupOpenDesign",
  "beginProtectedEntry",
  "botCatalog",
  "botConversation",
  "botTasks",
  "botUsage",
  "browserPanel",
  "browserPanelActivate",
  "browserPanelClose",
  "browserPanelNavigate",
  "browserPanelOpen",
  "browserPanelPlace",
  "browserPanelShot",
  "browserPanelShutdown",
  "browserProxy",
  "callEntries",
  "callLines",
  "callStarted",
  "callTool",
  "cancelMcpCall",
  "channelNotes",
  "chartPresets",
  "chatCall",
  "checkHostUpdate",
  "checkLinks",
  "checkMcpDispatch",
  "claimMcpCall",
  "claimSign",
  "clearAuditLog",
  "clearBrowserProxy",
  "clearDesignSource",
  "clearFailedRuns",
  "cloudStatus",
  "collections",
  "commentReplies",
  "compareSystems",
  "completeMcpCall",
  "composioCall",
  "composioConnect",
  "composioConnectFields",
  "composioConnection",
  "composioDispatchCall",
  "composioPrepareCall",
  "composioStatus",
  "composioToolkits",
  "computerCall",
  "computerPanel",
  "computerTools",
  "confirmVoiceDecisions",
  "connectRoutineFlow",
  "connectorCall",
  "connectorInfo",
  "connectorRequestFinish",
  "connectorRuntime",
  "connectorSignIn",
  "connectorSignInFinish",
  "connectorTarget",
  "connectorVerify",
  "connectors",
  "contrastFix",
  "createAppLink",
  "createBot",
  "createBriefRoutine",
  "credentialBotSecrets",
  "credentialLogins",
  "credentialRemoveBotSecret",
  "credentialRemoveLogin",
  "credentialSaveLogin",
  "credentialSetOnePassword",
  "credentialStatus",
  "credentialUpdateConnector",
  "decideAccessRequest",
  "decidePairing",
  "deleteAccount",
  "deleteArtifact",
  "deleteAsset",
  "deleteBookmark",
  "deleteBot",
  "deleteBotApp",
  "deleteDocument",
  "deleteEntry",
  "deleteRoutine",
  "deleteSavedSearch",
  "designActivity",
  "designDirections",
  "designDrift",
  "designFileVersion",
  "designFileVersions",
  "designFromIssue",
  "designFromLinear",
  "designInsights",
  "designLint",
  "designProjectFiles",
  "designProjectRole",
  "designProjects",
  "designProjectsShared",
  "designPrompts",
  "designQuotas",
  "designReferences",
  "designSource",
  "designStudio",
  "designSystemDiff",
  "designSystems",
  "designTemplates",
  "designTokens",
  "designWebhooks",
  "devices",
  "diagnostics",
  "disconnectDiscord",
  "disconnectEnterprise",
  "disconnectGitHub",
  "disconnectRoutineFlow",
  "disconnectSlack",
  "discordStatus",
  "dismissOpenItem",
  "dismissSkillProposal",
  "doctor",
  "duplicateBot",
  "editHandoff",
  "editSkillProposal",
  "endCall",
  "enterpriseStatus",
  "eventWebhooks",
  "exportArtifact",
  "exportArtifactFile",
  "exportBot",
  "exportBrandKit",
  "exportComputerActivity",
  "exportDesign",
  "exportPptx",
  "exportSpec",
  "exportStudioProject",
  "extractBrandAssets",
  "figmaComments",
  "fillProtectedCode",
  "fillProtectedLogin",
  "finishProtectedEntry",
  "fontAvailable",
  "forgetDevice",
  "forward",
  "getDocument",
  "getDocumentReview",
  "getMcpProxyConfig",
  "getMcpToolCall",
  "getMcpToolPolicy",
  "getMcpToolResult",
  "getMcpToolSettings",
  "githubStatus",
  "handoffChecklist",
  "hello",
  "history",
  "hostHealth",
  "hostUpdateStatus",
  "iconCatalog",
  "imageProvider",
  "importAgentMemory",
  "importBots",
  "importConnectors",
  "importDesignFolder",
  "importDesignPackage",
  "importFromStudio",
  "importSkill",
  "importStudioSystem",
  "installAgent",
  "installConnector",
  "installHostUpdate",
  "installPlugin",
  "installSkill",
  "installTeam",
  "instructionDiff",
  "instructionHistory",
  "integrationKeys",
  "joinAccount",
  "keepConversation",
  "library",
  "listAccounts",
  "listBookmarks",
  "listBotApps",
  "listComputerActivity",
  "listComputerFiles",
  "listDirs",
  "listDocumentReviews",
  "listDocuments",
  "listFiles",
  "listLottie",
  "listMcpToolCalls",
  "listOpenItems",
  "logCall",
  "manageCall",
  "markDesignReference",
  "markRead",
  "marketAgent",
  "marketAgents",
  "marketApps",
  "marketConnectors",
  "marketSkills",
  "members",
  "memory",
  "memoryCall",
  "memoryFile",
  "mergeDesignSystem",
  "messageContext",
  "messageResult",
  "moveDocument",
  "n8nStart",
  "n8nStatus",
  "n8nStop",
  "n8nUpdate",
  "n8nUpdateApply",
  "n8nUpdateCheck",
  "n8nUpdateUse",
  "networkCreate",
  "networkInvite",
  "networkJoin",
  "networkLeave",
  "networkPeers",
  "networkPromote",
  "networkRecover",
  "networkRemove",
  "networkStatus",
  "networkView",
  "newSession",
  "noteExport",
  "notionExport",
  "notionImport",
  "observeMcpTools",
  "openDesignAccount",
  "openDesignBackups",
  "openDesignSignIn",
  "openDesignSignInCancel",
  "openDesignSignOut",
  "openDesignSources",
  "openDesignStatus",
  "openDesignUpdate",
  "openDesignUpdateApply",
  "openDesignUpdateCheck",
  "openDesignUpdatePolicy",
  "openInStudio",
  "openProtectedBrowser",
  "optimizeImage",
  "pageOutline",
  "pairTelegram",
  "pairing",
  "pairingCodeOpen",
  "pairingRequests",
  "pinArtifact",
  "pinMessage",
  "placeRoutineFlowBot",
  "pluginScaffold",
  "pluginValidate",
  "plugins",
  "presentationTimer",
  "previewImport",
  "problemReportPreview",
  "problemReportScreenshot",
  "problemReports",
  "projectQuota",
  "proposeRule",
  "providerPresets",
  "publishArtifactLink",
  "publishToStudio",
  "publishUiSpec",
  "react",
  "readArtifact",
  "readArtifactCommentShot",
  "readArtifactVersion",
  "readComputerFile",
  "readDesignFile",
  "readFile",
  "readUpload",
  "refreshBackends",
  "registerActivity",
  "registerDevice",
  "removeChannelNote",
  "removeConnector",
  "removeMember",
  "removeRoutineFlowPosition",
  "removeSkill",
  "removeTelegramBot",
  "renameArtifact",
  "renameSection",
  "renderRemotion",
  "reorderBots",
  "reportError",
  "requestPermission",
  "requestScreenPermission",
  "researchPacket",
  "researchSources",
  "researchStatus",
  "resetMcpToolPolicy",
  "resolveAction",
  "resolveArtifact",
  "resolveToolCall",
  "respondPermission",
  "restoreArtifact",
  "restoreInstructions",
  "restoreLibrary",
  "restoreSystem",
  "retireDormantSkills",
  "retryProblemReport",
  "retryRoutineRun",
  "reviewDocument",
  "reviewItems",
  "reviewSla",
  "reviewerLink",
  "revokeAppLink",
  "revokeArtifactLink",
  "revokeDevice",
  "revokeMcpToolCalls",
  "revokePlugin",
  "rollbackOpenDesign",
  "rosterPreview",
  "rotateScim",
  "routineCalendar",
  "routineCall",
  "routineFlowCanvas",
  "routineSchedule",
  "routineWebhook",
  "routines",
  "runComputerCommand",
  "runRoutine",
  "saveBookmark",
  "saveDocument",
  "saveRoutine",
  "saveRoutineFlowPosition",
  "saveSearch",
  "savedSearches",
  "screenCandidate",
  "screenClose",
  "screenOffer",
  "screenPrepare",
  "screenStatus",
  "screenTakeover",
  "searchArtifacts",
  "searchMessages",
  "securityAllowlist",
  "securityProfiles",
  "selectWorkspace",
  "send",
  "sentinelHealth",
  "servicesOverview",
  "setAgentEnv",
  "setAnalytics",
  "setApproval",
  "setArtifactApproval",
  "setArtifactExpiry",
  "setArtifactRetention",
  "setAssistants",
  "setAudioProvider",
  "setBrowserProxy",
  "setCallNotes",
  "setChannelIcon",
  "setChannelMemory",
  "setCloud",
  "setCloudUrl",
  "setCollection",
  "setComposioKey",
  "setDesignQuotas",
  "setDesignSource",
  "setDesignWebhook",
  "setDiscordChannel",
  "setEnterprise",
  "setEventWebhook",
  "setGitHubToken",
  "setHealthThresholds",
  "setHostAutomaticUpdates",
  "setImageProvider",
  "setIntegrationKey",
  "setLead",
  "setMcpToolPolicy",
  "setModelHidden",
  "setN8nEnabled",
  "setN8nPath",
  "setN8nPort",
  "setNetworkRules",
  "setOpenDesignService",
  "setOpenDesignUpdatePolicy",
  "setPresentationTimer",
  "setProjectQuota",
  "setResearchKey",
  "setRoutineEnabled",
  "setScreenEnabled",
  "setSecurityAllowlist",
  "setSlackChannel",
  "setSlideApproval",
  "setTelegramAllowed",
  "setTheme",
  "setTokenBudget",
  "setVideoTools",
  "setViewerPreferences",
  "setVoiceKey",
  "shareDesignProject",
  "signArtifact",
  "skillDetails",
  "skillProposals",
  "skills",
  "slackStatus",
  "snippets",
  "startCall",
  "stop",
  "stopAll",
  "storybook",
  "studioCapabilities",
  "studioCatalog",
  "studioComments",
  "studioConversations",
  "studioOffline",
  "studioOverview",
  "studioProjects",
  "studioRenders",
  "submitProblemReport",
  "switchBack",
  "systemVersions",
  "teamCall",
  "telegramStatus",
  "termClose",
  "termInput",
  "termResize",
  "testApprovalRule",
  "testProvider",
  "testRoutineFlow",
  "themeThemes",
  "thread",
  "tokenBudgets",
  "track",
  "uiSpec",
  "unclaim",
  "unregisterActivity",
  "unregisterDevice",
  "updateBot",
  "updateRoutineFlowLink",
  "upload",
  "usage",
  "verifyArtifact",
  "videoTools",
  "viewerPreferences",
  "visualTestAll",
  "voiceDecisions",
  "voiceModels",
  "voiceSession",
  "voiceSpeak",
  "voiceStatus",
  "voiceTranscribe",
  "watchDesignTokens",
  "watermarkArtifact",
  "weekSummary",
  "weeklyDigest",
  "whatsappAllowed",
  "whatsappConnect",
  "whatsappLogout",
  "whatsappSend",
  "whatsappSetAllowed",
  "whatsappSetBot",
  "whatsappState",
  "workspaceDesignSystem"
]"##;

/// The full document served at `GET /api/openapi.json`.
pub static DOCUMENT: LazyLock<String> = LazyLock::new(|| merged().to_string());

fn merged() -> Value {
    let mut document: Value =
        serde_json::from_str(super::openapi::OPENAPI).expect("the base OpenAPI document is valid JSON");
    let events: Value = serde_json::from_str(EVENTS).expect("the event OpenAPI fragment is valid JSON");
    let schemas = &mut document["components"]["schemas"];
    let methods: Value = serde_json::from_str(METHODS).expect("the method list is valid JSON");
    extend(&mut schemas["Method"]["enum"], &methods);
    extend(&mut schemas["Method"]["enum"], &events["methods"]);
    // The base document and the generated list overlap: name each method once, in order.
    if let Some(list) = schemas["Method"]["enum"].as_array_mut() {
        let mut names: Vec<String> = list.iter().filter_map(Value::as_str).map(str::to_owned).collect();
        names.sort();
        names.dedup();
        *list = names.into_iter().map(Value::String).collect();
    }
    for (name, schema) in events["schemas"].as_object().into_iter().flatten() {
        schemas[name] = schema.clone();
    }
    for (path, item) in events["paths"].as_object().into_iter().flatten() {
        document["paths"][path] = item.clone();
    }
    document["webhooks"] = events["webhooks"].clone();
    let post = &mut document["paths"]["/api/{method}"]["post"];
    if let (Some(description), Some(rows)) = (post["description"].as_str(), events["table"].as_str()) {
        post["description"] = Value::String(format!("{description}{rows}"));
    }
    let refs = |names: &Value| -> Value {
        names
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|name| serde_json::json!({ "$ref": format!("#/components/schemas/{name}") }))
            .collect()
    };
    extend(&mut post["requestBody"]["content"]["application/json"]["schema"]["oneOf"], &refs(&events["requests"]));
    extend(
        &mut post["responses"]["200"]["content"]["application/json"]["schema"]["oneOf"],
        &refs(&events["responses"]),
    );
    document
}

fn extend(target: &mut Value, items: &Value) {
    if let (Some(target), Some(items)) = (target.as_array_mut(), items.as_array()) {
        target.extend(items.iter().cloned());
    }
}

#[cfg(test)]
mod tests {
    use super::merged;

    #[test]
    fn event_methods_webhooks_and_stream_join_the_base_document() {
        let document = merged();
        let methods = document["components"]["schemas"]["Method"]["enum"].as_array().expect("a method enum");
        for method in [
            "designSystems",
            "searchMessages",
            "eventWebhooks",
            "setEventWebhook",
            "callEntries",
            "setCallNotes",
            "problemReportPreview",
            "submitProblemReport",
            "problemReports",
            "retryProblemReport",
            "designDirections",
            "setDesignWebhook",
            "send",
            "runRoutine",
            "networkCreate",
        ] {
            assert!(methods.iter().any(|value| value == method), "{method} is documented");
        }
        // Every method is named once: a duplicated name would make the contract ambiguous.
        let mut names: Vec<&str> = methods.iter().filter_map(Value::as_str).collect();
        names.sort_unstable();
        assert!(names.windows(2).all(|pair| pair[0] != pair[1]), "the method list has no duplicates");
        assert!(names.len() > 250, "the document names the host's methods, not only the first few");
        assert!(document["paths"]["/events"]["get"].is_object());
        assert!(document["paths"]["/api/{method}"]["post"].is_object());
        assert!(document["webhooks"]["hostEvent"]["post"].is_object());
        // Every reference the fragment adds resolves to a schema of the merged document.
        let text = document.to_string();
        for name in text.split("#/components/schemas/").skip(1).filter_map(|rest| rest.split('"').next()) {
            assert!(document["components"]["schemas"][name].is_object(), "{name} is defined");
        }
    }
}
