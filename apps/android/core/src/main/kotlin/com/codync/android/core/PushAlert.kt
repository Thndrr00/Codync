package com.codync.android.core

import kotlinx.serialization.Serializable

/** The private alert the host seals to this phone's push key (spec §6.7). */
@Serializable data class PushAlert(
    val title: String,
    /** What happened: "Task complete", "Response needed" or "Task failed". */
    val subtitle: String? = null,
    val body: String,
    /** The member bot speaking, when the alert is for a group chat. */
    val from: String? = null,
    /** The chat, its first members and the speaker: names and avatars only, sent with the alert
     *  so a bot the phone hasn't seen yet still shows its face. */
    val faces: List<Bot> = emptyList(),
    /** A pending approval this alert can answer without opening the app; null for other alerts. */
    val approval: PushApproval? = null,
    /** A daily summary: held alerts with no one chat to reply in. */
    val digest: List<PushDigestItem> = emptyList(),
) {
    /** Who the alert is from, for a conversation notification; null when no face came for the chat. */
    fun conversation(botId: String): AlertConversation? {
        val chat = faces.firstOrNull { it.id == botId } ?: return null
        val members = chat.members.mapNotNull { id -> faces.firstOrNull { it.id == id } }
        val speaker = faces.firstOrNull { it.id == from }.takeIf { chat.kind == "group" }
        return AlertConversation(chat, members, speaker)
    }

    companion object {
        fun decode(plain: String): PushAlert = WireJson.decodeFromString<PushAlert>(plain).run {
            copy(title = title.take(120), subtitle = subtitle?.take(120), body = body.take(400), faces = faces.take(8),
                approval = approval?.sanitized(),
                digest = digest.take(50).map { it.copy(botName = it.botName.take(80), title = it.title.take(160), body = it.body.take(400)) })
        }
    }
}

/** One line of a daily summary. */
@Serializable data class PushDigestItem(
    val botId: String = "", val botName: String = "", val kind: String = "",
    val title: String = "", val body: String = "", val from: String? = null, val at: Long = 0,
)

/** What an alert may offer without opening the app. A summary names no bot to answer. */
sealed interface PushAction {
    /** Open the bot list, where every alert the summary mentions can be found. */
    data object OpenSummary : PushAction
    data object OpenConversation : PushAction
    data object Reply : PushAction
    data class Approve(val option: PushOption) : PushAction
}

/**
 * The notification's actions, from what the alert carries and its category. A daily summary
 * never replies to whichever bot happened to be first; only an input request offers the
 * agent's own approval options or a reply.
 */
fun PushAlert.actions(kind: String?): List<PushAction> {
    val approval = approval
    return when {
        digest.isNotEmpty() -> listOf(PushAction.OpenSummary)
        // Only the one-shot options: "always allow" and "never" save a rule the person must see
        // first, so an alert that offers only those carries no button and its tap opens the card.
        approval != null -> approval.inline().map { PushAction.Approve(it) }
        kind == "needsInput" -> listOf(PushAction.Reply)
        else -> listOf(PushAction.OpenConversation)
    }
}

/** One option of a pending approval, as the agent offered it. */
@Serializable data class PushOption(val optionId: String, val name: String, val kind: String = "")

/** The pending approval an alert carries (host 2.x): the card to answer and the agent's real options. */
@Serializable data class PushApproval(val entryId: String, val options: List<PushOption> = emptyList()) {
    /** What a notification may show: a bounded entry id and a few named options; null when nothing is answerable. */
    fun sanitized(): PushApproval? {
        // The same checks that accept a tap: a button a notification shows must be one the receiver keeps.
        if (!NotificationActionPlan.validEntry(entryId)) return null
        val kept = options.filter { NotificationActionPlan.validOption(it.optionId) && it.name.isNotBlank() }
            .take(MAX_OPTIONS)
            .map { it.copy(name = it.name.take(60), kind = it.kind.take(20)) }
        return if (kept.isEmpty()) null else copy(options = kept)
    }

    /** The option of exactly [kind], when the card offers one. */
    fun option(kind: String): PushOption? = options.firstOrNull { it.kind == kind }

    /**
     * The options a notification answers without opening the app: only the one-shot kinds. "Always
     * allow" and "never" save a rule the person has to see first, so those taps open the card.
     */
    fun inline(): List<PushOption> = listOfNotNull(option("allow_once"), option("reject_once"))

    companion object {
        /** The notification shows at most three: the system drops the extra ones anyway. */
        const val MAX_OPTIONS = 3
    }
}

/** A chat's alert: the chat, its members the alert carried a face for, and in a group the member speaking. */
data class AlertConversation(val chat: Bot, val members: List<Bot>, val speaker: Bot?)
