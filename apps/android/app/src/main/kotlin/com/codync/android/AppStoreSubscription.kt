package com.codync.android

import com.codync.android.core.SubscriptionStatus
import com.codync.android.core.WireJson
import kotlinx.serialization.json.buildJsonObject

internal suspend fun AppStore.subscriptionStatus(): SubscriptionStatus =
    WireJson.decodeFromJsonElement(hostQuery("subscriptionStatus", buildJsonObject {}))

internal suspend fun AppStore.retrySubscriptionProvisioning(): SubscriptionStatus =
    WireJson.decodeFromJsonElement(hostQuery("retrySubscriptionProvisioning", buildJsonObject {}))
