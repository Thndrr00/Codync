package com.codync.android

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import com.codync.android.design.*
import kotlinx.coroutines.delay

/** The command palette: search everything on this computer and run the row's action. */
@Composable internal fun CommandPalette(state: AppState, store: AppStore, onDismiss: () -> Unit) {
    val context = LocalContext.current
    var query by rememberSaveable(state.contextId) { mutableStateOf("") }
    var answer by remember(state.contextId) { mutableStateOf<GlobalSearchAnswer?>(null) }
    var loading by remember { mutableStateOf(false) }
    LaunchedEffect(query) {
        loading = true
        delay(300)
        answer = store.globalSearch(query)
        loading = false
    }
    Column(Modifier.fillMaxWidth().padding(bottom = 16.dp)) {
        ModalHeader("Search everything")
        SearchField(query, { query = it }, Modifier.padding(horizontal = 16.dp), prompt = "Search everything")
        if (query.isBlank() && answer == null) {
            Text("Bots, messages, artifacts, files, routines and settings.", Modifier.padding(24.dp),
                style = Type.callout, color = Palette.secondary)
            return@Column
        }
        if (loading && answer == null) {
            Text("Searching…", Modifier.padding(24.dp), style = Type.callout, color = Palette.secondary)
            return@Column
        }
        val results = answer
        val rows = results?.let(::searchRows) ?: emptyList()
        LazyColumn(Modifier.fillMaxWidth()) {
            if (rows.isEmpty()) item { Text("Nothing matches", Modifier.padding(24.dp), style = Type.callout, color = Palette.secondary) }
            items(rows, key = { it.id }) { row ->
                Row(Modifier.fillMaxWidth().clickable {
                    store.runSearchAction(row.action, context)
                    onDismiss()
                }.padding(horizontal = 16.dp, vertical = 10.dp), verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    Symbol(row.icon, size = 20.dp, tint = Palette.secondary)
                    Column(Modifier.weight(1f)) {
                        Text(row.title, style = Type.body, color = Palette.text, maxLines = 1)
                        if (row.subtitle.isNotEmpty()) Text(row.subtitle, style = Type.caption, color = Palette.secondary, maxLines = 1)
                    }
                }
            }
        }
    }
}

private data class PaletteRow(val id: String, val icon: String, val title: String, val subtitle: String, val action: SearchAction)

private fun searchRows(answer: GlobalSearchAnswer): List<PaletteRow> = buildList {
    answer.bots.forEach { add(PaletteRow("bot:${it.id}", "bubble.left", it.name, it.description.ifEmpty { "Bot" }, it.action)) }
    answer.messages.forEach { add(PaletteRow("message:${it.id}", "text.bubble", it.text, it.botName, it.action)) }
    answer.artifacts.forEach { add(PaletteRow("artifact:${it.id}", "doc.richtext", it.title, "Artifact · ${it.botName}", it.action)) }
    answer.files.forEach { add(PaletteRow("file:${it.path}", "doc", it.name, it.path, it.action)) }
    answer.routines.forEach { add(PaletteRow("routine:${it.id}", "clock.arrow.circlepath", it.name, "Routine · ${it.botName}", it.action)) }
    answer.settings.forEach { add(PaletteRow("setting:${it.id}", "gearshape", it.label, it.detail, it.action)) }
}

/** Opens the chat a result belongs to; artifacts, messages and routines open where they live. */
internal fun AppStore.clearFocusEntry() = mutableState.update { it.copy(focusEntry = null) }
internal fun AppStore.clearOpenRoutine() = mutableState.update { it.copy(openRoutine = null) }

/** A message the chat should place in view, as the command palette and the outline do; the chat clears it. */
internal fun AppStore.focusEntry(entryId: String) = mutableState.update { it.copy(focusEntry = entryId) }

internal fun AppStore.runSearchAction(action: SearchAction, context: Context) {
    if (action.kind == "openSettings") {
        mutableState.update {
            it.copy(error = null, selectedBot = null, thread = null, removedComputer = false,
                navigationRequest = it.navigationRequest + 1, navigationPage = LinkPage.Settings)
        }
        return
    }
    if (action.kind == "openFile") {
        action.path?.let { path ->
            context.getSystemService(ClipboardManager::class.java)?.setPrimaryClip(ClipData.newPlainText("Path", path))
            mutableState.update { it.copy(error = "Path copied: $path") }
        }
        return
    }
    val botId = action.botId ?: return
    openBot(botId)
    when (action.kind) {
        "openArtifact" -> if (action.artifactId != null) {
            mutableState.update { it.copy(openArtifact = OpenArtifact(botId, action.artifactId, "", null)) }
        }
        "openMessage" -> if (action.entryId != null) mutableState.update { it.copy(focusEntry = action.entryId) }
        "openRoutine" -> if (action.routineId != null) {
            mutableState.update { it.copy(openRoutine = OpenRoutine(botId, action.routineId)) }
        }
        else -> Unit
    }
}
