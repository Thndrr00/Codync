package com.codync.android

import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.design.*
import kotlinx.coroutines.launch

/** The saved-reply variables the host fills, named once under the list so a person knows what they can type. */
private const val SAVED_REPLY_VARIABLES = "{{bot}}, {{computer}}, {{date}}, {{time}}, {{datetime}}"

@Composable internal fun SavedRepliesSheet(store: AppStore, botId: String, draft: String, insert: (String) -> Unit, close: () -> Unit) {
    val model = remember(store, botId) { SavedRepliesModel(store, botId) }
    val scope = rememberCoroutineScope()
    var query by remember { mutableStateOf("") }
    var name by remember { mutableStateOf("") }
    var text by remember { mutableStateOf(if (draft.startsWith("/")) "" else draft) }
    var global by remember { mutableStateOf(false) }
    var editing by remember { mutableStateOf<String?>(null) }
    var preview by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(model) { model.request() }
    // The reply goes in with its variables filled; if the host can't, the text goes in as saved.
    fun insertExpanded(raw: String) {
        scope.launch { insert(model.expand(raw) ?: raw); close() }
    }
    fun showPreview(raw: String) {
        scope.launch { preview = model.expand(raw) ?: raw }
    }
    Column {
        ModalHeader("Saved replies")
        CardForm {
            CardSection {
                row { SearchField(query, { query = it }, prompt = "Search saved replies") }
                row { Text("Variables: $SAVED_REPLY_VARIABLES", style = Type.caption2, color = Palette.tertiary) }
                if (model.busy) row { Text(tr("Loading…"), color = Palette.secondary) }
                model.error?.let { error -> row { Text(error, color = Palette.danger) }; row { SecondaryButton("Retry") { scope.launch { model.request() } } } }
                if (!model.busy && model.error == null && model.replies.isEmpty()) row { Text(tr("No saved replies yet. Save text, a prompt, or code below."), color = Palette.secondary) }
                for (reply in model.replies.filter { it.name.contains(query, true) || it.text.contains(query, true) }) row {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        SecondaryButton(reply.name + " · " + tr(if (reply.botId == null) "Global" else "This bot"), Modifier.weight(1f), enabled = !model.busy) { insertExpanded(reply.text) }
                        IconButton("Preview", "eye", enabled = !model.busy, action = { showPreview(reply.text) })
                        IconButton("Edit", "pencil", enabled = !model.busy, action = { editing = reply.id; name = reply.name; text = reply.text; global = reply.botId == null; preview = null })
                        IconButton("Delete", "trash", enabled = !model.busy, action = { scope.launch { model.request("deleteReply", mapOf("id" to reply.id)) } })
                    }
                }
            }
            preview?.let { expanded ->
                CardSection("Preview") {
                    row { Text(expanded, style = Type.body, color = Palette.text) }
                    row { Text("Variables: $SAVED_REPLY_VARIABLES", style = Type.caption, color = Palette.secondary) }
                    row { SecondaryButton("Close preview") { preview = null } }
                }
            }
            CardSection(if (editing == null) "Save reply" else "Edit reply") {
                row { PlainTextField(name, { name = it }, prompt = "Reply name") }
                row { PlainTextField(text, { text = it }, prompt = "Reply text", singleLine = false) }
                row { SecondaryButton(if (global) "Scope: Global" else "Scope: This bot") { global = !global } }
                row { SecondaryButton("Preview") { showPreview(text) } }                row { PrimaryButton(if (editing == null) "Save reply" else "Update reply", enabled = !model.busy && name.isNotBlank() && text.isNotBlank()) {
                    scope.launch {
                        val fields = mutableMapOf("name" to name, "text" to text, "scope" to if (global) "global" else "bot")
                        editing?.let { fields["id"] = it }
                        if (model.request("saveReply", fields)) { editing = null; name = ""; text = ""; preview = null }
                    }
                } }
                if (editing != null) row { SecondaryButton("Cancel edit") { editing = null; name = ""; text = ""; preview = null } }
            }
        }
    }
}
