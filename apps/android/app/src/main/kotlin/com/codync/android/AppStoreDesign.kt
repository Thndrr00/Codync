package com.codync.android

import com.codync.android.core.DesignSystem
import com.codync.android.core.Entry
import com.codync.android.core.HostClient
import com.codync.android.core.QuestionsAnswer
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

/** The files the user marked as this bot's design reference; empty from an older host. */
internal suspend fun AppStore.designReferences(botId: String): Set<String> {
    designReferenceCache[botId]?.let { return it }
    val refs = runCatching { HostClient.designReferences(ready(), botId).map { it.id }.toSet() }.getOrDefault(emptySet())
    designReferenceCache[botId] = refs
    return refs
}

/** Marks an attachment as a design reference, or takes it back; null when the computer refused. */
internal suspend fun AppStore.setDesignReference(botId: String, uploadId: String, on: Boolean): Set<String>? {
    val refs = runCatching { HostClient.markDesignReference(ready(), botId, uploadId, on).map { it.id }.toSet() }.getOrNull()
    if (refs != null) designReferenceCache[botId] = refs
    return refs
}

/// The reference ids last read per bot, so every attachment list in a chat doesn't ask again.
private val designReferenceCache = mutableMapOf<String, Set<String>>()

/** Answers a questions card; the error to show, or null when the computer took it. */
internal suspend fun AppStore.answerQuestions(entry: Entry, answers: List<QuestionsAnswer>): String? =
    runCatching { HostClient.answerQuestions(ready(), entry.botId, entry.id, answers) }
        .exceptionOrNull()?.let { it.message ?: "Couldn't send the answers." }
