package com.codync.android

import com.codync.android.core.OmniRouteStatus
import com.codync.android.core.WireJson
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.decodeFromJsonElement

/** The computer's local OmniRoute: installed, running and whether its key is saved (never the key). */
internal suspend fun AppStore.omnirouteStatus(): OmniRouteStatus =
    WireJson.decodeFromJsonElement(hostCall("omnirouteStatus", buildJsonObject {}, 30_000))
