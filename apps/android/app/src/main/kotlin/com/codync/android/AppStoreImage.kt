package com.codync.android

import com.codync.android.core.ImageProvider
import com.codync.android.core.WireJson
import kotlinx.serialization.json.*

// The computer's image provider: an OpenAI-compatible endpoint whose key stays in its vault.

internal suspend fun AppStore.imageProvider(): ImageProvider =
    WireJson.decodeFromJsonElement(hostCall("imageProvider", JsonObject(emptyMap()), 30_000))

/** Saves the endpoint and model, and the key when one is typed; an empty key keeps the saved one. */
internal suspend fun AppStore.setImageProvider(url: String, model: String, key: String): ImageProvider =
    WireJson.decodeFromJsonElement(hostCall("setImageProvider", buildJsonObject {
        put("url", url)
        put("model", model)
        if (key.isNotEmpty()) put("key", key)
    }, 30_000))

/** Saves the endpoint and model from a phone, which never carries the key. */
internal suspend fun AppStore.setImageProvider(url: String, model: String): ImageProvider =
    setImageProvider(url, model, key = "")
