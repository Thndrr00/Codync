package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class StudioOverviewTest {
    private fun answer(json: String) = StudioOverview.from(WireJson.parseToJsonElement(json))

    @Test fun `a studio overview decodes what every client shows`() {
        val overview = answer(
            """
            {"state":"running","version":"0.27.1","space":2048,"error":null,
             "projects":[{"id":"acme","name":"Acme"}],
             "catalog":{"skills":2,"skillNames":["Logo","Deck"],"templates":1,"templateNames":["Pitch"],
                        "plugins":3,"media":{"images":4,"videos":1}},
             "renders":[{"id":"r1","projectName":"Acme","kind":"pdf","state":"running","progress":0.5}],
             "backups":[{"name":"1-manual.zip","size":9,"createdAt":1763913600000}],
             "update":{"installed":"0.27.1","latest":"0.27.2","available":true,"phase":"idle"}}
            """,
        )!!
        assertEquals("Running", overview.stateLabel)
        assertEquals(listOf(StudioOverview.Project("acme", "Acme")), overview.projects)
        assertEquals(listOf("Logo", "Deck"), overview.catalog.skillNames)
        assertEquals(4, overview.catalog.media?.images ?: -1)
        assertEquals(0.5, overview.renders.single().progress ?: -1.0, 0.0001)
        assertEquals(9L, overview.backups.single().size ?: -1L)
        assertTrue(overview.update.available)
        assertEquals("2 · Logo, Deck, Poster", overview.countLine(2, listOf("Logo", "Deck", "Poster", "Menu")))
    }

    @Test fun `an older studio overview leaves the empty sections out`() {
        val overview = answer("""{"state":"stopped"}""")!!
        assertEquals("Stopped", overview.stateLabel)
        assertTrue(overview.projects.isEmpty())
        assertTrue(overview.renders.isEmpty())
        assertTrue(overview.backups.isEmpty())
        assertNull(overview.catalog.skills)
        assertEquals("Not reported", overview.countLine(null, emptyList()))
        assertFalse(overview.update.available)
    }

    @Test fun `an answer that is not an overview is none`() {
        assertNull(answer("[]"))
        assertNull(answer("\"soon\""))
    }
}
