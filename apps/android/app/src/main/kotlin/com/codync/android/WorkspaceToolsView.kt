package com.codync.android

import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.core.Bot
import com.codync.android.design.*

/** The Computer page of a bot's details: files, snapshots, git, read-only terminals and health on the phone. */
@Composable internal fun WorkspaceToolsView(bot: Bot, state: AppState, store: AppStore) {
    val scope = rememberCoroutineScope()
    val model = remember(store, state.generation, bot.id) { WorkspaceToolsModel(bot.id, store, scope, state.generation) }
    var tab by remember(model) { mutableStateOf("files") }
    LaunchedEffect(model) { model.loadSummary() }
    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        SegmentedChoice(tab, listOf("files" to "Files", "snapshots" to "Snapshots", "git" to "Git", "terminal" to "Terminal", "health" to "Health"), { tab = it })
        val summary = model.summary
        if (summary != null && (!summary.enabled || !summary.permissions.files)) {
            Text("Enable computer access and Workspace files in the bot's Details page on this computer.", style = Type.caption, color = Palette.secondary)
        }
        when (tab) {
            "snapshots" -> WorkspaceSnapshotsScreen(model)
            "git" -> WorkspaceGitScreen(model)
            "terminal" -> WorkspaceTerminalScreen(model)
            "health" -> ComputerHealthScreen(model)
            else -> WorkspaceFilesScreen(model)
        }
        model.error?.let { Text(it, style = Type.caption, color = Palette.danger) }
        model.notice?.let { Text(it, style = Type.caption, color = Palette.secondary) }
    }
    val pending = model.pending
    CodyncDialog(
        title = pending?.summary ?: "Approve this change?",
        isPresented = pending != null,
        onDismiss = { model.cancelApproval() },
        message = "Review the summary. Nothing has changed yet.",
        actions = { listOf(DialogAction("Approve", destructive = true) { model.resolve(true) }) },
    )
}
