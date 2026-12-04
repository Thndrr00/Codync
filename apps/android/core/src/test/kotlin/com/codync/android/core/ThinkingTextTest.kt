package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Test

class ThinkingTextTest {
    @Test fun `thinking steps read without markdown marks and keep their lines`() {
        assertEquals("Checking files\nsrc/app.ts\nthe build", thinkingText("**Checking files**\n- `src/app.ts`\n- the build"))
        assertEquals("Read the log\nRetry", thinkingText("1. Read the log\n2. Retry"))
        assertEquals("quoted\nHeading", thinkingText("> quoted\n### Heading"))
        assertEquals("2 * 3 = 6, snake_case stays", thinkingText("2 * 3 = 6, snake_case stays"))
    }

    @Test fun `a thought with only a comment is not a step and the raw text stays for the trace title`() {
        assertEquals("", thinkingText("<!-- internal note -->"))
        assertEquals("", thinkingText("  \n\t"))
        assertEquals("Reads the file\n\nThen edits", thinkingText("Reads the file\n\n<!-- more? -->\nThen edits"))
        assertEquals("Reads\nThen edits", thinkingText("Reads\n<!-- one\ntwo -->\nThen edits"))
    }
}
