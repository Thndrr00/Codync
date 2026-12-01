package com.codync.android.core

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.addJsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray

@Serializable
data class Bot(
    val id: String,
    val name: String = "",
    val kind: String = "agent",
    val members: List<String> = emptyList(),
    val description: String = "",
    val avatarColor: String = "blue",
    val avatarShape: String = "blob",
    val avatarLook: String? = null,
    /** A small square photo as a data URL, instead of the generated face. */
    val avatarPhoto: String? = null,
    val actionRules: Map<String, String> = emptyMap(),
    val proactive: ProactiveSettings? = null,
    val command: String? = null,
    val cwd: String = "",
    val managedWorkspace: Boolean = false,
    val permission: String = "ask",
    val mode: String? = null,
    val customIcon: CustomIcon? = null,
    val model: String? = null,
    /** The model's own settings (effort, fast…): agent option id → value. */
    val modelOptions: Map<String, String> = emptyMap(),
    /** The agent's Fast mode: faster replies for more usage. */
    val fastMode: Boolean = false,
    /** `unknown` (no session yet), `offered`, `unsupported` or `refused` (`fastModeIssue` says why). */
    val fastModeSupport: String = "unknown",
    val fastModeIssue: String? = null,
    val notify: Boolean? = null,
    val connectors: List<String> = emptyList(),
    val skills: List<String> = emptyList(),
    val computer: Boolean = false,
    /** The bot can create bots (which can too) and change its own setup and the bots it created (the built-in `manage` tools); null from an older host. */
    val manageTeam: Boolean? = null,
    /** A command run in the workspace after each turn: the turn counts as done only if it passes; null when none. */
    val verifyCommand: String? = null,
    /** The model routine runs and check-ins use instead of [model]; null when none. */
    val backgroundModel: String? = null,
    /** The design system its visual work follows (`designSystems`); null when none. */
    val designSystem: String? = null,
    /** The local OpenDesign project its visual work reads (`designProject`); null when none. */
    val designProject: String? = null,
    /** This bot's own image endpoint and model; null uses the computer's provider (its key is always the computer's). */
    val imageProvider: BotImageProvider? = null,
    /** This bot's own audio endpoint, model and voice; null uses the computer's. */
    val audioProvider: BotAudioProvider? = null,
    /** A named protected-browser profile: its sign-ins persist. */
    val browserProfile: String? = null,
    /** A hex tint behind this bot's chat. */
    val chatColor: String? = null,
    /** Saver: at 80 percent of the daily token budget, new sessions start on [backgroundModel] until tomorrow; null from an older host. */
    val saver: Boolean? = null,
    /** The user's rules for the agent's permission requests, first match first. */
    val approvalRules: List<ApprovalRule> = emptyList(),
    /** Whether the quick rules ([actionRules]) are enforced; null from an older host. */
    val actionRulesOn: Boolean? = null,
    /** The security profile it follows, until its rules are changed away from it; null when none (or an older host). */
    val securityProfile: String? = null,
    /** The bot's character, written by the user. */
    val personality: Personality = Personality(),
    /** The user's other computers list this bot and may message it; null from an older host. */
    val offeredToNetwork: Boolean? = null,
    /** The user's cloud assistant lists this bot and may message it; null from an older host. */
    val reachableByAssistants: Boolean? = null,
    /** The bot that created this one; null when the user did. */
    val createdBy: String? = null,
    val computerPermissions: ComputerPermissions = ComputerPermissions(),
    val autoName: Boolean = false,
    val createdAt: Long = 0,
    val startedAt: Long? = null,
    val workingChat: String? = null,
    /** The side conversation the running turn belongs to (`branch:…`, `doc:…`); null in the main chat. */
    val workingThread: String? = null,
    val lastMessage: String? = null,
    val lastAt: Long = 0,
    val status: String = "idle",
    val activity: String = "",
    val backend: String = "",
    val pinned: Boolean = false,
    /** The computer's lead bot, which the host makes: first in the roster, never deleted, hidden or pinned. */
    val lead: Boolean = false,
    /** Where the user dragged it in the roster, synced by the host to every device. */
    val position: Int = 0,
    val hidden: Boolean = false,
    val unread: Int = 0,
    val rev: Long = 0,
    val deleted: Boolean = false,
    /** Uses the memory all the user's bots share ("About you"). Null from an older host. */
    val sharedMemory: Boolean? = null,
    /** Keeps the harness's own memory (Claude Code's…) on beside Codync's. Null where it has no switch. */
    val harnessMemory: Boolean? = null,
    /** Moves whenever memory changes, so an open memory screen fetches it again. */
    val memoryRev: Long? = null,
    /** Host-owned isolated agent sign-in; independent of the app's cloud account. */
    val account: String? = null,
    val isChief: Boolean = false,
    val chiefBotId: String? = null,
    /** Agents that carry on, in order, when its own can't answer (out of usage, rate limited, signed out…); null from an older host. */
    val fallbacks: List<Fallback>? = null,
    /** The bot may set its own fallbacks, for example when the user asks it to; null from an older host. */
    val selfFallbacks: Boolean? = null,
    /** The fallback it runs on right now; null on its own agent. */
    val agentStep: AgentStep? = null,
    /** Agents of its chain resting now. */
    val resting: List<Resting> = emptyList(),
) {
    /** Its band in the roster: the lead, then pinned bots, then the rest. Reordering stays inside a band. */
    val band: Int get() = when { lead -> 0; pinned -> 1; else -> 2 }

    /** [agent]'s rest, unless it's over. */
    fun restOf(agent: String, now: Long = System.currentTimeMillis()): Resting? = resting.firstOrNull { it.agent == agent && it.until > now }

    /** An agent bot unless its agent said it has no Fast mode, or one that has it on (so it can be turned off). */
    val fastModeShown: Boolean get() = kind != "group" && (fastMode || fastModeSupport != "unsupported")

    /** Why Fast mode isn't in effect, when the agent turned it off itself. */
    val fastModeRefusal: String? get() = if (fastMode && fastModeSupport == "refused")
        "The agent turned it off: ${fastModeIssue ?: "not available"}. Switch it off and on to try again." else null

    /** A group's bots, in member order, from [bots]. */
    fun memberBots(bots: List<Bot>): List<Bot> = members.mapNotNull { id -> bots.firstOrNull { it.id == id } }

    /** Working right now in this chat (its own, or a group it's in). */
    fun isWorking(chat: String): Boolean = status in listOf("working", "needsInput") && (workingChat ?: id) == chat
    fun isWorking(chat: String, thread: String?): Boolean =
        isWorking(chat) && workingThread == thread
}

object HostClient {
    private val json = Json { ignoreUnknownKeys = true }

    suspend fun hello(channel: EncryptedChannel, computer: Computer): Computer {
        val response = channel.call("hello")
        val hello = response.jsonObject
        require(hello.text("computerId") == computer.id && hello.text("signKey") == computer.signKey) {
            "This computer's identity changed. Pair it again."
        }
        val updated = computer.copy(
            name = hello.text("name")?.takeIf(String::isNotBlank) ?: computer.name,
            boxKey = hello.text("boxKey") ?: computer.boxKey,
            urls = hello["urls"]?.jsonArray?.map { it.jsonPrimitive.content }?.filter(::isDirectUrl) ?: computer.urls,
            cloud = hello.text("cloud"),
        )
        updated.validate()
        return updated
    }

    suspend fun bots(channel: EncryptedChannel): List<Bot> {
        // The host exposes its roster through revision-ordered events, like iOS.
        // This finite read never advances the caller's durable mirror cursor.
        return deadline(20_000, "The computer didn't send its bots in time.") { botSnapshot(channel.events(0)) }
    }

    /** The design systems this host offers; the same catalog every client renders. */
    suspend fun designSystems(channel: EncryptedChannel): List<DesignSystem> =
        json.decodeFromJsonElement(channel.call("designSystems").jsonObject.getValue("systems"))

    /** The render templates this host lists (`designTemplates`), for Extensions > Templates. */
    suspend fun designTemplates(channel: EncryptedChannel): List<DesignTemplate> =
        json.decodeFromJsonElement(channel.call("designTemplates").jsonObject.getValue("templates"))

    /** The image prompt catalog and the categories a client groups it by (`designPrompts`). */
    suspend fun designPrompts(channel: EncryptedChannel): DesignPromptCatalog =
        json.decodeFromJsonElement(channel.call("designPrompts"))

    /** The projects the computer's OpenDesign design source lists; no source, or an answer this app doesn't know, yields none. */
    suspend fun designProjects(channel: EncryptedChannel): List<DesignProject> =
        DesignProject.list(channel.call("designProjects"))

    /** The design projects shared with this computer's team; an older host has none, so the read-only list stays out. */
    suspend fun designProjectsShared(channel: EncryptedChannel): List<SharedDesignProject> =
        SharedDesignProject.list(channel.call("designProjectsShared"))

    /** The brand kits this computer keeps (`brandKits`), read-only on a phone; none from an older host. */
    suspend fun brandKits(channel: EncryptedChannel): List<BrandKit> =
        BrandKit.list(channel.call("brandKits"))

    /** A read-only view of the computer's OpenDesign studio (`studioOverview`); older hosts have none. */
    suspend fun studioOverview(channel: EncryptedChannel): StudioOverview? =
        StudioOverview.from(channel.call("studioOverview"))

    /** The files the user marked as a bot's design reference (`designReferences`). */
    suspend fun designReferences(channel: EncryptedChannel, botId: String): List<DesignReference> =
        json.decodeFromJsonElement(channel.call("designReferences", buildJsonObject { put("botId", botId) }).jsonObject.getValue("references"))

    /** Marks an attachment as a design reference, or takes it back (`markDesignReference`); the new list. */
    suspend fun markDesignReference(channel: EncryptedChannel, botId: String, uploadId: String, on: Boolean): List<DesignReference> =
        json.decodeFromJsonElement(channel.call("markDesignReference", buildJsonObject {
            put("botId", botId); put("uploadId", uploadId); put("on", on)
        }).jsonObject.getValue("references"))

    /** Answers a questions card; the computer posts the answers as the user's next message (`answerQuestions`). */
    suspend fun answerQuestions(channel: EncryptedChannel, botId: String, entryId: String, answers: List<QuestionsAnswer>) {
        channel.call("answerQuestions", buildJsonObject {
            put("botId", botId); put("entryId", entryId)
            putJsonArray("answers") { for (answer in answers) addJsonObject { put("id", answer.id); put("answer", answer.answer) } }
        })
    }

    fun decodeBot(event: JsonObject): Bot? {
        if (event.text("type") != "bot") return null
        return decode(event.getValue("bot").jsonObject)
    }

    fun decode(value: JsonObject): Bot {
        val bot = json.decodeFromJsonElement<Bot>(value)
        require(bot.id.isNotBlank() && bot.rev >= 0 && (bot.deleted || bot.name.isNotBlank())) { "The computer sent an invalid bot update." }
        return bot
    }
}
