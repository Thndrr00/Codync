package com.codync.android

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.util.UUID
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class LocalStoreAdoptTest {
    @Test fun `adopting a signed-out context moves its identity and rewrites draft paths`() {
        // The test APK's own context: never the installed app's local account.
        val context = InstrumentationRegistry.getInstrumentation().context
        val local = LocalStore(context, "local")
        local.erase()
        local.identity()
        val oldOutgoing = File(local.directory, "outgoing").apply { mkdirs() }
        File(oldOutgoing, "photo.jpg").writeBytes(byteArrayOf(1, 2, 3))
        File(local.directory, "drafts-test.json").writeText(
            """[{"botId":"bot","text":"hi","files":[{"path":"${File(oldOutgoing, "photo.jpg").absolutePath}","name":"photo.jpg","size":3}]}]""",
        )

        val account = LocalStore(context, "adopt-${UUID.randomUUID()}")
        val adoption = account.adopt(local)

        assertNotNull(adoption)
        assertNull("every file moved", adoption!!.warning)
        assertTrue("the identity moves with the pairings", account.hasIdentity())
        assertFalse("the signed-out context is erased", local.hasIdentity())
        val drafts = File(account.directory, "drafts-test.json").readText()
        assertTrue("the draft points at the account's outgoing folder", drafts.contains(File(account.directory, "outgoing").absolutePath))
        assertTrue("the attachment came along", File(account.directory, "outgoing/photo.jpg").isFile)
    }
}
