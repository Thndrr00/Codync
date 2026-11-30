package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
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
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.StudioOverview
import com.codync.android.design.CardForm
import com.codync.android.design.CardSection
import com.codync.android.design.IconButton
import com.codync.android.design.ModalHeader
import com.codync.android.design.Palette
import com.codync.android.design.Spinner
import com.codync.android.design.Symbol
import com.codync.android.design.Type
import com.codync.android.design.ValueRow
import com.codync.android.design.tr
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import kotlin.math.roundToInt

/**
 * The computer's OpenDesign studio, read-only (iOS `StudioOverviewView`): state, catalog, project
 * folders, render queue, kept backups and update status. Opened from the computer's card in
 * Computer management. Starting, updating, exporting and backing up stay on the computer.
 */
@Composable internal fun StudioOverviewSheet(store: AppStore) {
    val scope = rememberCoroutineScope()
    var browsing by remember { mutableStateOf(false) }
    var overview by remember { mutableStateOf<StudioOverview?>(null) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf<String?>(null) }

    suspend fun load() {
        loading = true
        error = null
        try {
            overview = store.loadStudioOverview()
            if (overview == null) error = "The studio isn't available from this computer yet."
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = failure.message ?: "Couldn't read the studio."
        } finally {
            loading = false
        }
    }

    LaunchedEffect(store) { load() }

    com.codync.android.design.CodyncSheet(browsing, { browsing = false }) { StudioBrowserSheet(store) }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({
            Symbol("paintpalette", size = 24.dp, tint = Palette.text)
            Spacer(Modifier.width(8.dp))
            Text(tr("OpenDesign"), style = Type.body.semibold, color = Palette.text, maxLines = 1,
                overflow = TextOverflow.Ellipsis)
        }, trailing = {
            IconButton("Refresh", "arrow.clockwise") { scope.launch { load() } }
        })
        CardForm {
            val current = overview
            if (current != null) {
                studio(current)
                catalog(current)
                CardSection { row { com.codync.android.design.SecondaryButton("Browse studio files and comments") { browsing = true } } }
                projects(current.projects)
                renders(current.renders)
                backups(current)
                update(current.update)
            } else if (loading) {
                CardSection {
                    row {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Spinner(12.dp)
                            Spacer(Modifier.width(10.dp))
                            Text(tr("Reading this computer's studio…"), style = Type.body, color = Palette.secondary)
                        }
                    }
                }
            } else {
                CardSection(footer = error ?: "Update Codync on this computer to see its OpenDesign studio here.") {
                    row { Text(tr("The studio isn't available."), style = Type.body, color = Palette.secondary) }
                }
            }
        }
    }
}

@Composable private fun studio(overview: StudioOverview) {
    CardSection("Studio", footer = "Read-only from this phone. Starting, updating and backing up the studio stay on the computer.") {
        row { ValueRow("State", value = overview.stateLabel) }
        overview.version?.takeIf { it.isNotBlank() }?.let { version -> row { ValueRow("Version", value = version) } }
        overview.space?.let { space -> row { ValueRow("Space used", value = sizeText(space)) } }
        overview.error?.takeIf { it.isNotBlank() }?.let { detail ->
            row { Text(detail, style = Type.footnote, color = Palette.secondary) }
        }
    }
}

@Composable private fun catalog(overview: StudioOverview) {
    val catalog = overview.catalog
    CardSection("Catalog", footer = "What the studio reports it can use. Edit it in the studio window on the computer.") {
        row {
            ValueRow("Skills", detail = overview.countLine(catalog.skills, catalog.skillNames),
                value = catalog.skills?.toString() ?: "—")
        }
        row {
            ValueRow("Templates", detail = overview.countLine(catalog.templates, catalog.templateNames),
                value = catalog.templates?.toString() ?: "—")
        }
        row { ValueRow("Plugins", value = catalog.plugins?.toString() ?: "—") }
        row { ValueRow("Image models", value = catalog.media?.images?.toString() ?: "—") }
        row { ValueRow("Video models", value = catalog.media?.videos?.toString() ?: "—") }
    }
}

@Composable private fun projects(projects: List<StudioOverview.Project>) {
    CardSection("Projects", footer = "The studio's own project folders. Each bot can follow one for its visual work.") {
        if (projects.isEmpty()) {
            row { Text(tr("No project folders yet."), style = Type.body, color = Palette.secondary) }
        } else {
            for (project in projects) row { ValueRow(project.name, value = project.id) }
        }
    }
}

@Composable private fun renders(renders: List<StudioOverview.Render>) {
    CardSection("Render queue", footer = "Rendering itself stays in the studio window on the computer.") {
        if (renders.isEmpty()) {
            row { Text(tr("No renders are queued."), style = Type.body, color = Palette.secondary) }
        } else {
            for (render in renders) {
                val detail = listOfNotNull(render.kind, render.state,
                    render.progress?.let { "${(it * 100).roundToInt()}%" }).joinToString(" · ")
                row {
                    ValueRow(render.projectName ?: tr("Render"), detail = detail.takeIf { it.isNotBlank() },
                        value = render.id)
                }
            }
        }
    }
}

@Composable private fun backups(overview: StudioOverview) {
    CardSection("Backups", footer = "The newest zips Codync keeps beside the studio's data. Creating or restoring one stays on the computer.") {
        if (overview.backups.isEmpty()) {
            row {
                Text(tr(overview.backupsMessage ?: "No studio data has been backed up yet."),
                    style = Type.body, color = Palette.secondary)
            }
        } else {
            for (backup in overview.backups) {
                val detail = listOfNotNull(
                    backup.size?.let(::sizeText),
                    backup.createdAt?.let { RelativeTime.short(it) },
                ).joinToString(" · ")
                row { ValueRow(backup.name, detail = detail.takeIf { it.isNotBlank() }, value = "") }
            }
        }
    }
}

@Composable private fun update(update: StudioOverview.Update) {
    CardSection("Updates", footer = "Checking for and installing a build stays in Settings → OpenDesign on the computer.") {
        row { ValueRow("Installed", value = update.installed ?: tr("Unknown")) }
        update.latest?.takeIf { it.isNotBlank() }?.let { latest ->
            row {
                ValueRow("Latest", value = if (update.available) "$latest · ${tr("Update ready")}" else latest)
            }
        }
        update.phase?.takeIf { it.isNotBlank() && update.available }?.let { phase ->
            row { ValueRow("Last check", value = phase) }
        }
    }
}

/** A byte count as a short row: "12.4 MB" or "1.2 GB". */
private fun sizeText(bytes: Long): String =
    if (bytes >= 1024L * 1024 * 1024) "%.1f GB".format(bytes / 1024.0 / 1024 / 1024)
    else "%.0f MB".format(bytes / 1024.0 / 1024)
