package com.codync.android

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import com.codync.android.core.AccountImportPreview
import com.codync.android.core.AccountImportReport
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/** The whole account as one portable file: export it, or preview and import one this computer or another made. */
@Composable internal fun AccountArchiveSheet(store: AppStore) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var exporting by remember { mutableStateOf(false) }
    var importing by remember { mutableStateOf(false) }
    var text by remember { mutableStateOf<String?>(null) }
    var name by remember { mutableStateOf("") }
    var preview by remember { mutableStateOf<AccountImportPreview?>(null) }
    var report by remember { mutableStateOf<AccountImportReport?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var included by remember { mutableStateOf(emptySet<String>()) }
    var resolution by remember { mutableStateOf("skip") }
    var cwd by remember { mutableStateOf(store.state.value.hello?.text("home").orEmpty()) }
    suspend fun refresh() {
        val file = text ?: return
        if (included.isEmpty() && preview != null) return
        try {
            val next = store.previewAccountImport(file, included, resolution, cwd)
            preview = next
            if (included.isEmpty()) included = next.sections.map { it.section }.toSet()
            error = null
        } catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { error = failure.message ?: "Couldn't read the account file." }
    }
    LaunchedEffect(resolution) { refresh() }
    val chooser = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                text = context.contentResolver.openInputStream(uri)?.bufferedReader()?.use { it.readText() }
                    ?: error("That file can't be read.")
                name = uri.lastPathSegment?.substringAfterLast('/').orEmpty()
                report = null
                error = null
                cwd = store.state.value.hello?.text("home").orEmpty()
                preview = null
                included = emptySet()
                refresh()
            } catch (cancelled: CancellationException) { throw cancelled }
            catch (failure: Exception) { error = failure.message ?: "That file can't be read." }
        }
    }
    val bots = preview?.sections?.firstOrNull { it.section == "bots" }
    val needsFolder = "bots" in included && (bots?.imported ?: 0) > 0 && cwd.isBlank()
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({ Text(tr("Account archive"), style = Type.body.semibold, color = Palette.text) })
        CardForm {
            CardSection("Export", tr("Bots, their instructions and settings, routines, memory and artifact metadata in one file. Folders, accounts, connectors, keys, conversations and artifact contents stay on this computer.")) {
                row { Text(tr("Give the file to nobody you don't trust: memory and bot instructions are readable in it."), style = Type.body, color = Palette.secondary) }
                row { SecondaryButton(if (exporting) tr("Preparing…") else tr("Export account file"), enabled = !exporting) {
                    scope.launch {
                        exporting = true
                        error = null
                        try { store.shareAccountArchive() }
                        catch (cancelled: CancellationException) { throw cancelled }
                        catch (failure: Exception) { error = failure.message ?: "Couldn't export the account." }
                        finally { exporting = false }
                    }
                } }
            }
            CardSection("Import", preview?.let { tr(it.notice) }) {
                row { Text(tr("Choose a file this computer or another Codync made. Nothing is written until you import."), style = Type.body, color = Palette.secondary) }
                row { SecondaryButton(tr("Choose account file")) { chooser.launch(arrayOf("application/json", "text/plain", "application/octet-stream")) } }
                if (name.isNotBlank()) row { ValueRow(tr("File"), value = name) }
                val reportNow = report
                if (reportNow != null) {
                    for (section in reportNow.sections) row {
                        ValueRow(sectionTitle(section.section), value = "${section.imported} ${tr("imported")} · ${section.skipped} ${tr("skipped")}")
                    }
                    for (failure in reportNow.failed) row {
                        Text("${tr(failure.title)}: ${failure.error}", style = Type.caption, color = Palette.danger)
                    }
                }
                val previewNow = preview
                if (previewNow != null) {
                    if (previewNow.sections.isEmpty()) row {
                        Text(tr("This file has nothing to import."), style = Type.body, color = Palette.secondary)
                    }
                    for (section in previewNow.sections) {
                        row { SwitchRow(sectionTitle(section.section), summary(section), section.section in included, { on ->
                            included = if (on) included + section.section else included - section.section
                            scope.launch { refresh() }
                        }) }
                        for (item in section.items) row {
                            Column(Modifier.weight(1f)) {
                                Text(tr(item.title), style = Type.body, color = Palette.text)
                                Text(tr(item.detail), style = Type.caption, color = if (item.status == "conflict") Palette.danger else Palette.secondary)
                            }
                        }
                    }
                    if ("bots" in included && (bots?.imported ?: 0) > 0) row {
                        PlainTextField(cwd, { cwd = it }, Modifier.fillMaxWidth(), prompt = tr("An absolute path on this computer"))
                    }
                    row { SegmentedChoice(resolution, listOf("skip" to tr("Keep what's here"), "keepBoth" to tr("Keep both")), { resolution = it }) }
                    row { PrimaryButton(if (importing) tr("Importing…") else tr("Import account"),
                        enabled = !importing && included.isNotEmpty() && !needsFolder) {
                        scope.launch {
                            importing = true
                            error = null
                            try {
                                report = store.importAccount(text.orEmpty(), included, resolution, cwd)
                                preview = null
                                text = null
                                name = ""
                            } catch (cancelled: CancellationException) { throw cancelled }
                            catch (failure: Exception) { error = failure.message ?: "Couldn't import the account." }
                            finally { importing = false }
                        }
                    } }
                }
                error?.let { message ->
                    row { Text(message, style = Type.body, color = Palette.danger) }
                    if (text != null) row {
                        SecondaryButton(tr("Try again"), action = { scope.launch { refresh() } })
                    }
                }
            }
        }
    }
}

@Composable private fun sectionTitle(section: String) = when (section) {
    "bots" -> tr("Bots")
    "routines" -> tr("Routines")
    "memory" -> tr("Memory")
    "artifacts" -> tr("Artifact metadata")
    "settings" -> tr("Settings")
    else -> section
}

@Composable private fun summary(section: com.codync.android.core.AccountPreviewSection) =
    "${section.new} ${tr("new")} · ${section.conflicts} ${tr("conflicts")} · ${section.same} ${tr("already here")} · ${section.unavailable} ${tr("unavailable")}"
