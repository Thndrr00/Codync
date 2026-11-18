package com.codync.android

import com.codync.android.core.AudioProvider
import com.codync.android.core.DesignPromptCatalog
import com.codync.android.core.HostClient
import com.codync.android.core.WireJson
import kotlinx.serialization.json.*

// The image prompt catalog and the audio provider: both extend the image settings surface.

/** The prompts this computer lists; empty from an older host or one that can't be reached. */
suspend fun AppStore.designPrompts(): DesignPromptCatalog =
    runCatching { HostClient.designPrompts(ready()) }.getOrDefault(DesignPromptCatalog())

/** What Settings shows for audio generation: the endpoint, model, voice and whether a key is saved. */
internal suspend fun AppStore.audioProvider(): AudioProvider =
    WireJson.decodeFromJsonElement(hostCall("audioProvider", JsonObject(emptyMap()), 30_000))

/** Saves the endpoint, model and voice from a phone, which never carries the key. */
internal suspend fun AppStore.setAudioProvider(url: String, model: String, voice: String): AudioProvider =
    WireJson.decodeFromJsonElement(hostCall("setAudioProvider", buildJsonObject {
        put("url", url)
        put("model", model)
        put("voice", voice)
    }, 30_000))
