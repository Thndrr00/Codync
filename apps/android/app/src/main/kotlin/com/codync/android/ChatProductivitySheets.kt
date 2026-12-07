package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.core.Entry
import com.codync.android.core.MessageVersion
import com.codync.android.core.PromptPreview
import com.codync.android.core.PromptTemplate
import com.codync.android.core.promptVariables
import com.codync.android.design.*
import com.kyant.shapes.RoundedRectangle
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/**
 * The prompt templates of this bot's project (iOS `PromptTemplatesView`): a saved prompt with `{{variables}}` the host
 * fills and the ones the person types. Picking one fills it, `previewPromptTemplate` checks the required variables, and only
 * a ready prompt reaches the composer.
 */
@Composable internal fun PromptTemplatesSheet(store: AppStore, botId: String, insert: (String) -> Unit, close: () -> Unit) {
    val scope = rememberCoroutineScope()
    var templates by remember(botId) { mutableStateOf<List<PromptTemplate>?>(null) }
    var error by remember(botId) { mutableStateOf<String?>(null) }
    var picking by remember(botId) { mutableStateOf<PromptTemplate?>(null) }
    var values by remember(botId) { mutableStateOf<Map<String, String>>(emptyMap()) }
    var preview by remember(botId) { mutableStateOf<PromptPreview?>(null) }
    var name by remember(botId) { mutableStateOf("") }
    var text by remember(botId) { mutableStateOf("") }
    var editing by remember(botId) { mutableStateOf<PromptTemplate?>(null) }
    var busy by remember(botId) { mutableStateOf(false) }

    suspend fun load() {
        try {
            templates = store.promptTemplates(botId)
            error = null
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = "Couldn't load the project's prompts: ${failure.message}"
        }
    }
    LaunchedEffect(botId) { load() }

    fun run(template: PromptTemplate) {
        scope.launch {
            try {
                preview = store.previewPromptTemplate(botId, template.id, values)
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                error = failure.message
            }
        }
    }

    CodyncSheet(true, close, detents = setOf(SheetDetent.Expanded)) {
        Column {
            ModalHeader("Project prompts")
            CardForm {
                error?.let { failure -> CardSection { row { Text(failure, color = Palette.danger) } } }
                val list = templates
                if (list != null && list.isEmpty()) {
                    CardSection { row { Text("No prompt templates yet. Save one below.", color = Palette.secondary) } }
                }
                if (list != null && list.isNotEmpty()) {
                    CardSection("This project's prompts") {
                        for (template in list) row {
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                SecondaryButton(template.name, Modifier.weight(1f)) {
                                    picking = template; values = emptyMap(); run(template)
                                }
                                IconButton("Edit", "pencil") { editing = template; name = template.name; text = template.text }
                                IconButton("Delete", "trash") {
                                    scope.launch {
                                        try {
                                            store.deletePromptTemplate(botId, template.id)
                                            if (picking?.id == template.id) { picking = null; preview = null }
                                            load()
                                        } catch (cancelled: CancellationException) {
                                            throw cancelled
                                        } catch (failure: Exception) {
                                            error = failure.message
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                picking?.let { template ->
                    CardSection(template.name) {
                        for (variable in template.variables) row {
                            Column(Modifier.fillMaxWidth()) {
                                Text(variable.name + if (variable.required) "" else " (optional)", style = Type.caption, color = Palette.secondary)
                                PlainTextField(values[variable.name].orEmpty(), { next ->
                                    values = values + (variable.name to next); run(template)
                                }, prompt = variable.description.ifEmpty { variable.name }, singleLine = true)
                            }
                        }
                        preview?.let { shown ->
                            row {
                                Text(if (shown.missing.isEmpty()) "Preview" else "Still needed: ${shown.missing.joinToString(", ")}",
                                    style = Type.caption, color = Palette.tertiary)
                            }
                            row {
                                Text(shown.text, style = Type.footnote, color = Palette.text,
                                    modifier = Modifier.fillMaxWidth().background(Palette.surface, RoundedRectangle(10.dp)).padding(8.dp))
                            }
                            row {
                                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                                    PrimaryButton({ insert(shown.text); close() }, enabled = shown.valid) { Text("Use prompt") }
                                    SecondaryButton("Cancel") { picking = null; preview = null }
                                }
                            }
                        }
                    }
                }
                CardSection(if (editing == null) "New template" else "Edit template") {
                    row { PlainTextField(name, { name = it }, prompt = "Template name", singleLine = true) }
                    row { PlainTextField(text, { text = it }, prompt = "For example: Review {{file}} for {{goal}}") }
                    row { Text("Variables: ${promptVariables(text).joinToString(", ").ifEmpty { "none" }}", style = Type.caption, color = Palette.tertiary) }
                    row {
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            PrimaryButton({
                                scope.launch {
                                    busy = true
                                    try {
                                        store.savePromptTemplate(botId, editing?.id, name, text)
                                        editing = null; name = ""; text = ""; load()
                                    } catch (cancelled: CancellationException) {
                                        throw cancelled
                                    } catch (failure: Exception) {
                                        error = failure.message
                                    } finally {
                                        busy = false
                                    }
                                }
                            }, enabled = !busy && name.isNotBlank() && text.isNotBlank()) {
                                Text(if (editing == null) "Save template" else "Update template")
                            }
                            if (editing != null) SecondaryButton("Cancel edit") { editing = null; name = ""; text = "" }
                        }
                    }
                }
            }
        }
    }
}

/** Editing one of the user's own messages, with every earlier version kept (iOS `EditMessageView`). */
@Composable internal fun EditMessageSheet(store: AppStore, entry: Entry, close: () -> Unit) {
    val scope = rememberCoroutineScope()
    var text by remember(entry.id) { mutableStateOf(entry.text) }
    var versions by remember(entry.id) { mutableStateOf<List<MessageVersion>>(emptyList()) }
    var current by remember(entry.id) { mutableStateOf(1) }
    var diff by remember(entry.id) { mutableStateOf<Pair<Pair<Int, Int>, String>?>(null) }
    var error by remember(entry.id) { mutableStateOf<String?>(null) }
    var busy by remember(entry.id) { mutableStateOf(false) }

    LaunchedEffect(entry.id) {
        try {
            val answer = store.messageEdits(entry.botId, entry.id)
            versions = answer.versions
            current = answer.current
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = failure.message
        }
    }
    CodyncSheet(true, close, detents = setOf(SheetDetent.Expanded)) {
        Column {
            ModalHeader("Edit message")
            CardForm {
                CardSection {
                    row { PlainTextField(text, { text = it }, prompt = "Message text") }
                    entry.editedFrom?.let { answered -> row { Text("The bot answered: $answered", style = Type.caption, color = Palette.tertiary) } }
                    error?.let { failure -> row { Text(failure, color = Palette.danger) } }
                    row {
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            PrimaryButton({
                                scope.launch {
                                    busy = true
                                    try {
                                        store.editMessage(entry.botId, entry.id, text); close()
                                    } catch (cancelled: CancellationException) {
                                        throw cancelled
                                    } catch (failure: Exception) {
                                        error = failure.message
                                    } finally {
                                        busy = false
                                    }
                                }
                            }, enabled = !busy && text.isNotBlank() && text != entry.text) { Text("Save") }
                            SecondaryButton("Cancel") { close() }
                        }
                    }
                }
                CardSection("History") {
                    if (versions.size <= 1) row {
                        Text("No earlier versions yet.", style = Type.footnote, color = Palette.secondary)
                    }
                    for (version in versions) row {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Version ${version.version}${if (version.current) " · current" else ""} · ${version.chars} characters",
                                Modifier.weight(1f), style = Type.footnote, color = Palette.text)
                            if (!version.current) {
                                SecondaryButton("Compare") {
                                    scope.launch {
                                        try {
                                            diff = (version.version to current) to
                                                store.messageEditDiff(entry.botId, entry.id, version.version, current)
                                        } catch (cancelled: CancellationException) {
                                            throw cancelled
                                        } catch (failure: Exception) {
                                            error = failure.message
                                        }
                                    }
                                }
                                SecondaryButton("Restore", enabled = !busy) {
                                    scope.launch {
                                        busy = true
                                        try {
                                            store.restoreMessage(entry.botId, entry.id, version.version); close()
                                        } catch (cancelled: CancellationException) {
                                            throw cancelled
                                        } catch (failure: Exception) {
                                            error = failure.message
                                        } finally {
                                            busy = false
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                diff?.let { (range, shown) ->
                    CardSection("Versions ${range.first} → ${range.second}") {
                        row {
                            Text(shown.ifEmpty { "No line changed." }, style = Type.footnote.monospaced, color = Palette.text,
                                modifier = Modifier.fillMaxWidth().heightIn(max = 240.dp)
                                    .background(Palette.surface, RoundedRectangle(10.dp)).padding(10.dp))
                        }
                    }
                }
            }
        }
    }
}

/** Answers a message in a thread of its own (iOS `ThreadReplyView`): the main chat keeps one line; one alert when it closes. */
@Composable internal fun ThreadReplySheet(store: AppStore, entry: Entry, close: () -> Unit, onOpened: (String) -> Unit) {
    val scope = rememberCoroutineScope()
    var text by remember(entry.id) { mutableStateOf("") }
    var error by remember(entry.id) { mutableStateOf<String?>(null) }
    var busy by remember(entry.id) { mutableStateOf(false) }
    CodyncSheet(true, close, detents = setOf(SheetDetent.Medium)) {
        Column {
            ModalHeader("Reply in a thread")
            CardForm {
                CardSection {
                    row { Text(entry.quotePreview, style = Type.caption, color = Palette.secondary) }
                    row { PlainTextField(text, { text = it }, prompt = "Write the reply…") }
                    error?.let { failure -> row { Text(failure, color = Palette.danger) } }
                    row {
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            PrimaryButton({
                                scope.launch {
                                    busy = true
                                    try {
                                        onOpened(store.replyInThread(entry.botId, entry.id, text.trim()).threadId); close()
                                    } catch (cancelled: CancellationException) {
                                        throw cancelled
                                    } catch (failure: Exception) {
                                        error = failure.message
                                    } finally {
                                        busy = false
                                    }
                                }
                            }, enabled = !busy && text.isNotBlank()) { Text("Reply in thread") }
                            SecondaryButton("Cancel") { close() }
                        }
                    }
                }
            }
        }
    }
}
