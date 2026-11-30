package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class PrivacyDataMapTest {
    @Test fun `map keeps retention and management links`() {
        val map = WireJson.decodeFromJsonElement<PrivacyDataMap>(WireJson.parseToJsonElement(
            """{"policyUrl":"https://codync.dev/privacy","entries":[{"id":"work","title":"Work","location":"Computer","retention":"Until removed","egress":"Provider","manageUrl":"https://codync.dev/docs/privacy"}]}"""))
        assertEquals("work", map.entries.first().id)
        assertEquals("Until removed", map.entries.first().retention)
        assertEquals("https://codync.dev/docs/privacy", map.entries.first().manageUrl)
    }
    @Test fun `empty map stays empty`() {
        val map = WireJson.decodeFromJsonElement<PrivacyDataMap>(WireJson.parseToJsonElement(
            """{"policyUrl":"https://codync.dev/privacy","entries":[]}"""))
        assertTrue(map.entries.isEmpty())
    }
}
