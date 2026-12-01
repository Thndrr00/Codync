package com.codync.android

import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.design.*

/** CPU, memory, disk per service, ports, large files and the reviewed cleanup on the phone. */
@Composable internal fun ComputerHealthScreen(model: WorkspaceToolsModel) {
    var chosen by remember { mutableStateOf<Set<String>>(emptySet()) }
    LaunchedEffect(model) { model.loadHealth() }
    LaunchedEffect(model.health) {
        val ids = model.health?.cleanup?.candidates?.map { it.id }?.toSet() ?: emptySet()
        if (chosen.isNotEmpty()) chosen = chosen.intersect(ids)
    }
    CardSection("Computer health", footer = "Readings come from this computer. Cleanup only lists known-safe files and deletes the exact list you approve; workspace files larger than 25 MB appear too and are never removed without that approval.") {
        val health = model.health
        if (health == null) {
            row { Waiting(if (model.loading) "Reading this computer…" else "Health is not available for this bot.") }
            return@CardSection
        }
        row {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                metric("Memory", health.health.ramUsedPercent?.let { "$it%" } ?: "—", Modifier.weight(1f))
                metric("CPU", health.health.cpu?.let { "${it.toInt()}%" } ?: "—", Modifier.weight(1f))
                metric("Disk", health.diskTotal?.let { "${sizeText((it - (health.diskFree ?: 0)).coerceAtLeast(0))} / ${sizeText(it)}" } ?: "—", Modifier.weight(1f))
                metric("Level", health.health.level ?: "normal", Modifier.weight(1f))
            }
        }
        row { Text("Services", style = Type.body.semibold, color = Palette.text) }
        for (service in health.services) {
            row {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(service.name, style = Type.caption, color = Palette.text, modifier = Modifier.weight(1f))
                    Text(listOfNotNull(service.state, service.pid?.let { "pid $it" }, service.rss?.let(::sizeText)).joinToString(" · "), style = Type.caption2, color = Palette.secondary)
                }
            }
        }
        row { Text("Disk by service", style = Type.body.semibold, color = Palette.text) }
        for (entry in health.disk.services) {
            row {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(entry.label, style = Type.caption, color = Palette.text, maxLines = 1, overflow = TextOverflow.MiddleEllipsis, modifier = Modifier.weight(1f))
                    Text(sizeText(entry.bytes), style = Type.caption2, color = Palette.secondary)
                }
            }
        }
        row { Text("Ports in use", style = Type.body.semibold, color = Palette.text) }
        health.ports.note?.let { row { Text(it, style = Type.caption2, color = Palette.tertiary) } }
        for (port in health.ports.ports) {
            row {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("${port.address}:${port.port ?: "—"}", style = Type.caption, color = Palette.text, modifier = Modifier.weight(1f))
                    Text(listOfNotNull(port.process, port.pid?.let { "pid $it" }).joinToString(" · "), style = Type.caption2, color = Palette.secondary)
                }
            }
        }
        if (health.ports.ports.isEmpty() && health.ports.note == null) row { Text("No listening ports reported.", style = Type.caption2, color = Palette.tertiary) }
        row { Text("Largest workspace files", style = Type.body.semibold, color = Palette.text) }
        for (file in health.largeFiles) {
            row {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(file.path, style = Type.caption, color = Palette.text, maxLines = 1, overflow = TextOverflow.MiddleEllipsis, modifier = Modifier.weight(1f))
                    Text(sizeText(file.size), style = Type.caption2, color = Palette.secondary)
                }
            }
        }
        if (health.largeFiles.isEmpty()) row { Text("No workspace file is larger than 10 MB.", style = Type.caption2, color = Palette.tertiary) }
        row {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Safe cleanup · ${sizeText(health.cleanup.bytes)}", style = Type.body.semibold, color = Palette.text, modifier = Modifier.weight(1f))
                SecondaryButton(if (chosen.size == health.cleanup.candidates.size) "Clear" else "Select all", enabled = health.cleanup.candidates.isNotEmpty()) {
                    chosen = if (chosen.size == health.cleanup.candidates.size) emptySet() else health.cleanup.candidates.map { it.id }.toSet()
                }
                PrimaryButton("Clean", enabled = chosen.isNotEmpty() && !model.busy) { model.clean(chosen.toList()) }
            }
        }
        for (candidate in health.cleanup.candidates) {
            row {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    IconButton(if (chosen.contains(candidate.id)) "Deselect" else "Select", if (chosen.contains(candidate.id)) "checkmark.circle.fill" else "circle") {
                        chosen = if (chosen.contains(candidate.id)) chosen - candidate.id else chosen + candidate.id
                    }
                    Column(Modifier.weight(1f)) {
                        Text("${candidate.label}: ${candidate.name}", style = Type.caption, color = Palette.text, maxLines = 1, overflow = TextOverflow.MiddleEllipsis)
                        Text(candidate.path, style = Type.caption2, color = Palette.tertiary, maxLines = 1, overflow = TextOverflow.MiddleEllipsis)
                    }
                    Text(sizeText(candidate.size), style = Type.caption2, color = Palette.secondary)
                }
            }
        }
        if (health.cleanup.candidates.isEmpty()) row { Text("Nothing to clean: no old snapshots, stale uploads or large files.", style = Type.caption2, color = Palette.tertiary) }
        row { Text("Old snapshots keep the ten newest. Nothing is deleted until you approve the exact list.", style = Type.caption2, color = Palette.tertiary) }
    }
}

@Composable private fun metric(title: String, value: String, modifier: Modifier) {
    Column(modifier.padding(2.dp)) {
        Text(title, style = Type.caption, color = Palette.secondary)
        Text(value, style = Type.subheadline.semibold, color = Palette.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}
