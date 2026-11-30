package com.codync.android.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SendOrderTest {
    private fun send(nonce: String, at: Long, status: SendStatus, bot: String = "bot", thread: String? = null,
        call: String? = null) = PendingSend(nonce, bot, nonce, at, status, threadId = thread, call = call)

    @Test fun `a message waits behind an earlier one that did not go`() {
        val failed = send("failed", 1, SendStatus.Failed)
        val waiting = send("waiting", 2, SendStatus.Waiting)
        val held = send("held", 3, SendStatus.Held)
        assertEquals(listOf("waiting", "held"), listOf(waiting, held).filter { heldByUnsent(it, listOf(failed, waiting, held)) }
            .map { it.nonce })
        assertFalse(heldByUnsent(failed, listOf(failed, waiting)))
    }

    @Test fun `another chat or thread never holds this one`() {
        val failed = send("failed", 1, SendStatus.Failed)
        assertFalse(heldByUnsent(send("other-bot", 2, SendStatus.Waiting, bot = "elsewhere"), listOf(failed)))
        assertFalse(heldByUnsent(send("other-thread", 2, SendStatus.Waiting, thread = "doc:x"), listOf(failed)))
        assertTrue(heldByUnsent(send("same-thread", 2, SendStatus.Waiting, thread = "doc:x"),
            listOf(send("failed", 1, SendStatus.Failed, thread = "doc:x"))))
        // A call's failed message never holds a chat message, or the reverse.
        val call = send("call", 1, SendStatus.Failed, call = "call")
        assertTrue(heldByUnsent(send("in-call", 2, SendStatus.Waiting, call = "call"), listOf(call)))
        assertFalse(heldByUnsent(send("chat", 2, SendStatus.Waiting), listOf(call)))
    }

    @Test fun `only what comes after the unsent message waits`() {
        val failed = send("failed", 2, SendStatus.Failed)
        val before = send("before", 1, SendStatus.Waiting)
        val after = send("after", 3, SendStatus.Waiting)
        assertFalse(heldByUnsent(before, listOf(before, failed, after)))
        assertTrue(heldByUnsent(after, listOf(before, failed, after)))
        assertEquals(listOf("after"), waitingBehind(failed, listOf(before, failed, after)).map { it.nonce })
    }
}
