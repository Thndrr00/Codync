package com.codync.android

import com.codync.android.core.OmniRouteModels
import com.codync.android.core.OmniRouteStatus
import com.codync.android.core.WireJson
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.decodeFromJsonElement

/** The computer's local OmniRoute: installed, running and whether its key is saved (never the key). */
internal suspend fun AppStore.omnirouteStatus(): OmniRouteStatus =
    WireJson.decodeFromJsonElement(hostCall("omnirouteStatus", buildJsonObject {}, 30_000))

/** The models the gateway lists with the key it keeps; a missing key or an answer comes as `error`. */
internal suspend fun AppStore.omnirouteModels(): OmniRouteModels =
    WireJson.decodeFromJsonElement(hostCall("omnirouteModels", buildJsonObject {}, 30_000))
