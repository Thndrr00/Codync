package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.Artifact
import com.codync.android.core.ArtifactCollection
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/**
 * Picking the collections an artifact belongs to (`setCollection`): each row adds or removes it, and a new collection
 * starts with it. A change is saved at once, so closing the sheet keeps what the user did.
 */
@Composable internal fun ArtifactCollectionSheet(artifact: Artifact?, collections: List<ArtifactCollection>, botId: String, store: AppStore, dismiss: () -> Unit) {
    CodyncSheet(item = artifact, onDismiss = dismiss) { target -> CollectionsBody(target, collections, botId, store) }
}

@Composable private fun CollectionsBody(artifact: Artifact, collections: List<ArtifactCollection>, botId: String, store: AppStore) {
    val scope = rememberCoroutineScope()
    var list by remember(artifact.id) { mutableStateOf(collections) }
    var name by remember(artifact.id) { mutableStateOf("") }
    var busy by remember(artifact.id) { mutableStateOf(false) }
    var error by remember(artifact.id) { mutableStateOf<String?>(null) }
    fun save(chosen: String, ids: List<String>) {
        if (busy) return
        busy = true
        scope.launch {
            try {
                list = store.setArtifactCollection(botId, chosen, ids)
                error = null
                if (chosen == name.trim()) name = ""
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                error = failure.message ?: "Couldn't save the collection."
            } finally {
                busy = false
            }
        }
    }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("Collections") { if (busy) Spinner(16.dp) }
        CardForm(Modifier.weight(1f)) {
            CardSection("Collections", "Each row adds this artifact or takes it out.") {
                if (list.isEmpty()) row {
                    Text("No collections yet. Name one below to keep this artifact in it.", style = Type.body, color = Palette.secondary)
                }
                for (entry in list) row {
                    val included = artifact.id in entry.artifactIds
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        Symbol(if (included) "checkmark.circle.fill" else "rectangle.stack", size = 22.dp, tint = Palette.secondary)
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(entry.name, style = Type.body, color = Palette.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(entry.rules ?: "${entry.artifactIds.size} artifacts", style = Type.caption2, color = Palette.secondary)
                        }
                        SecondaryButton(if (entry.rules != null) "Delete" else if (included) "Remove" else "Add", enabled = !busy) {
                            val ids = if (entry.rules != null) emptyList() else if (included) entry.artifactIds.filter { it != artifact.id } else listOf(artifact.id) + entry.artifactIds
                            save(entry.name, ids)
                        }
                    }
                }
                error?.let { row { ErrorRow(it) } }
            }
            CardSection("New collection") {
                row {
                    PlainTextField(name, { name = it }, Modifier.fillMaxWidth().pill(Palette.background), "Name | state:in_review kind:page", singleLine = true)
                }
                row {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                        SecondaryButton("Create", enabled = !busy && name.isNotBlank()) { save(name.trim(), listOf(artifact.id)) }
                    }
                }
            }
        }
    }
}
