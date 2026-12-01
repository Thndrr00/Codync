package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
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
import com.codync.android.core.Artifact
import com.codync.android.core.ArtifactVersion
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/**
 * An artifact's saved versions (Grok Bot's version history), newest first: when it was published, how big it was, and
 * Restore, which asks first. A restore saves the state it replaces as a version too, so it can be undone.
 */
@Composable internal fun ArtifactVersionsSheet(artifact: Artifact?, botId: String, store: AppStore, dismiss: () -> Unit) {
    CodyncSheet(item = artifact, onDismiss = dismiss) { target -> VersionsBody(target, botId, store) }
}

@Composable private fun VersionsBody(artifact: Artifact, botId: String, store: AppStore) {
    val scope = rememberCoroutineScope()
    var versions by remember(artifact.id) { mutableStateOf<List<ArtifactVersion>?>(null) }
    var error by remember(artifact.id) { mutableStateOf<String?>(null) }
    var restoring by remember(artifact.id) { mutableStateOf<ArtifactVersion?>(null) }
    var busy by remember(artifact.id) { mutableStateOf(false) }
    // A restore saves the state it replaces as a version too: the list is read again.
    var reload by remember(artifact.id) { mutableStateOf(0) }
    LaunchedEffect(artifact.id, reload) {
        try {
            versions = store.artifactVersions(botId, artifact.id)
            error = null
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = failure.message ?: "Couldn't load the versions."
        }
    }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("Versions") { if (busy) Spinner(16.dp) }
        CardForm(Modifier.weight(1f)) {
            CardSection("Saved versions",
                "Each publish keeps the one it replaces. Restoring keeps the state it replaces too, so it can be undone.") {
                val list = versions
                when {
                    list == null && error == null -> row { Waiting("Loading versions…") }
                    list != null && list.isEmpty() -> row {
                        Text("No earlier versions yet.", style = Type.body, color = Palette.secondary)
                    }
                    list != null -> for (version in list) row {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(version.title, style = Type.body, color = Palette.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text("${ago(version.at)} · ${formatBytes(version.size)}" +
                                    (version.turn?.let { " · " + tr("Turn {n}").replace("{n}", it.toString()) } ?: ""),
                                    style = Type.caption2, color = Palette.secondary)
                            }
                            SecondaryButton("Restore", enabled = !busy) { restoring = version }
                        }
                    }
                }
                error?.let { row { ErrorRow(it) } }
            }
        }
    }
    val target = restoring
    CodyncDialog("Restore this version?", target != null, { restoring = null },
        "The version shown now is kept as a version too, so this can be undone.") {
        listOf(DialogAction("Restore") {
            target?.let { chosen ->
                busy = true
                restoring = null
                scope.launch {
                    try {
                        store.restoreArtifact(botId, artifact.id, chosen.at)
                        reload += 1
                    } catch (cancelled: CancellationException) {
                        throw cancelled
                    } catch (failure: Exception) {
                        error = failure.message ?: "Couldn't restore the version."
                    } finally {
                        busy = false
                    }
                }
            }
        })
    }
}
