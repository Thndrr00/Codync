package com.codync.android

import com.codync.android.core.DesignProject
import com.codync.android.core.HostClient
import com.codync.android.core.SharedDesignProject
import kotlinx.coroutines.flow.update

// The OpenDesign projects a bot's visual work reads (`designProjects`), and the design projects shared with this
// computer's team (`designProjectsShared`).

/** The design source's projects; empty without a source, from an older host or when it can't be reached. */
private suspend fun AppStore.loadDesignProjects(): List<DesignProject> =
    runCatching { HostClient.designProjects(ready()) }.getOrDefault(emptyList())

/** The projects shared on this computer; empty from an older host or when it can't be reached. */
internal suspend fun AppStore.loadSharedDesignProjects(): List<SharedDesignProject> =
    runCatching { HostClient.designProjectsShared(ready()) }.getOrDefault(emptyList())

/** Loads the projects the bot editor picks from, like [refreshDesignSystems]. */
fun AppStore.refreshDesignProjects() = action("designProjects") {
    val projects = loadDesignProjects()
    val shared = loadSharedDesignProjects()
    mutableState.update { it.copy(designProjects = projects, sharedDesignProjects = shared) }
}
