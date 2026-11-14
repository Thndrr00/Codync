package com.codync.android

import com.codync.android.core.DesignProject
import com.codync.android.core.HostClient
import kotlinx.coroutines.flow.update

// The OpenDesign projects a bot's visual work reads, from the computer (`designProjects`).

/** The design source's projects; empty without a source, from an older host or when it can't be reached. */
private suspend fun AppStore.loadDesignProjects(): List<DesignProject> =
    runCatching { HostClient.designProjects(ready()) }.getOrDefault(emptyList())

/** Loads the projects the bot editor picks from, like [refreshDesignSystems]. */
fun AppStore.refreshDesignProjects() = action("designProjects") {
    val projects = loadDesignProjects()
    mutableState.update { it.copy(designProjects = projects) }
}
