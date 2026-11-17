package com.codync.android.core

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull

/** One bot that reads a shared design project, as the user sees it. */
data class SharedDesignProjectMember(val id: String, val name: String)

/**
 * A design project shared with this computer's team (`designProjectsShared`): a bot workspace folder, the artifacts
 * its bots published and the design system they follow. Local to this computer: nothing syncs to the cloud or another
 * computer.
 */
data class SharedDesignProject(
    val id: String,
    val name: String,
    /** The workspace folder the project's bots read. */
    val path: String,
    /** The bots that read it. */
    val members: List<SharedDesignProjectMember>,
    /** The artifacts its member bots published. */
    val artifactCount: Int,
) {
    /** Whether `botId` reads this project. */
    fun hasMember(botId: String): Boolean = members.any { it.id == botId }

    /** Who reads it, as its row says it. */
    val membersLine: String
        get() = if (members.isEmpty()) "Shared with nobody yet" else members.joinToString(", ") { it.name }

    /** What it counts: "1 artifact" or "4 artifacts". */
    val artifactsLine: String get() = if (artifactCount == 1) "1 artifact" else "$artifactCount artifacts"

    companion object {
        /**
         * The projects in one `designProjectsShared` answer. An entry without an id is skipped and one without a name
         * shows its id; a host that doesn't answer in this shape (an older one) has none, so the list stays out.
         */
        fun list(answer: JsonElement): List<SharedDesignProject> {
            val rows = (answer as? JsonObject)?.get("projects") as? JsonArray ?: return emptyList()
            return rows.mapNotNull { row ->
                val project = row as? JsonObject ?: return@mapNotNull null
                val id = project["id"].plainText()?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
                val members = (project["members"] as? JsonArray).orEmpty().mapNotNull { member ->
                    val entry = member as? JsonObject ?: return@mapNotNull null
                    val memberId = entry["id"].plainText()?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
                    SharedDesignProjectMember(memberId, entry["name"].plainText() ?: memberId)
                }
                SharedDesignProject(
                    id = id,
                    name = project["name"].plainText() ?: id,
                    path = project["path"].plainText().orEmpty(),
                    members = members,
                    artifactCount = (project["artifactCount"] as? JsonPrimitive)?.intOrNull ?: 0,
                )
            }
        }
    }
}

/** A string field of one of the answer's objects, or null when it isn't one. */
private fun JsonElement?.plainText(): String? = (this as? JsonPrimitive)?.contentOrNull
