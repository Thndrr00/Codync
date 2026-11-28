package com.codync.android.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.*

/** A group uses the existing bot endpoints; it never owns an agent or workspace. */
data class GroupDraft(
    val id: String? = null,
    val name: String = "",
    val description: String = "",
    /** The system its members inherit unless they pin their own; null clears it. */
    val designSystem: String? = null,
    val members: List<String> = emptyList(),
    val pinned: Boolean = false,
    val chiefBotId: String? = null,
) {
    fun body(roster: List<Bot>): JsonObject {
        val picked = members.distinct().map { id ->
            requireNotNull(roster.firstOrNull { it.id == id && !it.deleted && it.kind != "group" }) {
                "A member is no longer available. Remove it before saving."
            }
        }
        require(picked.isNotEmpty()) { "Choose at least one bot." }
        return buildJsonObject {
            id?.let { put("id", it) }
            put("kind", "group")
            put("name", name.trim().ifEmpty { picked.joinToString(", ") { it.name } })
            put("description", description.trim())
            // Null clears a previous look; leaving it out would keep it.
            put("designSystem", designSystem?.let { JsonPrimitive(it) } ?: JsonNull)
            put("members", JsonArray(picked.map { JsonPrimitive(it.id) }))
            put("pinned", pinned)
            put("chiefBotId", chiefBotId?.let { JsonPrimitive(it) } ?: JsonNull)
        }
    }

    companion object {
        fun from(bot: Bot): GroupDraft {
            require(bot.kind == "group")
            return GroupDraft(bot.id, bot.name, bot.description, bot.designSystem, bot.members, bot.pinned, bot.chiefBotId)
        }
    }
}
