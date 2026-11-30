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
import com.codync.android.core.SharedDesignProject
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

/**
 * The design projects shared on this computer (`designProjectsShared`): the workspace folders, the
 * bots that read each one and what they published. Read-only from this phone; the desktop shares,
 * updates or removes a folder (iOS `DesignProjectsView`).
 */
@Composable internal fun DesignProjectsSheet(store: AppStore) {
    val scope = rememberCoroutineScope()
    var projects by remember { mutableStateOf<List<SharedDesignProject>?>(null) }
    var error by remember { mutableStateOf<String?>(null) }

    suspend fun load() {
        error = null
        try {
            projects = store.loadSharedDesignProjects()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = failure.message ?: "Couldn't read the shared folders."
        }
    }

    LaunchedEffect(store) { load() }

    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({
            Symbol("folder", size = 24.dp, tint = Palette.text)
            Spacer(Modifier.width(8.dp))
            Text(tr("Design projects"), style = Type.body.semibold, color = Palette.text, maxLines = 1,
                overflow = TextOverflow.Ellipsis)
        }, trailing = {
            IconButton("Refresh", "arrow.clockwise") { scope.launch { load() } }
        })
        CardForm {
            val list = projects
            when {
                list == null && error == null -> CardSection {
                    row {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Spinner(12.dp)
                            Spacer(Modifier.width(10.dp))
                            Text(tr("Reading this computer's shared folders…"), style = Type.body,
                                color = Palette.secondary)
                        }
                    }
                }
                error != null -> CardSection(footer = error) {
                    row { Text(tr("The shared folders aren't available."), style = Type.body, color = Palette.secondary) }
                }
                list.isNullOrEmpty() -> CardSection(
                    footer = "A folder is shared on the computer, with the bots that read it as a design reference.",
                ) {
                    row { Text(tr("No folder is shared yet."), style = Type.body, color = Palette.secondary) }
                }
                else -> for (project in list.orEmpty()) {
                    CardSection(project.name, footer = "Shared on this computer; the desktop changes who reads it.") {
                        row { ValueRow("Folder", value = project.path) }
                        row { ValueRow("Read by", value = project.membersLine) }
                        row { ValueRow("Artifacts", value = project.artifactsLine) }
                    }
                }
            }
        }
    }
}
