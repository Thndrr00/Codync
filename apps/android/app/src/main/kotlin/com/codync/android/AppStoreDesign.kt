package com.codync.android

import com.codync.android.core.DesignSystem
import com.codync.android.core.HostClient
import kotlinx.coroutines.flow.update

// The design systems a bot's visual work follows, from the computer (`designSystems`).

/** The host's catalog; empty from an older host or when it can't be reached. */
private suspend fun AppStore.loadDesignSystems(): List<DesignSystem> =
    runCatching { HostClient.designSystems(ready()) }.getOrDefault(emptyList())

/** Loads the catalog the bot editor picks from, like [refreshPlugins]. */
fun AppStore.refreshDesignSystems() = action("designSystems") {
    val catalog = loadDesignSystems()
    mutableState.update { it.copy(designSystems = catalog) }
}
