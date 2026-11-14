package com.codync.android.core

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

/** A project of a local OpenDesign daemon (`designProjects`): the files a bot's visual work reads. */
data class DesignProject(val id: String, val name: String) {
    companion object {
        /**
         * The projects in one `designProjects` answer, which the host passes through from OpenDesign: its own
         * array, or `{"projects": [...]}`. An entry without an id is skipped and one without a name shows its
         * id; an answer in neither shape (an older or newer daemon) is none, so the picker stays out.
         */
        fun list(answer: JsonElement): List<DesignProject> {
            val rows = when (answer) {
                is JsonArray -> answer
                is JsonObject -> answer["projects"] as? JsonArray ?: return emptyList()
                else -> return emptyList()
            }
            return rows.mapNotNull { row ->
                val project = row as? JsonObject ?: return@mapNotNull null
                val id = (project["id"] as? JsonPrimitive)?.contentOrNull?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
                val name = (project["name"] as? JsonPrimitive)?.contentOrNull?.takeIf { it.isNotBlank() } ?: id
                DesignProject(id, name)
            }
        }
    }
}
