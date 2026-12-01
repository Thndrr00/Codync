package com.codync.android

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.design.*
import java.util.UUID

private val ruleEvents = listOf("all" to "Every event", "needsInput" to "Needs input", "done" to "Finished",
    "failed" to "Failed", "paused" to "Paused")
private val ruleChannels = listOf("push" to "Notification", "inApp" to "In app only", "off" to "Off")
private val quietTimes = listOf<Pair<Int?, String>>(null to "Off") + (0 until 48).map { (it * 30) to String.format("%02d:%02d", it / 2, if (it % 2 == 0) 0 else 30) }

/** Per-bot rules, quiet hours and the daily summary, stored by the computer. */
@Composable internal fun NotificationRulesSection(state: AppState, store: AppStore) {
    var settings by remember { mutableStateOf(NotificationSettings()) }
    var pending by remember { mutableStateOf(0) }
    var loaded by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(store) {
        val view = store.notificationRules()
        if (view != null) { settings = view.settings; pending = view.pending.size }
        loaded = true
    }
    CardSection("Notification rules", "Per bot and event; the most specific rule wins. A daily summary replaces individual notifications.") {
        if (!loaded) {
            row { Text("Reading rules…", style = Type.callout, color = Palette.secondary) }
            return@CardSection
        }
        row {
            ValueRow("Time zone") {
                PlainTextField(settings.timezone, { settings = settings.copy(timezone = it) },
                    Modifier.fillMaxWidth(), "Empty uses this computer's zone", singleLine = true)
            }
        }
        row {
            ValueRow("Quiet from") { TimeMenu(settings.quietStart) { settings = settings.copy(quietStart = it) } }
        }
        row {
            ValueRow("Quiet until") { TimeMenu(settings.quietEnd) { settings = settings.copy(quietEnd = it) } }
        }
        row {
            ValueRow("Summary") {
                DropdownMenu({
                    listOf(
                        MenuItem("Individual notifications", selected = settings.digest == "off") { settings = settings.copy(digest = "off") },
                        MenuItem("One daily summary", selected = settings.digest == "daily") { settings = settings.copy(digest = "daily") },
                    )
                }) { Text(if (settings.digest == "daily") "Daily" else "Individual", style = Type.caption) }
            }
        }
        if (settings.digest == "daily") row {
            ValueRow("Summary at") {
                DropdownMenu({
                    (0 until 24).map { hour ->
                        val label = String.format("%02d:00", hour)
                        MenuItem(label, selected = settings.digestHour == hour) { settings = settings.copy(digestHour = hour) }
                    }
                }) { Text(String.format("%02d:00", settings.digestHour), style = Type.caption) }
            }
        }
        if (pending > 0) row { Text("$pending waiting for the next summary.", style = Type.caption, color = Palette.secondary) }
        settings.rules.forEach { rule ->
            row {
                Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        DropdownMenu({
                            buildList {
                                add(MenuItem("All bots", selected = rule.botId == null) {
                                    settings = settings.copy(rules = settings.rules.map { if (it.id == rule.id) it.copy(botId = null) else it })
                                })
                                state.bots.filterNot { it.hidden }.forEach { bot ->
                                    add(MenuItem(bot.name, selected = rule.botId == bot.id) {
                                        settings = settings.copy(rules = settings.rules.map { if (it.id == rule.id) it.copy(botId = bot.id) else it })
                                    })
                                }
                            }
                        }) { Text(rule.botId?.let { id -> state.bots.firstOrNull { it.id == id }?.name } ?: "All bots", style = Type.caption) }
                        DropdownMenu({
                            ruleEvents.map { (id, label) ->
                                MenuItem(label, selected = rule.event == id) {
                                    settings = settings.copy(rules = settings.rules.map { if (it.id == rule.id) it.copy(event = id) else it })
                                }
                            }
                        }) { Text(ruleEvents.first { it.first == rule.event }.second, style = Type.caption) }
                        DropdownMenu({
                            ruleChannels.map { (id, label) ->
                                MenuItem(label, selected = rule.channel == id) {
                                    settings = settings.copy(rules = settings.rules.map { if (it.id == rule.id) it.copy(channel = id) else it })
                                }
                            }
                        }) { Text(ruleChannels.first { it.first == rule.channel }.second, style = Type.caption) }
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        TimeMenu(rule.quietStart) { value ->
                            settings = settings.copy(rules = settings.rules.map { if (it.id == rule.id) it.copy(quietStart = value) else it })
                        }
                        TimeMenu(rule.quietEnd) { value ->
                            settings = settings.copy(rules = settings.rules.map { if (it.id == rule.id) it.copy(quietEnd = value) else it })
                        }
                        LinkButton("Remove", color = Palette.danger) {
                            settings = settings.copy(rules = settings.rules - rule)
                        }
                    }
                }
            }
        }
        row {
            SecondaryButton("Add rule") {
                settings = settings.copy(rules = settings.rules + NotificationRule(UUID.randomUUID().toString(),
                    state.bots.firstOrNull { !it.hidden }?.id, "all", "push"))
            }
        }
        row {
            SecondaryButton("Save rules") {
                val saved = store.saveNotificationRules(settings)
                if (saved == null) error = "The rules couldn't be saved. Check the connection."
                else { settings = saved.settings; pending = saved.pending.size; error = null }
            }
        }
        error?.let { row { Text(it, style = Type.caption, color = Palette.danger) } }
    }
}

@Composable private fun TimeMenu(value: Int?, choose: (Int?) -> Unit) {
    DropdownMenu({
        quietTimes.map { (minutes, label) -> MenuItem(label, selected = minutes == value) { choose(minutes) } }
    }) { Text(quietTimes.first { it.first == value }.second, style = Type.caption) }
}
