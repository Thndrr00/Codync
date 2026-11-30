package com.codync.android.core

/**
 * A message that waits on this phone behind an earlier one in its lane that did not go
 * (OpenBot triage-17727). Until that message is retried or dismissed, the later one stays held
 * so the person's messages never overtake each other in the chat.
 */
fun heldByUnsent(send: PendingSend, pending: List<PendingSend>): Boolean {
    if (send.status != SendStatus.Waiting && send.status != SendStatus.Held) return false
    return pending.any { earlier ->
        earlier.botId == send.botId && earlier.threadId == send.threadId && earlier.call == send.call &&
            earlier.createdAt < send.createdAt && earlier.status == SendStatus.Failed
    }
}

/** [send] and the pending messages after it in the same lane, oldest first. */
fun waitingBehind(send: PendingSend, pending: List<PendingSend>): List<PendingSend> =
    pending.filter {
        it.botId == send.botId && it.threadId == send.threadId && it.call == send.call && it.createdAt > send.createdAt
    }.sortedBy(PendingSend::createdAt)
