package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SecurityCenterTest {
    @Test fun `report keeps keys, scopes, revocation rights and alerts`() {
        val report = WireJson.decodeFromJsonElement<SecurityCenter>(WireJson.parseToJsonElement(
            """{"signKey":"sign","boxKey":"box","revocationNotice":"r","activityNotice":"a",
               "devices":[{"key":"k1","name":"Phone","platform":"android","source":"local","scopes":["control"],
                 "createdAt":1,"lastSeenAt":null,"leaseUntil":null,"connected":true,"isCurrent":true,"canRevoke":true,
                 "alerts":["New access in the last 24 hours; check that you recognize this device."]},
                 {"key":"k2","name":"Laptop","platform":"macos","source":"account","scopes":["control","screen"],
                 "createdAt":2,"connected":false,"isCurrent":false,"canRevoke":false,"alerts":[]}],
               "activity":[{"at":5,"action":"A device paired"}]}"""))
        assertEquals("sign", report.signKey)
        assertTrue(report.devices[0].canRevoke)
        assertNull(report.devices[0].lastSeenAt)
        assertFalse(report.devices[1].canRevoke)
        assertEquals(listOf("control", "screen"), report.devices[1].scopes)
        assertEquals(1, report.devices[0].alerts.size)
        assertEquals("A device paired", report.activity.single().action)
    }
}
