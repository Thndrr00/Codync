package com.codync.android

import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.design.*

/** The bot's terminals on the phone: read output, search, copy and approve closing. Typing stays on the desktop. */
@Composable internal fun WorkspaceTerminalScreen(model: WorkspaceToolsModel) {
    val context = LocalContext.current
    var query by remember { mutableStateOf("") }
    LaunchedEffect(model) {
        model.loadTabs()
        model.watchTerminals()
    }
    CardSection("Terminals", footer = "Read-only on this phone. Open a terminal on the desktop or terminal UI to type; here you can read, search, copy and approve closing one.") {
        row {
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for (tab in model.tabs) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                        SecondaryButton(tab.title + if (tab.alive) "" else " · ended") { model.attach(tab.id) }
                        IconButton("Close ${tab.title}", "xmark") { model.closeTerminal(tab.id) }
                    }
                }
                if (model.tabs.isEmpty()) Text("No terminals yet.", style = Type.caption, color = Palette.tertiary)
            }
        }
        if (model.selectedTab != null) {
            row {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    SecondaryButton("Copy output") {
                        val clipboard = context.getSystemService(ClipboardManager::class.java)
                        clipboard?.setPrimaryClip(ClipData.newPlainText("Terminal output", model.terminalOutput))
                    }
                    SecondaryButton("Reconnect") { model.selectedTab?.let { model.attach(it) } }
                    Text(model.terminalAlive ? "running" : model.terminalExit?.let { "exited $it" } ?: "ended", style = Type.caption2, color = Palette.tertiary)
                }
            }
            row {
                SelectionContainer {
                    Text(model.terminalOutput.ifEmpty { "The terminal is empty." }, style = Type.caption2.monospaced, color = Palette.text,
                        modifier = Modifier.fillMaxWidth().heightIn(min = 180.dp, max = 340.dp).verticalScroll(rememberScrollState()))
                }
            }
            row {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Box(Modifier.weight(1f)) { PlainInput(query, { query = it }, "Find in this terminal") }
                    SecondaryButton("Find", enabled = query.isNotBlank()) { model.searchTerminal(query) }
                }
            }
            for (match in model.matches) {
                row { Text("L${match.line}: ${match.text}", style = Type.caption2, color = Palette.secondary, maxLines = 1, overflow = TextOverflow.MiddleEllipsis) }
            }
        }
    }
}
