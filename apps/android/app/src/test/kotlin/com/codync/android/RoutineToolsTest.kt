package com.codync.android

import com.codync.android.core.WireJson
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RoutineToolsTest {
    @Test fun `routine tools keep their diff and action fields`() {
        val page = WireJson.decodeFromJsonElement<RoutineTools>(
            WireJson.parseToJsonElement(
                """
                {"section":"compare","cards":[
                  {"title":"What changed","detail":"− old\n+ new","diff":true,"actions":[
                    {"name":"compare","label":"Compare","values":{"section":"compare"},"submitOnChange":true,
                     "fields":[{"key":"runA","label":"First run","value":"run-a",
                                "options":[{"value":"run-a","label":"A"}]}]}
                  ],"columns":[{"title":"First","detail":"Started: 1"}]}
                ]}
                """,
            ),
        )
        assertEquals(1, page.cards.size)
        assertTrue(page.cards[0].diff)
        assertEquals("First", page.cards[0].columns[0].title)
        assertTrue(page.cards[0].actions[0].submitOnChange)
        assertEquals("run-a", page.cards[0].actions[0].fields[0].options[0].value)
    }

    @Test fun `an export file and a confirmation decode, and an older card keeps its defaults`() {
        val page = WireJson.decodeFromJsonElement<RoutineTools>(
            WireJson.parseToJsonElement(
                """
                {"section":"compare","cards":[
                  {"title":"Exported runs as CSV","detail":"runId,routineId","pre":true,"filename":"runs-bot.csv","actions":[]},
                  {"title":"Restore this run's output?","detail":"It posts the reply.","warn":true,"actions":[]},
                  {"title":"Earlier card","detail":"d","actions":[]}
                ]}
                """,
            ),
        )
        assertTrue(page.cards[0].pre)
        assertEquals("runs-bot.csv", page.cards[0].filename)
        assertTrue(page.cards[1].warn)
        // A card the host wrote before these fields decodes with them absent.
        assertEquals(false, page.cards[2].pre)
        assertNull(page.cards[2].filename)
        assertEquals(false, page.cards[2].warn)
    }
}
