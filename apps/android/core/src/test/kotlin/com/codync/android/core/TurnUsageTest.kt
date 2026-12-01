package com.codync.android.core

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlinx.serialization.decodeFromString

class TurnUsageTest {
    @Test fun `a turn sums the counts the agent reported and keeps a reported cost`() {
        val usage = TurnUsage(inputTokens = 10, outputTokens = 5, costUsd = 0.031)
        assertEquals(15, usage.tokens)
        assertEquals("15 tokens · \$0.03", usage.line())
    }

    @Test fun `a reported total wins and an empty report has no line`() {
        assertEquals(40, TurnUsage(inputTokens = 10, totalTokens = 40).tokens)
        assertNull(TurnUsage().line())
        assertNull(TurnUsage(costUsd = 0.0).line())
    }

    @Test fun `an artifact version keeps the turn that published it`() {
        assertEquals(7, WireJson.decodeFromString<ArtifactVersion>("""{"at":1,"title":"A","turn":7}""").turn)
        assertNull(WireJson.decodeFromString<ArtifactVersion>("""{"at":1,"title":"A"}""").turn)
    }
}
