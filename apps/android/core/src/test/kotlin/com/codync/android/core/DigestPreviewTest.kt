package com.codync.android.core

import org.junit.Assert.*
import org.junit.Test

class DigestPreviewTest {
    private fun line(bot: String, body: String, title: String = bot) = DigestLine(bot, title, body)

    @Test fun `an empty summary has nothing to preview`() {
        assertEquals(DigestPreview.Preview("", emptyList()), DigestPreview.of(emptyList()))
    }

    @Test fun `one bot names it with the count`() {
        val preview = DigestPreview.of(listOf(line("Builder", "first", "Finished"), line("Builder", "second", "Tests")))
        assertEquals("Builder · 2 updates", preview.title)
        assertEquals(listOf("second", "first"), preview.lines)
    }

    @Test fun `several bots say from your bots and keep the newest three lines`() {
        val preview = DigestPreview.of(listOf(line("Builder", "first"), line("Reviewer", "second"),
            line("Builder", "third"), line("Docs", "fourth")))
        assertEquals("4 updates from your bots", preview.title)
        assertEquals(listOf("fourth", "third", "second"), preview.lines)
    }

    @Test fun `a line without a body names the bot and its notice`() {
        assertEquals(listOf("Builder: Finished"), DigestPreview.of(listOf(line("Builder", "", "Finished"))).lines)
    }

    @Test fun `a single alert reads singular`() {
        assertEquals("Builder · 1 update", DigestPreview.of(listOf(line("Builder", "done"))).title)
    }
}
