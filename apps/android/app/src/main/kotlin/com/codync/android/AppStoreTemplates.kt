package com.codync.android

import com.codync.android.core.*
import kotlinx.coroutines.flow.update

// Render templates: the computer lists them, and one starts a chat with its message already typed.

/** The templates the computer lists; none from an older host or one that can't be reached. */
suspend fun AppStore.designTemplates(): List<DesignTemplate> =
    runCatching { HostClient.designTemplates(ready()) }.getOrDefault(emptyList())

/** The bot a template's message goes to: the open one, else the first chat. */
internal fun AppState.templateBot(): Bot? =
    bots.firstOrNull { it.id == selectedBot } ?: bots.firstOrNull { it.kind != "group" && !it.hidden } ?: bots.firstOrNull()

/**
 * Starts a chat from [template]: its message goes into that bot's draft, after anything already typed, and its
 * chat opens. The user sends it.
 */
fun AppStore.useTemplate(template: DesignTemplate) {
    val bot = state.value.templateBot()
    if (bot == null) {
        mutableState.update { it.copy(error = "Add a bot to start from a template.") }
        return
    }
    val lane = ComposerDraft.lane(bot.id, null)
    val kept = state.value.drafts[lane]?.text.orEmpty().trimEnd()
    editDraft(bot.id, null, if (kept.isEmpty()) template.prompt else "$kept\n\n${template.prompt}")
    openBot(bot.id)
}
