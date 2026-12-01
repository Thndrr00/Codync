package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import com.codync.android.core.SecurityCenter
import com.codync.android.core.SecurityDevice
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import java.text.DateFormat
import java.util.Date

@Composable internal fun SecurityCenterSheet(store: AppStore) {
    var data by remember { mutableStateOf<SecurityCenter?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var loading by remember { mutableStateOf(true) }
    var attempt by remember { mutableIntStateOf(0) }
    var target by remember { mutableStateOf<SecurityDevice?>(null) }
    val scope = rememberCoroutineScope()
    LaunchedEffect(store, attempt) {
        loading = true
        error = null
        try { data = store.securityCenter() }
        catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { error = failure.message ?: "Couldn't read the security center." }
        finally { loading = false }
    }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({ Text(tr("Security center"), style = Type.body.semibold, color = Palette.text) },
            trailing = { IconButton(tr("Refresh"), "arrow.clockwise") { attempt++ } })
        CardForm {
            val report = data
            when {
                loading -> CardSection { row { Spinner() } }
                error != null -> CardSection(footer = error) { row { SecondaryButton(tr("Try again"), action = { attempt++ }) } }
                report != null -> {
                    CardSection(footer = tr(report.revocationNotice)) {
                        row { ValueRow(tr("Computer signing key"), value = report.signKey) }
                        row { ValueRow(tr("Computer encryption key"), value = report.boxKey) }
                    }
                    if (report.devices.isEmpty()) CardSection {
                        row { Text(tr("No devices have access."), color = Palette.secondary) }
                    }
                    for (device in report.devices) CardSection(deviceTitle(device)) {
                        val scopes = device.scopes.ifEmpty { listOf("no scopes") }.map { tr(it) }.joinToString(", ")
                        row { ValueRow(tr("State"), value = tr(if (device.connected) "Connected" else "Disconnected")) }
                        row { ValueRow(tr("Scopes"), value = scopes) }
                        row { ValueRow(tr("Source"), value = tr(if (device.source == "account") "Approved through the account" else "Paired with a QR code")) }
                        row { ValueRow(tr("Public device key"), value = device.key) }
                        row { ValueRow(tr("Last access"), value = device.lastSeenAt?.let(::securityTime) ?: tr("Not recorded")) }
                        for (alert in device.alerts) row { Text(tr(alert), color = Palette.danger, style = Type.body) }
                        if (device.canRevoke) row { SecondaryButton(tr("Revoke access"), action = { target = device }) }
                    }
                    CardSection("Security activity", footer = tr(report.activityNotice)) {
                        if (report.activity.isEmpty()) row { Text(tr("No recorded security activity."), color = Palette.secondary) }
                        for (event in report.activity) row { ValueRow(event.action, value = securityTime(event.at)) }
                    }
                }
            }
        }
    }
    CodyncDialog("Revoke access?", target != null, { target = null }, data?.let { tr(it.revocationNotice) }) {
        listOfNotNull(target?.let { device -> DialogAction("Revoke access", destructive = true) {
            scope.launch {
                try { store.revokeSecurityDevice(device.key); attempt++ }
                catch (cancelled: CancellationException) { throw cancelled }
                catch (failure: Exception) { error = failure.message ?: "Couldn't revoke access." }
            }
        } })
    }
}
@Composable private fun deviceTitle(device: SecurityDevice): String =
    if (device.isCurrent) tr("{name} (this device)").replace("{name}", device.name) else device.name

private fun securityTime(at: Long): String = DateFormat.getDateTimeInstance().format(Date(at))
