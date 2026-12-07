package com.codync.android

import com.codync.android.core.WireJson
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.*

@Serializable internal data class RoutineTools(val cards: List<RoutineToolCard>)
@Serializable internal data class RoutineToolCard(
    val title: String,
    val detail: String,
    val actions: List<RoutineToolAction>,
    val columns: List<RoutineToolColumn> = emptyList(),
    val diff: Boolean = false,
    /** The detail is a file kept whole (an export), saved as `filename`. */
    val pre: Boolean = false,
    val filename: String? = null,
    /** The card asks before it acts. */
    val warn: Boolean = false,
)
@Serializable internal data class RoutineToolColumn(val title: String, val detail: String)
@Serializable internal data class RoutineToolAction(
    val name: String,
    val label: String,
    val values: JsonObject,
    val fields: List<RoutineToolField>,
    val submitOnChange: Boolean = false,
)
@Serializable internal data class RoutineToolField(
    val key: String,
    val label: String,
    val value: String,
    val options: List<RoutineToolOption> = emptyList(),
)
@Serializable internal data class RoutineToolOption(val value: String, val label: String)

internal suspend fun AppStore.routineTools(
    bot: String,
    action: String = "load",
    values: JsonObject = JsonObject(emptyMap()),
): RoutineTools = WireJson.decodeFromJsonElement(hostQuery("routineWorkbench", buildJsonObject {
    put("botId", bot)
    put("action", action)
    put("values", values)
}))
