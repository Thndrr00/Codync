//! `GET /api/openapi.json`: the design, artifact and plugin methods this computer's own
//! apps and helpers call, as an `OpenAPI` 3.1 document.
//!
//! The document is static: the host keeps it here so an editor, a script or the desktop app
//! can read the contract without a client-side copy. Only loopback callers with this
//! computer's bearer token may fetch it, like every other route.

/// The `OpenAPI` document, checked in as JSON and parsed by [`tests`].
pub const OPENAPI: &str = r##"{
  "openapi": "3.1.0",
  "info": {
    "title": "Codync local design and artifact API",
    "version": "1.0.0",
    "summary": "Design catalogs, OpenDesign projects, artifacts and plugins on this computer.",
    "description": "Every call is `POST /api/<method>` with a JSON body (`{}` when the method takes none) and `Authorization: Bearer <token>`, where the token is the one in this computer's data folder (`~/.codync/token`). Only loopback callers are accepted: a paired phone uses the end-to-end channel instead. A failed call answers `{\"error\": \"...\"}` with 400 (a refused argument), 401 (invalid token), 403 (a method only this computer may call), 404 (unknown method) or 409 (a conflict). Methods not named here share the same endpoint and keep their own shapes."
  },
  "servers": [
    {
      "url": "http://127.0.0.1:19222",
      "description": "This computer's default host port. Development builds use their own."
    }
  ],
  "security": [{ "bearer": [] }],
  "paths": {
    "/api/openapi.json": {
      "get": {
        "summary": "This document",
        "description": "Loopback and bearer token, like every other route.",
        "responses": {
          "200": {
            "description": "The OpenAPI document.",
            "content": {
              "application/json": {
                "schema": { "type": "object", "additionalProperties": true }
              }
            }
          },
          "401": { "$ref": "#/components/responses/Unauthorized" }
        }
      }
    },
    "/api/{method}": {
      "post": {
        "summary": "Run one host method",
        "description": "The method names the operation and the body carries its arguments. The method table below documents the subset of methods whose request and answer shapes are worth naming; the rest answer on the same endpoint with their own shapes.\n\n| Method | Request | Answer |\n| --- | --- | --- |\n| `privacyDataMap` | `EmptyRequest` | `PrivacyDataMap` |\n| `exportAccount` | `EmptyRequest` | `AccountArchive` |\n| `previewAccountImport` | `{archive, sections?, resolution?, cwd?}` | `AccountImportPreview` |\n| `importAccount` | `{archive, sections?, resolution?, cwd?}` | `AccountImportReport` |\n| `backupStatus`, `backupList` | `EmptyRequest` | `BackupStatus` |\n| `setBackupSchedule` | `{enabled, cadence, hour, weekday}` | `BackupStatus` |\n| `runBackup` | `EmptyRequest` | `{record, status}` |\n| `previewBackup`, `restoreBackup` | `{id, sections?, resolution?, cwd?}` | `AccountImportPreview` or `AccountImportReport` |\n| `deleteBackup` | `{id}` | `BackupStatus` |\n| `revealBackupKey` | `EmptyRequest` | `{key, fingerprint, notice}` |\n| `recoverBackupKey` | `{key}` | `{keyFingerprint, checked}` |\n| `subscriptionStatus`, `retrySubscriptionProvisioning`, `prepareSubscriptionMigration` | `EmptyRequest` | `SubscriptionStatus` |\n| `securityCenter` | `EmptyRequest` | `SecurityCenter` |\n| `revokeSecurityDevice` | `DeviceKeyRequest` | `OkResponse` |\n| `designSystems` | `EmptyRequest` | `DesignSystemsResponse` |\n| `designTemplates` | `EmptyRequest` | `DesignTemplatesResponse` |\n| `designPrompts` | `EmptyRequest` | `DesignPromptsResponse` |\n| `designProjects` | `EmptyRequest` | `DesignProjectsResponse` |\n| `designProjectFiles` | `StudioProjectRequest` | `DesignProjectFilesResponse` |\n| `readDesignFile` | `ReadDesignFileRequest` | `ReadDesignFileResponse` |\n| `designSource`, `designStudio` | `EmptyRequest` | `DesignSourceStatus` |\n| `designProjectsShared` | `EmptyRequest` | `DesignProjectsSharedResponse` |\n| `shareDesignProject` | `ShareDesignProjectRequest` | `ShareDesignProjectResponse` |\n| `library` | `LibraryRequest` | `LibraryResponse` |\n| `readArtifact` | `ReadArtifactRequest` | `ReadArtifactResponse` |\n| `exportArtifact` | `ArtifactRequest` | `ExportArtifactResponse` |\n| `exportArtifactFile` | `ExportArtifactFileRequest` | `ExportArtifactFileResponse` |\n| `artifactVersions` | `ArtifactRequest` | `ArtifactVersionsResponse` |\n| `reviewItems` | `ReviewItemsRequest` | `ReviewItemsResponse` |\n| `chatCall` | `ChatCallRequest` | `PublishArtifactResponse` or `ListArtifactsResponse` |\n| `plugins` | `EmptyRequest` | `PluginsResponse` |\n| `installPlugin` | `InstallPluginRequest` | `InstallPluginResponse` |\n| `approvePlugin` | `ApprovePluginRequest` | `ApprovePluginResponse` |\n| `revokePlugin` | `RevokePluginRequest` | `RevokePluginResponse` |\n| `pluginScaffold` | `PluginScaffoldRequest` | `PluginCheckResponse` |\n| `pluginValidate` | `PluginValidateRequest` | `PluginCheckResponse` |\n| `brandKits` | `EmptyRequest` | `BrandKitsResponse` |\n| `brandKit` | `BrandKitRequest` | `BrandKitDetailResponse` |\n| `brandKitBaseTokens` | `BrandKitBaseRequest` | `BrandKitBaseResponse` |\n| `brandKitDocument` | `BrandKitRequest` | `BrandKitDocumentResponse` |\n| `saveBrandKit` | `SaveBrandKitRequest` | `SaveBrandKitResponse` |\n| `applyBrandKit` | `ApplyBrandKitRequest` | `ApplyBrandKitResponse` |\n| `deleteBrandKit` | `BrandKitRequest` | `Answer` |",
        "parameters": [
          {
            "name": "method",
            "in": "path",
            "required": true,
            "description": "The method to run.",
            "schema": { "$ref": "#/components/schemas/Method" }
          }
        ],
        "requestBody": {
          "required": false,
          "content": {
            "application/json": {
              "schema": {
                "oneOf": [
                  { "$ref": "#/components/schemas/EmptyRequest" },
                  { "$ref": "#/components/schemas/StudioProjectRequest" },
                  { "$ref": "#/components/schemas/ReadDesignFileRequest" },
                  { "$ref": "#/components/schemas/ShareDesignProjectRequest" },
                  { "$ref": "#/components/schemas/LibraryRequest" },
                  { "$ref": "#/components/schemas/ReadArtifactRequest" },
                  { "$ref": "#/components/schemas/ArtifactRequest" },
                  { "$ref": "#/components/schemas/ExportArtifactFileRequest" },
                  { "$ref": "#/components/schemas/ReviewItemsRequest" },
                  { "$ref": "#/components/schemas/ChatCallRequest" },
                  { "$ref": "#/components/schemas/InstallPluginRequest" },
                  { "$ref": "#/components/schemas/ApprovePluginRequest" },
                  { "$ref": "#/components/schemas/RevokePluginRequest" },
                  { "$ref": "#/components/schemas/PluginScaffoldRequest" },
                  { "$ref": "#/components/schemas/PluginValidateRequest" }
                ]
              }
            }
          }
        },
        "responses": {
          "200": {
            "description": "The method's answer.",
            "content": {
              "application/json": {
                "schema": {
                  "oneOf": [
                    { "$ref": "#/components/schemas/DesignSystemsResponse" },
                    { "$ref": "#/components/schemas/DesignTemplatesResponse" },
                    { "$ref": "#/components/schemas/DesignPromptsResponse" },
                    { "$ref": "#/components/schemas/DesignProjectsResponse" },
                    { "$ref": "#/components/schemas/DesignProjectFilesResponse" },
                    { "$ref": "#/components/schemas/ReadDesignFileResponse" },
                    { "$ref": "#/components/schemas/DesignSourceStatus" },
                    { "$ref": "#/components/schemas/DesignProjectsSharedResponse" },
                    { "$ref": "#/components/schemas/ShareDesignProjectResponse" },
                    { "$ref": "#/components/schemas/LibraryResponse" },
                    { "$ref": "#/components/schemas/ReadArtifactResponse" },
                    { "$ref": "#/components/schemas/ExportArtifactResponse" },
                    { "$ref": "#/components/schemas/ExportArtifactFileResponse" },
                    { "$ref": "#/components/schemas/ArtifactVersionsResponse" },
                    { "$ref": "#/components/schemas/ReviewItemsResponse" },
                    { "$ref": "#/components/schemas/PublishArtifactResponse" },
                    { "$ref": "#/components/schemas/ListArtifactsResponse" },
                    { "$ref": "#/components/schemas/PluginsResponse" },
                    { "$ref": "#/components/schemas/InstallPluginResponse" },
                    { "$ref": "#/components/schemas/ApprovePluginResponse" },
                    { "$ref": "#/components/schemas/RevokePluginResponse" },
                    { "$ref": "#/components/schemas/PluginCheckResponse" },
                    { "$ref": "#/components/schemas/SubscriptionStatus" },
                    { "$ref": "#/components/schemas/Answer" }
                  ]
                }
              }
            }
          },
          "400": { "$ref": "#/components/responses/BadRequest" },
          "401": { "$ref": "#/components/responses/Unauthorized" },
          "403": { "$ref": "#/components/responses/Forbidden" },
          "404": { "$ref": "#/components/responses/UnknownMethod" }
        }
      }
    }
  },
  "components": {
    "securitySchemes": {
      "bearer": {
        "type": "http",
        "scheme": "bearer",
        "description": "This computer's local API token: the contents of `~/.codync/token`, sent only from loopback."
      }
    },
    "responses": {
      "BadRequest": {
        "description": "A refused argument, an unknown id or an invalid body.",
        "content": { "application/json": { "schema": { "$ref": "#/components/schemas/Error" } } }
      },
      "Unauthorized": {
        "description": "A missing or wrong bearer token, or a caller that is not this computer.",
        "content": { "application/json": { "schema": { "$ref": "#/components/schemas/Error" } } }
      },
      "Forbidden": {
        "description": "A method only this computer may call.",
        "content": { "application/json": { "schema": { "$ref": "#/components/schemas/Error" } } }
      },
      "UnknownMethod": {
        "description": "This host doesn't know that method.",
        "content": { "application/json": { "schema": { "$ref": "#/components/schemas/Error" } } }
      }
    },
    "schemas": {
      "Error": {
        "type": "object",
        "required": ["error"],
        "properties": { "error": { "type": "string" } },
        "additionalProperties": false
      },
      "PrivacyDataMap": {
        "type": "object", "required": ["policyUrl", "entries"],
        "properties": {
          "policyUrl": { "type": "string", "format": "uri" },
          "entries": { "type": "array", "items": {
            "type": "object", "required": ["id", "title", "location", "retention", "egress", "manageUrl"],
            "properties": {
              "id": { "type": "string" }, "title": { "type": "string" },
              "location": { "type": "string" }, "retention": { "type": "string" },
              "egress": { "type": "string" }, "manageUrl": { "type": "string", "format": "uri" }
            }
          } }
        }
      },
      "SecurityCenter": {
        "type": "object", "required": ["signKey", "boxKey", "devices", "activity", "revocationNotice", "activityNotice"],
        "properties": {
          "signKey": { "type": "string" }, "boxKey": { "type": "string" },
          "devices": { "type": "array", "items": {
            "type": "object",
            "required": ["key", "name", "platform", "source", "scopes", "createdAt", "connected", "isCurrent", "canRevoke", "alerts"],
            "properties": {
              "key": { "type": "string" }, "name": { "type": "string" }, "platform": { "type": "string" },
              "source": { "type": "string", "enum": ["local", "account"] },
              "scopes": { "type": "array", "items": { "type": "string", "enum": ["control", "screen"] } },
              "createdAt": { "type": "integer" }, "lastSeenAt": { "type": ["integer", "null"] },
              "leaseUntil": { "type": ["integer", "null"] }, "connected": { "type": "boolean" },
              "isCurrent": { "type": "boolean" }, "canRevoke": { "type": "boolean" },
              "alerts": { "type": "array", "items": { "type": "string" } }
            }
          } },
          "activity": { "type": "array", "items": {
            "type": "object", "required": ["at", "action"],
            "properties": { "at": { "type": "integer" }, "action": { "type": "string" } }
          } },
          "revocationNotice": { "type": "string" }, "activityNotice": { "type": "string" }
        }
      },
      "AccountArchive": {
        "type": "object", "description": "The whole account file (format codync-account, version 1).",
        "additionalProperties": true
      },
      "AccountImportPreview": {
        "type": "object", "required": ["exportedAt", "sections", "notice"],
        "properties": {
          "exportedAt": { "type": "integer" }, "notice": { "type": "string" },
          "sections": { "type": "array", "items": {
            "type": "object",
            "required": ["section", "new", "same", "conflicts", "unavailable", "imported", "items"],
            "properties": {
              "section": { "type": "string", "enum": ["bots", "routines", "memory", "artifacts", "settings"] },
              "new": { "type": "integer" }, "same": { "type": "integer" },
              "conflicts": { "type": "integer" }, "unavailable": { "type": "integer" },
              "imported": { "type": "integer" },
              "items": { "type": "array", "items": {
                "type": "object", "required": ["title", "status", "detail"],
                "properties": {
                  "title": { "type": "string" },
                  "status": { "type": "string", "enum": ["new", "same", "conflict", "unavailable"] },
                  "detail": { "type": "string" }
                }
              } }
            }
          } }
        }
      },
      "AccountImportReport": {
        "type": "object", "required": ["sections", "failed"],
        "properties": {
          "sections": { "type": "array", "items": {
            "type": "object", "required": ["section", "imported", "skipped"],
            "properties": {
              "section": { "type": "string", "enum": ["bots", "routines", "memory", "artifacts", "settings"] },
              "imported": { "type": "integer" }, "skipped": { "type": "integer" }
            }
          } },
          "failed": { "type": "array", "items": {
            "type": "object", "required": ["section", "title", "error"],
            "properties": {
              "section": { "type": "string" }, "title": { "type": "string" }, "error": { "type": "string" }
            }
          } }
        }
      },
      "BackupStatus": {
        "type": "object",
        "required": ["enabled", "cadence", "hour", "weekday", "cloudReady", "backups", "notice", "restoreNotice"],
        "properties": {
          "enabled": { "type": "boolean" }, "cadence": { "type": "string", "enum": ["daily", "weekly"] },
          "hour": { "type": "integer" }, "weekday": { "type": "integer" },
          "lastRunAt": { "type": ["integer", "null"] }, "nextRunAt": { "type": ["integer", "null"] },
          "lastError": { "type": ["string", "null"] }, "lastErrorAt": { "type": ["integer", "null"] },
          "retryAt": { "type": ["integer", "null"] },
          "keyFingerprint": { "type": ["string", "null"] }, "cloudReady": { "type": "boolean" },
          "backups": { "type": "array", "items": {
            "type": "object", "required": ["id", "sha256", "size", "createdAt"],
            "properties": {
              "id": { "type": "string" }, "sha256": { "type": "string" },
              "size": { "type": "integer" }, "createdAt": { "type": "integer" }
            }
          } },
          "notice": { "type": "string" }, "restoreNotice": { "type": "string" }
        }
      },
      "DeviceKeyRequest": {
        "type": "object", "required": ["key"],
        "properties": { "key": { "type": "string", "description": "The device's public key." } },
        "additionalProperties": false
      },
      "OkResponse": {
        "type": "object", "properties": { "ok": { "type": "boolean" } }
      },
      "SubscriptionProvider": {
        "type": "object",
        "required": ["name", "label", "available", "notice"],
        "properties": {
          "name": { "type": "string", "description": "The adapter's identifier, `local` until a provider is chosen." },
          "label": { "type": "string" },
          "available": { "type": "boolean", "description": "Whether this build can create and manage the machine here." },
          "notice": { "type": "string", "description": "One sentence shown when the adapter is missing or disabled." }
        },
        "additionalProperties": false
      },
      "SubscriptionMachine": {
        "type": "object",
        "required": ["id", "name", "state", "provider", "address", "region", "createdAt"],
        "properties": {
          "id": { "type": "string" },
          "name": { "type": "string" },
          "state": { "type": "string", "enum": ["provisioning", "running", "stopped", "failed"] },
          "provider": { "type": "string" },
          "address": { "type": ["string", "null"] },
          "region": { "type": ["string", "null"] },
          "createdAt": { "type": ["integer", "null"] }
        },
        "additionalProperties": false
      },
      "SubscriptionLimits": {
        "type": "object",
        "description": "What the plan includes; `0` means not included or not reported, never unlimited.",
        "required": ["hostedComputers", "vcpus", "memoryGb", "diskGb", "cpuHoursPerMonth", "storageGb", "backupDays", "graceDays", "keepStoppedDays"],
        "properties": {
          "hostedComputers": { "type": "integer", "minimum": 0 },
          "vcpus": { "type": "integer", "minimum": 0 },
          "memoryGb": { "type": "integer", "minimum": 0 },
          "diskGb": { "type": "integer", "minimum": 0 },
          "cpuHoursPerMonth": { "type": "number", "minimum": 0 },
          "storageGb": { "type": "number", "minimum": 0 },
          "backupDays": { "type": "integer", "minimum": 0 },
          "graceDays": { "type": "integer", "minimum": 0, "description": "Read-only days after the period ends." },
          "keepStoppedDays": { "type": "integer", "minimum": 0, "description": "Days a stopped machine's disk is kept." }
        },
        "additionalProperties": false
      },
      "SubscriptionUsage": {
        "type": "object",
        "required": ["cpuHours", "storageGb", "hostedComputers", "periodStart", "periodEnd"],
        "properties": {
          "cpuHours": { "type": "number", "minimum": 0 },
          "storageGb": { "type": "number", "minimum": 0 },
          "hostedComputers": { "type": "integer", "minimum": 0 },
          "periodStart": { "type": ["integer", "null"] },
          "periodEnd": { "type": ["integer", "null"] }
        },
        "additionalProperties": false
      },
      "SubscriptionActions": {
        "type": "object",
        "required": ["canRetry", "canPrepareMigration", "canChoosePlan", "canManageBilling"],
        "properties": {
          "canRetry": { "type": "boolean" },
          "canPrepareMigration": { "type": "boolean", "description": "Only this computer prepares the bundle." },
          "canChoosePlan": { "type": "boolean" },
          "canManageBilling": { "type": "boolean" }
        },
        "additionalProperties": false
      },
      "SubscriptionMigration": {
        "type": "object",
        "required": ["state", "exportedAt", "bundleBytes", "bots", "routines", "memoryNotes", "artifacts"],
        "properties": {
          "state": { "type": "string", "enum": ["none", "ready"] },
          "exportedAt": { "type": ["integer", "null"] },
          "bundleBytes": { "type": "integer", "minimum": 0 },
          "bots": { "type": "integer", "minimum": 0 },
          "routines": { "type": "integer", "minimum": 0 },
          "memoryNotes": { "type": "integer", "minimum": 0 },
          "artifacts": { "type": "integer", "minimum": 0 }
        },
        "additionalProperties": false
      },
      "SubscriptionActivity": {
        "type": "object",
        "required": ["at", "action"],
        "properties": { "at": { "type": "integer" }, "action": { "type": "string" } },
        "additionalProperties": false
      },
      "SubscriptionStatus": {
        "type": "object",
        "required": ["plan", "status", "provider", "hostedComputer", "limits", "usage", "periodEnd", "graceEndsAt", "keepStoppedUntil", "plansUrl", "manageUrl", "actions", "migration", "notice", "nextStep", "activity", "localNotice", "billingNotice", "limitsNotice", "warning"],
        "properties": {
          "plan": { "type": "string", "enum": ["local", "managed"] },
          "status": { "type": "string", "enum": ["localOnly", "provisioning", "active", "pastDue", "canceled", "failed"] },
          "provider": { "$ref": "#/components/schemas/SubscriptionProvider" },
          "hostedComputer": { "oneOf": [{ "$ref": "#/components/schemas/SubscriptionMachine" }, { "type": "null" }] },
          "limits": { "$ref": "#/components/schemas/SubscriptionLimits" },
          "usage": { "oneOf": [{ "$ref": "#/components/schemas/SubscriptionUsage" }, { "type": "null" }] },
          "periodEnd": { "type": ["integer", "null"] },
          "graceEndsAt": { "type": ["integer", "null"], "description": "When the read-only grace period ends." },
          "keepStoppedUntil": { "type": ["integer", "null"], "description": "When a stopped machine's disk is deleted." },
          "plansUrl": { "type": ["string", "null"], "description": "The owner-configured checkout or plans page; none until configured." },
          "manageUrl": { "type": ["string", "null"] },
          "actions": { "$ref": "#/components/schemas/SubscriptionActions" },
          "migration": { "$ref": "#/components/schemas/SubscriptionMigration" },
          "notice": { "type": "string", "description": "The one sentence every app shows for this state." },
          "nextStep": { "type": "string" },
          "activity": { "type": "array", "items": { "$ref": "#/components/schemas/SubscriptionActivity" } },
          "localNotice": { "type": "string" },
          "billingNotice": { "type": "string" },
          "limitsNotice": { "type": "string" },
          "warning": { "type": ["string", "null"], "description": "Set when the saved plan couldn't be read; the computer is on the free plan." }
        },
        "additionalProperties": false
      },
      "Method": {
        "type": "string",
        "description": "Every method this host answers. The method table above names those with detailed schemas; the rest answer with the generic `Answer` shape.",
        "enum": [
          "privacyDataMap",
          "exportAccount",
          "previewAccountImport",
          "importAccount",
          "backupStatus",
          "setBackupSchedule",
          "runBackup",
          "backupList",
          "previewBackup",
          "restoreBackup",
          "deleteBackup",
          "revealBackupKey",
          "recoverBackupKey",
          "subscriptionStatus",
          "retrySubscriptionProvisioning",
          "prepareSubscriptionMigration",
          "securityCenter",
          "revokeSecurityDevice",
          "designSystems",
          "designTemplates",
          "designPrompts",
          "designDirections",
          "designTokens",
          "brandKits",
          "brandKit",
          "brandKitBaseTokens",
          "brandKitDocument",
          "saveBrandKit",
          "applyBrandKit",
          "deleteBrandKit",
          "designInsights",
          "designProjects",
          "designProjectFiles",
          "readDesignFile",
          "designSource",
          "designStudio",
          "designProjectsShared",
          "shareDesignProject",
          "artifactSpec",
          "exportSpec",
          "uiSpec",
          "publishUiSpec",
          "designWebhooks",
          "setDesignWebhook",
          "library",
          "readArtifact",
          "exportArtifact",
          "exportArtifactFile",
          "artifactVersions",
          "reviewItems",
          "chatCall",
          "plugins",
          "installPlugin",
          "approvePlugin",
          "revokePlugin",
          "pluginScaffold",
          "pluginValidate",
          "pluginReviewQueue",
          "pluginReview",
          "pluginDiff",
          "pluginFilePair",
          "connectorHealth",
          "connectorTest",
          "connectorTestAll",
          "setConnectorEnabled",
          "reinstallConnector",
          "credentialVault",
          "credentialRotate",
          "credentialTest",
          "credentialAudit",
          "credentialReminders",
          "credentialSetExpiry",
          "acpAdapters",
          "extensionsHealth",
          "comfyStatus",
          "comfyQueue",
          "comfyModels",
          "comfyBackups",
          "comfyBootstrap",
          "comfyBootstrapInstall",
          "comfyBootstrapDependencies",
          "comfyBootstrapReset",
          "comfyStart",
          "comfyStop",
          "setComfyEnabled",
          "setComfyPath",
          "setComfyPort",
          "backupComfy",
          "comfyUpdate",
          "comfyUpdateCheck",
          "comfyUpdateApply",
          "comfyRollback"
        ]
      },
      "EmptyRequest": {
        "type": "object",
        "description": "No arguments; send `{}`.",
        "additionalProperties": false
      },
      "Answer": {
        "type": "object",
        "description": "A method-specific answer; see the method table.",
        "additionalProperties": true
      },
      "Swatch": {
        "type": "object",
        "required": ["background", "surface", "text", "accent"],
        "properties": {
          "background": { "type": "string", "examples": ["#ffffff"] },
          "surface": { "type": "string", "examples": ["#f4f4f4"] },
          "text": { "type": "string", "examples": ["#141414"] },
          "accent": { "type": "string", "examples": ["#000000"] }
        },
        "additionalProperties": false
      },
      "ContrastPair": {
        "type": "object",
        "required": ["name", "fg", "bg", "fgColor", "bgColor", "ratio", "aa", "aaa"],
        "properties": {
          "name": { "type": "string", "description": "The pair's role, such as `body text on background`." },
          "fg": { "type": "string", "description": "The foreground token." },
          "bg": { "type": "string", "description": "The background token." },
          "fgColor": { "type": "string" },
          "bgColor": { "type": "string" },
          "ratio": { "type": "number" },
          "aa": { "type": "boolean", "description": "Reaches 4.5:1." },
          "aaa": { "type": "boolean", "description": "Reaches 7:1." },
          "fixed": { "type": "string", "description": "A nearby foreground color that reaches AA, when this pair misses it." },
          "fixedRatio": { "type": "number" }
        },
        "additionalProperties": false
      },
      "DesignSystem": {
        "type": "object",
        "required": ["id", "name", "description", "swatch"],
        "properties": {
          "id": { "type": "string", "examples": ["neutral"] },
          "name": { "type": "string", "examples": ["Neutral Modern"] },
          "description": { "type": "string" },
          "swatch": { "$ref": "#/components/schemas/Swatch" },
          "theme": { "type": "string", "enum": ["light", "dark"] },
          "themes": { "type": "array", "items": { "type": "string", "enum": ["light", "dark"] } },
          "contrast": { "type": "array", "items": { "$ref": "#/components/schemas/ContrastPair" } },
          "overrides": {
            "type": "object",
            "description": "An imported system's own token groups (colors, type, shape, dark).",
            "additionalProperties": true
          },
          "dark": { "type": "object", "description": "An imported system's dark palette." }
        },
        "additionalProperties": true
      },
      "DesignSystemsResponse": {
        "type": "object",
        "required": ["systems", "themes"],
        "properties": {
          "systems": { "type": "array", "items": { "$ref": "#/components/schemas/DesignSystem" } },
          "themes": { "type": "array", "items": { "type": "string", "enum": ["light", "dark"] } }
        },
        "additionalProperties": false
      },
      "TemplateDuration": {
        "type": "object",
        "required": ["min", "max"],
        "properties": {
          "min": { "type": "integer", "minimum": 1, "description": "Seconds." },
          "max": { "type": "integer", "minimum": 1, "description": "Seconds." }
        },
        "additionalProperties": false
      },
      "DesignTemplate": {
        "type": "object",
        "required": ["id", "name", "mode", "scenario", "description", "outline"],
        "properties": {
          "id": { "type": "string", "examples": ["landing"] },
          "name": { "type": "string" },
          "mode": { "type": "string", "enum": ["page", "deck", "email", "video"] },
          "scenario": {
            "type": "string",
            "enum": ["design", "marketing", "operation", "engineering", "product", "finance", "hr", "sale", "personal"]
          },
          "description": { "type": "string" },
          "outline": { "type": "array", "items": { "type": "string" } },
          "aspect": { "type": "string", "description": "Video only: `16:9`, `9:16` or `1:1`." },
          "duration": { "$ref": "#/components/schemas/TemplateDuration" }
        },
        "additionalProperties": false
      },
      "DeckTheme": {
        "type": "object",
        "required": ["id", "name", "background", "text", "accent", "muted"],
        "properties": {
          "id": { "type": "string", "examples": ["swiss"] },
          "name": { "type": "string" },
          "background": { "type": "string" },
          "text": { "type": "string" },
          "accent": { "type": "string" },
          "muted": { "type": "string" }
        },
        "additionalProperties": false
      },
      "DesignTemplatesResponse": {
        "type": "object",
        "required": ["templates", "themes"],
        "properties": {
          "templates": { "type": "array", "items": { "$ref": "#/components/schemas/DesignTemplate" } },
          "themes": { "type": "array", "items": { "$ref": "#/components/schemas/DeckTheme" } }
        },
        "additionalProperties": false
      },
      "DesignPrompt": {
        "type": "object",
        "required": ["id", "name", "category", "aspect", "prompt"],
        "properties": {
          "id": { "type": "string", "examples": ["editorial-cover"] },
          "name": { "type": "string" },
          "category": {
            "type": "string",
            "enum": ["editorial", "cinematic", "product", "portrait", "infographic", "3d"]
          },
          "aspect": { "type": "string", "examples": ["4:5", "16:9", "1:1"] },
          "prompt": { "type": "string", "description": "The brief; `[subject]` is the part the user replaces." }
        },
        "additionalProperties": false
      },
      "DesignPromptsResponse": {
        "type": "object",
        "required": ["prompts", "categories"],
        "properties": {
          "prompts": { "type": "array", "items": { "$ref": "#/components/schemas/DesignPrompt" } },
          "categories": { "type": "array", "items": { "type": "string" } }
        },
        "additionalProperties": false
      },
      "StudioProjectRequest": {
        "type": "object",
        "description": "`designProjectFiles` names a project; `designProjects` takes nothing.",
        "properties": { "projectId": { "type": "string" } },
        "additionalProperties": false
      },
      "StudioProject": {
        "type": "object",
        "required": ["id", "name"],
        "properties": {
          "id": { "type": "string" },
          "name": { "type": "string" },
          "path": { "type": "string" }
        },
        "additionalProperties": true
      },
      "DesignProjectsResponse": {
        "type": "object",
        "description": "The connected OpenDesign studio's own answer, passed through. Its `projects` are the studio's live projects.",
        "required": ["projects"],
        "properties": {
          "projects": { "type": "array", "items": { "$ref": "#/components/schemas/StudioProject" } }
        },
        "additionalProperties": true
      },
      "DesignProjectFilesResponse": {
        "type": "object",
        "description": "The studio's own file list for one project, passed through.",
        "properties": {
          "files": {
            "type": "array",
            "items": { "type": "object", "additionalProperties": true }
          }
        },
        "additionalProperties": true
      },
      "ReadDesignFileRequest": {
        "type": "object",
        "required": ["projectId", "path"],
        "properties": {
          "projectId": { "type": "string" },
          "path": { "type": "string", "description": "A file inside the project; `..` is refused." }
        },
        "additionalProperties": false
      },
      "ReadDesignFileResponse": {
        "type": "object",
        "required": ["data", "size"],
        "properties": {
          "data": { "type": "string", "contentEncoding": "base64" },
          "size": { "type": "integer" }
        },
        "additionalProperties": false
      },
      "DesignSourceStatus": {
        "type": "object",
        "required": ["configured", "healthy"],
        "properties": {
          "configured": { "type": "boolean" },
          "healthy": { "type": "boolean" },
          "url": { "type": "string" },
          "managed": { "type": "boolean", "description": "The studio Codync runs, rather than the person's own connection." },
          "token": { "type": "string", "description": "`designStudio` only: loopback callers open the daemon signed in." }
        },
        "additionalProperties": false
      },
      "SharedProjectMember": {
        "type": "object",
        "required": ["id", "name"],
        "properties": {
          "id": { "type": "string", "description": "A bot id." },
          "name": { "type": "string" }
        },
        "additionalProperties": false
      },
      "SharedProject": {
        "type": "object",
        "required": ["id", "name", "path", "members", "artifactCount", "at"],
        "properties": {
          "id": { "type": "string" },
          "name": { "type": "string" },
          "path": { "type": "string" },
          "members": { "type": "array", "items": { "$ref": "#/components/schemas/SharedProjectMember" } },
          "artifactCount": { "type": "integer" },
          "at": { "type": "integer", "description": "When it was shared (epoch ms)." }
        },
        "additionalProperties": false
      },
      "DesignProjectsSharedResponse": {
        "type": "object",
        "required": ["projects"],
        "properties": {
          "projects": { "type": "array", "items": { "$ref": "#/components/schemas/SharedProject" } }
        },
        "additionalProperties": false
      },
      "ShareDesignProjectRequest": {
        "type": "object",
        "required": ["path", "name"],
        "properties": {
          "path": { "type": "string", "description": "An absolute folder that exists." },
          "name": { "type": "string", "maxLength": 80 },
          "addBotIds": { "type": "array", "items": { "type": "string" } },
          "removeBotIds": { "type": "array", "items": { "type": "string" } }
        },
        "additionalProperties": false
      },
      "ShareDesignProjectResponse": {
        "type": "object",
        "required": ["project"],
        "properties": { "project": { "$ref": "#/components/schemas/SharedProject" } },
        "additionalProperties": false
      },
      "BrandKitLogo": {
        "type": "object",
        "required": ["kind", "url"],
        "properties": {
          "kind": { "type": "string", "examples": ["icon"] },
          "url": { "type": "string", "description": "An http(s) address; the file is never downloaded." }
        },
        "additionalProperties": false
      },
      "BrandKitFont": {
        "type": "object",
        "required": ["family", "role"],
        "properties": {
          "family": { "type": "string", "maxLength": 80 },
          "role": { "type": "string", "enum": ["heading", "body"] },
          "available": { "type": "boolean", "description": "Whether this computer has the family." },
          "fallback": { "type": "string" }
        },
        "additionalProperties": false
      },
      "BrandKit": {
        "type": "object",
        "required": ["id", "name", "base", "swatch", "rules", "logos", "fonts", "bots", "systemId"],
        "properties": {
          "id": { "type": "string", "examples": ["kit-acme-1a2b"] },
          "name": { "type": "string", "maxLength": 80 },
          "description": { "type": "string", "maxLength": 400 },
          "sourceUrl": { "type": ["string", "null"] },
          "base": { "type": "string" },
          "swatch": { "$ref": "#/components/schemas/Swatch" },
          "rules": { "type": "array", "items": { "type": "string", "maxLength": 240 } },
          "logos": { "type": "array", "items": { "$ref": "#/components/schemas/BrandKitLogo" } },
          "fonts": { "type": "array", "items": { "$ref": "#/components/schemas/BrandKitFont" } },
          "bots": {
            "type": "array",
            "items": {
              "type": "object",
              "required": ["id", "name"],
              "properties": {
                "id": { "type": "string" },
                "name": { "type": "string" },
                "kind": { "type": "string", "enum": ["bot", "group"] }
              },
              "additionalProperties": false
            }
          },
          "systemId": { "type": "string", "description": "The imported design system bots follow; equal to `id`." },
          "createdAt": { "type": "integer" },
          "updatedAt": { "type": "integer" },
          "licenseWarning": { "type": "string" }
        },
        "additionalProperties": true
      },
      "BrandKitsResponse": {
        "type": "object",
        "required": ["kits", "count"],
        "properties": {
          "kits": { "type": "array", "items": { "$ref": "#/components/schemas/BrandKit" } },
          "count": { "type": "integer" },
          "licenseWarning": { "type": "string" }
        },
        "additionalProperties": false
      },
      "BrandKitRequest": {
        "type": "object",
        "required": ["id"],
        "properties": { "id": { "type": "string" } },
        "additionalProperties": false
      },
      "BrandKitDetailResponse": {
        "type": "object",
        "required": ["kit", "tokens", "baseTokens", "css", "designMd"],
        "properties": {
          "kit": { "$ref": "#/components/schemas/BrandKit" },
          "tokens": { "type": "object", "description": "Resolved colors, type, shape and layout.", "additionalProperties": true },
          "baseTokens": { "type": "object", "description": "The base system's groups, before the kit's edits.", "additionalProperties": true },
          "css": { "type": "string", "description": "The generated `tokens.css`." },
          "designMd": { "type": "string", "description": "The generated `DESIGN.md`." },
          "filenames": { "type": "object", "additionalProperties": { "type": "string" } },
          "licenseWarning": { "type": "string" }
        },
        "additionalProperties": false
      },
      "BrandKitBaseRequest": {
        "type": "object",
        "required": ["base"],
        "properties": { "base": { "type": "string", "description": "A built-in or imported design system id." } },
        "additionalProperties": false
      },
      "BrandKitBaseResponse": {
        "type": "object",
        "required": ["base", "name", "tokens"],
        "properties": {
          "base": { "type": "string" },
          "name": { "type": "string" },
          "tokens": { "type": "object", "description": "The base's resolved colors, type, shape and layout.", "additionalProperties": true }
        },
        "additionalProperties": false
      },
      "BrandKitDocumentResponse": {
        "type": "object",
        "required": ["id", "name", "tokensCss", "designMd"],
        "properties": {
          "id": { "type": "string" },
          "name": { "type": "string" },
          "tokensCss": { "type": "string" },
          "designMd": { "type": "string" },
          "filenames": { "type": "object", "additionalProperties": { "type": "string" } }
        },
        "additionalProperties": false
      },
      "SaveBrandKitRequest": {
        "type": "object",
        "required": ["name"],
        "properties": {
          "id": { "type": "string", "description": "Omitted to create a kit." },
          "name": { "type": "string", "maxLength": 80 },
          "description": { "type": "string", "maxLength": 400 },
          "sourceUrl": { "type": ["string", "null"] },
          "base": { "type": "string" },
          "overrides": { "type": "object", "description": "colors, typeScale and shape over the base.", "additionalProperties": true },
          "dark": { "type": "object", "description": "A colors-only group for the dark sheet." },
          "rules": {
            "oneOf": [
              { "type": "array", "items": { "type": "string" } },
              { "type": "string", "description": "One rule per line." }
            ]
          },
          "logos": { "type": "array", "items": { "$ref": "#/components/schemas/BrandKitLogo" } },
          "fonts": { "type": "array", "items": { "$ref": "#/components/schemas/BrandKitFont" } }
        },
        "additionalProperties": false
      },
      "SaveBrandKitResponse": {
        "type": "object",
        "required": ["kit", "systemId"],
        "properties": {
          "kit": { "$ref": "#/components/schemas/BrandKit" },
          "systemId": { "type": "string" }
        },
        "additionalProperties": false
      },
      "ApplyBrandKitRequest": {
        "type": "object",
        "required": ["id", "botIds"],
        "properties": {
          "id": { "type": "string" },
          "botIds": { "type": "array", "items": { "type": "string" }, "minItems": 1 }
        },
        "additionalProperties": false
      },
      "ApplyBrandKitResponse": {
        "type": "object",
        "required": ["id", "applied", "bots"],
        "properties": {
          "id": { "type": "string" },
          "applied": { "type": "integer" },
          "bots": {
            "type": "array",
            "items": {
              "type": "object",
              "required": ["id", "name"],
              "properties": { "id": { "type": "string" }, "name": { "type": "string" } },
              "additionalProperties": false
            }
          }
        },
        "additionalProperties": false
      },
      "LibraryRequest": {
        "type": "object",
        "required": ["botId"],
        "properties": { "botId": { "type": "string" } },
        "additionalProperties": false
      },
      "ArtifactKind": {
        "type": "string",
        "enum": ["page", "deck"]
      },
      "ArtifactReviewRoomRequest": {
        "type": "object", "required": ["botId", "artifactId"],
        "description": "artifactReviewRoom: compareAt names a saved version (artifactVersions[].at); it defaults to the newest.",
        "properties": {"botId": {"type": "string"}, "artifactId": {"type": "string"}, "compareAt": {"type": "integer"}}
      },
      "ArtifactReviewRoomResponse": {
        "type": "object", "required": ["artifact", "versions", "compare", "comments", "openComments"],
        "properties": {
          "artifact": {"type": "object"}, "versions": {"type": "array", "items": {"type": "object"}},
          "compare": {"type": ["object", "null"], "properties": {
            "at": {"type": "integer"}, "addedCount": {"type": "integer"}, "removedCount": {"type": "integer"},
            "added": {"type": "array", "items": {"type": "string"}}, "removed": {"type": "array", "items": {"type": "string"}},
            "identical": {"type": "boolean"}
          }},
          "comments": {"type": "array", "items": {"type": "object", "description": "An artifactComments comment plus addressed (written before the current revision)."}},
          "openComments": {"type": "integer"}
        }
      },
      "RequestArtifactRevisionRequest": {
        "type": "object", "required": ["botId", "artifactId"],
        "description": "requestArtifactRevision: marks Changes requested and messages the bot with the open comments; needs a note or an open comment. Answers {artifact, entry}.",
        "properties": {"botId": {"type": "string"}, "artifactId": {"type": "string"}, "note": {"type": "string", "maxLength": 2000}}
      },
      "StudioBrowseRequest": {
        "type": "object",
        "description": "Pass an items[].request from studioBrowse; omit fields to list projects. Read-only; file and version handles are opaque.",
        "properties": {
          "projectId": {"type": "string"}, "fileId": {"type": "string"},
          "versionId": {"type": "string"}, "conversationId": {"type": "string"}, "section": {"type": "string"}
        }
      },
      "StudioBrowseResponse": {
        "type": "object", "required": ["title", "items"],
        "properties": {
          "title": {"type": "string"}, "content": {"type": ["string", "null"]},
          "items": {"type": "array", "items": {
            "type": "object", "required": ["id", "label", "detail", "request"],
            "properties": {"id": {"type": "string"}, "label": {"type": "string"}, "detail": {"type": "string"}, "request": {"$ref": "#/components/schemas/StudioBrowseRequest"}}
          }}
        }
      },
      "Approval": {
        "type": "string",
        "enum": ["draft", "in_review", "changes_requested", "approved"]
      },
      "Slide": {
        "type": "object",
        "required": ["title"],
        "properties": {
          "title": { "type": "string", "maxLength": 200 },
          "notes": { "type": "string" }
        },
        "additionalProperties": false
      },
      "SlideApproval": {
        "type": "object",
        "required": ["index", "status"],
        "properties": {
          "index": { "type": "integer", "minimum": 0, "description": "The slide's position in `slides`, 0-based." },
          "status": { "$ref": "#/components/schemas/Approval" }
        },
        "additionalProperties": false
      },
      "Provenance": {
        "type": "object",
        "description": "What the artifact followed when this version was published.",
        "properties": {
          "designSystem": { "type": "string" },
          "designProject": { "type": "string" },
          "template": { "type": "string" },
          "at": { "type": "integer" }
        },
        "additionalProperties": false
      },
      "Artifact": {
        "type": "object",
        "required": ["id", "botId", "title", "size", "sha256", "createdAt", "updatedAt"],
        "properties": {
          "id": { "type": "string" },
          "botId": { "type": "string" },
          "title": { "type": "string" },
          "size": { "type": "integer", "description": "Bytes." },
          "sha256": { "type": "string" },
          "createdAt": { "type": "integer", "description": "Epoch ms." },
          "updatedAt": { "type": "integer", "description": "Epoch ms." },
          "entryId": { "type": "string", "description": "Its newest card in the chat." },
          "turn": { "type": "integer", "description": "The bot turn that published the version shown; absent from an older host." },
          "rev": { "type": "integer" },
          "pinned": { "type": "boolean" },
          "kind": { "$ref": "#/components/schemas/ArtifactKind" },
          "slides": { "type": "array", "items": { "$ref": "#/components/schemas/Slide" } },
          "slideApproval": { "type": "array", "items": { "$ref": "#/components/schemas/SlideApproval" } },
          "path": { "type": "string", "description": "The file this computer keeps the HTML in." },
          "approval": { "$ref": "#/components/schemas/Approval" },
          "provenance": { "$ref": "#/components/schemas/Provenance" },
          "signature": { "type": "object", "additionalProperties": true },
          "watermark": { "type": "string" }
        },
        "additionalProperties": false
      },
      "LibraryFile": {
        "type": "object",
        "description": "A file a bot sent (`send_file`) or the person attached.",
        "properties": {
          "name": { "type": "string" },
          "path": { "type": "string" },
          "size": { "type": "integer" },
          "mime": { "type": "string" }
        },
        "additionalProperties": true
      },
      "ArtifactItem": {
        "type": "object",
        "required": ["kind", "at", "artifact"],
        "properties": {
          "kind": { "type": "string", "enum": ["artifact"] },
          "at": { "type": "integer" },
          "artifact": { "$ref": "#/components/schemas/Artifact" }
        },
        "additionalProperties": false
      },
      "FileItem": {
        "type": "object",
        "required": ["kind", "at", "entryId", "file"],
        "properties": {
          "kind": { "type": "string", "enum": ["file", "attachment"] },
          "at": { "type": "integer" },
          "entryId": { "type": "string" },
          "file": { "$ref": "#/components/schemas/LibraryFile" }
        },
        "additionalProperties": false
      },
      "LibraryResponse": {
        "type": "object",
        "required": ["items"],
        "properties": {
          "items": {
            "type": "array",
            "description": "Newest first. A group lists its members' artifacts published into it.",
            "items": {
              "oneOf": [
                { "$ref": "#/components/schemas/ArtifactItem" },
                { "$ref": "#/components/schemas/FileItem" }
              ]
            }
          }
        },
        "additionalProperties": false
      },
      "ReadArtifactRequest": {
        "type": "object",
        "required": ["botId", "artifactId", "offset"],
        "properties": {
          "botId": { "type": "string" },
          "artifactId": { "type": "string" },
          "offset": { "type": "integer", "minimum": 0, "description": "Where the chunk starts." }
        },
        "additionalProperties": false
      },
      "ReadArtifactResponse": {
        "type": "object",
        "required": ["data", "size", "artifact"],
        "properties": {
          "data": { "type": "string", "contentEncoding": "base64", "description": "One chunk of the current HTML." },
          "size": { "type": "integer", "description": "The whole artifact's size, so a caller can page." },
          "artifact": { "$ref": "#/components/schemas/Artifact" }
        },
        "additionalProperties": false
      },
      "ArtifactRequest": {
        "type": "object",
        "required": ["botId", "artifactId"],
        "properties": {
          "botId": { "type": "string" },
          "artifactId": { "type": "string" }
        },
        "additionalProperties": false
      },
      "ExportArtifactResponse": {
        "type": "object",
        "required": ["data", "size", "sha256", "artifact"],
        "properties": {
          "data": { "type": "string", "contentEncoding": "base64", "description": "The whole HTML." },
          "size": { "type": "integer" },
          "sha256": { "type": "string" },
          "artifact": { "$ref": "#/components/schemas/Artifact" }
        },
        "additionalProperties": false
      },
      "ExportArtifactFileRequest": {
        "type": "object",
        "required": ["botId", "artifactId", "format"],
        "properties": {
          "botId": { "type": "string" },
          "artifactId": { "type": "string" },
          "format": { "type": "string", "enum": ["pdf", "png"] }
        },
        "additionalProperties": false
      },
      "ExportArtifactFileResponse": {
        "type": "object",
        "required": ["data", "size", "sha256", "format", "artifact"],
        "properties": {
          "data": { "type": "string", "contentEncoding": "base64", "description": "The rendered PDF or PNG." },
          "size": { "type": "integer" },
          "sha256": { "type": "string" },
          "format": { "type": "string", "enum": ["pdf", "png"] },
          "artifact": { "$ref": "#/components/schemas/Artifact" }
        },
        "additionalProperties": false
      },
      "ArtifactVersion": {
        "type": "object",
        "properties": {
          "at": { "type": "integer" },
          "size": { "type": "integer" },
          "sha256": { "type": "string" },
          "title": { "type": "string" },
          "turn": { "type": "integer", "description": "The bot turn that published this version; absent from an older host." }
        },
        "additionalProperties": true
      },
      "ArtifactVersionsResponse": {
        "type": "object",
        "required": ["versions"],
        "properties": {
          "versions": { "type": "array", "items": { "$ref": "#/components/schemas/ArtifactVersion" } }
        },
        "additionalProperties": false
      },
      "ReviewItemsRequest": {
        "type": "object",
        "properties": {
          "botId": { "type": "string" },
          "projectId": { "type": "string" },
          "approval": { "$ref": "#/components/schemas/Approval" }
        },
        "additionalProperties": false
      },
      "ReviewItem": {
        "type": "object",
        "required": ["botId", "artifactId", "title", "approval"],
        "properties": {
          "botId": { "type": "string" },
          "artifactId": { "type": "string" },
          "title": { "type": "string" },
          "approval": { "$ref": "#/components/schemas/Approval" },
          "author": { "type": "string" },
          "at": { "type": "integer", "description": "When it was last published (epoch ms)." },
          "age": { "type": "integer", "description": "Milliseconds since then." },
          "ageHours": { "type": "integer" },
          "overdue": { "type": "boolean" },
          "projectId": { "type": ["string", "null"] }
        },
        "additionalProperties": false
      },
      "ReviewItemsResponse": {
        "type": "object",
        "required": ["items", "slaHours"],
        "properties": {
          "items": { "type": "array", "items": { "$ref": "#/components/schemas/ReviewItem" } },
          "slaHours": { "type": "integer", "description": "The review deadline in hours; `0` turns it off." }
        },
        "additionalProperties": false
      },
      "PublishArtifactArguments": {
        "type": "object",
        "required": ["path"],
        "properties": {
          "path": { "type": "string", "description": "The HTML file, absolute or relative to the bot's workspace." },
          "title": { "type": "string", "maxLength": 200, "description": "Required for a new artifact." },
          "artifact": { "type": "string", "description": "The id of an artifact to replace." },
          "template": { "type": "string", "description": "The render template id the work started from." },
          "kind": { "$ref": "#/components/schemas/ArtifactKind" },
          "slides": {
            "type": "array",
            "maxItems": 200,
            "items": { "$ref": "#/components/schemas/Slide" }
          }
        },
        "additionalProperties": false
      },
      "ChatCallRequest": {
        "type": "object",
        "required": ["botId", "name", "arguments"],
        "properties": {
          "botId": { "type": "string" },
          "name": {
            "type": "string",
            "enum": ["publish_artifact", "list_artifacts"],
            "description": "The bot tool to run. `publish_artifact` posts a card in the chat and publishes to the Library; `list_artifacts` lists ids and paths."
          },
          "arguments": {
            "oneOf": [
              { "$ref": "#/components/schemas/PublishArtifactArguments" },
              { "$ref": "#/components/schemas/EmptyRequest" }
            ]
          }
        },
        "additionalProperties": false
      },
      "LintIssue": {
        "type": "object",
        "required": ["level", "rule", "message"],
        "properties": {
          "level": { "type": "string", "enum": ["error", "warning"] },
          "rule": { "type": "string" },
          "message": { "type": "string" }
        },
        "additionalProperties": false
      },
      "PublishArtifactResponse": {
        "type": "object",
        "required": ["published", "artifact", "lint"],
        "properties": {
          "published": { "type": "boolean" },
          "artifact": {
            "type": "object",
            "required": ["id", "title", "kind"],
            "properties": {
              "id": { "type": "string" },
              "title": { "type": "string" },
              "kind": { "$ref": "#/components/schemas/ArtifactKind" }
            },
            "additionalProperties": false
          },
          "lint": {
            "type": "object",
            "required": ["ok", "issues"],
            "properties": {
              "ok": { "type": "boolean" },
              "issues": { "type": "array", "items": { "$ref": "#/components/schemas/LintIssue" } }
            },
            "additionalProperties": false
          },
          "card": { "type": "string", "description": "Present when the card couldn't be posted." },
          "tokenNotice": { "type": "string" }
        },
        "additionalProperties": false
      },
      "ListArtifactsResponse": {
        "type": "object",
        "required": ["artifacts"],
        "properties": {
          "artifacts": {
            "type": "array",
            "items": {
              "type": "object",
              "required": ["id", "title", "updatedAt", "kind", "path"],
              "properties": {
                "id": { "type": "string" },
                "title": { "type": "string" },
                "updatedAt": { "type": "integer" },
                "kind": { "$ref": "#/components/schemas/ArtifactKind" },
                "path": { "type": "string" }
              },
              "additionalProperties": false
            }
          }
        },
        "additionalProperties": false
      },
      "PluginEntry": {
        "type": "object",
        "required": ["id", "version"],
        "properties": {
          "id": { "type": "string", "examples": ["od-logo"] },
          "version": { "type": "string", "examples": ["1.2.0"] },
          "title": { "type": "string" },
          "kind": { "type": "string", "enum": ["skill", "scenario", "atom", "bundle"] },
          "sha256": { "type": "string" },
          "signature": { "type": "string" },
          "signedBy": { "type": "string" },
          "ownerSignature": { "type": "string" },
          "ownerKeyId": { "type": "string", "description": "The public key that verifies `ownerSignature`." },
          "ownerSignedAt": { "type": "integer" },
          "installed": { "type": "boolean" },
          "approved": { "type": "boolean" },
          "revoked": { "type": "boolean" },
          "path": { "type": "string", "description": "Its quarantine folder." }
        },
        "additionalProperties": true
      },
      "PluginsResponse": {
        "type": "object",
        "required": ["items", "registry", "folder"],
        "properties": {
          "items": { "type": "array", "items": { "$ref": "#/components/schemas/PluginEntry" } },
          "registry": { "type": "string", "description": "The index file." },
          "folder": { "type": "string", "description": "Where quarantined plugins live." }
        },
        "additionalProperties": false
      },
      "InstallPluginRequest": {
        "type": "object",
        "required": ["source"],
        "properties": {
          "source": {
            "type": "string",
            "description": "A folder (`./my-plugin`, `~/plugins/my-plugin`), an https `.zip` or `.tar.gz`, or an id this computer's registry already has."
          }
        },
        "additionalProperties": false
      },
      "InstallPluginResponse": {
        "type": "object",
        "required": ["plugin", "requiresApproval"],
        "properties": {
          "plugin": { "$ref": "#/components/schemas/PluginEntry" },
          "requiresApproval": { "type": "boolean", "description": "Always `true`: staging installs nothing." }
        },
        "additionalProperties": false
      },
      "ApprovePluginRequest": {
        "type": "object",
        "required": ["id", "version"],
        "properties": {
          "id": { "type": "string" },
          "version": { "type": "string" },
          "backend": { "type": "string", "description": "A scenario or bundle's bots use this agent." },
          "model": { "type": "string" }
        },
        "additionalProperties": false
      },
      "ApprovePluginResponse": {
        "type": "object",
        "required": ["plugin"],
        "properties": {
          "plugin": { "$ref": "#/components/schemas/PluginEntry" },
          "skills": { "type": "array", "items": { "type": "string" } },
          "bot": { "type": "object", "additionalProperties": true },
          "bots": { "type": "array", "items": { "type": "object", "additionalProperties": true } },
          "group": { "type": "object", "additionalProperties": true },
          "installed": { "type": "boolean" },
          "note": { "type": "string" }
        },
        "additionalProperties": false
      },
      "RevokePluginRequest": {
        "type": "object",
        "required": ["id"],
        "properties": {
          "id": { "type": "string" },
          "version": { "type": "string", "description": "Its newest version when left out." }
        },
        "additionalProperties": false
      },
      "RevokePluginResponse": {
        "type": "object",
        "required": ["plugin"],
        "properties": { "plugin": { "$ref": "#/components/schemas/PluginEntry" } },
        "additionalProperties": false
      },
      "PluginScaffoldRequest": {
        "type": "object",
        "required": ["id"],
        "properties": {
          "id": { "type": "string", "description": "Lowercase letters, digits, `.` or `-`, like `od-logo`." },
          "title": { "type": "string" },
          "botId": { "type": "string", "description": "When given, the bot's workspace holds it instead of the plugins folder." }
        },
        "additionalProperties": false
      },
      "PluginValidateRequest": {
        "type": "object",
        "required": ["path"],
        "properties": {
          "path": { "type": "string", "description": "Relative to the bot's workspace (when `botId` is given) or the plugins folder." },
          "botId": { "type": "string" }
        },
        "additionalProperties": false
      },
      "PluginCheckResponse": {
        "type": "object",
        "required": ["path", "ok", "issues"],
        "properties": {
          "path": { "type": "string" },
          "ok": { "type": "boolean" },
          "issues": { "type": "array", "items": { "type": "object", "additionalProperties": true } },
          "manifest": { "type": "object", "additionalProperties": true },
          "files": { "type": "array", "items": { "type": "string" }, "description": "`pluginScaffold` only." }
        },
        "additionalProperties": false
      }
    }
  }
}"##;

#[cfg(test)]
mod tests {
    use super::OPENAPI;

    #[test]
    fn the_method_table_names_only_known_methods_and_schemas() {
        let document: serde_json::Value = serde_json::from_str(OPENAPI).expect("the OpenAPI document is valid JSON");
        assert_eq!(document["openapi"], "3.1.0");
        assert!(document["paths"]["/api/{method}"]["post"]["responses"]["200"].is_object());
        assert!(document["paths"]["/api/openapi.json"]["get"].is_object());
        let schemas = document["components"]["schemas"].as_object().expect("the schemas");
        let methods: Vec<&str> = schemas["Method"]["enum"]
            .as_array()
            .expect("a method enum")
            .iter()
            .map(|value| value.as_str().expect("a method name"))
            .collect();
        let mut seen = std::collections::BTreeSet::new();
        for method in &methods {
            assert!(!method.is_empty(), "every method has a name");
            assert!(seen.insert(*method), "{method} is listed once");
        }
        // The table documents a subset of the enum; every name it mentions is a method or a schema,
        // so a renamed or removed method cannot stay behind in the table. A backticked argument
        // shape (`{}` or `{id}`) is not a name and is skipped.
        let table = document["paths"]["/api/{method}"]["post"]["description"].as_str().expect("the method table");
        for name in table.split('`').skip(1).step_by(2) {
            let named = name.chars().all(|c| c.is_ascii_alphanumeric());
            if !named {
                continue;
            }
            assert!(
                methods.contains(&name) || schemas.contains_key(name),
                "the method table names `{name}`, which is neither a method nor a schema"
            );
        }
        for method in [
            "privacyDataMap",
            "exportAccount",
            "backupStatus",
            "runBackup",
            "revealBackupKey",
            "recoverBackupKey",
            "subscriptionStatus",
            "retrySubscriptionProvisioning",
            "prepareSubscriptionMigration",
            "securityCenter",
            "brandKits",
            "saveBrandKit",
            "designProjects",
            "library",
            "readArtifact",
            "installPlugin",
            "pluginValidate",
        ] {
            assert!(methods.contains(&method), "{method} is a documented method");
            assert!(table.contains(&format!("`{method}`")), "{method} is in the method table");
        }
        for schema in [
            "PrivacyDataMap",
            "AccountArchive",
            "AccountImportPreview",
            "AccountImportReport",
            "SubscriptionStatus",
            "BackupStatus",
            "SecurityCenter",
            "BrandKitsResponse",
            "BrandKitDetailResponse",
            "BrandKitBaseResponse",
            "BrandKitDocumentResponse",
            "SaveBrandKitRequest",
            "SaveBrandKitResponse",
            "ApplyBrandKitRequest",
            "ApplyBrandKitResponse",
            "DesignSystemsResponse",
            "DesignTemplatesResponse",
            "DesignPromptsResponse",
            "DesignProjectsResponse",
            "LibraryResponse",
            "ReadArtifactResponse",
            "ExportArtifactResponse",
            "ExportArtifactFileResponse",
            "PluginsResponse",
        ] {
            assert!(document["components"]["schemas"][schema].is_object(), "{schema} is defined");
        }
    }
}
