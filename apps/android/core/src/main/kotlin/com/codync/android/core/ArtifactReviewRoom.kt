package com.codync.android.core

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.decodeFromJsonElement

/** What the current revision changed against a saved version's readable text (`artifactReviewRoom.compare`). */
@Serializable data class ArtifactReviewCompare(
    /** The saved version compared with (`artifactVersions[].at`). */
    val at: Long,
    val addedCount: Int = 0,
    val removedCount: Int = 0,
    val added: List<String> = emptyList(),
    val removed: List<String> = emptyList(),
    val identical: Boolean = false,
)

/** A comment in the room: whether the current revision answered it (written before it was published). */
@Serializable data class ArtifactReviewComment(
    val id: String,
    val selector: String = "",
    val text: String = "",
    val at: Long = 0,
    val addressed: Boolean = false,
)

/** The design review room for one artifact (`artifactReviewRoom`). */
data class ArtifactReviewRoom(
    val artifact: Artifact,
    val versions: List<ArtifactVersion>,
    /** `null` when no earlier version is saved. */
    val compare: ArtifactReviewCompare?,
    val comments: List<ArtifactReviewComment>,
    val openComments: Int,
) {
    /** The comparison's one-line summary, as every app shows it. */
    val summary: String get() = when {
        compare == null -> "No earlier version to compare with."
        compare.identical -> "The text didn't change since that version."
        else -> "+${compare.addedCount} −${compare.removedCount} lines"
    }

    companion object {
        fun decode(value: JsonElement): ArtifactReviewRoom {
            val body = value as? JsonObject ?: error("The computer sent an invalid review room.")
            val compare = body["compare"]?.takeIf { it is JsonObject }
            return ArtifactReviewRoom(
                artifact = Artifact.decode(body.getValue("artifact")),
                versions = body["versions"]?.let { WireJson.decodeFromJsonElement<List<ArtifactVersion>>(it) }.orEmpty(),
                compare = compare?.let { WireJson.decodeFromJsonElement<ArtifactReviewCompare>(it) },
                comments = body["comments"]?.let { WireJson.decodeFromJsonElement<List<ArtifactReviewComment>>(it) }.orEmpty(),
                openComments = (body["openComments"] as? JsonPrimitive)?.intOrNull ?: 0,
            )
        }
    }
}
