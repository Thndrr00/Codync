package com.codync.android.core

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlinx.serialization.decodeFromString

class MemoryWorkbenchTest {
    @Test fun editingKeepsTheLoadedHashAndCurrentNote() {
        val action = WireJson.decodeFromString<MemoryWorkbenchAction>("""{"id":"save","label":"Edit","args":{"base":"sha256","shared":"false"},"confirmation":"","fields":[{"key":"content","label":"Note","value":"Current note","multiline":true,"options":[]}]}""")
        assertEquals(mapOf("base" to "sha256", "shared" to "false", "content" to "Current note"), action.initialArguments())
    }
}
