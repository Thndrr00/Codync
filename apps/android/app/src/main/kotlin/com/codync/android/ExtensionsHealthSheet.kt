package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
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
import com.codync.android.core.PluginReview
import com.codync.android.core.PluginReviewQueue
import com.codync.android.core.PluginReviewSummary
import com.codync.android.design.CardForm
import com.codync.android.design.CardSection
import com.codync.android.design.CodyncSheet
import com.codync.android.design.IconButton
import com.codync.android.design.ModalHeader
import com.codync.android.design.Palette
import com.codync.android.design.PrimaryButton
import com.codync.android.design.SecondaryButton
import com.codync.android.design.Spinner
import com.codync.android.design.Symbol
import com.codync.android.design.Type
import com.codync.android.design.ValueRow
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
    var reviewing by remember { mutableStateOf<PluginReviewSummary?>(null) }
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
                credentialSection(store, vault, audit, busy, onRotate = { rotating = it }, ::act)
                pluginSection(queue?.items.orEmpty(), onReview = { reviewing = it })
                adapterSection(adapters?.adapters.orEmpty())
            }
        }
    }

    CodyncSheet(rotating != null, { rotating = null }) {
        rotating?.let { item ->
            RotateCredentialSheet(store, item, onClose = { rotating = null }, onChanged = ::reload)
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
    for (connector in items) {
        CardSection(connector.name, footer = connector.failureLine) {
            row { ValueRow("State", value = if (connector.enabled) tr("On") else tr("Off")) }
            row { ValueRow("Sign-in", value = connector.authLabel) }
            row { ValueRow("Tools", value = connector.toolCount.toString()) }
            val lastOk = connector.lastTest?.ok
            if (lastOk != null) row { ValueRow("Last test", value = if (lastOk) tr("Passed") else tr("Failed")) }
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
            if (busy == "test-${connector.id}" || busy == "toggle-${connector.id}" || busy == "reinstall-${connector.id}") {
                row { Spinner(12.dp) }
            }
        }
    }
}

@Composable private fun credentialSection(store: AppStore, vault: CredentialVault?, audit: List<CredentialAuditLine>,
    busy: String?, onRotate: (CredentialReference) -> Unit, act: (String, suspend () -> Unit) -> Unit) {
    if (vault == null) return
    CardSection("Credentials", footer = "References only. Values stay encrypted on the computer; replace a connector's value where the connector uses it.") {
        if (vault.items.isEmpty()) row {
            Text(tr("No saved credentials yet."), style = Type.body, color = Palette.secondary)
        }
        for (item in vault.items) row {
            Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(item.label, style = Type.body, color = Palette.text)
                        Text(item.serviceName, style = Type.caption, color = Palette.secondary)
                    }
                    ButtonRow {
                        SecondaryButton(tr("Test"), enabled = busy == null, clickLabel = tr("Test ${item.label}")) {
                            act("cred-${item.id}") { store.testCredential(item.id) }
                        }
                        SecondaryButton(tr("Rotate"), enabled = busy == null, clickLabel = tr("Rotate ${item.label}")) {
                            if (item.requiresValue) onRotate(item)
                            else act("rotate-${item.id}") { store.rotateCredential(item.id) }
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
                    Text(item.title, style = Type.body, color = Palette.text)
                    Text("${item.kind} · ${item.version} · ${item.fileCount} files", style = Type.caption, color = Palette.secondary)
                    Text(item.permissions.actions.joinToString(" "), style = Type.caption, color = Palette.secondary)
                }
                SecondaryButton(tr("Review"), clickLabel = tr("Review ${item.title}")) { onReview(item) }
            }
        }
    }
}

@Composable private fun adapterSection(items: List<AcpAdapter>) {
    if (items.isEmpty()) return
    CardSection("Agent adapters", footer = "Full workaround details and upstream issues are on the desktop and in the terminal.") {
        for (adapter in items) row {
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Row(Modifier.fillMaxWidth()) {
                    Text(adapter.name, Modifier.weight(1f), style = Type.body, color = Palette.text)
                    Text(adapter.health.message, style = Type.caption, color = Palette.secondary)
                }
                Text("${adapter.versionLine} · ${adapter.workarounds.size} workarounds · ${adapter.upstreamIssues.size} upstream issues",
                    style = Type.caption, color = Palette.secondary)
                adapter.failures.firstOrNull()?.let { failure ->
                    Text("${failure.botName}: ${failure.text}", style = Type.caption, color = Palette.danger, maxLines = 2,
                        overflow = TextOverflow.Ellipsis)
                }
            }
        }
    }
}

/** Replaces a provider value or rotates a secret Codync owns; the typed value never comes back. */
@Composable private fun RotateCredentialSheet(store: AppStore, item: CredentialReference, onClose: () -> Unit,
    onChanged: () -> Unit) {
    var value by remember(item.id) { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("Rotate ${item.label}", trailing = { IconButton("Close", "xmark", action = onClose) })
        CardForm {
            CardSection(item.serviceName, footer = "Paste the provider's new value. It is stored encrypted on the computer and is never shown again.") {
                row {
                    PlainInput(value, { value = it }, "New value", secret = true)
                }
                row {
                    PrimaryButton(if (busy) tr("Saving…") else tr("Save new value"), enabled = !busy && value.isNotBlank()) {
                        busy = true; error = null
                        scope.launch {
                            try {
                                store.rotateCredential(item.id, value)
                                value = ""
                                onChanged()
                                onClose()
                            } catch (cancelled: CancellationException) {
                                throw cancelled
                            } catch (failure: Exception) {
                                error = failure.message ?: "The credential wasn't replaced."
                            } finally { busy = false }
                        }
                    }
                }
            }
            error?.let { message -> CardSection { row { Text(message, style = Type.body, color = Palette.danger) } } }
        }
    }
}

/** The permissions, files, update diff and approve/revoke of one staged plugin. */
@Composable private fun PluginReviewSheet(store: AppStore, item: PluginReviewSummary, onClose: () -> Unit,
    onChanged: () -> Unit) {
    var review by remember(item.id, item.version) { mutableStateOf<PluginReview?>(null) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    LaunchedEffect(item.id, item.version) {
        review = runCatching { store.pluginReview(item.id, item.version) }.onFailure { error = it.message }.getOrNull()
    }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader(item.title, trailing = { IconButton("Close", "xmark", action = onClose) })
        CardForm {
            val current = review
            if (current == null) {
                CardSection(footer = error) {
                    row {
                        if (error == null) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Spinner(12.dp); Spacer(Modifier.width(10.dp))
                                Text(tr("Reading the plugin…"), style = Type.body, color = Palette.secondary)
                            }
                        } else {
                            Text(tr("The review isn't available."), style = Type.body, color = Palette.secondary)
                        }
                    }
                }
            } else {
                CardSection("Permissions", footer = current.permissions.files) {
                    for (action in current.permissions.actions) row { Text("• $action", style = Type.caption, color = Palette.text) }
                    row { Text(current.permissions.capabilities.joinToString(" · "), style = Type.caption, color = Palette.secondary) }
                }
                CardSection("Files", footer = "${current.files.size} files, read only. Nothing in a plugin is executed.") {
                    for (file in current.files.take(20)) row { Text("${file.path} · ${file.size} bytes", style = Type.caption, color = Palette.text) }
                    if (current.files.size > 20) row {
                        Text(tr("And more files in the review on the desktop."), style = Type.caption, color = Palette.secondary)
                    }
                }
                val diff = current.diff
                if (diff != null) {
                    CardSection("Changes since ${current.diffFrom ?: "the previous version"}") {
                        val files = diff.files
                        if (files != null) row {
                            Text("+ ${files.added.size} · ~ ${files.changed.size} · − ${files.removed.size}", style = Type.caption, color = Palette.secondary)
                        }
                        val manifest = diff.manifest
                        if (manifest != null) {
                            if (manifest.capabilitiesAdded.isNotEmpty()) row {
                                Text("New permissions: ${manifest.capabilitiesAdded.joinToString(", ")}", style = Type.caption, color = Palette.danger)
                            }
                            if (manifest.capabilitiesRemoved.isNotEmpty()) row {
                                Text("Removed permissions: ${manifest.capabilitiesRemoved.joinToString(", ")}", style = Type.caption, color = Palette.text)
                            }
                        }
                    }
                }
                CardSection {
                    row {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            PrimaryButton(if (busy) tr("Working…") else tr("Approve"), enabled = !busy && !current.approved,
                                clickLabel = tr("Installs the files and permissions shown above.")) {
                                busy = true; error = null
                                scope.launch {
                                    try { store.approvePluginReview(item); onChanged(); onClose() }
                                    catch (cancelled: CancellationException) { throw cancelled }
                                    catch (failure: Exception) { error = failure.message ?: "The plugin wasn't approved." }
                                    finally { busy = false }
                                }
                            }
                            SecondaryButton(tr("Revoke"), enabled = !busy,
                                clickLabel = tr("Withdraws this plugin's approval.")) {
                                busy = true; error = null
                                scope.launch {
                                    try { store.revokePluginReview(item); onChanged(); onClose() }
                                    catch (cancelled: CancellationException) { throw cancelled }
                                    catch (failure: Exception) { error = failure.message ?: "The plugin wasn't revoked." }
                                    finally { busy = false }
                                }
                            }
                        }
                    }
                    val message = error
                    if (message != null) row { Text(message, style = Type.caption, color = Palette.danger) }
                }
            }
        }
    }
}

/** A small horizontal button group. */
@Composable private fun ButtonRow(content: @Composable () -> Unit) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) { content() }
}
