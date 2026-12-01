package com.codync.android

import com.codync.android.core.PrivacyDataMap
import com.codync.android.core.WireJson
import kotlinx.serialization.json.buildJsonObject

internal suspend fun AppStore.privacyDataMap(): PrivacyDataMap =
    WireJson.decodeFromJsonElement(hostQuery("privacyDataMap", buildJsonObject {}))
