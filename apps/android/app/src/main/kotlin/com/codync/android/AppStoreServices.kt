package com.codync.android

import com.codync.android.core.ServicesOverview
import kotlinx.serialization.json.buildJsonObject

/** The services this computer runs; null from an older host or when it can't be reached. */
internal suspend fun AppStore.loadServicesOverview(): ServicesOverview? =
    runCatching { WireJson.decodeFromJsonElement<ServicesOverview>(hostQuery("servicesOverview", buildJsonObject {})) }.getOrNull()
