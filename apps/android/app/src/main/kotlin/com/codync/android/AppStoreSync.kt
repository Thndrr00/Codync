package com.codync.android

import com.codync.android.core.*
import kotlinx.coroutines.*
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.*

// Cross-device state (drafts and reading positions), global search and notification rules.
// The computer owns all of it; this file only reads and writes through the same host methods
// the other clients use.

@Serializable data class ScrollAnchor(val seq: Long? = null, val ratio: Double? = null)

@Serializable data class SyncedChat(
    val botId: String,
    val draft: String = "",
    val draftRev: Long = 0,
    val draftAt: Long = 0,
    val draftDevice: String = "",
    val lastReadSeq: Long = 0,
    val scrollAnchor: ScrollAnchor? = null,
    val readAt: Long = 0,
)

@Serializable data class SyncedChatValue(val chat: SyncedChat, val latestSeq: Long = 0, val unread: Long = 0)
@Serializable data class SyncStateAnswer(val chats: List<SyncedChatValue> = emptyList(), val rev: Long = 0)
@Serializable data class DraftSaveAnswer(val saved: Boolean = false, val state: SyncedChatValue)

@Serializable data class NotificationRule(
    val id: String,
    val botId: String? = null,
    val event: String = "all",
    val channel: String = "push",
    val quietStart: Int? = null,
    val quietEnd: Int? = null,
    val enabled: Boolean = true,
)

@Serializable data class NotificationSettings(
    val timezone: String = "",
    val quietStart: Int? = null,
    val quietEnd: Int? = null,
    val digest: String = "off",
    val digestHour: Int = 9,
    val rules: List<NotificationRule> = emptyList(),
    /** A device's own channel, window and summary, which win over the shared ones for it only. */
    val deviceRules: List<DeviceNotificationRule> = emptyList(),
)

/** One device's adjustment of the shared rules, keyed by the key its push tickets bind to. */
@Serializable data class DeviceNotificationRule(
    val device: String,
    val name: String = "",
    /** `push`, `inApp`, `off`, or empty to keep the shared rules' channel. */
    val channel: String = "",
    val quietStart: Int? = null,
    val quietEnd: Int? = null,
    /** `off`, `daily`, or empty to keep the shared summary. */
    val digest: String = "",
)

/** A device an alert can reach, for the notification sheet's overrides. */
@Serializable data class NotificationDevice(val key: String, val name: String = "")

@Serializable data class DigestItem(
    val botId: String = "", val botName: String = "", val kind: String = "", val title: String = "",
    val body: String = "", val from: String? = null, val at: Long = 0,
)

@Serializable data class NotificationViewAnswer(
    val settings: NotificationSettings = NotificationSettings(),
    val pending: List<DigestItem> = emptyList(),
    val devices: List<NotificationDevice> = emptyList(),
)

/** Sends the held alerts now, instead of waiting for the summary's time. */
internal suspend fun AppStore.flushDigest(): Boolean =
    runCatching { ready().call("flushNotificationDigest", buildJsonObject {})["sent"]?.jsonPrimitive?.booleanOrNull == true }
        .getOrDefault(false)

@Serializable data class SearchAction(
    val kind: String,
    val botId: String? = null,
    val entryId: String? = null,
    val artifactId: String? = null,
    val routineId: String? = null,
    val settingsId: String? = null,
    val path: String? = null,
)

@Serializable data class SearchBotResult(val id: String, val kind: String = "agent", val name: String, val description: String = "",
    val avatarColor: String = "blue", val avatarShape: String = "blob", val action: SearchAction)

@Serializable data class SearchMessageResult(val id: String, val botId: String, val botName: String = "", val seq: Long = 0,
    val text: String = "", val createdAt: Long = 0, val action: SearchAction)

@Serializable data class SearchArtifactResult(val id: String, val botId: String, val botName: String = "", val title: String,
    val updatedAt: Long = 0, val approval: String = "approved", val action: SearchAction)

@Serializable data class SearchFileResult(val name: String, val path: String, val botId: String? = null, val action: SearchAction)

@Serializable data class SearchRoutineResult(val id: String, val botId: String, val botName: String = "", val name: String,
    val enabled: Boolean = true, val nextRuns: List<Long>? = null, val action: SearchAction)

@Serializable data class SearchSettingResult(val id: String, val label: String, val detail: String = "", val action: SearchAction)

@Serializable data class GlobalSearchAnswer(
    val query: String = "",
    val bots: List<SearchBotResult> = emptyList(),
    val messages: List<SearchMessageResult> = emptyList(),
    val artifacts: List<SearchArtifactResult> = emptyList(),
    val files: List<SearchFileResult> = emptyList(),
    val routines: List<SearchRoutineResult> = emptyList(),
    val settings: List<SearchSettingResult> = emptyList(),
)

@Serializable data class OfflineOperation(
    val id: String, val kind: String, val botId: String, val clientNonce: String? = null, val replyTo: String? = null,
    val entryId: String? = null, val optionId: String? = null, val routineId: String? = null, val routineName: String? = null,
    val baseRev: Long? = null, val draft: String? = null, val text: String? = null, val ratio: Double? = null,
    /** A routine creation's whole request, replayed as it was written. */
    val routine: JsonObject? = null,
)

@Serializable data class OfflineResult(val id: String, val kind: String = "", val botId: String = "", val status: String = "pending")
@Serializable data class OfflineAnswer(val results: List<OfflineResult> = emptyList())

/** Loads every device's draft and reading position; text typed here stays until the host answers. */
private fun AppStore.isOnline() = state.value.connection is LinkState.Ready

internal suspend fun AppStore.loadSyncedState() {
    if (!isOnline()) return
    val answer = runCatching { WireJson.decodeFromJsonElement<SyncStateAnswer>(
        ready().call("syncState", buildJsonObject {})) }.getOrNull() ?: return
    val chats = answer.chats.associate { it.chat.botId to it.chat }
    mutableState.update { current ->
        val drafts = current.drafts.toMutableMap()
        for ((botId, chat) in chats) {
            val lane = ComposerDraft.lane(botId, null)
            if (drafts[lane]?.text.isNullOrEmpty() && chat.draft.isNotEmpty()) {
                drafts[lane] = ComposerDraft(botId, text = chat.draft)
            }
        }
        current.copy(syncedChats = chats, drafts = drafts)
    }
    persistDrafts()
    // Text typed while the computer was away is newer than the copy that just arrived.
    for ((botId, chat) in chats) {
        val local = state.value.drafts[ComposerDraft.lane(botId, null)]?.text
        if (!local.isNullOrEmpty() && local != chat.draft) syncDraft(botId, local)
    }
}

/** Another device saved a draft or reading position: show it without waiting for a reconnect. */
internal fun AppStore.applySyncedEvent(event: JsonObject) {
    val chat = runCatching { WireJson.decodeFromJsonElement<SyncedChat>(event.getValue("chat")) }.getOrNull() ?: return
    mutableState.update { current ->
        val draft = current.drafts[ComposerDraft.lane(chat.botId, null)]
        val drafts = if (draft?.text.isNullOrEmpty() && chat.draft.isNotEmpty()) {
            current.drafts + (ComposerDraft.lane(chat.botId, null) to ComposerDraft(chat.botId, text = chat.draft))
        } else current.drafts
        val conflicts = if (draft?.text?.isNotEmpty() == true && draft.text != chat.draft) {
            current.draftConflicts + (chat.botId to chat)
        } else current.draftConflicts - chat.botId
        current.copy(syncedChats = current.syncedChats + (chat.botId to chat), drafts = drafts, draftConflicts = conflicts)
    }
    persistDrafts()
}

/** Saves this chat's draft after a pause in typing. */
internal fun AppStore.syncDraft(botId: String, text: String) {
    contextScope.launch {
        delay(700)
        if (state.value.drafts[ComposerDraft.lane(botId, null)]?.text != text) return@launch
        val base = state.value.syncedChats[botId]?.draftRev ?: 0
        if (!isOnline()) { queueOfflineDraft(botId, text, base); return@launch }
        val answer = runCatching { WireJson.decodeFromJsonElement<DraftSaveAnswer>(ready().call("saveSyncedDraft",
            buildJsonObject { put("botId", botId); put("draft", text); put("baseRev", base) })) }.getOrNull()
        if (answer == null) { queueOfflineDraft(botId, text, base); return@launch }
        if (answer.saved) {
            mutableState.update { it.copy(syncedChats = it.syncedChats + (botId to answer.state.chat),
                draftConflicts = it.draftConflicts - botId,
                offlineOperations = it.offlineOperations.filterNot { saved ->
                    saved.id == "draft:$botId" && saved.draft == text
                }) }
            persistOffline()
        } else if (text != answer.state.chat.draft) {
            mutableState.update { it.copy(draftConflicts = it.draftConflicts + (botId to answer.state.chat)) }
        }
    }
}

internal fun AppStore.resolveDraftConflict(botId: String, keepMine: Boolean) = action("draft-conflict:" + botId) {
    val conflict = state.value.draftConflicts[botId] ?: return@action
    if (!keepMine) {
        mutableState.update { current ->
            current.copy(drafts = current.drafts + (ComposerDraft.lane(botId, null) to ComposerDraft(botId, text = conflict.draft)))
        }
        persistDrafts()
    }
    ready().call("resolveOfflineConflict", buildJsonObject {
        put("id", "draft:" + botId); put("kind", "draft"); put("botId", botId)
        put("resolution", if (keepMine) "keepMine" else "keepTheirs")
        put("draft", state.value.drafts[ComposerDraft.lane(botId, null)]?.text.orEmpty())
    })
    mutableState.update { it.copy(draftConflicts = it.draftConflicts - botId) }
    loadSyncedState()
}

/** Saves where this phone is reading; the fraction survives different screen sizes. */
internal fun AppStore.saveReadingPosition(botId: String, seq: Long, ratio: Double) {
    contextScope.launch {
        if (!isOnline()) { queueOfflineReading(botId, seq, ratio); return@launch }
        runCatching {
            val answer = WireJson.decodeFromJsonElement<JsonObject>(ready().call("saveReadingPosition", buildJsonObject {
                put("botId", botId); put("seq", seq)
                put("anchor", buildJsonObject { put("seq", seq); put("ratio", ratio) })
            }))
            val chat = WireJson.decodeFromJsonElement<SyncedChatValue>(answer.getValue("state")).chat
            mutableState.update { it.copy(syncedChats = it.syncedChats + (botId to chat),
                offlineOperations = it.offlineOperations.filterNot { saved ->
                    saved.id == "reading:$botId" && saved.baseRev == seq
                }) }
            persistOffline()
        }.onFailure { queueOfflineReading(botId, seq, ratio) }
    }
}

internal fun AppStore.takeReadingAnchor(botId: String): ScrollAnchor? =
    state.value.syncedChats[botId]?.scrollAnchor

internal suspend fun AppStore.globalSearch(query: String): GlobalSearchAnswer? =
    if (!isOnline()) null
    else runCatching { WireJson.decodeFromJsonElement<GlobalSearchAnswer>(ready().call("globalSearch",
        buildJsonObject { put("query", query) })) }.getOrNull()

internal suspend fun AppStore.notificationRules(): NotificationViewAnswer? =
    runCatching { WireJson.decodeFromJsonElement<NotificationViewAnswer>(ready().call("notificationRules", buildJsonObject {})) }.getOrNull()

internal suspend fun AppStore.saveNotificationRules(settings: NotificationSettings): NotificationViewAnswer? =
    runCatching { WireJson.decodeFromJsonElement<NotificationViewAnswer>(ready().call("setNotificationRules", buildJsonObject {
        put("settings", WireJson.encodeToJsonElement(settings))
    })) }.getOrNull()

/** Saves one device's override; empty fields keep the shared rules' value. */
internal suspend fun AppStore.setDeviceNotificationRule(rule: DeviceNotificationRule): NotificationViewAnswer? =
    runCatching { WireJson.decodeFromJsonElement<NotificationViewAnswer>(ready().call("setDeviceNotificationRule",
        WireJson.encodeToJsonElement(rule))) }.getOrNull()

/** Forgets a device's override; it follows the shared rules again. */
internal suspend fun AppStore.clearDeviceNotificationRule(device: String): NotificationViewAnswer? =
    runCatching { WireJson.decodeFromJsonElement<NotificationViewAnswer>(ready().call("clearDeviceNotificationRule",
        buildJsonObject { put("device", device) })) }.getOrNull()

/** Messages that couldn't leave while the computer was away try again, with the same nonce. */
internal fun AppStore.resumePendingSends() {
    for (send in state.value.pending.filter { it.status == SendStatus.Failed }) {
        contextScope.launch { deliver(send.copy(status = SendStatus.Sending, error = null)) }
    }
}

// MARK: offline queue

private fun AppStore.persistOffline() {
    val book = offlineBook ?: return
    val operations = state.value.offlineOperations
    contextScope.launch { withContext(Dispatchers.IO) { runCatching { book.save(operations) } } }
}

/** Adds one operation, once per id. */
internal fun AppStore.queueOffline(operation: OfflineOperation) {
    if (state.value.offlineOperations.any { it.id == operation.id }) return
    mutableState.update { it.copy(offlineOperations = (it.offlineOperations + operation).takeLast(100)) }
    persistOffline()
}

/** The newest text for a chat replaces its earlier queued draft. */
internal fun AppStore.queueOfflineDraft(botId: String, text: String, baseRev: Long) {
    val operation = OfflineOperation("draft:$botId", "draft", botId, baseRev = baseRev, draft = text)
    mutableState.update {
        it.copy(offlineOperations = (it.offlineOperations.filterNot { saved -> saved.id == operation.id } + operation).takeLast(100))
    }
    persistOffline()
}

/** The newest place in a chat replaces its earlier queued position. */
internal fun AppStore.queueOfflineReading(botId: String, seq: Long, ratio: Double) {
    val operation = OfflineOperation("reading:$botId", "reading", botId, baseRev = seq, ratio = ratio)
    mutableState.update {
        it.copy(offlineOperations = (it.offlineOperations.filterNot { saved -> saved.id == operation.id } + operation).takeLast(100))
    }
    persistOffline()
}

internal fun AppStore.queueOfflineApproval(entry: Entry, option: String?) {
    queueOffline(OfflineOperation("approval:${entry.id}:${option.orEmpty()}", "approval", entry.botId,
        entryId = entry.id, optionId = option))
}

internal fun AppStore.discardOffline(id: String) {
    if (state.value.offlineOperations.none { it.id == id }) return
    mutableState.update { it.copy(offlineOperations = it.offlineOperations.filterNot { saved -> saved.id == id }) }
    persistOffline()
}

/** Reconciles every queued operation, then replays only what the computer hasn't seen. */
internal suspend fun AppStore.flushOffline() {
    val queued = state.value.offlineOperations
    if (queued.isEmpty() || !isOnline()) return
    val answer = runCatching { WireJson.decodeFromJsonElement<OfflineAnswer>(ready().call("offlineReconcile",
        buildJsonObject { put("operations", WireJson.encodeToJsonElement(queued)) })) }.getOrNull() ?: return
    var conflict: String? = null
    for (result in answer.results) {
        val operation = queued.firstOrNull { it.id == result.id } ?: continue
        when (result.status) {
            "applied" -> discardOffline(operation.id)
            "conflict" -> if (operation.kind == "draft" && refreshSyncedChat(operation.botId) != null) {
                discardOffline(operation.id)
            } else {
                conflict = "A queued ${operation.kind} changed on the computer. Open the chat to review it."
            }
            else -> if (replay(operation)) discardOffline(operation.id)
        }
    }
    if (conflict != null) mutableState.update { it.copy(error = conflict) }
}

/** Another device's current draft, kept as a conflict against the text typed here. */
private suspend fun AppStore.refreshSyncedChat(botId: String): SyncedChat? {
    val answer = runCatching { WireJson.decodeFromJsonElement<SyncStateAnswer>(ready().call("syncState",
        buildJsonObject { put("botId", botId) })) }.getOrNull() ?: return null
    val chat = answer.chats.firstOrNull()?.chat ?: return null
    mutableState.update { current ->
        val local = current.drafts[ComposerDraft.lane(botId, null)]?.text.orEmpty()
        current.copy(syncedChats = current.syncedChats + (botId to chat),
            draftConflicts = if (local.isNotEmpty() && local != chat.draft) current.draftConflicts + (botId to chat)
            else current.draftConflicts - botId)
    }
    return chat
}

private suspend fun AppStore.replay(operation: OfflineOperation): Boolean = runCatching {
    when (operation.kind) {
        "approval" -> ready().call("respondPermission", body("entryId" to operation.entryId, "optionId" to operation.optionId))
        "routine" -> {
            val request = operation.routine ?: return@runCatching
            ready().call("saveRoutine", request)
            receiveRoutines(operation.botId)
        }
        "draft" -> {
            val answer = WireJson.decodeFromJsonElement<DraftSaveAnswer>(ready().call("saveSyncedDraft", buildJsonObject {
                put("botId", operation.botId); put("draft", operation.draft.orEmpty()); put("baseRev", operation.baseRev ?: 0)
            }))
            check(answer.saved) { "Another device edited this draft." }
        }
        "reading" -> ready().call("saveReadingPosition", buildJsonObject {
            put("botId", operation.botId); put("seq", operation.baseRev ?: 0)
            put("anchor", buildJsonObject { put("seq", operation.baseRev ?: 0); put("ratio", operation.ratio ?: 0.0) })
        })
        else -> return@runCatching
    }
}.isSuccess
