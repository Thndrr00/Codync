package com.codync.android.core

import kotlinx.serialization.json.Json
import org.junit.Assert.*
import org.junit.Test

class SavedReplyTest {
    @Test fun `global replies preserve multiline code`() {
        val reply = Json { ignoreUnknownKeys = true }.decodeFromString(SavedReply.serializer(), """{"id":"r1","botId":null,"name":"Code","text":"```kotlin\nval x = 1\n```\n","future":true}""")
        assertNull(reply.botId)
        assertEquals("```kotlin\nval x = 1\n```\n", reply.text)
    }
}
