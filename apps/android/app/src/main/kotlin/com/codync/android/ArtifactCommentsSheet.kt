package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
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
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.Artifact
import com.codync.android.core.ArtifactComment
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/**
 * An artifact's anchored comments, newest first: what to change at one node (a CSS selector) or on the page, and a box
 * to add one. The bot reads them as surgical edits (`read_artifact_comments`).
 */
@Composable internal fun ArtifactCommentsSheet(artifact: Artifact?, botId: String, store: AppStore, dismiss: () -> Unit) {
    CodyncSheet(item = artifact, onDismiss = dismiss) { target -> CommentsBody(target, botId, store) }
}

@Composable private fun CommentsBody(artifact: Artifact, botId: String, store: AppStore) {
    val scope = rememberCoroutineScope()
    var comments by remember(artifact.id) { mutableStateOf<List<ArtifactComment>?>(null) }
    var text by remember(artifact.id) { mutableStateOf("") }
    var selector by remember(artifact.id) { mutableStateOf("") }
    var busy by remember(artifact.id) { mutableStateOf(false) }
    var error by remember(artifact.id) { mutableStateOf<String?>(null) }
    var reload by remember(artifact.id) { mutableStateOf(0) }
    LaunchedEffect(artifact.id, reload) {
        try {
            comments = store.artifactComments(botId, artifact.id)
            error = null
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = failure.message ?: "Couldn't load the comments."
        }
    }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("Comments") { if (busy) Spinner(16.dp) }
        CardForm(Modifier.weight(1f)) {
            CardSection("Comments", "Point at a node with a selector, or comment on the whole page.") {
                val list = comments
                when {
                    list == null && error == null -> row { Waiting("Loading comments…") }
                    list != null && list.isEmpty() -> row {
                        Text("No comments yet. Point at a node and say what to change.", style = Type.body, color = Palette.secondary)
                    }
                    list != null -> for (comment in list) row {
                        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            Text(comment.text, style = Type.body, color = Palette.text)
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text(comment.selector, Modifier.weight(1f), style = Type.caption2.copy(fontFamily = FontFamily.Monospace),
                                    color = Palette.tertiary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text(ago(comment.at), style = Type.caption2, color = Palette.tertiary)
                            }
                        }
                    }
                }
                error?.let { row { ErrorRow(it) } }
            }
            CardSection("Add a comment") {
                row {
                    PlainTextField(text, { text = it }, Modifier.fillMaxWidth().heightIn(min = 56.dp), "What to change here", minLines = 2, maxLines = 5)
                }
                row {
                    PlainTextField(selector, { selector = it }, Modifier.fillMaxWidth(), "Paste selector (optional), e.g. #pricing .card",
                        singleLine = true, style = Type.body.copy(fontFamily = FontFamily.Monospace))
                }
            }
            PrimaryButton(if (busy) "Adding…" else "Add comment", Modifier.fillMaxWidth(), enabled = !busy && text.isNotBlank()) {
                val message = text.trim()
                if (message.isNotEmpty()) {
                    busy = true
                    scope.launch {
                        try {
                            store.addArtifactComment(botId, artifact.id, selector.trim().ifEmpty { "body" }, message)
                            text = ""
                            selector = ""
                            error = null
                            reload += 1
                        } catch (cancelled: CancellationException) {
                            throw cancelled
                        } catch (failure: Exception) {
                            error = failure.message ?: "Couldn't add the comment."
                        } finally {
                            busy = false
                        }
                    }
                }
            }
        }
    }
}
