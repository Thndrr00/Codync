package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.DesignPlugin
import com.codync.android.core.PluginScaffold
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

// Plugins (iOS `DesignPluginSheets`): the manifest of a package in quarantine, the two ways to bring
// one in, and the owner's verdict. Nothing it carries is used until Approve.

/** A plugin's page: its manifest summary, capabilities, and Approve or Revoke. */
@Composable internal fun DesignPluginSheet(plugin: DesignPlugin, store: AppStore, onChanged: (DesignPlugin) -> Unit) {
    val scope = rememberCoroutineScope()
    var shown by remember(plugin.identity) { mutableStateOf(plugin) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }

    fun decide(approve: Boolean) {
        if (busy) return
        busy = true
        error = null
        scope.launch {
            try {
                val next = if (approve) store.approveDesignPlugin(shown) else store.revokeDesignPlugin(shown)
                shown = next
                onChanged(next)
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                error = failure.message ?: "Couldn't record the decision."
            } finally {
                busy = false
            }
        }
    }

    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader(shown.title.ifEmpty { shown.id }) {
            when {
                busy -> Box(Modifier.size(36.dp), contentAlignment = Alignment.Center) { Spinner() }
                shown.usable -> SecondaryButton({ decide(false) }) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Symbol("xmark.circle", size = 18.dp, tint = Palette.text)
                        Text("Revoke", maxLines = 1, overflow = TextOverflow.Ellipsis)
                    }
                }
                shown.installed && !shown.revoked -> PrimaryButton({ decide(true) }, label = { Text("Approve") })
            }
        }
        CardForm(Modifier.weight(1f)) {
            CardSection("State") {
                row {
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text(tr(shown.stateLabel), style = Type.body.semibold, color = Palette.text)
                        Text(tr(explanation(shown)), style = Type.subheadline, color = Palette.secondary)
                    }
                }
            }
            CardSection("Manifest") {
                row { ValueRow("Kind", value = { Text(shown.kind) }) }
                row { ValueRow("Version", value = { Text(shown.version) }) }
                shown.specVersion?.let { spec -> row { ValueRow("Spec", value = { Text(spec) }) } }
                shown.name?.let { name -> row { ValueRow("Id", value = { Text(name) }) } }
                shown.mode?.let { mode -> row { ValueRow("Mode", value = { Text(mode) }) } }
                shown.designSystem?.let { system -> row { ValueRow("Design system", value = { Text(system) }) } }
                shown.path?.let { path -> row {
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text("Folder", style = Type.body, color = Palette.text)
                        Text(path, style = Type.caption.monospaced, color = Palette.secondary)
                    }
                } }
            }
            val description = shown.description
            if (!description.isNullOrEmpty()) {
                CardSection("About") { row { Text(description, style = Type.body, color = Palette.secondary) } }
            }
            CardSection("Capabilities", "Only prompt:inject is granted yet; a manifest asking for more is refused when it is read.") {
                val capabilities = shown.capabilities.orEmpty()
                if (capabilities.isEmpty()) row { Text("None listed.", style = Type.body, color = Palette.secondary) }
                else capabilities.forEach { capability -> row { Text(capability, style = Type.body.monospaced, color = Palette.text) } }
            }
            if (!shown.inputs.isNullOrEmpty()) {
                CardSection("Inputs", "Listed for a client that will render them; nothing answers them yet.") {
                    shown.inputs.orEmpty().forEach { input ->
                        row { ValueRow(input.label, detail = input.type, value = { Text(if (input.required == true) "Required" else "Optional") }) }
                    }
                }
            }
            CardSection("Integrity", "A digest of the files, not of who made them: it shows the payload didn't change after install.") {
                row {
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text("SHA-256", style = Type.body, color = Palette.text)
                        Text(shown.sha256 ?: "—", style = Type.caption.monospaced, color = Palette.secondary)
                    }
                }
                shown.signedBy?.let { signer -> row { ValueRow("Signed by", detail = shown.signature, value = { Text(signer) }) } }
            }
            error?.let { message -> CardSection { row { ErrorRow(message) } } }
        }
    }
}

/** Installing a plugin: a folder on this computer, an https archive, or an id the registry has. */
@Composable internal fun InstallPluginSheet(store: AppStore, onInstalled: (DesignPlugin) -> Unit) {
    val scope = rememberCoroutineScope()
    val dismiss = LocalDismissModal.current
    var source by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("Install a plugin")
        CardForm(Modifier.weight(1f)) {
            CardSection("Source", "A new payload always waits unapproved, even at a version that was approved before: an approval is about the files.") {
                row {
                    Field("Folder or URL") {
                        FieldBox(source, { source = it }, "~/plugins/my-plugin", capitalize = false)
                    }
                }
                row {
                    Text("A folder on this computer, an https .zip or .tar.gz, or an id this computer already knows.",
                        style = Type.caption, color = Palette.secondary)
                }
            }
            CardSection {
                row {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        PrimaryButton("Install", enabled = !busy && source.isNotBlank(), action = {
                            if (busy || source.isBlank()) return@PrimaryButton
                            busy = true
                            error = null
                            scope.launch {
                                try {
                                    val plugin = store.installDesignPlugin(source.trim())
                                    onInstalled(plugin)
                                    dismiss()
                                } catch (cancelled: CancellationException) {
                                    throw cancelled
                                } catch (failure: Exception) {
                                    error = failure.message ?: "Couldn't install the plugin."
                                } finally {
                                    busy = false
                                }
                            }
                        })
                        Text("Nothing is installed until you approve it.", style = Type.caption, color = Palette.secondary)
                    }
                }
                error?.let { message -> row { ErrorRow(message) } }
            }
        }
    }
}

/** Scaffolding a plugin: an id and a title write a minimal skill plugin to edit. */
@Composable internal fun ScaffoldPluginSheet(store: AppStore) {
    val scope = rememberCoroutineScope()
    var id by remember { mutableStateOf("") }
    var title by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    var written by remember { mutableStateOf<PluginScaffold?>(null) }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("Create a plugin")
        CardForm(Modifier.weight(1f)) {
            CardSection("New plugin", "A minimal skill plugin (open-design.json, skill/SKILL.md, README.md). A folder that isn't empty is never overwritten.") {
                row { Field("Id") { FieldBox(id, { id = it }, "od-logo", capitalize = false) } }
                row { Field("Title") { FieldBox(title, { title = it }, "Logo system") } }
            }
            CardSection {
                row {
                    PrimaryButton("Create", enabled = !busy && id.isNotBlank(), action = {
                        if (busy || id.isBlank()) return@PrimaryButton
                        busy = true
                        error = null
                        scope.launch {
                            try {
                                written = store.scaffoldDesignPlugin(id.trim(), title.trim().ifEmpty { id.trim() })
                            } catch (cancelled: CancellationException) {
                                throw cancelled
                            } catch (failure: Exception) {
                                error = failure.message ?: "Couldn't write the plugin."
                            } finally {
                                busy = false
                            }
                        }
                    })
                }
                written?.let { result ->
                    row {
                        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(result.path, style = Type.subheadline.monospaced, color = Palette.text)
                            result.files?.takeIf { it.isNotEmpty() }?.let { files ->
                                Text(files.joinToString(", "), style = Type.caption, color = Palette.secondary)
                            }
                            if (result.ok == false) Text("The manifest still has issues.", style = Type.caption, color = Palette.danger)
                        }
                    }
                }
                error?.let { message -> row { ErrorRow(message) } }
            }
        }
    }
}

/** Where the entry stands, in a sentence. */
private fun explanation(plugin: DesignPlugin): String = when {
    plugin.revoked -> "Approval was taken back. This version is never used or installed again; what an earlier approval installed stays."
    plugin.approved -> "The owner approved these files. What it carries is installed and in use."
    plugin.installed -> "Quarantined: the files are here, but nothing runs them and nothing was installed. Approve them to use it."
    else -> "Nothing is installed from this entry. Install it again to review the files."
}
