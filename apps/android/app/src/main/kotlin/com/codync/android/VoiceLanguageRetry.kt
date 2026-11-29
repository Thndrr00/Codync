package com.codync.android

/**
 * A reply can be in a language the phone has no offline voice for. Read it with an installed
 * English voice rather than staying silent (OpenBot 0.70.0's voice-language retry). Pure.
 */
internal object VoiceLanguageRetry {
    /** The language tag to try next, or `null` when no retry is possible. */
    fun fallback(wanted: String, installed: Set<String>): String? {
        val language = wanted.lowercase().substringBefore('-')
        if (installed.any { it.lowercase().substringBefore('-') == language }) return null
        if (installed.any { it.lowercase().startsWith("en") }) return "en"
        return null
    }
}
