package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.unit.dp
import com.codync.android.core.SubscriptionStatus
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import java.text.DateFormat
import java.util.Date
import java.util.Locale

/** Codync Cloud on this computer: the plan, the hosted computer, limits and the move off it (iOS `SubscriptionView`). */
@Composable internal fun SubscriptionSheet(store: AppStore) {
    var data by remember { mutableStateOf<SubscriptionStatus?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var actionError by remember { mutableStateOf<String?>(null) }
    var loading by remember { mutableStateOf(true) }
    var busy by remember { mutableStateOf(false) }
    var attempt by remember { mutableIntStateOf(0) }
    val scope = rememberCoroutineScope()
    val open = LocalUriHandler.current
    LaunchedEffect(store, attempt) {
        loading = true
        error = null
        actionError = null
        busy = false
        try { data = store.subscriptionStatus() }
        catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { error = failure.message ?: "Couldn't read Codync Cloud." }
        finally { loading = false }
    }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({ Text(tr("Codync Cloud"), style = Type.body.semibold, color = Palette.text) },
            trailing = { IconButton(tr("Refresh"), "arrow.clockwise") { attempt++ } })
        CardForm {
            val status = data
            when {
                loading -> CardSection { row { Spinner() } }
                error != null -> CardSection(footer = tr("This computer keeps working with or without a subscription.")) {
                    row { Text(error!!, color = Palette.danger, style = Type.body) }
                    row { SecondaryButton(tr("Try again"), clickLabel = tr("Reads the plan again from Codync."), action = { attempt++ }) }
                }
                status != null -> SubscriptionContent(status, busy, actionError, open) {
                    scope.launch {
                        busy = true
                        actionError = null
                        try { data = store.retrySubscriptionProvisioning() }
                        catch (cancelled: CancellationException) { throw cancelled }
                        catch (failure: Exception) { actionError = failure.message ?: "Couldn't set up the cloud computer." }
                        finally { busy = false }
                    }
                }
            }
        }
    }
}

@Composable private fun SubscriptionContent(status: SubscriptionStatus, busy: Boolean, actionError: String?,
    open: androidx.compose.ui.platform.UriHandler, onRetry: () -> Unit) {
    CardSection(footer = tr(status.localNotice)) {
        val warning = status.warning
        if (warning != null) row { Text(tr(warning), color = Palette.danger, style = Type.body) }
        row {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                    Text(tr(status.notice), style = Type.body, color = Palette.text)
                    Text(tr(status.nextStep), style = Type.caption, color = Palette.secondary)
                }
                Text(tr(stateLabel(status.status)), style = Type.caption,
                    color = if (status.status == "failed") Palette.danger else Palette.secondary)
            }
        }
        if (status.plan == "managed" && !status.provider.available) {
            row { Text(tr(status.provider.notice), style = Type.caption, color = Palette.warning) }
        }
        val computer = status.hostedComputer
        if (computer != null) {
            row {
                ValueRow(computer.name, value = listOfNotNull(
                    tr(machineLabel(computer.state)), computer.address, computer.region).joinToString(" · "))
            }
        }
        for (line in dates(status)) row { Text(line, style = Type.caption, color = Palette.secondary) }
        val message = actionError
        if (message != null) row { Text(tr(message), color = Palette.danger, style = Type.body) }
        if (hasActions(status)) row {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                val plansUrl = status.plansUrl
                if (status.actions.canChoosePlan && plansUrl != null) {
                    PrimaryButton(tr(if (status.plan == "managed") "Change plan" else "See plans"),
                        clickLabel = tr("Opens the plan page in your browser.")) { open.openUri(plansUrl) }
                }
                val manageUrl = status.manageUrl
                if (status.actions.canManageBilling && manageUrl != null) {
                    SecondaryButton(tr("Manage billing"), clickLabel = tr("Opens billing in your browser.")) { open.openUri(manageUrl) }
                }
                if (status.actions.canRetry) {
                    SecondaryButton(retryLabel(status, busy), enabled = !busy,
                        clickLabel = tr("Asks Codync to set up or check the cloud computer."), action = onRetry)
                }
            }
        }
    }
    if (status.plan == "managed") {
        val rows = subscriptionRows(status)
        if (rows.isNotEmpty()) CardSection("Plan limits", footer = tr(status.limitsNotice)) {
            for (item in rows) row {
                ValueRow(tr(item.label), value = item.value)
                if (item.over) Text(tr("Over the plan's limit"), style = Type.caption, color = Palette.danger)
            }
        }
    }
    if (status.migration.state == "ready") {
        CardSection("Moving this computer",
            footer = tr("Bots, their settings, routines, memory and artifact metadata; no credentials, folders, conversations or artifact contents.")) {
            row {
                Text(tr("Bundle ready: {bots} bots, {routines} routines, {notes} memory notes and {artifacts} artifact records.")
                    .replace("{bots}", status.migration.bots.toString())
                    .replace("{routines}", status.migration.routines.toString())
                    .replace("{notes}", status.migration.memoryNotes.toString())
                    .replace("{artifacts}", status.migration.artifacts.toString()), style = Type.body, color = Palette.text)
            }
            val exportedAt = status.migration.exportedAt
            if (exportedAt != null) {
                row { Text(tr("Prepared {when}.").replace("{when}", date(exportedAt)), style = Type.caption, color = Palette.tertiary) }
            }
        }
    }
    CardSection("Cloud activity", footer = tr(status.billingNotice)) {
        if (status.activity.isEmpty()) row { Text(tr("Nothing recorded yet."), color = Palette.secondary) }
        for (event in status.activity) row {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(tr(event.action), Modifier.weight(1f), style = Type.body, color = Palette.text)
                Text(date(event.at), style = Type.caption, color = Palette.tertiary)
            }
        }
    }
}

private data class SubRow(val label: String, val value: String, val over: Boolean)

@Composable private fun subscriptionRows(status: SubscriptionStatus): List<SubRow> {
    val limits = status.limits
    val rows = mutableListOf<SubRow>()
    if (limits.hostedComputers > 0) {
        val used = status.usage?.hostedComputers ?: if (status.hostedComputer != null) 1 else 0
        rows += SubRow("Hosted computers", "${number(used.toDouble())} ${tr("of")} ${number(limits.hostedComputers.toDouble())}",
            used > limits.hostedComputers)
    }
    val cpu = status.usage?.cpuHours ?: 0.0
    if (limits.cpuHoursPerMonth > 0 || cpu > 0) {
        rows += SubRow("CPU this month", if (limits.cpuHoursPerMonth > 0)
            "${number(cpu)} ${tr("of")} ${number(limits.cpuHoursPerMonth)} ${tr("hours")}" else "${number(cpu)} ${tr("hours")}",
            limits.cpuHoursPerMonth > 0 && cpu > limits.cpuHoursPerMonth)
    }
    val storage = status.usage?.storageGb ?: 0.0
    if (limits.storageGb > 0 || storage > 0) {
        rows += SubRow("Storage", if (limits.storageGb > 0)
            "${number(storage)} ${tr("of")} ${number(limits.storageGb)} GB" else "${number(storage)} GB",
            limits.storageGb > 0 && storage > limits.storageGb)
    }
    val machine = listOfNotNull(
        if (limits.vcpus > 0) "${limits.vcpus} vCPU" else null,
        if (limits.memoryGb > 0) "${limits.memoryGb} GB RAM" else null,
        if (limits.diskGb > 0) "${limits.diskGb} GB ${tr("disk")}" else null,
    ).joinToString(" · ")
    if (machine.isNotEmpty()) rows += SubRow("Included computer", machine, false)
    if (limits.backupDays > 0) rows += SubRow("Daily backups", "${limits.backupDays} ${tr("days")}", false)
    return rows
}

private fun number(value: Double): String =
    if (value % 1.0 == 0.0) value.toLong().toString() else String.format(Locale.US, "%.1f", value)

private fun hasActions(status: SubscriptionStatus): Boolean =
    (status.actions.canChoosePlan && status.plansUrl != null) ||
        (status.actions.canManageBilling && status.manageUrl != null) || status.actions.canRetry

/** A provisioning plan with no machine starts it; one with a machine checks it; a failed one retries. */
@Composable private fun retryLabel(status: SubscriptionStatus, busy: Boolean): String {
    if (busy) return tr(if (status.status == "failed") "Trying…" else if (status.hostedComputer == null) "Setting up…" else "Checking…")
    return tr(if (status.status == "failed") "Try again" else if (status.hostedComputer == null) "Set up now" else "Check again")
}

@Composable private fun dates(status: SubscriptionStatus): List<String> {
    val lines = mutableListOf<String>()
    val graceEndsAt = status.graceEndsAt
    if (status.status == "pastDue" && graceEndsAt != null) {
        lines += tr("The cloud computer stops on {date}.").replace("{date}", date(graceEndsAt))
    }
    val periodEnd = status.periodEnd
    if (periodEnd != null) {
        lines += tr("Current period ends {date}.").replace("{date}", date(periodEnd))
    }
    val keepStoppedUntil = status.keepStoppedUntil
    if (status.status == "canceled" && keepStoppedUntil != null) {
        lines += tr("Its disk is kept until {date}.").replace("{date}", date(keepStoppedUntil))
    }
    return lines
}

private fun date(at: Long): String = DateFormat.getDateInstance().format(Date(at))

private fun stateLabel(state: String): String = when (state) {
    "localOnly" -> "On its own"
    "provisioning" -> "Being set up"
    "active" -> "Active"
    "pastDue" -> "Payment due"
    "canceled" -> "Ended"
    "failed" -> "Couldn't be set up"
    else -> state
}

private fun machineLabel(state: String): String = when (state) {
    "provisioning" -> "Starting"
    "running" -> "Running"
    "stopped" -> "Stopped"
    "failed" -> "Failed"
    else -> state
}
