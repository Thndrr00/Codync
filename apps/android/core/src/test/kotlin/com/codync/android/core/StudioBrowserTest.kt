package com.codync.android.core

import org.junit.Assert.*
import org.junit.Test

class StudioBrowserTest {
    @Test fun `browser decodes opaque navigation and text`() {
        val page = WireJson.decodeFromString(StudioBrowserPage.serializer(), """{"title":"Files","items":[{"id":"opaque","label":"home.html","detail":"File","request":{"projectId":"acme","fileId":"hashed"}}]}""")
        assertEquals("hashed", page.items.single().request["fileId"])
        assertEquals("home.html", page.items.single().label)
        assertNull(page.content)
    }
}
