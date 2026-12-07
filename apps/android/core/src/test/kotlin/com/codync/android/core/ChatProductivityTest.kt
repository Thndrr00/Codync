package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ChatProductivityTest {
    private val fast = HostSlashCommand("fast", "Fast mode", "", "builtin",
        listOf(SlashArgument("state", "on or off", false, listOf("on", "off"))))
    private val template = HostSlashCommand("template", "Prompt template", "", "builtin",
        listOf(SlashArgument("name", "a template", true, listOf("Review", "Ship"))))
    private val replies = HostSlashCommand("replies", "Saved replies", "", "builtin",
        listOf(SlashArgument("query", "part of a name", false, emptyList())))

    @Test fun `an argument completes with the host's own values`() {
        val catalog = listOf(fast, template, replies)
        assertNull(slashArgument(catalog, "/fast "))
        assertEquals(listOf("on", "off"), slashArgument(catalog, "/fast o")?.values)
        assertEquals(listOf("off"), slashArgument(catalog, "/fast of")?.values)
        assertEquals(listOf("Ship"), slashArgument(catalog, "/template s")?.values)
        assertNull(slashArgument(catalog, "/template"))
        assertNull(slashArgument(catalog, "/replies x"), "no listed values")
        assertNull(slashArgument(catalog, "/unknown x"))
        val pick = slashArgument(catalog, "/fast o")!!
        assertEquals("/fast off ", pick.completed("/fast o", "off"))
    }

    @Test fun `attachment limits name the first problem`() {
        val limits = AttachmentLimits(maxFileSize = 4L * 1024 * 1024, maxFiles = 2, maxTotal = 6L * 1024 * 1024)
        assertNull(limits.problem(listOf("a" to 10L)))
        assertEquals("a is larger than 4 MB.", limits.problem(listOf("a" to 5L * 1024 * 1024)))
        assertEquals("A message carries at most 2 files.", limits.problem(listOf("a" to 1L, "b" to 1L, "c" to 1L)))
        assertEquals("These files weigh more than 6 MB together.",
            limits.problem(listOf("a" to 4L * 1024 * 1024, "b" to 4L * 1024 * 1024)))
        assertEquals(20, AttachmentLimits.Standard.maxFiles)
    }

    @Test fun `a prompt's variables are the ones the host doesn't fill`() {
        assertEquals(listOf("file", "goal"), promptVariables("Review {{file}} for {{goal}} as {{bot}} on {{date}}"))
        assertEquals(listOf("file"), promptVariables("{{file}} then {{file}}"), "once each")
        assertEquals(emptyList<String>(), promptVariables("{{bot}} only"))
    }
}
