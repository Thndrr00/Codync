package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.core.ArtifactReviewItem
import com.codync.android.design.*
import kotlinx.coroutines.launch

/** The design review room over the review list: comparison, comments, and Approve or Request changes. */
@Composable internal fun ReviewRoomSheet(item: ArtifactReviewItem, store: AppStore) {
    val model = remember(item) { ReviewRoomStore(item) }
    val scope = rememberCoroutineScope()
    val dismiss = LocalDismissModal.current
    LaunchedEffect(item) { model.load(store) }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("Review room") {
            IconButton("Refresh", "arrow.clockwise", enabled = !model.busy) { scope.launch { model.load(store) } }
        }
        CardForm {
            CardSection(item.title) {
                model.error?.let { row { ErrorRow(it) } }
                val room = model.room
                if (room == null) {
                    if (model.error == null) row { Spinner(16.dp) }
                } else {
                    row {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text(tr(room.summary), style = Type.body.semibold, color = Palette.text, modifier = Modifier.weight(1f))
                            Text(tr(room.artifact.approval.label), style = Type.caption, color = Palette.secondary)
                        }
                    }
                    if (room.versions.isNotEmpty()) row {
                        ChoicePicker(room.compare?.at ?: room.versions.first().at, room.versions.map { it.at to ago(it.at) }, { at ->
                            scope.launch { model.load(store, at) }
                        })
                    }
                    room.compare?.takeIf { !it.identical }?.let { compare ->
                        for (line in compare.added) row { Text("+ $line", style = Type.caption, color = Palette.added) }
                        for (line in compare.removed) row { Text("− $line", style = Type.caption, color = Palette.removed) }
                    }
                }
            }
            model.room?.let { room ->
                CardSection(tr("Comments · {count} open").replace("{count}", room.openComments.toString())) {
                    if (room.comments.isEmpty()) row { Text(tr("No comments on this artifact yet."), style = Type.body, color = Palette.secondary) }
                    for (comment in room.comments) row {
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            Symbol(if (comment.addressed) "checkmark.circle.fill" else "circle", size = 16.dp, tint = Palette.secondary)
                            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(comment.text, style = Type.body, color = Palette.text)
                                Text("${comment.selector} · ${ago(comment.at)}", style = Type.caption, color = Palette.tertiary)
                            }
                        }
                    }
                }
                CardSection(tr("What should change?")) {
                    row { FieldBox(model.note, { model.note = it.take(2000) }, "What should change?", minLines = 3, maxLines = 6) }
                    row {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp, androidx.compose.ui.Alignment.End)) {
                            if (model.busy) Spinner(14.dp)
                            LinkButton("Request changes", enabled = !model.busy && (model.note.isNotBlank() || room.openComments > 0)) {
                                scope.launch { if (model.requestChanges(store)) dismiss() }
                            }
                            PrimaryButton("Approve", enabled = !model.busy) {
                                scope.launch { if (model.approve(store)) dismiss() }
                            }
                        }
                    }
                }
            }
        }
    }
}
