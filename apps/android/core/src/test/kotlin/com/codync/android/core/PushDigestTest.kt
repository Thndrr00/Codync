package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PushDigestTest {

    @Test fun aDigestDecodesItsLinesAndKeepsNoReplyTarget() {
        val alert = PushAlert.decode(
            """{"title":"2 updates","body":"Builder: tests passed","digest":[
                {"botId":"b1","botName":"Builder","kind":"done","title":"Tests","body":"Passed","at":4}
            ]}""",
        )
        assertEquals(1, alert.digest.size)
        assertEquals("Builder", alert.digest.first().botName)
        assertNull(alert.approval)
        assertTrue(alert.digest.first().body == "Passed")
    }
}
