package com.codync.android

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

/** One program of the open catalog, as `toolboxList` answers it (iOS `ToolCatalog`). */
internal data class CatalogTool(
    val id: String,
    val name: String,
    val license: String,
    val mode: String,
    val stance: String,
    val note: String,
    val runnable: Boolean,
    val installed: Boolean?,
    val version: String?,
)

/** One of the catalog's thirty areas. */
internal data class CatalogArea(
    val id: String,
    val number: Int,
    val title: String,
    val note: String,
    val tools: List<CatalogTool>,
)

/** The computer's catalog: what it has, area by area, and how much of it it can run. */
internal data class ToolCatalog(
    val areas: List<CatalogArea>,
    val installed: Int,
    val runnable: Int,
    val probed: Boolean,
) {
    /**
     * What the page shows: what is installed, or everything, narrowed by the search. An area with
     * nothing left drops out, as it does on the desktop.
     */
    fun shown(query: String, all: Boolean): List<Pair<CatalogArea, List<CatalogTool>>> {
        val needle = query.trim()
        return areas.mapNotNull { area ->
            // Searching an area's name keeps its tools: with 724 entries, "audio" or "terminal"
            // should find the area even when no program's own line says it.
            val inArea = needle.isNotEmpty() &&
                (area.title.contains(needle, ignoreCase = true) || area.note.contains(needle, ignoreCase = true))
            val tools = area.tools.filter { tool ->
                (all || tool.installed == true) && (needle.isEmpty() || inArea || tool.matches(needle))
            }
            if (tools.isEmpty()) null else area to tools
        }
    }
}

/** The fields the Tools page matches, in the same order. */
internal fun CatalogTool.matches(query: String): Boolean {
    val needle = query.trim()
    return listOf(name, id, note, mode, license, stance).any { it.contains(needle, ignoreCase = true) }
}

internal fun parseToolCatalog(answer: JsonElement): ToolCatalog {
    val root = answer.jsonObject
    val areas = root["areas"]?.jsonArray.orEmpty().map { element ->
        val area = element.jsonObject
        val tools = area["tools"]?.jsonArray.orEmpty().map { entry ->
            val tool = entry.jsonObject
            CatalogTool(
                id = tool.text("id").orEmpty(),
                name = tool.text("name").orEmpty(),
                license = tool.text("license").orEmpty(),
                mode = tool.text("mode").orEmpty(),
                stance = tool.text("stance").orEmpty(),
                note = tool.text("note").orEmpty(),
                runnable = tool["runnable"]?.jsonPrimitive?.booleanOrNull == true,
                installed = tool["installed"]?.jsonPrimitive?.booleanOrNull,
                version = tool.text("version"),
            )
        }
        CatalogArea(
            id = area.text("id").orEmpty(),
            number = area["number"]?.jsonPrimitive?.intOrNull ?: 0,
            title = area.text("title").orEmpty(),
            note = area.text("note").orEmpty(),
            tools = tools,
        )
    }
    return ToolCatalog(
        areas = areas,
        installed = root["installed"]?.jsonPrimitive?.intOrNull ?: 0,
        runnable = root["runnable"]?.jsonPrimitive?.intOrNull ?: 0,
        probed = root["probed"]?.jsonPrimitive?.booleanOrNull == true,
    )
}
