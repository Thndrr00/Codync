package com.codync.android

import android.content.Context
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive

/**
 * Which chat and turn the app was last on, kept only so a crash written down for the next launch joins
 * the error to them (iOS `CrashContext`). Identifiers only: never a message, a bot name or a prompt.
 */
internal object CrashContext {
    private const val PREFS = "crash.context"
    private const val BOT = "bot"
    private const val ENTRY = "entry"
    private const val TURN = "turn"

    fun remember(context: Context, botId: String, entryId: String, turn: Long) {
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
            .putString(BOT, botId)
            .putString(ENTRY, entryId)
            .putLong(TURN, turn)
            .apply()
    }

    /** The identifiers for a crash event; empty when the app never showed a turn. */
    fun properties(context: Context): Map<String, JsonElement> {
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val bot = prefs.getString(BOT, null).orEmpty()
        val entry = prefs.getString(ENTRY, null).orEmpty()
        if (bot.isEmpty() || entry.isEmpty()) return emptyMap()
        return mapOf(
            "bot_id" to JsonPrimitive(bot),
            "entry_id" to JsonPrimitive(entry),
            "turn" to JsonPrimitive(prefs.getLong(TURN, 0).toString()),
        )
    }
}
