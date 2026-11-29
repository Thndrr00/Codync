package com.codync.android

import kotlin.test.Test
import kotlin.test.assertEquals

internal class VoiceLanguageRetryTest {
    @Test fun `a missing reply language retries with English`() {
        assertEquals("en", VoiceLanguageRetry.fallback("zh-TW", setOf("en-US", "fr-FR")))
        assertEquals("en", VoiceLanguageRetry.fallback("ja-JP", setOf("en-GB")))
    }

    @Test fun `an installed language needs no retry`() {
        assertEquals(null, VoiceLanguageRetry.fallback("zh-TW", setOf("zh-CN", "en-US")))
        assertEquals(null, VoiceLanguageRetry.fallback("en-US", setOf("en-US")))
    }

    @Test fun `no English voice means no retry`() {
        assertEquals(null, VoiceLanguageRetry.fallback("ja", emptySet()))
        assertEquals(null, VoiceLanguageRetry.fallback("ja", setOf("fr-FR")))
    }
}
