package com.codync.android

import androidx.compose.foundation.layout.*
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

/** The conversation's turn map, compact on the phone. */
@Composable internal fun ConversationOutlineSheet(bot: Bot, thread: String?, store: AppStore, close: () -> Unit) {
    var outline by remember { mutableStateOf<ConversationOutline?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var filter by remember { mutableStateOf("all") }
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
    Column(Modifier.fillMaxSize()) {
        ModalHeader("Conversation outline")
        CardForm {
            outline?.let { value ->
                row {
                    Text("${value.totals.turns} turns", style = Type.caption, color = Palette.secondary)
                    Text(outlineDuration(value.totals.durationMs), style = Type.caption, color = Palette.secondary)
                    Text("${value.totals.tools} tools", style = Type.caption, color = Palette.secondary)
                    if (value.totals.errors > 0) Text("${value.totals.errors} errors", style = Type.caption, color = Palette.danger)
                }
            }
            row {
                for (option in listOf("all" to "All", "tools" to "Tools", "artifacts" to "Artifacts", "errors" to "Errors")) {
                    if (filter == option.first) PrimaryButton(option.second) { filter = option.first }
                    else SecondaryButton(option.second) { filter = option.first }
                }
            }
            error?.let { message -> row { Text(message, style = Type.caption, color = Palette.danger) } }
            val turns = (outline?.turns ?: emptyList()).filter { turn ->
                when (filter) {
                    "tools" -> turn.tools.isNotEmpty()
                    "artifacts" -> turn.artifacts.isNotEmpty()
                    "errors" -> turn.errors.isNotEmpty()
                    else -> true
                }
            }
            if (outline == null && error == null) row { Text("Mapping the conversation…", style = Type.subheadline, color = Palette.secondary) }
            else if (turns.isEmpty()) row { Text("No turns match this filter.", style = Type.subheadline, color = Palette.secondary) }
            else {
                CardSection {
                    for (turn in turns) row {
                        Column(Modifier.fillMaxWidth().padding(vertical = 4.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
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
            row { SecondaryButton("Close") { close() } }
        }
    }
}
