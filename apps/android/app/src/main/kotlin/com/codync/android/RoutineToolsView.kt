package com.codync.android

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.*
import java.io.File

/**
 * The host's routine tools (iOS `RoutineToolsView`): load planner, pipelines, webhook inspector,
 * templates and run comparison. A card's `pre` file (a run export) is saved through the system
 * share sheet; a card whose action opens Extensions asks the app for that tab.
 */
@Composable internal fun RoutineToolsView(bot: String, store: AppStore, online: Boolean, openExtensions: () -> Unit = {}) {
    var data by remember(bot) { mutableStateOf<RoutineTools?>(null) }
    var error by remember(bot) { mutableStateOf<String?>(null) }
    var busy by remember(bot) { mutableStateOf(false) }
    var exportError by remember(bot) { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    fun exportFile(card: RoutineToolCard) {
        val name = card.filename ?: return
        scope.launch {
            try {
                val folder = withContext(Dispatchers.IO) { store.attachments.shareFolder().apply { mkdirs() } }
                val file = File(folder, AttachmentFiles.cleanName(name))
                withContext(Dispatchers.IO) { file.writeText(card.detail) }
                // The system chooser saves or sends the file; the host's own copy stays on disk.
                store.attachments.open(file, file.name)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                exportError = e.message ?: "Could not write the file."
            }
        }
    }
    fun perform(action: String = "load", values: JsonObject = JsonObject(emptyMap())) {
        if (busy || !online) return
        if (action == "openMarketplace") {
            openExtensions()
            return
        }
        busy = true
        scope.launch {
            try {
                data = store.routineTools(bot, action, values)
                error = null
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                error = e.message ?: "Could not load routine tools"
            } finally {
                busy = false
            }
        }
    }
    LaunchedEffect(bot, online) { if (online) perform() }
    Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            SecondaryButton("Refresh routine tools", enabled = online && !busy) { perform() }
            // A file the page made (a run export): the system chooser saves or sends it.
            data?.cards?.firstOrNull { it.pre && it.filename != null }?.let { card ->
                val name = card.filename ?: return@let
                SecondaryButton("Save $name", enabled = !busy) { exportFile(card) }
            }
        }
        if (!online) Text(tr("Offline. Reconnect to use routine tools."), color = Palette.secondary)
        exportError?.let { Text(it, color = Palette.danger) }
        error?.let {
            Text(it, color = Palette.danger)
            Text(tr("Refresh to retry. An older host may need an update."), color = Palette.secondary)
        }
        if (busy) Text(tr("Loading routine tools…"), color = Palette.secondary)
        for ((index, card) in data?.cards.orEmpty().withIndex()) {
            key(index, card.title, card.detail) { RoutineToolCardView(card, online && !busy) { name, values -> perform(name, values) } }
        }
    }
}

@Composable private fun RoutineToolCardView(card: RoutineToolCard, enabled: Boolean, perform: (String, JsonObject) -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        if (card.warn) {
            // A card that asks before it acts: its heading carries the warning color.
            Text(card.title, Modifier.semantics { heading() }, style = Type.system(15f).semibold, color = Palette.danger)
        } else {
            SectionHeading(card.title)
        }
        if (card.pre) {
            // A file kept whole: scrolls on its own so the page stays arm's length.
            SelectionContainer {
                Text(card.detail, style = Type.caption.monospaced, color = Palette.text,
                    modifier = Modifier.fillMaxWidth().heightIn(max = 220.dp).verticalScroll(rememberScrollState()))
            }
        } else if (card.diff) {
            // A run comparison: added and removed reply lines keep the colors used by code diffs.
            Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                for (line in card.detail.lines()) {
                    Text(
                        line.ifEmpty { " " },
                        style = Type.caption.monospaced,
                        color = when {
                            line.startsWith("+") -> Palette.added
                            line.startsWith("−") -> Palette.removed
                            else -> Palette.text
                        },
                    )
                }
            }
        } else {
            SelectionContainer { Text(card.detail, color = Palette.text) }
        }
        if (card.columns.isNotEmpty()) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                for ((index, column) in card.columns.withIndex()) {
                    key(index, column.title) {
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            SectionHeading(column.title)
                            SelectionContainer { Text(column.detail, color = Palette.text) }
                        }
                    }
                }
            }
        }
        for ((index, action) in card.actions.withIndex()) {
            key(index, action.name, action.label) { RoutineToolForm(action, enabled, perform) }
        }
    }
}

@Composable private fun RoutineToolForm(action: RoutineToolAction, enabled: Boolean, perform: (String, JsonObject) -> Unit) {
    var draft by remember(action) { mutableStateOf<Map<String, String>>(emptyMap()) }
    fun value(field: RoutineToolField) = draft[field.key] ?: field.value.ifEmpty { field.options.firstOrNull()?.value.orEmpty() }
    fun values(overrides: Map<String, String> = emptyMap()): JsonObject = JsonObject(
        action.values + action.fields.associate { field ->
            field.key to JsonPrimitive(overrides[field.key] ?: value(field))
        },
    )
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        for (field in action.fields) {
            Field(field.label) {
                if (field.options.isEmpty()) {
                    FieldBox(value(field), { draft = draft + (field.key to it) }, "",
                        // A template search sends on its button, like an install: no keyboard action
                        // would know which of the two it is.
                        capitalize = false)
                } else {
                    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        ChoicePicker(
                            selection = value(field),
                            options = field.options.map { it.value to it.label },
                            select = { chosen ->
                                draft = draft + (field.key to chosen)
                                if (action.submitOnChange) perform(action.name, values(mapOf(field.key to chosen)))
                            },
                            enabled = enabled,
                            fill = Palette.surface,
                        )
                    }
                }
            }
        }
        if (!action.submitOnChange) {
            SecondaryButton(action.label, enabled = enabled) { perform(action.name, values()) }
        }
    }
}
