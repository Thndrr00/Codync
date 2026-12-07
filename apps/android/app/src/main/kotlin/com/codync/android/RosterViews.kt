package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.RosterView
import com.codync.android.core.RosterViewFilter
import com.codync.android.design.*
import kotlinx.coroutines.launch

/** The saved-views control in the roster header. */
@Composable internal fun RosterViewsButton(store: AppStore, state: AppState, active: RosterView?, currentFilter: RosterViewFilter, apply: (RosterView) -> Unit) {
    val model = remember(store) { RosterViewsModel(listOf(store)) }
    var open by remember { mutableStateOf(false) }
    LaunchedEffect(model) { model.refresh() }
    SecondaryButton({ open = true }, label = {
        Row(horizontalArrangement = Arrangement.spacedBy(5.dp), verticalAlignment = androidx.compose.ui.Alignment.CenterVertically) {
            Symbol("line.3.horizontal.decrease.circle", size = 13.dp, tint = Palette.secondary)
            Text(active?.name ?: "Views", style = Type.caption.medium, color = Palette.secondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
            active?.count?.takeIf { it > 0 }?.let {
                Text("$it", style = Type.caption2.semibold, color = Palette.onAccent,
                    modifier = Modifier.background(Palette.attention, androidx.compose.foundation.shape.CircleShape).padding(horizontal = 4.dp))
            }
        }
    })
    CodyncSheet(open, { open = false }, detents = setOf(SheetDetent.Medium, SheetDetent.Expanded), initialDetent = SheetDetent.Expanded) {
        RosterViewsSheet(model, state, active, currentFilter, { view -> apply(view); open = false }, { open = false })
    }
}

@Composable private fun RosterViewsSheet(
    model: RosterViewsModel,
    state: AppState,
    active: RosterView?,
    initialFilter: RosterViewFilter,
    apply: (RosterView) -> Unit,
    close: () -> Unit,
) {
    val scope = rememberCoroutineScope()
    // The form starts from the roster as it is now: its filter plus the saved view that narrows it.
    var name by remember { mutableStateOf("") }
    var filter by remember(initialFilter) { mutableStateOf(initialFilter) }
    var modelId by remember(active?.id) { mutableStateOf(active?.model.orEmpty()) }
    var section by remember(active?.id) { mutableStateOf(active?.section.orEmpty()) }
    // Only this computer is shown here, so a view for another one starts the form as Every computer.
    var computer by remember(active?.id) {
        mutableStateOf(active?.computerId?.takeIf { it == state.computer?.id }.orEmpty())
    }
    val models = state.bots.mapNotNull { it.model?.takeIf(String::isNotBlank) }.distinct().sorted()
    val sections = state.bots.mapNotNull { it.section?.takeIf(String::isNotBlank) }.distinct().sorted()
    Column(Modifier.fillMaxSize()) {
        ModalHeader("Saved views")
        CardForm {
            if (model.error != null || model.views.isEmpty()) {
                CardSection {
                    model.error?.let { message -> row { Text(message, style = Type.caption, color = Palette.danger) } }
                    if (model.views.isEmpty()) {
                        row {
                            Text(if (model.loaded) "No saved views yet. Narrow the roster and save it below." else "Loading saved views…",
                                style = Type.subheadline, color = Palette.secondary)
                        }
                    }
                }
            }
            if (model.views.isNotEmpty()) {
                CardSection {
                    for (view in model.views) row {
                        Row(Modifier.fillMaxWidth().padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
                            Column(Modifier.weight(1f).clickable { apply(view) }, verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(view.name, style = Type.body.semibold, color = Palette.text)
                                Text(listOf(view.filter.title, view.model, view.section, view.computerId?.let { "one computer" })
                                    .filterNotNull().filter { it.isNotBlank() }.joinToString(" · "),
                                    style = Type.caption, color = Palette.secondary)
                            }
                            view.count?.takeIf { it > 0 }?.let { Text("$it", style = Type.caption2.semibold, color = Palette.secondary) }
                            SecondaryButton("Delete", enabled = !model.busy) { scope.launch { model.remove(view.id) } }
                        }
                    }
                }
            }
            CardSection("Save a view") {
                row { PlainTextField(name, { name = it }, prompt = "For example: my reviewers") }
                row {
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        DropdownMenu({ listOf(
                            RosterViewFilter.All, RosterViewFilter.Unread, RosterViewFilter.Attention, RosterViewFilter.Working, RosterViewFilter.Pinned,
                        ).map { MenuItem(it.title, selected = filter == it) { filter = it } } }, label = "Status") {
                            Text(filter.title, style = Type.body, color = Palette.text)
                        }
                        DropdownMenu({ listOf(MenuItem("Every model", selected = modelId.isEmpty()) { modelId = "" })
                            + models.map { MenuItem(it, selected = modelId == it) { modelId = it } } }, label = "Model") {
                            Text(modelId.ifEmpty { "Every model" }, style = Type.body, color = Palette.text)
                        }
                        DropdownMenu({ listOf(MenuItem("Every section", selected = section.isEmpty()) { section = "" })
                            + sections.map { MenuItem(it, selected = section == it) { section = it } } }, label = "Section") {
                            Text(section.ifEmpty { "Every section" }, style = Type.body, color = Palette.text)
                        }
                        DropdownMenu({ listOf(MenuItem("Every computer", selected = computer.isEmpty()) { computer = "" })
                            + listOfNotNull(state.computer?.let { it.id to it.name }).map { MenuItem(it.second, selected = computer == it.first) { computer = it.first } } }, label = "Computer") {
                            Text(if (computer.isEmpty()) "Every computer" else state.computer?.name.orEmpty(), style = Type.body, color = Palette.text)
                        }
                    }
                }
                row {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        PrimaryButton("Save view", enabled = !model.busy && name.isNotBlank()) {
                            scope.launch {
                                val view = RosterView(
                                    name = name.trim(), filter = filter,
                                    model = modelId.ifBlank { null }, section = section.ifBlank { null },
                                    computerId = computer.ifBlank { null },
                                )
                                if (model.save(view)) name = ""
                            }
                        }
                        SecondaryButton("Close") { close() }
                    }
                }
            }
        }
    }
}
