package com.codync.android.core

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.add
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.put

/** Behaviors brought from agentes.chat. The host owns them; this file only calls and decodes. */

@Serializable
data class PresenceStatus(val text: String, val until: Long? = null)

@Serializable
data class SetupStep(val id: String, val done: Boolean, val label: String)

@Serializable
data class SetupChecklist(val steps: List<SetupStep>, val done: Int, val total: Int, val complete: Boolean)

@Serializable
data class StretchCard(
    val type: String,
    val agent: String,
    val reason: String,
    val action: String,
    val bodyCode: String,
)

@Serializable
data class ApprovalOption(val id: String, val label: String, val kind: String)

@Serializable
data class ApprovalRequest(
    val type: String,
    val requestId: String,
    val agent: String,
    val reason: String,
    val options: List<ApprovalOption>,
    val status: String,
    val selected: String? = null,
)

@Serializable
data class VaultEntry(val name: String, val source: String, val masked: String)

@Serializable
data class QualityFlag(val measure: String, val now: Double, val usual: Double, val fix: String)

@Serializable
data class QualityAnswer(val flag: QualityFlag? = null, val week: Long? = null)

@Serializable
data class AgentProxyDecision(val useProxy: Boolean, val sealed: String? = null, val text: String)

@Serializable
data class McpToolDecision(val allowed: Boolean, val reason: String, val vaultKey: String? = null)

@Serializable
data class ToolList(val tools: List<String>)

@Serializable
data class AllowDecision(val allowed: Boolean)

@Serializable
data class TurnThread(val placement: String, val closed: Boolean)

@Serializable
data class RoutineReport(
    val appendTo: String? = null,
    val post: String? = null,
    val unread: Boolean,
    val day: Long,
)

@Serializable
data class AttachmentTiles(val shown: Int, val extra: Int)

@Serializable
data class BootRead(val read: String, val liveOnlyNew: Boolean)

@Serializable
data class FrameTick(val work: Boolean, val idle: Boolean)

@Serializable
data class FrameState(val running: Boolean, val still: Boolean, val tick: FrameTick)

@Serializable
data class ChatScrollDecision(val changed: Boolean, val readFrom: String? = null)

@Serializable
data class SavepointEventAnswer(
    val committed: Boolean? = null,
    val dropped: Boolean? = null,
    val skipped: Boolean? = null,
    val jobs: JsonElement? = null,
)

@Serializable
data class MessageSplit(val parts: List<String>)

@Serializable
data class PartPosting(val notify: Boolean, val route: Boolean, val meta: Boolean)

@Serializable
data class FactLead(val lead: String? = null)

@Serializable
data class TalkWork(val state: List<String>? = null)

@Serializable
data class HiddenRows(val hidden: List<String>)

@Serializable
data class ClaimSide(val line: String, val agents: List<Int>)

@Serializable
data class AcceptedSides(val sides: List<ClaimSide>)

@Serializable
data class ClaimAnswer(val accepted: AcceptedSides? = null)

@Serializable
data class WithheldServer(val name: String, val reason: String, val keys: List<String>? = null)

@Serializable
data class MissingMcp(val ownMcpMissing: List<WithheldServer>)

@Serializable
data class WithheldStep(val step: MissingMcp? = null)

private val chatJson = Json { ignoreUnknownKeys = true }

private fun strings(values: List<String>) = buildJsonArray { values.forEach { add(it) } }

private suspend fun EncryptedChannel.presenceStatus(botId: String, status: String? = null, until: Long? = null): PresenceStatus? {
    val body = buildJsonObject {
        put("botId", botId)
        status?.let { put("status", it) }
        until?.let { put("until", it) }
    }
    val value = call("botPresence", body).jsonObject["status"] ?: return null
    if (value is JsonNull) return null
    return chatJson.decodeFromJsonElement(value)
}

suspend fun EncryptedChannel.presence(botId: String): PresenceStatus? = presenceStatus(botId)

suspend fun EncryptedChannel.setPresence(botId: String, status: String, until: Long? = null): PresenceStatus? =
    presenceStatus(botId, status, until)

suspend fun EncryptedChannel.setup(botId: String): SetupChecklist =
    chatJson.decodeFromJsonElement(call("botSetup", buildJsonObject { put("botId", botId) }))

suspend fun EncryptedChannel.stretchCard(agent: String, reason: String): StretchCard =
    chatJson.decodeFromJsonElement(call("stretchCard", buildJsonObject {
        put("agent", agent); put("reason", reason)
    }))

suspend fun EncryptedChannel.approvalCard(agent: String, reason: String, requestId: String): ApprovalRequest =
    chatJson.decodeFromJsonElement(call("agentApproval", buildJsonObject {
        put("agent", agent); put("reason", reason); put("requestId", requestId)
    }))

suspend fun EncryptedChannel.vaultMask(name: String, secret: String, source: String = "keychain"): VaultEntry =
    chatJson.decodeFromJsonElement(call("vaultMask", buildJsonObject {
        put("name", name); put("secret", secret); put("source", source)
    }))

suspend fun EncryptedChannel.agentQuality(weeks: List<JsonElement>): QualityAnswer =
    chatJson.decodeFromJsonElement(call("agentQuality", buildJsonObject {
        put("weeks", chatJson.encodeToJsonElement(weeks))
    }))

suspend fun EncryptedChannel.agentProxy(address: String?, tested: Boolean, text: String): AgentProxyDecision =
    chatJson.decodeFromJsonElement(call("agentProxy", buildJsonObject {
        address?.let { put("address", it) }; put("tested", tested); put("text", text)
    }))

suspend fun EncryptedChannel.mcpTool(
    enabled: Boolean,
    hidden: Boolean,
    approved: Boolean,
    vaultKey: String? = null,
): McpToolDecision = chatJson.decodeFromJsonElement(call("mcpTool", buildJsonObject {
    put("enabled", enabled); put("hidden", hidden); put("approved", approved)
    vaultKey?.let { put("vaultKey", it) }
}))

suspend fun EncryptedChannel.mcpTools(tools: List<JsonElement>, hidden: List<String>): ToolList =
    chatJson.decodeFromJsonElement(call("mcpTools", buildJsonObject {
        put("tools", chatJson.encodeToJsonElement(tools)); put("hidden", strings(hidden))
    }))

suspend fun EncryptedChannel.egressAllowed(address: String, listed: List<String>): AllowDecision =
    chatJson.decodeFromJsonElement(call("egressAllowed", buildJsonObject {
        put("address", address); put("listed", strings(listed))
    }))

suspend fun EncryptedChannel.turnThread(parts: Int, threadsOn: Boolean, finished: Boolean): TurnThread =
    chatJson.decodeFromJsonElement(call("turnThread", buildJsonObject {
        put("parts", parts); put("threadsOn", threadsOn); put("finished", finished)
    }))

suspend fun EncryptedChannel.routineReport(todayPost: String?, text: String, day: Long): RoutineReport =
    chatJson.decodeFromJsonElement(call("routineReport", buildJsonObject {
        todayPost?.let { put("todayPost", it) }; put("text", text); put("day", day)
    }))

suspend fun EncryptedChannel.attachmentTiles(count: Int): AttachmentTiles =
    chatJson.decodeFromJsonElement(call("attachmentTiles", buildJsonObject { put("count", count) }))

suspend fun EncryptedChannel.bootRead(returning: Boolean, live: Boolean): BootRead =
    chatJson.decodeFromJsonElement(call("bootRead", buildJsonObject {
        put("returning", returning); put("live", live)
    }))

suspend fun EncryptedChannel.frameClock(
    paused: Boolean,
    holds: Int,
    idleHolds: Int,
    workListeners: Int,
    idleListeners: Int,
): FrameState = chatJson.decodeFromJsonElement(call("frameClock", buildJsonObject {
    put("paused", paused); put("holds", holds); put("idleHolds", idleHolds)
    put("workListeners", workListeners); put("idleListeners", idleListeners)
}))

suspend fun EncryptedChannel.chatScroll(
    appended: List<JsonElement>,
    landed: List<String>,
    openedAt: Long,
): ChatScrollDecision = chatJson.decodeFromJsonElement(call("chatScroll", buildJsonObject {
    put("appended", chatJson.encodeToJsonElement(appended)); put("landed", strings(landed)); put("openedAt", openedAt)
}))

suspend fun EncryptedChannel.savepointEvent(body: JsonElement): SavepointEventAnswer =
    chatJson.decodeFromJsonElement(call("savepointEvent", body))

suspend fun EncryptedChannel.messageSplit(text: String, max: Int? = null): MessageSplit =
    chatJson.decodeFromJsonElement(call("messageSplit", buildJsonObject {
        put("text", text); max?.let { put("max", it) }
    }))

suspend fun EncryptedChannel.messagePartPosting(parts: Int, index: Int): PartPosting =
    chatJson.decodeFromJsonElement(call("messagePartPosting", buildJsonObject {
        put("parts", parts); put("index", index)
    }))

suspend fun EncryptedChannel.factLead(text: String, facts: String): FactLead =
    chatJson.decodeFromJsonElement(call("factLead", buildJsonObject {
        put("text", text); put("facts", facts)
    }))

suspend fun EncryptedChannel.talkWork(state: String, mine: Boolean, forMe: Boolean): TalkWork =
    chatJson.decodeFromJsonElement(call("talkWork", buildJsonObject {
        put("state", state); put("mine", mine); put("forMe", forMe)
    }))

suspend fun EncryptedChannel.talkFolds(rows: List<JsonElement>): HiddenRows =
    chatJson.decodeFromJsonElement(call("talkFolds", buildJsonObject {
        put("rows", chatJson.encodeToJsonElement(rows))
    }))

suspend fun EncryptedChannel.claimQuotes(sides: List<JsonElement>, agents: List<JsonElement>): ClaimAnswer =
    chatJson.decodeFromJsonElement(call("claimQuotes", buildJsonObject {
        put("sides", chatJson.encodeToJsonElement(sides)); put("agents", chatJson.encodeToJsonElement(agents))
    }))

suspend fun EncryptedChannel.withheldMcp(withheld: List<JsonElement>, noted: List<String>): WithheldStep =
    chatJson.decodeFromJsonElement(call("withheldMcp", buildJsonObject {
        put("withheld", chatJson.encodeToJsonElement(withheld)); put("noted", strings(noted))
    }))
