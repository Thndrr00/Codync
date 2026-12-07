package com.codync.android

import android.text.format.Formatter
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.AnnotatedString
import com.codync.android.core.AccountImportPreview
import com.codync.android.core.AccountImportReport
import com.codync.android.core.BackupKey
import com.codync.android.core.BackupRecord
import com.codync.android.core.BackupStatus
import com.codync.android.core.RestoreStep
import com.codync.android.core.restoreStep
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import java.text.DateFormat
import java.util.Date

/** Encrypted cloud backups: schedule, run, restore with preview, and the recovery key (proposal 37). */
@Composable internal fun BackupSheet(store: AppStore) {
    val context = LocalContext.current
    val clipboard = LocalClipboardManager.current
    val scope = rememberCoroutineScope()
    var status by remember { mutableStateOf<BackupStatus?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf(false) }
    var selected by remember { mutableStateOf("") }
    var preview by remember { mutableStateOf<AccountImportPreview?>(null) }
    var previewId by remember { mutableStateOf<String?>(null) }
    var report by remember { mutableStateOf<AccountImportReport?>(null) }
    var resolution by remember { mutableStateOf("skip") }
    var cwd by remember { mutableStateOf(store.state.value.hello?.text("home").orEmpty()) }
    var revealed by remember { mutableStateOf<BackupKey?>(null) }
    var recovery by remember { mutableStateOf("") }
    /** The backup a second tap deletes. */
    var deleting by remember { mutableStateOf<BackupRecord?>(null) }
    /** The recovery code proved a backup open, so the wizard may continue. */
    var recovered by remember { mutableStateOf(false) }
    suspend fun load() {
        try {
            val recoveredStatus = store.backupStatus()
            status = recoveredStatus
            // A key is on file now: the step's "code opens it" note belongs to an earlier attempt.
            if (recoveredStatus.keyFingerprint != null) recovered = false
            error = null
        }
        catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { error = failure.message ?: "Couldn't read the backup status." }
    }
    suspend fun save(enabled: Boolean? = null, cadence: String? = null, hour: Int? = null, weekday: Int? = null) {
        val now = status ?: return
        busy = true
        try {
            status = store.setBackupSchedule(enabled ?: now.enabled, cadence ?: now.cadence, hour ?: now.hour, weekday ?: now.weekday)
            error = null
        } catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { error = failure.message ?: "Couldn't save the schedule." }
        finally { busy = false }
    }
    suspend fun recover() {
        val code = recovery.trim()
        if (code.isEmpty()) return
        busy = true
        recovered = false
        try {
            recovered = store.recoverBackupKey(code).checked
            recovery = ""
            load()
        } catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { error = failure.message ?: "That recovery code didn't work." }
        finally { busy = false }
    }
    suspend fun remove(record: BackupRecord) {
        busy = true
        deleting = null
        try {
            status = store.deleteBackup(record.id)
            if (selected == record.id) pick("")
            error = null
        } catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { error = failure.message ?: "Couldn't delete the backup." }
        finally { busy = false }
    }
    /** Picks a backup: its old preview and report belong to another one. */
    fun pick(id: String) {
        selected = id
        preview = null
        previewId = null
        report = null
    }
    LaunchedEffect(store) { load() }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({ Text(tr("Cloud backup"), style = Type.body.semibold, color = Palette.text) },
            trailing = { IconButton(tr("Refresh"), "arrow.clockwise") { scope.launch { load() } } })
        CardForm {
            val now = status
            if (now == null) {
                CardSection(footer = error) {
                    row {
                        if (error != null) SecondaryButton(tr("Try again"), action = { scope.launch { load() } }) else Spinner()
                    }
                }
            } else {
                val step = now.restoreStep(selected, previewId)
                CardSection("Schedule", tr(now.notice)) {
                    row { SwitchRow("Back up on a schedule", null, now.enabled, { on -> scope.launch { save(enabled = on) } }) }
                    row { ValueRow(tr("How often")) {
                        ChoicePicker(now.cadence, listOf("daily" to tr("Daily"), "weekly" to tr("Weekly")), { value -> scope.launch { save(cadence = value) } })
                    } }
                    if (now.cadence == "weekly") row { ValueRow(tr("Day")) {
                        ChoicePicker(now.weekday, (1..7).map { it to tr(weekdayName(it)) }, { value -> scope.launch { save(weekday = value) } })
                    } }
                    row { ValueRow(tr("At")) {
                        ChoicePicker(now.hour, (0..23).map { it to String.format("%02d:00", it) }, { value -> scope.launch { save(hour = value) } })
                    } }
                    now.lastRunAt?.let { row { Text(tr("Last backup") + ": " + time(it), style = Type.caption, color = Palette.secondary) } }
                    now.nextRunAt?.let { row { Text(tr("Next") + ": " + time(it), style = Type.caption, color = Palette.secondary) } }
                    now.failure?.let { failure ->
                        row { Text(tr("The last backup failed") + ": " + failure.reason, style = Type.caption, color = Palette.danger) }
                        row {
                            Text(failure.retryAt?.let { tr("Trying again") + ": " + time(it) }
                                ?: tr("Not retried: fix the backup setting first, or back up now."),
                                style = Type.caption, color = Palette.secondary)
                        }
                    }
                    if (!now.cloudReady) row {
                        Text(tr("Sign in and keep this computer in your account, with the Codync cloud on, to back it up."),
                            style = Type.caption, color = Palette.danger)
                    }
                    row {
                        PrimaryButton(if (busy) tr("Working…") else tr("Back up now"), enabled = !busy && now.cloudReady) {
                            scope.launch {
                                busy = true
                                try { status = store.runBackup().status; error = null }
                                catch (cancelled: CancellationException) { throw cancelled }
                                catch (failure: Exception) { error = failure.message ?: "Couldn't back up the account." }
                                finally { busy = false }
                            }
                        }
                    }
                    row {
                        SecondaryButton(tr("Refresh list"), enabled = !busy) {
                            scope.launch {
                                busy = true
                                try { status = store.backupList(); error = null }
                                catch (cancelled: CancellationException) { throw cancelled }
                                catch (failure: Exception) { error = failure.message ?: "Couldn't list the backups." }
                                finally { busy = false }
                            }
                        }
                    }
                    for (record in now.backups) row {
                        Row(Modifier.fillMaxWidth(), verticalAlignment = androidx.compose.ui.Alignment.CenterVertically) {
                            Row(Modifier.weight(1f).plainButton { pick(record.id) }) {
                                ValueRow(time(record.createdAt), value = Formatter.formatShortFileSize(context, record.size))
                            }
                            IconButton(tr("Delete this backup"), "trash", enabled = !busy) { deleting = record }
                        }
                    }
                    error?.let { message -> row { Text(message, style = Type.body, color = Palette.danger) } }
                }
                CardSection("Restore", tr(now.restoreNotice)) {
                    if (now.backups.isEmpty()) {
                        row { Text(tr("No backups in the cloud yet."), color = Palette.secondary) }
                        row { SecondaryButton(tr("Show backups in the cloud"), enabled = !busy) {
                            scope.launch {
                                busy = true
                                try { status = store.backupList(); error = null }
                                catch (cancelled: CancellationException) { throw cancelled }
                                catch (failure: Exception) { error = failure.message ?: "Couldn't list the backups." }
                                finally { busy = false }
                            }
                        } }
                    } else {
                        row { ValueRow(tr("Backup")) {
                            ChoicePicker(selected, now.backups.map { it.id to time(it.createdAt) }, { pick(it) })
                        } }
                        when (step) {
                            RestoreStep.Key -> {
                                row { Text(tr("This computer needs your backup key before it can restore."),
                                    style = Type.body, color = Palette.attention) }
                                row { Text(tr("Paste the recovery code you kept; without it, nobody, not even Codync, can open these backups."),
                                    style = Type.caption, color = Palette.secondary) }
                                row { PlainTextField(recovery, { recovery = it }, Modifier.fillMaxWidth(), prompt = tr("Recovery code")) }
                                row { SecondaryButton(tr("Use this recovery code"), enabled = recovery.isNotBlank() && !busy) {
                                    scope.launch { recover() }
                                } }
                                if (recovered) row {
                                    Text(tr("Key saved. You can preview the backup now."), style = Type.caption, color = Palette.secondary)
                                }
                            }
                            RestoreStep.Preview, RestoreStep.Restore -> {
                                row { ValueRow(tr("When an item exists here")) {
                                    SegmentedChoice(resolution, listOf("skip" to tr("Keep what's here"), "keepBoth" to tr("Keep both")), { resolution = it })
                                } }
                                if (step == RestoreStep.Restore && preview?.sections?.any { it.section == "bots" && it.imported > 0 } == true) row {
                                    PlainTextField(cwd, { cwd = it }, Modifier.fillMaxWidth(), prompt = tr("An absolute path on this computer"))
                                }
                            }
                            RestoreStep.Choose -> Unit
                        }
                        row {
                            SecondaryButton(tr("Preview"), enabled = step == RestoreStep.Preview && !busy) {
                                scope.launch {
                                    busy = true
                                    try { preview = store.previewBackup(selected, resolution, cwd); previewId = selected; report = null; error = null }
                                    catch (cancelled: CancellationException) { throw cancelled }
                                    catch (failure: Exception) { error = failure.message ?: "Couldn't read the backup." }
                                    finally { busy = false }
                                }
                            }
                        }
                        row {
                            val needsFolder = preview?.sections?.any { it.section == "bots" && it.imported > 0 } == true && cwd.isBlank()
                            PrimaryButton(if (busy) tr("Restoring…") else tr("Restore"),
                                enabled = step == RestoreStep.Restore && !busy && !needsFolder) {
                                scope.launch {
                                    busy = true
                                    try { report = store.restoreBackup(selected, resolution, cwd); preview = null; previewId = null; error = null }
                                    catch (cancelled: CancellationException) { throw cancelled }
                                    catch (failure: Exception) { error = failure.message ?: "Couldn't restore the backup." }
                                    finally { busy = false }
                                }
                            }
                        }
                        preview?.let { shown ->
                            for (section in shown.sections) row {
                                Text("${tr(section.section.replaceFirstChar(Char::uppercase))}: ${section.new} ${tr("new")} · "
                                    + "${section.conflicts} ${tr("conflicts")} · ${section.same} ${tr("already here")}",
                                    style = Type.caption, color = Palette.secondary)
                            }
                        }
                        report?.let { done ->
                            for (section in done.sections) row {
                                Text("${section.imported} ${tr("imported")} · ${section.skipped} ${tr("skipped")}",
                                    style = Type.caption, color = Palette.secondary)
                            }
                            for (failure in done.failed) row {
                                Text("${failure.title}: ${failure.error}", style = Type.caption, color = Palette.danger)
                            }
                        }
                    }
                }
                CardSection("Backup key", now.keyFingerprint?.let { tr("Key fingerprint") + ": " + it }) {
                    row { Text(tr("This computer keeps the key. Without it, nobody, not even Codync, can open these backups."),
                        style = Type.caption, color = Palette.secondary) }
                    if (now.keyFingerprint == null) row {
                        Text(tr("No backup key on this computer yet. Back up once here, or enter the recovery code below."),
                            style = Type.caption, color = Palette.attention)
                    }
                    row { SecondaryButton(tr("Show recovery code")) {
                        scope.launch {
                            try { revealed = store.revealBackupKey() }
                            catch (cancelled: CancellationException) { throw cancelled }
                            catch (failure: Exception) { error = failure.message ?: "Couldn't read the backup key." }
                        }
                    } }
                    row { PlainTextField(recovery, { recovery = it }, Modifier.fillMaxWidth(), prompt = tr("Recovery code")) }
                    row { SecondaryButton(tr("Use this recovery code"), enabled = recovery.isNotBlank() && !busy) {
                        scope.launch { recover() }
                    } }
                    if (recovered) row {
                        Text(tr("The code opens your latest backup."), style = Type.caption, color = Palette.secondary)
                    }
                }
            }
        }
    }
    CodyncDialog("Backup recovery code", revealed != null, { revealed = null },
        revealed?.let { tr(it.notice) + "\n\n" + it.key }) {
        listOfNotNull(revealed?.let { key ->
            DialogAction("Copy code") { clipboard.setText(AnnotatedString(key.key)); revealed = null }
        })
    }
    CodyncDialog("Delete this backup?", deleting != null, { deleting = null },
        deleting?.let { time(it.createdAt) + " · " + Formatter.formatShortFileSize(context, it.size) + "\n"
            + tr("The cloud keeps nothing of it afterwards. This cannot be undone.") }) {
        listOfNotNull(deleting?.let { record ->
            DialogAction(tr("Delete"), destructive = true) { scope.launch { remove(record) } }
        })
    }
}

private fun time(at: Long): String = DateFormat.getDateTimeInstance().format(Date(at))

private fun weekdayName(day: Int): String =
    listOf("Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday")[day.coerceIn(1, 7) - 1]
