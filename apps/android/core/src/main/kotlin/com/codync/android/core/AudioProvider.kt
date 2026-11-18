package com.codync.android.core

import kotlinx.serialization.Serializable

/**
 * The audio provider Settings shows (`audioProvider`): an OpenAI-compatible `audio/speech` endpoint, its model and
 * voice, and whether a key is saved on the computer. The key never comes back; a phone changes the fields, never the
 * secret.
 */
@Serializable data class AudioProvider(
    /** The fields are saved and a key is in the computer's vault (its own, or the image provider's). */
    val configured: Boolean = false,
    val url: String = DEFAULT_AUDIO_URL,
    val model: String = DEFAULT_AUDIO_MODEL,
    val voice: String = DEFAULT_AUDIO_VOICE,
) {
    companion object {
        /** The first host with `audioProvider`; an older one has no method, so Settings leaves Audio out. */
        const val FIRST_HOST = "2.39.0"
    }
}

/** What the host uses until Settings saves another endpoint. */
const val DEFAULT_AUDIO_URL = "https://api.openai.com/v1"

/** What the host asks for until Settings saves another model. */
const val DEFAULT_AUDIO_MODEL = "gpt-4o-mini-tts"

/** The voice the host uses until Settings saves another one. */
const val DEFAULT_AUDIO_VOICE = "alloy"

/** Whether this computer has the audio provider methods; an older host has none. */
fun hasAudioProvider(hostVersion: String?): Boolean =
    hostVersion != null && !AppVersion.isBelow(hostVersion, AudioProvider.FIRST_HOST)
