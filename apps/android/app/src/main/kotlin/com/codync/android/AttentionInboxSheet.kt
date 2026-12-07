package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.*
import com.codync.android.design.*
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** The unified attention inbox for this computer, with filters and batch actions. */
@Composable internal fun AttentionInboxSheet(store: AppStore, open: (AttentionItem) -> Unit) {
    val model = remember(store) { AttentionInboxModel(store) }
    val scope = rememberCoroutineScope()
    var picked by remember { mutableStateOf<Set<String>>(emptySet()) }
    var kind by remember { mutableStateOf<AttentionKind?>(null) }
    var bot by remember { mutableStateOf("") }
    var age by remember { mutableStateOf(0L) }
    var snoozed by remember { mutableStateOf(false) }
    var applying by remember { mutableStateOf(false) }
    var pickingSnooze by remember { mutableStateOf(false) }
    // The moment a "Pick a date…" snooze ends; the number steppers change these and recompose.
    val startSnooze = remember { java.util.Calendar.getInstance().apply { add(java.util.Calendar.HOUR_OF_DAY, 1) } }
    var snoozeDay by remember { mutableStateOf(startSnooze.get(java.util.Calendar.DAY_OF_MONTH)) }
    var snoozeHour by remember { mutableStateOf(startSnooze.get(java.util.Calendar.HOUR_OF_DAY)) }
    var snoozeMinute by remember { mutableStateOf(startSnooze.get(java.util.Calendar.MINUTE)) }
    val bots = model.page.items.distinctBy(AttentionItem::botId).map { it.botId to it.botName }
    val selected = model.page.items.filter { it.key in picked }
    val actions = model.sharedActions(selected)

    fun applyFilter() {
        scope.launch {
            model.setFilter(AttentionFilter(kinds = listOfNotNull(kind), botIds = listOfNotNull(bot.ifBlank { null }), minAgeMs = age, snoozed = snoozed))
            picked = emptySet()
        }
    }

    fun run(action: AttentionAction, until: Long? = null) {
        scope.launch {
            applying = true
            if (model.act(action, selected, until)) picked = emptySet()
            applying = false
        }
    }

    LaunchedEffect(model) {
        while (true) {
            model.refresh()
            delay(15_000)
        }
    }
    Column(Modifier.fillMaxSize()) {
        ModalHeader("Attention")
        CardForm {
            CardSection {
                row {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                        Text(when {
                            model.loading -> "Loading…"
                            model.total == 0 -> "Nothing waiting"
                            else -> "${model.total} waiting"
                        }, style = Type.subheadline.semibold, color = if (model.total == 0 && !model.loading) Palette.secondary else Palette.text)
                        Spacer(Modifier.weight(1f))
                        if (model.snoozed > 0) Text("${model.snoozed} snoozed", style = Type.caption, color = Palette.secondary)
                    }
                }
                row {
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        DropdownMenu({ listOf(MenuItem("All types", selected = kind == null) { kind = null; applyFilter() }) +
                            AttentionKind.entries.map { MenuItem(it.title, icon = it.symbol, selected = kind == it) { kind = it; applyFilter() } } }, label = "Type") {
                            Text(kind?.title ?: "All types", style = Type.body, color = Palette.text)
                        }
                        DropdownMenu({ listOf(MenuItem("Every bot", selected = bot.isEmpty()) { bot = ""; applyFilter() }) +
                            bots.map { MenuItem(it.second, selected = bot == it.first) { bot = it.first; applyFilter() } } }, label = "Bot") {
                            Text(bot.ifEmpty { "Every bot" }, style = Type.body, color = Palette.text)
                        }
                        DropdownMenu({ AttentionFilter.ages.map { MenuItem(AttentionFilter.ageTitle(it), selected = age == it) { age = it; applyFilter() } } }, label = "Age") {
                            Text(AttentionFilter.ageTitle(age), style = Type.body, color = Palette.text)
                        }
                    }
                }
                row {
                    Row(Modifier.fillMaxWidth()) {
                        CodyncSwitch(snoozed, { snoozed = it; applyFilter() }, Modifier.weight(1f)) {
                            Text("Snoozed (${model.snoozed})", style = Type.body, color = Palette.text)
                        }
                    }
                }
                model.error?.let { message ->
                    row {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text(message, style = Type.caption, color = Palette.danger)
                            SecondaryButton("Retry") { scope.launch { model.refresh() } }
                        }
                    }
                }
                if (model.failures.isNotEmpty()) row { Text(model.failures.joinToString(" · "), style = Type.caption, color = Palette.danger) }
            }
            if (selected.isNotEmpty()) {
                CardSection {
                    row {
                        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically) {
                            Text("${selected.size} selected", style = Type.caption, color = Palette.secondary)
                            actions.filter { it != AttentionAction.Snooze }.forEach { action ->
                                if (action == AttentionAction.Approve) PrimaryButton(action.title, enabled = !applying) { run(action) }
                                else SecondaryButton(action.title, enabled = !applying) { run(action) }
                            }
                            if (AttentionAction.Snooze in actions) {
                                DropdownMenu({ listOf(
                                    MenuItem("For 1 hour", icon = "clock") { run(AttentionAction.Snooze, System.currentTimeMillis() + 3_600_000) },
                                    MenuItem("Until tomorrow", icon = "sunrise") { run(AttentionAction.Snooze, attentionSnoozeTomorrow()) },
                                    MenuItem("Pick a date…", icon = "calendar") {
                                        pickedAt.value = java.util.Calendar.getInstance().apply { add(java.util.Calendar.HOUR_OF_DAY, 1) }
                                        pickingSnooze = true
                                    },
                                ) }, label = "Snooze") { Text("Snooze", style = Type.caption, color = Palette.text) }
                            }
                            SecondaryButton("Clear") { picked = emptySet() }
                        }
                    }
                }
            }
            if (model.loading && model.page.items.isEmpty()) {
                CardSection { row { Spinner() } }
            } else if (model.page.items.isEmpty() && model.error == null) {
                CardSection {
                    row { Text(if (snoozed) "No snoozed items." else "Nothing needs you right now.", style = Type.subheadline, color = Palette.secondary) }
                }
            } else if (model.page.items.isNotEmpty()) {                CardSection {
                    for (item in model.page.items) row {
                        Row(Modifier.fillMaxWidth().padding(vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                            Box(
                                Modifier.size(32.dp).clip(CircleShape).clickable(role = Role.Checkbox) {
                                    picked = if (item.key in picked) picked - item.key else picked + item.key
                                },
                                contentAlignment = Alignment.Center,
                            ) { Symbol(if (item.key in picked) "checkmark.circle.fill" else "circle", size = 18.dp, tint = if (item.key in picked) Palette.accent else Palette.tertiary) }
                            Symbol(item.kind.symbol, size = 17.dp, tint = Palette.secondary)
                            Spacer(Modifier.size(8.dp))
                            Column(Modifier.weight(1f).clickable(role = Role.Button) { open(item) }, verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(item.title, style = Type.body.semibold, color = Palette.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text(listOf(item.botName, item.detail, if (item.since > 0) RelativeTime.short(item.since) else "").filter { it.isNotBlank() }.joinToString(" · "),
                                    style = Type.caption, color = Palette.secondary, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            }
                        }
                    }
                }
            }
        }
    }
    // Snooze until a chosen date and time: the same three choices every client offers.
    if (pickingSnooze) {
        val at = java.util.Calendar.getInstance().apply {
            set(java.util.Calendar.DAY_OF_MONTH, snoozeDay)
            set(java.util.Calendar.HOUR_OF_DAY, snoozeHour)
            set(java.util.Calendar.MINUTE, snoozeMinute)
            set(java.util.Calendar.SECOND, 0)
        }
        CodyncDialog(
            title = "Snooze until when?",
            isPresented = true,
            onDismiss = { pickingSnooze = false },
            field = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        SnoozeStepper("Day", (1..31).map { it to it.toString() }, snoozeDay) { snoozeDay = it }
                        SnoozeStepper("Hour", (0..23).map { it to "%02d".format(it) }, snoozeHour) { snoozeHour = it }
                        SnoozeStepper("Minute", (0..59).map { it to "%02d".format(it) }, snoozeMinute) { snoozeMinute = it }
                    }
                    Text("${at.get(java.util.Calendar.YEAR)}-${"%02d".format(at.get(java.util.Calendar.MONTH) + 1)}-${"%02d".format(snoozeDay)} · ${"%02d".format(snoozeHour)}:${"%02d".format(snoozeMinute)}",
                        style = Type.caption, color = Palette.secondary)
                }
            },
            actions = {
                listOf(
                    DialogAction("Cancel") { pickingSnooze = false },
                    DialogAction("Snooze") {
                        // A pick in the past is refused: the dialog stays until a future time is chosen.
                        if (at.timeInMillis > System.currentTimeMillis()) {
                            run(AttentionAction.Snooze, at.timeInMillis)
                            pickingSnooze = false
                        }
                    },
                )
            },
        )
    }
}

/** A labelled number in a Codync dialog: the day, hour or minute a snooze ends. */
@Composable private fun SnoozeStepper(label: String, options: List<Pair<Int, String>>, value: Int, change: (Int) -> Unit) {
    DropdownMenu({ options.map { MenuItem(it.second, selected = it.first == value) { change(it.first) } } }, label = label) {
        Text("%02d".format(value), style = Type.body, color = Palette.text)
    }
}

private fun attentionSnoozeTomorrow(): Long {
    val calendar = java.util.Calendar.getInstance()
    calendar.add(java.util.Calendar.DAY_OF_YEAR, 1)
    calendar.set(java.util.Calendar.HOUR_OF_DAY, 9)
    calendar.set(java.util.Calendar.MINUTE, 0)
    calendar.set(java.util.Calendar.SECOND, 0)
    calendar.set(java.util.Calendar.MILLISECOND, 0)
    return calendar.timeInMillis
}

/** The roster's attention badge, refreshed while it is on screen. */
@Composable internal fun AttentionBadge(store: AppStore, open: () -> Unit) {
    val model = remember(store) { AttentionInboxModel(store) }
    LaunchedEffect(model) {
        while (true) {
            model.refresh()
            delay(15_000)
        }
    }
    Box(
        Modifier.size(44.dp).clip(CircleShape).clickable(role = Role.Button, onClick = open)
            .background(Palette.surface),
        contentAlignment = Alignment.Center,
    ) {
        Symbol("tray", size = 20.dp, tint = Palette.text)
        if (model.total > 0) {
            Text(if (model.total > 99) "99+" else "${model.total}", style = Type.caption2.semibold, color = Palette.onAccent,
                modifier = Modifier.align(Alignment.TopEnd).padding(top = 4.dp, end = 3.dp)
                    .background(Palette.attention, CircleShape).padding(horizontal = 4.dp))
        }
    }
}
