package com.codync.android

import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.*
import com.codync.android.design.*
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/** The conversation's turn map: a search narrows the turns, and a row jumps to it in the chat. */
@Composable internal fun ConversationOutlineSheet(bot: Bot, thread: String?, store: AppStore, close: () -> Unit) {
    var outline by remember { mutableStateOf<ConversationOutline?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var filter by remember { mutableStateOf("all") }
    var query by remember { mutableStateOf("") }
    LaunchedEffect(bot.id, thread) {
        try {
            outline = WireJson.decodeFromJsonElement(ConversationOutline.serializer(), store.hostCall("conversationOutline", buildJsonObject {
                put("botId", bot.id)
                thread?.let { put("threadId", it) }
            }))
            error = null
        } catch (failure: Exception) {
            error = "Couldn't map the conversation: ${failure.message}"
        }
    }
    val turns = (outline?.turns ?: emptyList()).filter { turn ->
        val byFilter = when (filter) {
            "tools" -> turn.tools.isNotEmpty()
            "artifacts" -> turn.artifacts.isNotEmpty()
            "approvals" -> turn.approvals > 0
            "errors" -> turn.errors.isNotEmpty()
            else -> true
        }
        byFilter && outlineMatches(turn, query)
    }
    Column(Modifier.fillMaxSize()) {
        ModalHeader("Conversation outline")
        CardForm {
            CardSection {
                outline?.let { value ->
                    row {
                        Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                            Text("${value.totals.turns} turns", style = Type.caption, color = Palette.secondary)
                            Text(outlineDuration(value.totals.durationMs), style = Type.caption, color = Palette.secondary)
                            Text("${value.totals.tools} tools", style = Type.caption, color = Palette.secondary)
                            if (value.totals.errors > 0) Text("${value.totals.errors} errors", style = Type.caption, color = Palette.danger)
                        }
                    }
                }
                row { SearchField(query, { query = it }, prompt = "Search turns, tools, artifacts and errors") }
                row {
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        for (option in listOf(
                            "all" to "All", "tools" to "Tools", "artifacts" to "Artifacts",
                            "approvals" to "Approvals", "errors" to "Errors",
                        )) {
                            if (filter == option.first) PrimaryButton(option.second) { filter = option.first }
                            else SecondaryButton(option.second) { filter = option.first }
                        }
                    }
                }
                error?.let { message -> row { Text(message, style = Type.caption, color = Palette.danger) } }
                if (outline == null && error == null) row { Text("Mapping the conversation…", style = Type.subheadline, color = Palette.secondary) }
            }
            if (outline != null && error == null) {
                if (turns.isEmpty()) {
                    val empty = if (query.isBlank()) "No turns match this filter." else "No turns match this search."
                    CardSection { row { Text(empty, style = Type.subheadline, color = Palette.secondary) } }
                } else {
                    CardSection {
                        for (turn in turns) row {
                            Column(Modifier.fillMaxWidth().padding(vertical = 4.dp).clickable {
                                // The chat places the turn's first entry; this sheet closes over it.
                                turn.entryId?.let { store.focusEntry(it) }
                                close()
                            }, verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    Symbol(if (turn.status == "error") "exclamationmark.triangle" else if (turn.status == "working") "circle.dotted" else "checkmark.circle",
                                        size = 13.dp, tint = if (turn.status == "error") Palette.danger else Palette.secondary)
                                    Spacer(Modifier.size(6.dp))
                                    Text(turn.title, Modifier.weight(1f), style = Type.subheadline.semibold, color = Palette.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                    Text(outlineDuration(turn.durationMs), style = Type.caption, color = Palette.tertiary)
                                }
                                Text(listOf("Turn ${turn.turn}", "${turn.tools.size} tools".takeIf { turn.tools.isNotEmpty() },
                                    "${turn.artifacts.size} artifacts".takeIf { turn.artifacts.isNotEmpty() },
                                    "${turn.approvals} approvals".takeIf { turn.approvals > 0 },
                                    "waiting on you".takeIf { turn.pendingApprovals > 0 }).filterNotNull().joinToString(" · "),
                                    style = Type.caption, color = Palette.secondary)
                                for (message in turn.errors) Text(message, style = Type.caption, color = Palette.danger)
                            }
                        }
                    }
                }
            }
            CardSection { row { SecondaryButton("Close") { close() } } }
        }
    }
}
