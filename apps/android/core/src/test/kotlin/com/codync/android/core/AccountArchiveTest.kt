package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class AccountArchiveTest {
    @Test fun `preview counts and item details are kept`() {
        val preview = WireJson.decodeFromJsonElement<AccountImportPreview>(WireJson.parseToJsonElement(
            """{"exportedAt":1,"notice":"Routines start turned off.","sections":[{"section":"bots","new":1,"same":0,"conflicts":1,"unavailable":0,"imported":1,"items":[{"title":"Reviewer","status":"conflict","detail":"Uses the bot already here with this name"}]}]}"""))
        assertEquals("bots", preview.sections.first().section)
        assertEquals(1, preview.sections.first().conflicts)
        assertEquals("conflict", preview.sections.first().items.first().status)
        assertTrue(preview.notice.contains("turned off"))
    }
    @Test fun `report keeps failures beside counts`() {
        val report = WireJson.decodeFromJsonElement<AccountImportReport>(WireJson.parseToJsonElement(
            """{"sections":[{"section":"memory","imported":2,"skipped":1}],"failed":[{"section":"artifacts","title":"Deck","error":"Its bot wasn't imported"}]}"""))
        assertEquals(2, report.sections.first().imported)
        assertEquals("Deck", report.failed.first().title)
    }
}
