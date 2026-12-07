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
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.CredentialReference
import com.codync.android.core.PluginFilePair
import com.codync.android.core.PluginFileSide
import com.codync.android.core.PluginReview
import com.codync.android.core.PluginReviewSummary
import com.codync.android.design.CardForm
import com.codync.android.design.CardSection
import com.codync.android.design.IconButton
import com.codync.android.design.ModalHeader
import com.codync.android.design.Palette
import com.codync.android.design.PrimaryButton
import com.codync.android.design.SecondaryButton
import com.codync.android.design.Spinner
import com.codync.android.design.Type
import com.codync.android.design.tr
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
// The extension health sheets that act on one item: a credential's new value or expiry, and one
// plugin's review with its side-by-side comparison (iOS `ExtensionsHealthView`'s sheets).

/** Replaces a provider value or rotates a secret Codync owns; the typed value never comes back. */
@Composable internal fun RotateCredentialSheet(store: AppStore, item: CredentialReference, onClose: () -> Unit,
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

/** Shows a credential's date and lets a phone clear it; setting or changing it stays on the desktop. */
@Composable internal fun CredentialExpirySheet(store: AppStore, item: CredentialReference, onClose: () -> Unit,
    onChanged: () -> Unit) {
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    val formatter = remember { SimpleDateFormat("yyyy-MM-dd", Locale.getDefault()) }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("${item.label} expiry", trailing = { IconButton("Close", "xmark", action = onClose) })
        CardForm {
            CardSection(item.serviceName, footer = "Codync reminds you once a day from fourteen days before the date, in the credential activity list. The value is not changed. Set or change the date in Settings → Health on the computer.") {
                row {
                    Text(item.expiry?.let { formatter.format(Date(it.expiresAt)) } ?: tr("No expiry date"),
                        style = Type.body, color = Palette.text)
                }
                if (item.expiry != null) row {
                    SecondaryButton(tr("Clear expiry"), enabled = !busy) {
                        busy = true; error = null
                        scope.launch {
                            try { store.setCredentialExpiry(item.id, null); onChanged(); onClose() }
                            catch (cancelled: CancellationException) { throw cancelled }
                            catch (failure: Exception) { error = failure.message ?: "The expiry wasn't cleared." }
                            finally { busy = false }
                        }
                    }
                }
            }
            error?.let { message -> CardSection { row { Text(message, style = Type.body, color = Palette.danger) } } }
        }
    }
}

/** The permissions, files, update diff, a side-by-side file pair and approve/revoke of one staged plugin. */
@Composable internal fun PluginReviewSheet(store: AppStore, item: PluginReviewSummary, onClose: () -> Unit,
    onChanged: () -> Unit) {
    var review by remember(item.id, item.version) { mutableStateOf<PluginReview?>(null) }
    var pair by remember(item.id, item.version) { mutableStateOf<PluginFilePair?>(null) }
    var pairingPath by remember { mutableStateOf<String?>(null) }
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
                    current.risk?.let { risk -> row { RiskPill(risk) } }
                    for (action in current.permissions.actions) row { Text("• $action", style = Type.caption, color = Palette.text) }
                    row { Text(current.permissions.capabilities.joinToString(" · "), style = Type.caption, color = Palette.secondary) }
                    for (reason in current.risk?.reasons.orEmpty()) row {
                        Text("• $reason", style = Type.caption, color = Palette.secondary)
                    }
                }
                CardSection("Files", footer = "${current.files.size} files, read only. Nothing in a plugin is executed. Tap a file to compare it with the previous version.") {
                    for (file in current.files.take(20)) row {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                            Text("${file.path} · ${file.size} bytes", Modifier.weight(1f), style = Type.caption, color = Palette.text)
                            if (pairingPath == file.path) Spinner(11.dp)
                            else SecondaryButton(tr("Compare")) {
                                pairingPath = file.path
                                scope.launch {
                                    try { pair = store.pluginFilePair(item.id, file.path, null, item.version) }
                                    catch (cancelled: CancellationException) { throw cancelled }
                                    catch (failure: Exception) { error = failure.message }
                                    finally { pairingPath = null }
                                }
                            }
                        }
                    }
                    if (current.files.size > 20) row {
                        Text(tr("And more files in the review on the desktop."), style = Type.caption, color = Palette.secondary)
                    }
                }
                pair?.let { sideBySide ->
                    CardSection("${sideBySide.path} · ${sideBySide.from ?: tr("previous")} → ${sideBySide.to}",
                        footer = "The first column is the earlier version; the second is what you would approve.") {
                        row {
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                                PairSideColumn(sideBySide.left, sideBySide.from ?: tr("Not in this version"), Modifier.weight(1f))
                                PairSideColumn(sideBySide.right, sideBySide.to, Modifier.weight(1f))
                            }
                        }
                    }
                }
                val diff = current.diff
                if (diff != null) {
                    CardSection("Changes since ${current.diffFrom ?: "the previous version"}") {
                        val files = diff.files
                        if (files != null) row {
                            Text("+ ${files.added.size} · ~ ${files.changed.size} · − ${files.removed.size}", style = Type.caption, color = Palette.secondary)
                        }
                        diff.risk?.let { change ->
                            if (change.from.level != change.to.level) row {
                                Text("${tr("Risk")}: ${change.from.label} → ${change.to.label}", style = Type.caption, color = Palette.danger)
                            }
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

/** One column of the side-by-side comparison: the text, or why there is none. */
@Composable private fun PairSideColumn(side: PluginFileSide?, label: String, modifier: Modifier = Modifier) {
    Column(modifier, verticalArrangement = Arrangement.spacedBy(3.dp)) {
        Text(label, style = Type.caption, color = Palette.secondary)
        if (side == null) {
            Text(tr("Not in this version."), style = Type.caption, color = Palette.tertiary)
        } else {
            Text("${side.size} bytes", style = Type.caption, color = Palette.tertiary)
            when {
                side.binary == true -> Text(tr("A binary file, not shown."), style = Type.caption, color = Palette.tertiary)
                side.truncated == true -> Text(tr("Larger than 256 KB, not shown."), style = Type.caption, color = Palette.tertiary)
                else -> Text(side.text.orEmpty(), style = Type.caption.copy(fontFamily = FontFamily.Monospace),
                    color = Palette.text, maxLines = 40, overflow = TextOverflow.Ellipsis)
            }
        }
    }
}
