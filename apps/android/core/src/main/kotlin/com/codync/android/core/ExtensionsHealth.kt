package com.codync.android.core

import kotlinx.serialization.Serializable

// The extension health center: connector health, credential references, the plugin review queue and
// the ACP adapters. No value ever appears in these answers.

@Serializable data class ConnectorHealthOverview(val items: List<ConnectorHealth> = emptyList())

@Serializable data class ConnectorHealth(
    val id: String,
    val name: String,
    val description: String = "",
    val kind: String = "",
    val auth: String = "none",
    val url: String? = null,
    val keys: List<String> = emptyList(),
    val enabled: Boolean = false,
    val bots: List<ConnectorUser> = emptyList(),
    val tools: List<ConnectorTool> = emptyList(),
    val toolCount: Int = 0,
    val lastFailure: ConnectorFailure? = null,
    val lastTest: ConnectorTest? = null,
) {
    val authLabel: String
        get() = when (auth) {
            "signedIn" -> "Signed in"
            "signedOut" -> "Needs sign-in"
            else -> "No sign-in"
        }

    val failureLine: String?
        get() = lastFailure?.let { "${it.kind}: ${it.message}" }
}

@Serializable data class ConnectorUser(val id: String, val name: String)
@Serializable data class ConnectorTool(val tool: String, val mode: String, val explicit: Boolean = false)
@Serializable data class ConnectorFailure(val kind: String, val message: String, val at: Long)
@Serializable data class ConnectorTest(val at: Long? = null, val ok: Boolean? = null, val status: String? = null,
    val toolCount: Int? = null, val message: String? = null)
@Serializable data class ConnectorTestAnswer(val status: String? = null, val toolCount: Int? = null,
    val test: ConnectorTest? = null)
@Serializable data class ReinstallAnswer(val reinstalled: Boolean = false, val test: ConnectorTestAnswer = ConnectorTestAnswer())

@Serializable data class CredentialVault(val items: List<CredentialReference> = emptyList(), val count: Int = 0)

@Serializable data class CredentialReference(
    val id: String,
    val label: String,
    val service: String,
    val serviceName: String,
    val kind: String = "secret",
    val slot: String = "",
    val connectorId: String? = null,
    val field: String? = null,
    val updatedAt: Long? = null,
    val fingerprint: String? = null,
    val rotatable: Boolean = false,
    val requiresValue: Boolean = false,
    val testable: Boolean = false,
)

@Serializable data class CredentialTestAnswer(val ok: Boolean = false, val message: String = "",
    val toolCount: Int? = null, val testedAt: Long? = null)
@Serializable data class CredentialAudit(val lines: List<CredentialAuditLine> = emptyList())
@Serializable data class CredentialAuditLine(val at: Long, val action: String, val detail: String = "")

@Serializable data class PluginReviewQueue(val items: List<PluginReviewSummary> = emptyList(), val count: Int = 0)

@Serializable data class PluginReviewSummary(
    val id: String,
    val version: String,
    val title: String = "",
    val description: String = "",
    val kind: String = "",
    val capabilities: List<String> = emptyList(),
    val fileCount: Int = 0,
    val permissions: PluginPermissions = PluginPermissions(),
    val approved: Boolean = false,
)

@Serializable data class PluginPermissions(val capabilities: List<String> = emptyList(),
    val actions: List<String> = emptyList(), val files: String = "")

@Serializable data class PluginReview(
    val id: String,
    val version: String,
    val title: String = "",
    val description: String = "",
    val kind: String = "",
    val capabilities: List<String> = emptyList(),
    val fileCount: Int = 0,
    val permissions: PluginPermissions = PluginPermissions(),
    val approved: Boolean = false,
    val files: List<PluginReviewFile> = emptyList(),
    val diff: PluginReviewDiff? = null,
    val diffFrom: String? = null,
    val sha256: String? = null,
    val signature: String? = null,
)

@Serializable data class PluginReviewFile(val path: String, val size: Long = 0, val sha256: String = "")

@Serializable data class PluginDiffAnswer(val id: String = "", val from: String = "", val to: String = "",
    val files: PluginFileDiff? = null, val manifest: PluginManifestDiff? = null)
@Serializable data class PluginReviewDiff(val files: PluginFileDiff? = null, val manifest: PluginManifestDiff? = null)
@Serializable data class PluginFileDiff(val added: List<String> = emptyList(), val removed: List<String> = emptyList(),
    val changed: List<String> = emptyList())
@Serializable data class PluginManifestDiff(val capabilitiesAdded: List<String> = emptyList(),
    val capabilitiesRemoved: List<String> = emptyList())

@Serializable data class AcpAdapterOverview(val adapters: List<AcpAdapter> = emptyList(), val checked: String = "",
    val workaroundsPath: String = "")

@Serializable data class AcpAdapter(
    val id: String,
    val name: String,
    val description: String = "",
    val version: String? = null,
    val installed: Boolean = false,
    val available: Boolean = false,
    val signedIn: Boolean = false,
    val health: AcpAdapterHealth = AcpAdapterHealth(),
    val workarounds: List<AcpWorkaround> = emptyList(),
    val upstreamIssues: List<AcpIssue> = emptyList(),
    val failures: List<AcpFailure> = emptyList(),
) {
    val versionLine: String get() = version ?: "Version unknown"
}

@Serializable data class AcpAdapterHealth(val state: String = "missing", val message: String = "")
@Serializable data class AcpWorkaround(val defect: String, val patch: String, val upstream: String = "", val dropWhen: String = "")
@Serializable data class AcpIssue(val label: String, val url: String? = null)
@Serializable data class AcpFailure(val botId: String, val botName: String, val at: Long, val text: String)
