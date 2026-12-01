package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.Bot
import com.codync.android.core.Branch
import com.codync.android.core.BranchColors
import com.codync.android.design.*
import kotlinx.coroutines.launch

/** A bot's conversation branches: named side conversations with their own session. */
@Composable internal fun BranchesView(bot: Bot, store: AppStore, open: (Branch) -> Unit, close: () -> Unit) {
    val model = remember(store, bot.id) { BranchesModel(store, bot.id) }
    val scope = rememberCoroutineScope()
    var name by remember { mutableStateOf("") }
    var color by remember { mutableStateOf("blue") }
    LaunchedEffect(model) { model.load() }
    Column(Modifier.fillMaxSize()) {
        ModalHeader("Branches")
        CardForm {
            if (model.error != null || model.branches.isEmpty()) {
                CardSection {
                    model.error?.let { message -> row { Text(message, style = Type.caption, color = Palette.danger) } }
                    if (model.branches.isEmpty()) {
                        row { Text("No branches yet. Start one to work in parallel without changing the main chat.", style = Type.subheadline, color = Palette.secondary) }
                    }
                }
            }
            if (model.branches.isNotEmpty()) {
                CardSection {
                    for (branch in model.branches) row {
                        Row(Modifier.fillMaxWidth().padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
                            Box(Modifier.size(9.dp).clip(CircleShape).background(AvatarPalette.tint(branch.color)))
                            Spacer(Modifier.size(8.dp))
                            Column(Modifier.weight(1f).clickable { open(branch) }, verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(branch.name, style = Type.body.semibold, color = Palette.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text(listOf(branch.stateTitle, branch.summary.ifBlank { branch.parentText }).filter { it.isNotBlank() }.joinToString(" · "),
                                    style = Type.caption, color = Palette.secondary, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            }
                            if (branch.isOpen) {
                                SecondaryButton("Bring back", enabled = !model.busy) {
                                    scope.launch { model.update(branch, "merge") }
                                }
                                IconButton("Archive branch", "archivebox", enabled = !model.busy) {
                                    scope.launch { model.update(branch, "archive") }
                                }
                            } else {
                                SecondaryButton("Reopen", enabled = !model.busy) {
                                    scope.launch { model.update(branch, "reopen") }
                                }
                            }
                        }
                    }
                }
            }
            CardSection("New branch") {
                row { PlainTextField(name, { name = it }, prompt = "For example: try the parser rewrite") }
                row {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        for (id in BranchColors) {
                            Box(
                                Modifier.size(26.dp).clip(CircleShape).background(AvatarPalette.tint(id))
                                    .clickable { color = id }
                                    .padding(2.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                if (color == id) Box(Modifier.size(10.dp).clip(CircleShape).background(Palette.background))
                            }
                        }
                    }
                }
                row {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        PrimaryButton("Start branch", enabled = !model.busy && name.isNotBlank()) {
                            scope.launch {
                                model.create(name.trim(), color)?.let {
                                    name = ""
                                    open(it)
                                }
                            }
                        }
                        SecondaryButton("Close") { close() }
                    }
                }
            }
        }
    }
}
