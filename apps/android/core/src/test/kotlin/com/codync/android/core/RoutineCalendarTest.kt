package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Test

class RoutineCalendarTest {
    @Test fun `a run and its occurrence become one calendar row`() {
        val calendar = WireJson.decodeFromJsonElement<RoutineCalendar>(
            WireJson.parseToJsonElement(
                """
                {"routines":[{"id":"r","botId":"b","name":"Morning","instruction":"Check","triggers":[],
                               "enabled":true,"createdAt":0,"updatedAt":0,"triggerDescriptions":[]}],
                 "runs":[{"id":"run","routineId":"r","botId":"b","status":"failed","createdAt":10,"scheduledFor":1000,"conflict":2}],
                 "scheduled":[{"routineId":"r","at":1000,"conflict":2},{"routineId":"r","at":2000,"conflict":1}]}
                """,
            ),
        )
        val entries = calendar.entries()
        assertEquals(2, entries.size)
        assertEquals("run", entries[0].runId)
        assertEquals("Failed", entries[0].status)
        assertEquals("Scheduled", entries[1].status)
        assertEquals("Morning", entries[0].name)
        assertEquals(2, entries[0].conflict)
        assertEquals(1, entries[1].conflict)
    }
}
