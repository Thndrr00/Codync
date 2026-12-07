package com.codync.android

import androidx.compose.foundation.background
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
    var devices by remember { mutableStateOf(emptyList<NotificationDevice>()) }
    var previewOpen by remember { mutableStateOf(false) }
    var zoneOpen by remember { mutableStateOf(false) }
    var loaded by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(store) {
        val view = store.notificationRules()
        if (view != null) { settings = view.settings; pending = view.pending.size; devices = view.devices }
        loaded = true
    }
    CardSection("Notification rules", "Per bot and event; the most specific rule wins. A daily summary replaces individual notifications.") {
        if (!loaded) {
            row { Text("Reading rules…", style = Type.callout, color = Palette.secondary) }
            return@CardSection
        }
        row {
            ValueRow("Time zone") {
                ZoneButton(settings.timezone) { zoneOpen = true }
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
        if (pending > 0) row {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("$pending waiting for the next summary.", style = Type.caption, color = Palette.secondary)
                if (settings.digest == "daily") LinkButton("Preview") { previewOpen = true }
            }
        }
        if (devices.isNotEmpty()) {
            row { Text("Per device", style = Type.caption, color = Palette.secondary) }
            devices.forEach { device -> DeviceRuleRow(device, settings) { change ->
                settings = settings.copy(deviceRules = settings.deviceRules.filter { it.device != device.key } + change)
                store.action("deviceRule:${device.key}") {
                    val answer = store.setDeviceNotificationRule(change)
                    if (answer != null) { settings = answer.settings; pending = answer.pending.size; devices = answer.devices }
                }
            } onClear = {
                settings = settings.copy(deviceRules = settings.deviceRules.filter { it.device != device.key })
                store.action("deviceRule:${device.key}") {
                    val answer = store.clearDeviceNotificationRule(device.key)
                    if (answer != null) { settings = answer.settings; pending = answer.pending.size; devices = answer.devices }
                }
            } }
        }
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
                else { settings = saved.settings; pending = saved.pending.size; devices = saved.devices; error = null }
            }
        }
        error?.let { row { Text(it, style = Type.caption, color = Palette.danger) } }
    }
    if (zoneOpen) CodyncSheet(true, { zoneOpen = false }) {
        ZonePicker(settings.timezone) { zone -> settings = settings.copy(timezone = zone); zoneOpen = false }
    }
    if (previewOpen) CodyncSheet(true, { previewOpen = false }) {
        DigestPreviewSheet(store)
    }
}

/** One device's channel, summary and quiet window, which win over the shared rules. */
@Composable private fun DeviceRuleRow(
    device: NotificationDevice,
    settings: NotificationSettings,
    onChange: (DeviceNotificationRule) -> Unit,
    onClear: () -> Unit,
) {
    val rule = settings.deviceRules.firstOrNull { it.device == device.key }
    val current = rule ?: DeviceNotificationRule(device = device.key, name = device.name)
    row {
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(device.name, style = Type.caption)
                if (rule != null) LinkButton("Follow the shared rules") { onClear() }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                DropdownMenu({
                    listOf("" to "Shared", "push" to "Notification", "inApp" to "In app only", "off" to "Off").map { (id, label) ->
                        MenuItem(label, selected = current.channel == id) { onChange(current.copy(channel = id)) }
                    }
                }) { Text(labelFor(current.channel, empty = "Shared", "push" to "Notification", "inApp" to "In app", "off" to "Off"), style = Type.caption) }
                DropdownMenu({
                    listOf("" to "Shared summary", "off" to "No summary", "daily" to "One daily summary").map { (id, label) ->
                        MenuItem(label, selected = current.digest == id) { onChange(current.copy(digest = id)) }
                    }
                }) { Text(labelFor(current.digest, empty = "Shared", "off" to "No summary", "daily" to "Daily"), style = Type.caption) }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                TimeMenu(current.quietStart) { onChange(current.copy(quietStart = it)) }
                TimeMenu(current.quietEnd) { onChange(current.copy(quietEnd = it)) }
            }
        }
    }
}

private fun labelFor(value: String, empty: String, vararg pairs: Pair<String, String>): String =
    pairs.firstOrNull { it.first == value }?.second ?: empty

/** What the next summary will send, as the host builds it. */
@Composable private fun DigestPreviewSheet(store: AppStore) {
    var pending by remember { mutableStateOf(emptyList<DigestItem>()) }
    var sent by remember { mutableStateOf(false) }
    LaunchedEffect(store) { pending = store.notificationRules()?.pending.orEmpty() }
    Column(Modifier.fillMaxWidth().background(Palette.background)) {
        ModalHeader("Next summary") {
            Text("Preview", style = Type.caption, color = Palette.secondary)
        }
        val preview = DigestPreview.of(pending.map { DigestLine(it.botName, it.title, it.body) })
        if (preview.lines.isEmpty()) {
            Text("Nothing is waiting for the next summary.", Modifier.padding(20.dp), style = Type.callout, color = Palette.secondary)
        } else {
            Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(preview.title, style = Type.headline, color = Palette.text)
                preview.lines.forEach { Text(it, style = Type.callout, color = Palette.text) }
                SecondaryButton(if (sent) "Sent" else "Send it now") {
                    store.action("flushDigest") {
                        val answer = store.flushDigest()
                        sent = answer
                        if (answer) pending = store.notificationRules()?.pending.orEmpty()
                    }
                }
            }
        }
    }
}

@Composable private fun TimeMenu(value: Int?, choose: (Int?) -> Unit) {
    DropdownMenu({
        quietTimes.map { (minutes, label) -> MenuItem(label, selected = minutes == value) { choose(minutes) } }
    }) { Text(quietTimes.first { it.first == value }.second, style = Type.caption) }
}
