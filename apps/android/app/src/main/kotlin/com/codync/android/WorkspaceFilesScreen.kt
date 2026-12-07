package com.codync.android

import android.graphics.BitmapFactory
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.design.*
import com.kyant.shapes.RoundedRectangle
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Browse, preview, upload, download, rename/delete with approval, and each file's change history. */
@Composable internal fun WorkspaceFilesScreen(model: WorkspaceToolsModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var historyFor by remember { mutableStateOf<String?>(null) }
    var renaming by remember { mutableStateOf<WorkspaceEntry?>(null) }
    var renameText by remember { mutableStateOf("") }
    val importFile = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
        if (uri != null) scope.launch {
            try {
                val (name, bytes) = withContext(Dispatchers.IO) {
                    var name = uri.lastPathSegment ?: "upload"
                    var declaredSize = -1L
                    context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { cursor ->
                        if (cursor.moveToFirst()) {
                            name = cursor.getString(0) ?: name
                            if (!cursor.isNull(1)) declaredSize = cursor.getLong(1)
                        }
                    }
                    if (workspaceFileTooLarge(declaredSize)) throw java.io.IOException("A workspace file is at most 100 MiB.")
                    val stream = context.contentResolver.openInputStream(uri)
                        ?: throw java.io.IOException("The document provider returned no stream.")
                    name to stream.use { it.readBytes() }
                }
                model.upload(name, bytes)
            } catch (failure: Exception) {
                model.report("Could not read that file: ${failure.message ?: "unknown error"}")
            }
        }
    }
    LaunchedEffect(model) { model.load("") }
    CardSection("Workspace files", footer = "Relative paths only. Rename and delete wait for your approval. Previews show UTF-8 text or an image; every file keeps its change history.") {
        row {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                SecondaryButton("Up", enabled = model.path.isNotEmpty()) {
                    model.load(model.path.split('/').dropLast(1).joinToString("/"))
                }
                PrimaryButton("Upload", enabled = !model.busy) { importFile.launch(arrayOf("*/*")) }
                SecondaryButton("Refresh", enabled = !model.loading) { model.load(model.path) }
            }
        }
        model.uploadName?.let { name ->
            row {
                Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                    Text("Uploading $name · ${(model.uploadProgress * 100).toInt()}%", style = Type.caption, color = Palette.text)
                    Box(Modifier.fillMaxWidth().height(4.dp).background(Palette.tertiary.copy(alpha = 0.25f), RoundedRectangle(2.dp))) {
                        Box(Modifier.fillMaxWidth(model.uploadProgress).fillMaxHeight().background(Palette.accentFill, RoundedRectangle(2.dp)))
                    }
                }
            }
        }
        model.uploadFailure?.let { failure ->
            row {
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(failure, style = Type.caption, color = Palette.danger)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        SecondaryButton("Retry", enabled = !model.busy) { model.retryUpload() }
                        SecondaryButton("Dismiss") { model.dismissUpload() }
                    }
                }
            }
        }
        row {
            Text(if (model.path.isEmpty()) "/" else "/${model.path}", style = Type.caption, color = Palette.secondary)
        }
        for (entry in model.files) {
            val target = if (model.path.isEmpty()) entry.name else "${model.path}/${entry.name}"
            row {
                Row(Modifier.fillMaxWidth().contextActions {
                    if (entry.directory) emptyList<MenuItem>() else listOf(
                        MenuItem("Download", icon = "arrow.down.to.line") { model.download(target, entry.name) },
                        MenuItem("Rename", icon = "pencil") { renaming = entry; renameText = entry.name },
                        MenuItem("Delete", icon = "trash", destructive = true) { model.delete(target) },
                    )
                }.padding(vertical = 3.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Symbol(if (entry.directory) "folder" else if (entry.link) "link" else "doc", size = 18.dp, tint = Palette.secondary)
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                        Text(entry.name, style = Type.body, color = Palette.text, maxLines = 1, overflow = TextOverflow.MiddleEllipsis)
                        if (!entry.directory && !entry.link) Text(sizeText(entry.size), style = Type.caption2, color = Palette.tertiary)
                    }
                    if (!entry.directory) IconButton("Download ${entry.name}", "arrow.down.to.line", enabled = !model.busy) { model.download(target, entry.name) }
                }
            }
        }
        if (model.files.isEmpty() && !model.loading) row { Text("This folder is empty.", style = Type.caption, color = Palette.tertiary) }
        if (model.loading) row { Waiting("Loading…") }
        model.info?.let { info ->
            row {
                Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(info.name, style = Type.subheadline.semibold, color = Palette.text, maxLines = 1, overflow = TextOverflow.MiddleEllipsis, modifier = Modifier.weight(1f))
                        Text(sizeText(info.size), style = Type.caption, color = Palette.secondary)
                        SecondaryButton("Download") { model.download(join(model.path, info.name), info.name) }
                        SecondaryButton(if (historyFor == info.name) "Hide history" else "History") {
                            if (historyFor == info.name) historyFor = null else { historyFor = info.name; model.loadHistory(join(model.path, info.name)) }
                        }
                    }
                    model.previewImage?.let { bytes ->
                        BitmapFactory.decodeByteArray(bytes, 0, bytes.size)?.let { bitmap ->
                            Image(bitmap.asImageBitmap(), contentDescription = info.name, modifier = Modifier.fillMaxWidth().heightIn(max = 320.dp), contentScale = ContentScale.Fit)
                        }
                    }
                    model.preview?.text?.let { text ->
                        SelectionContainer {
                            Text(text, style = Type.callout.monospaced, color = Palette.text, modifier = Modifier.heightIn(max = 320.dp).verticalScroll(rememberScrollState()))
                        }
                    }
                    if (model.preview?.binary == true && model.previewImage == null) Text("This file is binary; download it to open it.", style = Type.caption, color = Palette.secondary)
                    if (model.preview?.truncated == true) Text("Preview cut at 128 KiB.", style = Type.caption2, color = Palette.tertiary)
                    if (historyFor == info.name) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Change history", style = Type.caption.semibold, color = Palette.text, modifier = Modifier.weight(1f))
                            Text("${model.history.size} of ${model.historyTotal}", style = Type.caption2, color = Palette.tertiary)
                            if (model.historyNext != null) SecondaryButton("Older changes") { model.loadOlderHistory() }
                        }
                        if (model.history.isEmpty()) Text("No changes recorded for this file yet.", style = Type.caption2, color = Palette.tertiary)
                        for (event in model.history) {
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                Text(event.action, style = Type.caption.semibold, color = Palette.text)
                                Text(event.from?.let { "$it → ${event.path}" } ?: event.path, style = Type.caption, color = Palette.secondary, maxLines = 1, overflow = TextOverflow.MiddleEllipsis, modifier = Modifier.weight(1f))
                                Text("${sizeText(event.size)} · ${timeText(event.at)}", style = Type.caption2, color = Palette.tertiary)
                            }
                        }
                    }
                }
            }
        }
    }
    val renameTarget = renaming
    CodyncDialog(
        title = "Rename file",
        isPresented = renameTarget != null,
        onDismiss = { renaming = null },
        field = { PlainInput(renameText, { renameText = it }, "New name") },
        actions = {
            listOf(DialogAction("Rename") {
                renameTarget?.let { model.rename(join(model.path, it.name), renameText) }
                renaming = null
            })
        },
    )
}

private fun join(folder: String, name: String) = if (folder.isEmpty()) name else "$folder/$name"

internal fun sizeText(bytes: Long): String = when {
    bytes < 1024 -> "$bytes B"
    bytes < 1024 * 1024 -> "${bytes / 1024} KB"
    bytes < 1024L * 1024 * 1024 -> String.format("%.1f MB", bytes / 1024.0 / 1024.0)
    else -> String.format("%.1f GB", bytes / 1024.0 / 1024.0 / 1024.0)
}

internal fun timeText(at: Long): String = java.text.DateFormat.getDateTimeInstance(
    java.text.DateFormat.SHORT, java.text.DateFormat.SHORT,
).format(java.util.Date(at))
