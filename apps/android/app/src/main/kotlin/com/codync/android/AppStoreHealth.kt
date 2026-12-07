package com.codync.android

import com.codync.android.core.AcpAdapterOverview
import com.codync.android.core.ConnectorHealthOverview
import com.codync.android.core.ConnectorTestAll
import com.codync.android.core.ConnectorTestAnswer
import com.codync.android.core.CredentialAudit
import com.codync.android.core.CredentialReminders
import com.codync.android.core.CredentialTestAnswer
import com.codync.android.core.CredentialVault
import com.codync.android.core.PluginDiffAnswer
import com.codync.android.core.PluginFilePair
import com.codync.android.core.PluginReview
import com.codync.android.core.PluginReviewQueue
import com.codync.android.core.ReinstallAnswer
import com.codync.android.core.WireJson
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

// The extension health center's host calls (iOS `BotStore+Health`). Each load returns null on an
// older host so the section simply stays out; an action throws the host's sentence.

internal suspend fun AppStore.loadConnectorHealth(): ConnectorHealthOverview? =
    runCatching { WireJson.decodeFromJsonElement<ConnectorHealthOverview>(hostQuery("connectorHealth", buildJsonObject {})) }.getOrNull()

internal suspend fun AppStore.testConnector(id: String): ConnectorTestAnswer =
    WireJson.decodeFromJsonElement(hostQuery("connectorTest", buildJsonObject { put("id", id) }))

internal suspend fun AppStore.testAllConnectors(): ConnectorTestAll =
    WireJson.decodeFromJsonElement(hostQuery("connectorTestAll", buildJsonObject {}, 600_000))

internal suspend fun AppStore.setConnectorEnabled(id: String, enabled: Boolean): ConnectorHealthOverview =
    WireJson.decodeFromJsonElement(hostQuery("setConnectorEnabled", buildJsonObject { put("id", id); put("enabled", enabled) }))

internal suspend fun AppStore.reinstallConnector(id: String): ConnectorTestAnswer =
    WireJson.decodeFromJsonElement<ReinstallAnswer>(hostQuery("reinstallConnector", buildJsonObject { put("id", id) })).test

internal suspend fun AppStore.loadCredentialVault(): CredentialVault? =
    runCatching { WireJson.decodeFromJsonElement<CredentialVault>(hostQuery("credentialVault", buildJsonObject {})) }.getOrNull()

internal suspend fun AppStore.rotateCredential(id: String, value: String? = null): CredentialVault =
    WireJson.decodeFromJsonElement(hostQuery("credentialRotate", buildJsonObject {
        put("id", id)
        if (!value.isNullOrEmpty()) put("value", value)
    }))

internal suspend fun AppStore.testCredential(id: String): CredentialTestAnswer =
    WireJson.decodeFromJsonElement(hostQuery("credentialTest", buildJsonObject { put("id", id) }, 120_000))

internal suspend fun AppStore.credentialAudit(): CredentialAudit =
    WireJson.decodeFromJsonElement(hostQuery("credentialAudit", buildJsonObject {}))

internal suspend fun AppStore.credentialReminders(): CredentialReminders? =
    runCatching { WireJson.decodeFromJsonElement<CredentialReminders>(hostQuery("credentialReminders", buildJsonObject {})) }.getOrNull()

internal suspend fun AppStore.setCredentialExpiry(id: String, expiresAt: Long?, note: String? = null): CredentialVault =
    WireJson.decodeFromJsonElement(hostQuery("credentialSetExpiry", buildJsonObject {
        put("id", id)
        if (expiresAt != null) put("expiresAt", expiresAt) else put("expiresAt", kotlinx.serialization.json.JsonNull)
        if (!note.isNullOrEmpty()) put("note", note)
    }))

internal suspend fun AppStore.loadPluginReviewQueue(): PluginReviewQueue? =
    runCatching { WireJson.decodeFromJsonElement<PluginReviewQueue>(hostQuery("pluginReviewQueue", buildJsonObject {})) }.getOrNull()

internal suspend fun AppStore.pluginReview(id: String, version: String): PluginReview =
    WireJson.decodeFromJsonElement(hostQuery("pluginReview", buildJsonObject { put("id", id); put("version", version) }))

internal suspend fun AppStore.pluginDiff(id: String, from: String, to: String): PluginDiffAnswer =
    WireJson.decodeFromJsonElement(hostQuery("pluginDiff", buildJsonObject { put("id", id); put("from", from); put("to", to) }))

internal suspend fun AppStore.pluginFilePair(id: String, path: String, from: String?, to: String): PluginFilePair =
    WireJson.decodeFromJsonElement(hostQuery("pluginFilePair", buildJsonObject {
        put("id", id)
        put("path", path)
        if (!from.isNullOrEmpty()) put("from", from)
        put("to", to)
    }))

internal suspend fun AppStore.loadAcpAdapters(): AcpAdapterOverview? =
    runCatching { WireJson.decodeFromJsonElement<AcpAdapterOverview>(hostQuery("acpAdapters", buildJsonObject {})) }.getOrNull()

/** Re-detects the CLIs and fetches the ACP registry, then reads the panel again. */
internal suspend fun AppStore.refreshAcpAdapters(): AcpAdapterOverview? =
    runCatching {
        WireJson.decodeFromJsonElement<AcpAdapterOverview>(hostQuery("acpAdapters", buildJsonObject { put("refresh", true) }))
    }.getOrNull()

internal suspend fun AppStore.approvePluginReview(item: com.codync.android.core.PluginReviewSummary) {
    hostQuery("approvePlugin", buildJsonObject { put("id", item.id); put("version", item.version) }, 120_000)
    refreshPlugins()
}

internal suspend fun AppStore.revokePluginReview(item: com.codync.android.core.PluginReviewSummary) {
    hostQuery("revokePlugin", buildJsonObject { put("id", item.id); put("version", item.version) }, 60_000)
    refreshPlugins()
}
