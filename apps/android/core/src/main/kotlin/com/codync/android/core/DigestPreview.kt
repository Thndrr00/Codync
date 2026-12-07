package com.codync.android.core

/**
 * What a daily summary would say for the alerts it holds, built the same way the host
 * does in `sync::notifications::digest_summary`, so the phone's preview matches the push.
 */
object DigestPreview {
    /** The most lines a summary carries, as the host keeps. */
    const val MAX_LINES = 3
    /** The most bots a title names before it says "your bots", as the host does. */
    const val MAX_BOTS = 3

    data class Preview(val title: String, val lines: List<String>)

    /** `items` are the host's held alerts, oldest first; the preview keeps the newest lines. */
    fun of(items: List<DigestLine>): Preview {
        if (items.isEmpty()) return Preview("", emptyList())
        val named = items.map { it.botName }.distinct().take(MAX_BOTS)
        val count = items.size
        val title = if (named.size == 1) "${named.first()} · $count ${if (count == 1) "update" else "updates"}"
            else "$count ${if (count == 1) "update" else "updates"} from your bots"
        val lines = items.asReversed().take(MAX_LINES).map { if (it.body.isEmpty()) "${it.botName}: ${it.title}" else it.body }
        return Preview(title, lines)
    }
}

/** The parts of a held alert a summary shows. */
data class DigestLine(val botName: String, val title: String, val body: String)
