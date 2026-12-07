package com.codync.android

import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.design.*

/** Snapshots of the workspace: take one, compare it, restore exactly the files picked, and set retention. */
@Composable internal fun WorkspaceSnapshotsScreen(model: WorkspaceToolsModel) {
    var label by remember { mutableStateOf("") }
    var chosen by remember { mutableStateOf<Set<String>>(emptySet()) }
    var keep by remember { mutableStateOf("") }
    var days by remember { mutableStateOf("") }
    LaunchedEffect(model) { model.loadSnapshots() }
    LaunchedEffect(model.retention) {
        keep = (model.retention?.keep ?: 60).toString()
        days = model.retention?.days?.toString() ?: ""
    }
    CardSection("Snapshots", footer = "A snapshot skips .git, dependencies and build output and lives outside the workspace. Restoring first takes a “Before restore” snapshot.") {
        row {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(Modifier.weight(1f)) { PlainInput(label, { label = it }, "Snapshot label") }
                PrimaryButton("Take snapshot", enabled = !model.busy) {
                    val value = label.trim().ifEmpty { "Manual snapshot" }
                    label = ""
                    model.createSnapshot(value)
                }
            }
        }
        row {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Retention", style = Type.caption, color = Palette.secondary)
                Box(Modifier.width(96.dp)) { PlainInput(keep, { keep = it }, "Newest kept") }
                Box(Modifier.width(96.dp)) { PlainInput(days, { days = it }, "Age in days") }
                SecondaryButton("Save", enabled = !model.busy && keep.toIntOrNull() != null) {
                    model.saveRetention(keep.toIntOrNull() ?: 60, days.trim().toIntOrNull())
                }
                SecondaryButton("Clean up now", enabled = !model.busy) { model.cleanUpSnapshots() }
            }
        }
        model.retention?.let { retention ->
            row {
                Text("Keeping the newest ${retention.keep}${retention.days?.let { ", nothing older than $it days" } ?: ""}",
                    style = Type.caption2, color = Palette.tertiary)
            }
        }
        for (snapshot in model.snapshots) {
            row {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Column(Modifier.weight(1f)) {
                        Text(snapshot.label.ifEmpty { "Untitled snapshot" }, style = Type.body.semibold, color = Palette.text)
                        Text("${timeText(snapshot.createdAt)} · ${snapshot.files} file(s) · ${sizeText(snapshot.bytes)}", style = Type.caption2, color = Palette.tertiary)
                    }
                    SecondaryButton("Compare") { chosen = emptySet(); model.compareSnapshot(snapshot.id) }
                    IconButton("Delete snapshot", "trash") { model.deleteSnapshot(snapshot.id) }
                }
            }
        }
        if (model.snapshots.isEmpty() && !model.loading) row { Text("No snapshots yet.", style = Type.caption, color = Palette.tertiary) }
        if (model.loading) row { Waiting("Reading snapshots…") }
        model.diff?.let { diff ->
            val rows = diff.added.map { "added" to it } + diff.modified.map { "modified" to it } + diff.deleted.map { "deleted" to it }
            row {
                Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                    val restorable = rows.filter { it.first != "added" }
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text("Changes since this snapshot", style = Type.body.semibold, color = Palette.text, modifier = Modifier.weight(1f))
                        SecondaryButton("Select restorable", enabled = restorable.isNotEmpty()) { chosen = restorable.map { it.second.path }.toSet() }
                        PrimaryButton("Restore", enabled = chosen.isNotEmpty() && !model.busy) { model.restoreSnapshot(chosen.toList()) }
                    }
                    for ((kind, entry) in rows) {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            IconButton(if (kind == "added") "Cannot restore" else if (chosen.contains(entry.path)) "Deselect" else "Select",
                                if (kind == "added") "minus.circle" else if (chosen.contains(entry.path)) "checkmark.circle.fill" else "circle",
                                enabled = kind != "added") {
                                chosen = if (chosen.contains(entry.path)) chosen - entry.path else chosen + entry.path
                            }
                            Text(entry.path, style = Type.caption, color = Palette.text, maxLines = 1, overflow = TextOverflow.MiddleEllipsis, modifier = Modifier.weight(1f))
                            Text("$kind · ${sizeText(entry.size)}", style = Type.caption2, color = Palette.tertiary)
                        }
                    }
                    if (rows.isEmpty()) Text("The workspace matches this snapshot.", style = Type.caption, color = Palette.tertiary)
                }
            }
        }
    }
}
