package com.codync.android

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ArtifactFileNameTest {
    @Test fun `a shared artifact is its title as one html file of at most 200 bytes`() {
        assertEquals("Weekly report.html", artifactFileName("Weekly report"))
        assertEquals("Q3-Q4 plan.html", artifactFileName("Q3/Q4 plan"))
        val long = artifactFileName("週報".repeat(100))
        assertTrue(long.endsWith(".html") && long.toByteArray().size <= 200)
    }

    @Test fun `a rendered export keeps its title and takes the format's extension`() {
        assertEquals("Weekly report.pdf", artifactFileName("Weekly report", "pdf"))
        assertEquals("Q3-Q4 plan.png", artifactFileName("Q3/Q4 plan", "png"))
        val long = artifactFileName("週報".repeat(100), "pdf")
        assertTrue(long.endsWith(".pdf") && long.toByteArray().size <= 200)
    }
}
