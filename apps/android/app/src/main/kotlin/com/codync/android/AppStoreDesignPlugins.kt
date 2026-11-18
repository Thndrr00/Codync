package com.codync.android

import com.codync.android.core.DesignPlugin
import com.codync.android.core.PluginScaffold
import com.codync.android.core.WireJson
import kotlinx.serialization.json.*

// Plugins (host/src/market/plugins): a package installed from a folder, an https archive or this computer's registry.
// Installing only stages it; approval installs what it carries.

/** This computer's plugin registry (`plugins`). */
internal suspend fun AppStore.designPlugins(): List<DesignPlugin> {
    val response = hostQuery("plugins", JsonObject(emptyMap()), 30_000)
    return WireJson.decodeFromJsonElement(response.jsonObject.getValue("items"))
}

/** Stages a folder, an https archive or an id the registry has; it always lands unapproved. */
internal suspend fun AppStore.installDesignPlugin(source: String): DesignPlugin {
    val response = hostQuery("installPlugin", body("source" to source), 120_000)
    return WireJson.decodeFromJsonElement(response.jsonObject.getValue("plugin"))
}

/** Approves the files that are there now; that is what installs the payload. */
internal suspend fun AppStore.approveDesignPlugin(plugin: DesignPlugin): DesignPlugin {
    val response = hostQuery("approvePlugin", body("id" to plugin.id, "version" to plugin.version), 120_000)
    return WireJson.decodeFromJsonElement(response.jsonObject.getValue("plugin"))
}

/** Takes approval back; what the approval already installed stays. */
internal suspend fun AppStore.revokeDesignPlugin(plugin: DesignPlugin): DesignPlugin {
    val response = hostQuery("revokePlugin", body("id" to plugin.id, "version" to plugin.version), 60_000)
    return WireJson.decodeFromJsonElement(response.jsonObject.getValue("plugin"))
}

/** Writes a minimal skill plugin under this computer's plugins folder. */
internal suspend fun AppStore.scaffoldDesignPlugin(id: String, title: String): PluginScaffold {
    val response = hostQuery("pluginScaffold", body("id" to id, "title" to title), 60_000)
    return WireJson.decodeFromJsonElement(response)
}
