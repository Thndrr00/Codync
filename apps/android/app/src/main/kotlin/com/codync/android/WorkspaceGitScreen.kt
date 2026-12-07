package com.codync.android

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.design.*

/** The bot workspace's git panel: status, diff, commit, branches, push and a pull request. */
@Composable internal fun WorkspaceGitScreen(model: WorkspaceToolsModel) {
    var tab by remember { mutableStateOf("changes") }
    var message by remember { mutableStateOf("") }
    var branch by remember { mutableStateOf("") }
    var pr by remember { mutableStateOf(false) }
    var title by remember { mutableStateOf("") }
    var body by remember { mutableStateOf("") }
    var base by remember { mutableStateOf("") }
    LaunchedEffect(model) { model.loadGit() }
    val panel = model.git
    if (panel == null) {
        CardSection("Git") { row { Waiting(if (model.loading) "Reading git…" else "Git is not available for this bot.") } }
        return
    }
    if (!panel.available || !panel.repository) {
        CardSection("Git") {
            row { Text(panel.message ?: "This folder is not a git repository.", style = Type.body, color = Palette.secondary) }
            row { SecondaryButton("Check again") { model.loadGit() } }
        }
        return
    }
    CardSection("Git", footer = "Commands run in the bot workspace. Commit, branch, push and pull request wait for your approval; a pull request uses the GitHub connection in Settings.") {
        row {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Column(Modifier.weight(1f)) {
                    Text(panel.branch ?: "HEAD", style = Type.body.semibold, color = Palette.text)
                    Text(panel.repositoryName ?: panel.remote ?: "No origin remote", style = Type.caption2, color = Palette.tertiary, maxLines = 1, overflow = TextOverflow.MiddleEllipsis)
                }
                SecondaryButton("Push", enabled = !model.busy && !panel.clean) { model.push() }
                SecondaryButton("Pull request", enabled = !model.busy) { pr = !pr }
            }
        }
        row { SegmentedChoice(tab, listOf("changes" to "Changes", "branches" to "Branches", "history" to "History"), { tab = it }) }
        if (tab == "changes") {
            for (entry in panel.status) {
                row {
                    Row(Modifier.fillMaxWidth().padding(vertical = 2.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(entry.status, style = Type.caption2, color = Palette.tertiary, modifier = Modifier.width(64.dp))
                        Text(entry.originalPath?.let { "$it → ${entry.path}" } ?: entry.path, style = Type.caption, color = Palette.text, maxLines = 1, overflow = TextOverflow.MiddleEllipsis, modifier = Modifier.weight(1f))
                    }
                }
            }
            if (panel.clean) row { Text("Everything is committed.", style = Type.caption, color = Palette.tertiary) }
            model.gitDiff?.let { diff ->
                row {
                    SelectionContainer {
                        Text(diff.diff.ifEmpty { "No changes here." }, style = Type.caption2.monospaced, color = Palette.text,
                            modifier = Modifier.heightIn(max = 220.dp).verticalScroll(rememberScrollState()))
                    }
                }
            }
            row {
                Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    PlainInput(message, { message = it }, "Commit message")
                    PrimaryButton("Commit every change", enabled = message.isNotBlank() && !model.busy) {
                        val value = message
                        message = ""
                        model.commit(value)
                    }
                }
            }
        }
        if (tab == "branches") {
            row {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Box(Modifier.weight(1f)) { PlainInput(branch, { branch = it }, "New branch") }
                    PrimaryButton("Create", enabled = branch.isNotBlank() && !model.busy) {
                        val value = branch
                        branch = ""
                        model.createBranch(value)
                    }
                }
            }
            for (item in panel.branches) {
                row {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(item.name + if (item.current) " · current" else "", style = Type.body, color = Palette.text, modifier = Modifier.weight(1f))
                        if (!item.current) SecondaryButton("Switch") { model.checkout(item.name) }
                    }
                }
            }
        }
        if (tab == "history") {
            for (commit in model.gitLog) {
                row {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(commit.short, style = Type.caption2.monospaced, color = Palette.secondary)
                        Text(commit.subject, style = Type.caption, color = Palette.text, maxLines = 1, overflow = TextOverflow.MiddleEllipsis, modifier = Modifier.weight(1f))
                        Text(timeText(commit.at * 1000), style = Type.caption2, color = Palette.tertiary)
                    }
                }
            }
            if (model.gitLog.isEmpty()) row { Text("No commits yet.", style = Type.caption, color = Palette.tertiary) }
        }
        if (pr) {
            row {
                Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    PlainInput(title, { title = it }, "Pull request title")
                    PlainInput(body, { body = it }, "Description")
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        for (name in model.pullRequestBases(panel)) {
                            SecondaryButton(name) { base = name }
                        }
                    }
                    Text(if (panel.githubConfigured) "Uses the GitHub connection on this computer." else "Connect GitHub in Settings on this computer first.",
                        style = Type.caption2, color = if (panel.githubConfigured) Palette.secondary else Palette.danger)
                    PrimaryButton("Open pull request", enabled = title.isNotBlank() && !model.busy) {
                        val chosen = base.ifEmpty { panel.defaultBranch ?: panel.branches.firstOrNull { !it.current }?.name ?: "main" }
                        model.pullRequest(title, body, chosen)
                        pr = false
                    }
                }
            }
        }
    }
}
