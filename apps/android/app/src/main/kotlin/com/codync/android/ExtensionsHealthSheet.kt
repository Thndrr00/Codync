package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.AcpAdapter
import com.codync.android.core.AcpAdapterOverview
import com.codync.android.core.ConnectorHealthOverview
import com.codync.android.core.CredentialAuditLine
import com.codync.android.core.CredentialReference
import com.codync.android.core.CredentialVault
import com.codync.android.core.PluginReviewQueue
import com.codync.android.core.PluginReviewSummary
import com.codync.android.core.PluginRisk
import com.codync.android.design.CardForm
import com.codync.android.design.CardSection
import com.codync.android.design.CodyncSheet
import com.codync.android.design.IconButton
import com.codync.android.design.ModalHeader
import com.codync.android.design.Palette
import com.codync.android.design.SecondaryButton
import com.codync.android.design.Spinner
import com.codync.android.design.Symbol
import com.codync.android.design.Type
import com.codync.android.design.ValueRow
import com.codync.android.design.pill
import com.codync.android.design.semibold
import com.codync.android.design.tr
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/** Extension health on Android (iOS `ExtensionsHealthView`): connectors, vault references, plugin review and adapters. */
@Composable internal fun ExtensionsHealthSheet(store: AppStore) {
    var connectors by remember { mutableStateOf<ConnectorHealthOverview?>(null) }
    var vault by remember { mutableStateOf<CredentialVault?>(null) }
    var audit by remember { mutableStateOf<List<CredentialAuditLine>>(emptyList()) }
    var queue by remember { mutableStateOf<PluginReviewQueue?>(null) }
    var adapters by remember { mutableStateOf<AcpAdapterOverview?>(null) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf<String?>(null) }
    var unavailable by remember { mutableStateOf<List<String>>(emptyList()) }
    var busy by remember { mutableStateOf<String?>(null) }
    var attempt by remember { mutableIntStateOf(0) }
    var rotating by remember { mutableStateOf<CredentialReference?>(null) }
    var expiring by remember { mutableStateOf<CredentialReference?>(null) }
    var reviewing by remember { mutableStateOf<PluginReviewSummary?>(null) }
    var reminderCount by remember { mutableIntStateOf(0) }
    val scope = rememberCoroutineScope()

    fun reload() { attempt++ }

    fun act(key: String, work: suspend () -> Unit) {
        busy = key
        error = null
        scope.launch {
            try { work(); reload() }
            catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { error = failure.message ?: "The action didn't finish." }
            finally { busy = null }
        }
    }

    LaunchedEffect(store, attempt) {
        if (connectors == null) loading = true
        error = null
        connectors = store.loadConnectorHealth()
        vault = store.loadCredentialVault()
        queue = store.loadPluginReviewQueue()
        adapters = store.loadAcpAdapters()
        audit = runCatching { store.credentialAudit().lines }.getOrDefault(emptyList())
        reminderCount = runCatching { store.credentialReminders()?.items?.size ?: 0 }.getOrDefault(0)
        unavailable = listOfNotNull(
            if (connectors == null) "Connectors" else null,
            if (vault == null) "Credentials" else null,
            if (queue == null) "Plugin review" else null,
            if (adapters == null) "Agent adapters" else null,
        )
        if (connectors == null && vault == null && queue == null && adapters == null) {
            error = "Update Codync on this computer to see its extension health."
        }
        loading = false
    }

    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({
            Symbol("stethoscope", size = 24.dp, tint = Palette.text)
            Spacer(Modifier.width(8.dp))
            Text(tr("Extensions health"), style = Type.body.semibold, color = Palette.text, maxLines = 1,
                overflow = TextOverflow.Ellipsis)
        }, trailing = {
            IconButton("Refresh", "arrow.clockwise") { store.refreshBackends(); reload() }
        })
        CardForm {
            if (loading) {
                CardSection {
                    row {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Spinner(12.dp)
                            Spacer(Modifier.width(10.dp))
                            Text(tr("Checking this computer's extensions…"), style = Type.body, color = Palette.secondary)
                        }
                    }
                }
            } else {
                error?.let { message ->
                    CardSection(footer = message) {
                        row { Text(tr("Some checks didn't finish."), style = Type.body, color = Palette.danger) }
                    }
                }
                if (unavailable.isNotEmpty()) {
                    CardSection(footer = "Update Codync on this computer to see this panel.") {
                        row { Text(tr("Not available:") + " " + unavailable.joinToString(", "), style = Type.body, color = Palette.secondary) }
                    }
                }
                connectorSections(store, connectors, busy, ::act)
                credentialSection(store, vault, audit, reminderCount, busy, onRotate = { rotating = it }, onExpiry = { expiring = it }, ::act)
                pluginSection(queue?.items.orEmpty(), onReview = { reviewing = it })
                adapterSection(store, adapters?.adapters.orEmpty(), ::reload)
            }
        }
    }

    CodyncSheet(rotating != null, { rotating = null }) {
        rotating?.let { item ->
            RotateCredentialSheet(store, item, onClose = { rotating = null }, onChanged = ::reload)
        }
    }
    CodyncSheet(expiring != null, { expiring = null }) {
        expiring?.let { item ->
            CredentialExpirySheet(store, item, onClose = { expiring = null }, onChanged = ::reload)
        }
    }
    CodyncSheet(reviewing != null, { reviewing = null }) {
        reviewing?.let { item ->
            PluginReviewSheet(store, item, onClose = { reviewing = null }, onChanged = ::reload)
        }
    }
}

@Composable private fun connectorSections(store: AppStore, overview: ConnectorHealthOverview?, busy: String?,
    act: (String, suspend () -> Unit) -> Unit) {
    val items = overview?.items.orEmpty()
    if (overview == null) return
    if (items.isEmpty()) {
        CardSection("Connectors", footer = "Install an MCP server from Extensions to see its health here.") {
            row { Text(tr("No connectors are installed."), style = Type.body, color = Palette.secondary) }
        }
        return
    }
    CardSection(footer = "Each connector is tested in turn; a failure is retried twice before it counts, so a slow server doesn't read as broken.") {
        row {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Text(tr("{count} connectors installed").replace("{count}", items.size.toString()), Modifier.weight(1f),
                    style = Type.body, color = Palette.text)
                SecondaryButton(if (busy == "test-all") tr("Testing all…") else tr("Test all"), enabled = busy == null) {
                    act("test-all") { store.testAllConnectors() }
                }
            }
        }
    }
    for (connector in items) {
        CardSection(connector.name, footer = connector.failureLine) {
            row { ValueRow("State", value = if (connector.enabled) tr("On") else tr("Off")) }
            row { ValueRow("Sign-in", value = connector.authLabel) }
            row { ValueRow("Tools", value = connector.toolCount.toString()) }
            val lastOk = connector.lastTest?.ok
            if (lastOk != null) row {
                val attempts = connector.lastTest?.attempts ?: 1
                val line = if (attempts > 1) "${if (lastOk) tr("Passed") else tr("Failed")} · ${tr("tries")} $attempts"
                    else if (lastOk) tr("Passed") else tr("Failed")
                ValueRow("Last test", value = line)
            }
            if (connector.tools.isNotEmpty()) row {
                Text(connector.tools.take(6).joinToString(" · ") { it.tool }, style = Type.caption, color = Palette.secondary)
            }
            row {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    SecondaryButton(tr("Test"), enabled = busy == null, clickLabel = tr("Test ${connector.name}")) {
                        act("test-${connector.id}") { store.testConnector(connector.id) }
                    }
                    SecondaryButton(if (connector.enabled) tr("Disable") else tr("Enable"), enabled = busy == null,
                        clickLabel = tr(if (connector.enabled) "Disable ${connector.name}" else "Enable ${connector.name}")) {
                        act("toggle-${connector.id}") { store.setConnectorEnabled(connector.id, !connector.enabled) }
                    }
                    SecondaryButton(tr("Reinstall"), enabled = busy == null, clickLabel = tr("Reinstall ${connector.name}")) {
                        act("reinstall-${connector.id}") { store.reinstallConnector(connector.id) }
                    }
                }
            }
            if (busy == "test-${connector.id}" || busy == "toggle-${connector.id}" || busy == "reinstall-${connector.id}" || busy == "test-all") {
                row { Spinner(12.dp) }
            }
        }
    }
}

@Composable private fun credentialSection(store: AppStore, vault: CredentialVault?, audit: List<CredentialAuditLine>,
    reminderCount: Int, busy: String?, onRotate: (CredentialReference) -> Unit, onExpiry: (CredentialReference) -> Unit,
    act: (String, suspend () -> Unit) -> Unit) {
    if (vault == null) return
    CardSection("Credentials", footer = "References only. Values stay encrypted on the computer; replace a connector's value where the connector uses it. An expiry is a reminder; it changes nothing about the value.") {
        if (reminderCount > 0) row {
            Text(tr("{count} due · expired or expiring soon").replace("{count}", reminderCount.toString()),
                style = Type.caption, color = Palette.danger)
        }
        if (vault.items.isEmpty()) row {
            Text(tr("No saved credentials yet."), style = Type.body, color = Palette.secondary)
        }
        for (item in vault.items) row {
            Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(item.label, style = Type.body, color = Palette.text)
                        Text(item.serviceName, style = Type.caption, color = Palette.secondary)
                        item.expiryLine?.let { line ->
                            Text(line, style = Type.caption,
                                color = when (item.expiry?.state) {
                                    "expired" -> Palette.danger
                                    "soon" -> Palette.warning
                                    else -> Palette.tertiary
                                })
                        }
                    }
                    ButtonRow {
                        SecondaryButton(tr("Test"), enabled = busy == null, clickLabel = tr("Test ${item.label}")) {
                            act("cred-${item.id}") { store.testCredential(item.id) }
                        }
                        SecondaryButton(tr("Rotate"), enabled = busy == null, clickLabel = tr("Rotate ${item.label}")) {
                            if (item.requiresValue) onRotate(item)
                            else act("rotate-${item.id}") { store.rotateCredential(item.id) }
                        }
                        SecondaryButton(tr("Expiry…"), enabled = busy == null) {
                            onExpiry(item)
                        }
                    }
                }
            }
        }
        if (audit.isNotEmpty()) row {
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(tr("Recent credential activity"), style = Type.caption, color = Palette.secondary)
                for (line in audit.take(5)) Text("${line.action} · ${line.detail}", style = Type.caption, color = Palette.secondary)
            }
        }
    }
}

@Composable private fun pluginSection(items: List<PluginReviewSummary>, onReview: (PluginReviewSummary) -> Unit) {
    CardSection("Plugin review", footer = "A plugin installs nothing until you approve it; approving installs the files and permissions shown in its review.") {
        if (items.isEmpty()) row {
            Text(tr("No plugin waits for review."), style = Type.body, color = Palette.secondary)
        }
        for (item in items) row {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        item.risk?.let { risk -> RiskPill(risk) }
                        Text(item.title, style = Type.body, color = Palette.text)
                    }
                    Text("${item.kind} · ${item.version} · ${item.fileCount} files", style = Type.caption, color = Palette.secondary)
                    Text(item.permissions.actions.joinToString(" "), style = Type.caption, color = Palette.secondary)
                }
                SecondaryButton(tr("Review"), clickLabel = tr("Review ${item.title}")) { onReview(item) }
            }
        }
    }
}

/** The pending-approval risk as a colored pill. */
@Composable internal fun RiskPill(risk: PluginRisk) {
    val color = when (risk.level) {
        "high" -> Palette.danger
        "medium" -> Palette.warning
        else -> Palette.secondary
    }
    Text(risk.label, style = Type.caption, color = color,
        modifier = Modifier.pill(color.copy(alpha = 0.16f)).padding(horizontal = 7.dp, vertical = 1.dp))
}

@Composable private fun adapterSection(store: AppStore, items: List<AcpAdapter>, reload: () -> Unit) {
    if (items.isEmpty()) return
    val scope = rememberCoroutineScope()
    var refreshing by remember { mutableStateOf(false) }
    CardSection("Agent adapters", footer = "Full workaround details and upstream issues are on the desktop and in the terminal.") {
        row {
            SecondaryButton(if (refreshing) tr("Refreshing…") else tr("Refresh adapters"), enabled = !refreshing) {
                refreshing = true
                scope.launch {
                    try { store.refreshAcpAdapters(); reload() } finally { refreshing = false }
                }
            }
        }
        for (adapter in items) row {
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Row(Modifier.fillMaxWidth()) {
                    Text(adapter.name, Modifier.weight(1f), style = Type.body, color = Palette.text)
                    Text(adapter.health.message, style = Type.caption, color = Palette.secondary)
                }
                Text("${adapter.versionLine} · ${adapter.workarounds.size} workarounds · ${adapter.upstreamIssues.size} upstream issues",
                    style = Type.caption, color = Palette.secondary)
                for (issue in adapter.upstreamIssues) {
                    val links = issue.links.orEmpty().ifEmpty { listOfNotNull(issue.url) }
                    for (link in links) {
                        Text(link, style = Type.caption, color = Palette.accent, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                }
                adapter.failures.firstOrNull()?.let { failure ->
                    Text("${failure.botName}: ${failure.text}", style = Type.caption, color = Palette.danger, maxLines = 2,
                        overflow = TextOverflow.Ellipsis)
                }
            }
        }
    }
}

/** A small horizontal button group. */
@Composable private fun ButtonRow(content: @Composable () -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) { content() }
}
