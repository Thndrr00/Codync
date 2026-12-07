package com.codync.android.core

/** The search the conversation outline uses on every client: a case-insensitive match in a turn's title, a tool's
 *  kind or title, an artifact's title or one of its errors. */
fun outlineMatches(turn: OutlineTurn, needle: String): Boolean {
    val query = needle.trim().lowercase()
    if (query.isEmpty()) return true
    if (turn.title.lowercase().contains(query)) return true
    if (turn.tools.any { it.kind.lowercase().contains(query) || it.title.lowercase().contains(query) }) return true
    if (turn.artifacts.any { it.title.lowercase().contains(query) }) return true
    return turn.errors.any { it.lowercase().contains(query) }
}
