package com.codync.android

import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/** The computer's service addresses and their last update checks. */
internal suspend fun AppStore.services(): List<ServiceEntry> =
    parseServices(hostCall("servicesStatus", buildJsonObject {}))

/** Asks one service; the answer carries every service again. */
internal suspend fun AppStore.checkService(id: String): List<ServiceEntry> =
    parseServices(hostCall("serviceCheck", buildJsonObject { put("service", id) }, 60_000))
