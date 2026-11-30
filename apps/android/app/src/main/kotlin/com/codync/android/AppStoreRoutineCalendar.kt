package com.codync.android

import com.codync.android.core.RoutineCalendar
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/** The bot's runs and clock occurrences between two Unix millisecond instants (`routineCalendar`). */
internal suspend fun AppStore.routineCalendar(botId: String, from: Long, to: Long): RoutineCalendar =
    WireJson.decodeFromJsonElement(hostQuery("routineCalendar", buildJsonObject {
        put("botId", botId)
        put("from", from)
        put("to", to)
    }))
