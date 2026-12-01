package com.codync.android

import com.codync.android.core.SecurityCenter
import com.codync.android.core.WireJson
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal suspend fun AppStore.securityCenter(): SecurityCenter =
    WireJson.decodeFromJsonElement(hostQuery("securityCenter", buildJsonObject {}))
internal suspend fun AppStore.revokeSecurityDevice(key: String) {
    hostQuery("revokeSecurityDevice", buildJsonObject { put("key", key) })
}
