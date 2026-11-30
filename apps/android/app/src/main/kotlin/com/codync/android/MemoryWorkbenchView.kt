package com.codync.android

import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.core.MemoryWorkbenchAction
import com.codync.android.design.*
import kotlinx.coroutines.launch

@Composable internal fun MemoryWorkbenchView(botId: String, store: AppStore, rev: Long?) {
    val model = remember(botId) { MemoryWorkbenchModel(botId, store) }
    val scope = rememberCoroutineScope()
    var sectionId by remember(botId) { mutableStateOf("graph") }
    var nodeId by remember(botId) { mutableStateOf("") }
    var expanded by remember { mutableStateOf(false) }
    var action by remember(botId) { mutableStateOf<MemoryWorkbenchAction?>(null) }
    var arguments by remember(botId) { mutableStateOf<Map<String, String>>(emptyMap()) }
    var confirming by remember { mutableStateOf(false) }
    LaunchedEffect(botId, rev) { model.load() }
    fun open(value: MemoryWorkbenchAction) { action = value; arguments = value.initialArguments(); confirming = false }
    Column(Modifier.animateContentSize(Motion.layoutSize), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        SecondaryButton("Refresh", enabled = !model.busy) { scope.launch { model.load() } }
        model.error?.let { Text(it, style = Type.body, color = Palette.danger) }
        val view = model.view
        if (view == null && model.error == null) Text(tr("Loading memory tools…"), color = Palette.secondary)
        if (view != null) {
            ChoicePicker(sectionId, view.sections.map { it.id to it.title }, { sectionId = it; nodeId = ""; expanded = false }, label = "Memory tools")
            val section = view.sections.firstOrNull { it.id == sectionId } ?: view.sections.firstOrNull()
            if (section != null) {
                Text(tr(section.detail), style = Type.footnote, color = Palette.secondary)
                section.actions.forEach { value -> SecondaryButton(value.label, enabled = !model.busy && action == null) { open(value) } }
                if (section.items.isEmpty()) Text(tr("Nothing here yet."), color = Palette.secondary)
                else {
                    val node = section.items.firstOrNull { it.id == nodeId } ?: section.items.first()
                    ChoicePicker(node.id, section.items.map { it.id to it.title }, { nodeId = it; expanded = false }, label = section.title)
                    Text(node.title, style = Type.body.semibold, color = Palette.text)
                    Text(node.detail, style = Type.footnote, color = Palette.secondary)
                    node.links.forEach { link -> SecondaryButton(link.label) { nodeId = link.id; expanded = false } }
                    SecondaryButton(if (expanded) "Hide contents and history" else "Contents and history") { expanded = !expanded }
                    if (expanded) SelectionContainer { Text(node.text, style = Type.body, color = Palette.text) }
                    node.actions.forEach { value -> SecondaryButton(value.label, enabled = !model.busy && action == null) { open(value) } }
                }
            }
        }
        action?.let { current ->
            Text(tr(current.label), style = Type.body.semibold, color = Palette.text)
            current.fields.forEach { field ->
                Text(tr(field.label), style = Type.footnote, color = Palette.secondary)
                if (field.options.isNotEmpty()) ChoicePicker(arguments[field.key].orEmpty(), field.options.map { it.id to it.label }, {
                    arguments = arguments + (field.key to it); confirming = false
                }, label = field.label)
                else FieldBox(arguments[field.key].orEmpty(), { arguments = arguments + (field.key to it); confirming = false },
                    field.label, if (field.multiline) 6 else 1, if (field.multiline) 20 else 1)
            }
            if (confirming) Text(tr(current.confirmation), style = Type.body, color = Palette.danger)
            PrimaryButton(if (model.busy) "Saving…" else if (confirming) "Confirm change" else "Apply", enabled = !model.busy) {
                if (current.confirmation.isNotEmpty() && !confirming) confirming = true
                else scope.launch { if (model.act(current, arguments, confirming)) { action = null; confirming = false } }
            }
            SecondaryButton("Cancel", enabled = !model.busy) { action = null; confirming = false }
        }
    }
}
