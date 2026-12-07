package com.codync.android

import com.codync.android.core.Branch
import com.codync.android.core.BranchAnswer
import com.codync.android.core.HostSlashCommand
import com.codync.android.core.MessageDiffAnswer
import com.codync.android.core.MessageEditsAnswer
import com.codync.android.core.PromptPreview
import com.codync.android.core.PromptTemplate
import com.codync.android.core.PromptTemplateAnswer
import com.codync.android.core.PromptTemplatesAnswer
import com.codync.android.core.ResolvedSlashCommand
import com.codync.android.core.SlashCommandsAnswer
import com.codync.android.core.WireJson
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

// The host's `/` command catalog and its check before a send, a project's prompt templates, a message's edit history
// and a reply in its own thread (iOS `HostClient+ChatProductivity`). The host owns the checks; these calls only carry
// what it answers, so the phone refuses the same input as the desktop and the terminal.

/** Every `/` command of this chat with its arguments (empty from a host older than 2.59.0). */
internal suspend fun AppStore.slashCatalog(botId: String): List<HostSlashCommand> = try {
    WireJson.decodeFromJsonElement(SlashCommandsAnswer.serializer(), hostCall("slashCommands", body("botId" to botId))).commands
} catch (cancelled: CancellationException) {
    throw cancelled
} catch (_: Exception) {
    emptyList()
}

/** Checks a draft that starts with `/` before it is sent: the command, its argument, and what the agent reads for a skill. */
internal suspend fun AppStore.resolveSlash(botId: String, text: String): ResolvedSlashCommand =
    WireJson.decodeFromJsonElement(ResolvedSlashCommand.serializer(), hostCall("resolveSlashCommand", body("botId" to botId, "text" to text)))

/** The prompt templates of this bot's project. */
internal suspend fun AppStore.promptTemplates(botId: String): List<PromptTemplate> =
    WireJson.decodeFromJsonElement(PromptTemplatesAnswer.serializer(), hostCall("promptTemplates", body("botId" to botId))).templates

internal suspend fun AppStore.savePromptTemplate(botId: String, id: String?, name: String, text: String): PromptTemplate =
    WireJson.decodeFromJsonElement(PromptTemplateAnswer.serializer(), hostCall("savePromptTemplate", buildJsonObject {
        put("botId", botId); id?.let { put("id", it) }; put("name", name); put("text", text)
    })).template

internal suspend fun AppStore.deletePromptTemplate(botId: String, id: String) {
    hostCall("deletePromptTemplate", body("botId" to botId, "id" to id))
}

/** A template's text with what it has filled, and the required variables still empty. */
internal suspend fun AppStore.previewPromptTemplate(botId: String, id: String, values: Map<String, String>): PromptPreview =
    WireJson.decodeFromJsonElement(PromptPreview.serializer(), hostCall("previewPromptTemplate", buildJsonObject {
        put("botId", botId); put("id", id)
        putJsonObject("values") { for ((name, value) in values) put(name, value) }
    }))

/** Edits one of the user's own messages; the computer keeps the version it had, and answers with the saved entry. */
internal suspend fun AppStore.editMessage(botId: String, entryId: String, text: String) {
    hostCall("editMessage", buildJsonObject { put("botId", botId); put("entryId", entryId); put("text", text) })
}

internal suspend fun AppStore.messageEdits(botId: String, entryId: String): MessageEditsAnswer =
    WireJson.decodeFromJsonElement(MessageEditsAnswer.serializer(), hostCall("messageEdits", buildJsonObject { put("botId", botId); put("entryId", entryId) }))

internal suspend fun AppStore.messageEditDiff(botId: String, entryId: String, from: Int, to: Int): String =
    WireJson.decodeFromJsonElement(MessageDiffAnswer.serializer(), hostCall("messageEditDiff", buildJsonObject {
        put("botId", botId); put("entryId", entryId); put("from", from); put("to", to)
    })).diff

internal suspend fun AppStore.restoreMessage(botId: String, entryId: String, version: Int) {
    hostCall("restoreMessage", buildJsonObject { put("botId", botId); put("entryId", entryId); put("version", version) })
}

/** Answers a message in a thread of its own (a branch); a follow-up reply joins the same open thread. */
internal suspend fun AppStore.replyInThread(botId: String, entryId: String, text: String, name: String? = null): Branch =
    WireJson.decodeFromJsonElement(BranchAnswer.serializer(), hostCall("replyInThread", buildJsonObject {
        put("botId", botId); put("entryId", entryId); put("text", text); name?.let { put("name", it) }; put("color", "")
    })).branch
