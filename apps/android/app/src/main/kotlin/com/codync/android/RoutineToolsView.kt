package com.codync.android

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import kotlinx.serialization.json.*

@Composable internal fun RoutineToolsView(bot: String, store: AppStore, online: Boolean) {
    var data by remember(bot) { mutableStateOf<RoutineTools?>(null) }
    var error by remember(bot) { mutableStateOf<String?>(null) }
    var busy by remember(bot) { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    fun perform(action: String = "load", values: JsonObject = JsonObject(emptyMap())) {
        if (busy || !online) return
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
        SecondaryButton("Refresh routine tools", enabled = online && !busy) { perform() }
        if (!online) Text(tr("Offline. Reconnect to use routine tools."), color = Palette.secondary)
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
        SectionHeading(card.title)
        if (card.diff) {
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
                    FieldBox(value(field), { draft = draft + (field.key to it) }, "", capitalize = false)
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
