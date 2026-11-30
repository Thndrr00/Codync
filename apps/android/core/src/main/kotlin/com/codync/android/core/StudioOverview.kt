package com.codync.android.core

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.longOrNull

/**
 * The OpenDesign studio this computer runs (`studioOverview`), read-only and shared with every
 * client: state, catalog, projects, render queue, kept backups and update status. The host strips
 * local paths, so a phone can show all of it.
 */
data class StudioOverview(
    val state: String,
    val version: String?,
    val space: Long?,
    val error: String?,
    val projects: List<Project>,
    val catalog: Catalog,
    val renders: List<Render>,
    val backups: List<Backup>,
    val backupsMessage: String?,
    val update: Update,
) {
    data class Project(val id: String, val name: String)

    data class Catalog(
        val skills: Int?,
        val skillNames: List<String>,
        val templates: Int?,
        val templateNames: List<String>,
        val plugins: Int?,
        val media: Media?,
    ) {
        data class Media(val images: Int?, val videos: Int?)
    }

    data class Render(
        val id: String,
        val projectName: String?,
        val projectId: String?,
        val kind: String?,
        val state: String?,
        val progress: Double?,
    )

    data class Backup(val name: String, val size: Long?, val createdAt: Long?)

    data class Update(val installed: String?, val latest: String?, val available: Boolean, val phase: String?)

    /** "Running", "Starting…", and so on, as the status row says it. */
    val stateLabel: String
        get() = when (state) {
            "running" -> "Running"
            "starting" -> "Starting…"
            "missing" -> "Not installed"
            "error" -> "Not running"
            else -> "Stopped"
        }

    /** "3 skills · Logo, Deck, Poster", or the count alone when the build names nothing. */
    fun countLine(count: Int?, names: List<String>): String {
        if (count == null) return "Not reported"
        val shown = names.map { it.trim() }.filter { it.isNotEmpty() }.take(3)
        return if (shown.isEmpty()) "$count" else "$count · ${shown.joinToString(", ")}"
    }

    companion object {
        /** A host that isn't running, or an answer this app can't read, has no overview. */
        fun from(answer: JsonElement): StudioOverview? {
            val root = answer as? JsonObject ?: return null
            val catalog = (root["catalog"] as? JsonObject)?.let { c ->
                Catalog(
                    skills = c["skills"].studioInt(),
                    skillNames = (c["skillNames"] as? JsonArray).orEmpty().mapNotNull { it.studioText() },
                    templates = c["templates"].studioInt(),
                    templateNames = (c["templateNames"] as? JsonArray).orEmpty().mapNotNull { it.studioText() },
                    plugins = c["plugins"].studioInt(),
                    media = (c["media"] as? JsonObject)?.let { m ->
                        Catalog.Media(images = m["images"].studioInt(), videos = m["videos"].studioInt())
                    },
                )
            } ?: Catalog(null, emptyList(), null, emptyList(), null, null)
            val update = (root["update"] as? JsonObject)?.let { u ->
                Update(
                    installed = u["installed"].studioText(),
                    latest = u["latest"].studioText(),
                    available = u["available"].studioBool() ?: false,
                    phase = u["phase"].studioText(),
                )
            } ?: Update(null, null, false, null)
            return StudioOverview(
                state = root["state"].studioText() ?: "stopped",
                version = root["version"].studioText(),
                space = root["space"].studioLong(),
                error = root["error"].studioText(),
                projects = (root["projects"] as? JsonArray).orEmpty().mapNotNull { row ->
                    val project = row as? JsonObject ?: return@mapNotNull null
                    val id = project["id"].studioText()?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
                    Project(id = id, name = project["name"].studioText() ?: id)
                },
                catalog = catalog,
                renders = (root["renders"] as? JsonArray).orEmpty().mapIndexedNotNull { index, row ->
                    val render = row as? JsonObject ?: return@mapIndexedNotNull null
                    val id = render["id"].studioText()
                        ?: render["id"].studioInt()?.toString()
                        ?: render["renderId"].studioText()
                        ?: index.toString()
                    Render(
                        id = id,
                        projectName = render["projectName"].studioText() ?: render["project"].studioText(),
                        projectId = render["projectId"].studioText(),
                        kind = render["kind"].studioText() ?: render["format"].studioText() ?: render["type"].studioText(),
                        state = render["state"].studioText() ?: render["status"].studioText(),
                        progress = render["progress"].studioDouble(),
                    )
                },
                backups = (root["backups"] as? JsonArray).orEmpty().mapNotNull { row ->
                    val backup = row as? JsonObject ?: return@mapNotNull null
                    val name = backup["name"].studioText()?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
                    Backup(name = name, size = backup["size"].studioLong(), createdAt = backup["createdAt"].studioLong())
                },
                backupsMessage = root["backupsMessage"].studioText(),
                update = update,
            )
        }
    }
}

private fun JsonElement?.studioText(): String? = (this as? JsonPrimitive)?.contentOrNull
private fun JsonElement?.studioInt(): Int? = (this as? JsonPrimitive)?.intOrNull
private fun JsonElement?.studioLong(): Long? = (this as? JsonPrimitive)?.longOrNull
private fun JsonElement?.studioDouble(): Double? = (this as? JsonPrimitive)?.doubleOrNull
private fun JsonElement?.studioBool(): Boolean? = (this as? JsonPrimitive)?.booleanOrNull
