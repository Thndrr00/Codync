package com.codync.android.core

import kotlinx.serialization.json.*
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SharedDesignProjectTest {
    private fun answer(json: String) = SharedDesignProject.list(WireJson.parseToJsonElement(json))

    @Test fun `a shared project names its folder, its readers and what it holds`() {
        val projects = answer(
            """
            {"projects":[
              {"id":"acme-1a2b3c4d","name":"Acme site","path":"/Users/me/acme",
               "members":[{"id":"b1","name":"Mika"}],"artifactCount":4}
            ]}
            """,
        )
        assertEquals(1, projects.size)
        val project = projects.single()
        assertEquals("Acme site", project.name)
        assertEquals("/Users/me/acme", project.path)
        assertTrue(project.hasMember("b1"))
        assertFalse(project.hasMember("b2"))
        assertEquals("Mika", project.membersLine)
        assertEquals("4 artifacts", project.artifactsLine)
    }

    @Test fun `a project shared with nobody, or an answer this app does not know, is empty`() {
        assertTrue(answer("""{"projects":"soon"}""").isEmpty())
        assertTrue(answer("""[]""").isEmpty())
        val bare = answer("""{"projects":[{"id":"p1"}]}""").single()
        assertEquals("p1", bare.name)
        assertEquals("", bare.path)
        assertEquals("Shared with nobody yet", bare.membersLine)
        assertEquals("0 artifacts", bare.artifactsLine)
    }
}
