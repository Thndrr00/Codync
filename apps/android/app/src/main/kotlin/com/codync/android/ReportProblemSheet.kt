package com.codync.android

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.codync.android.design.*
import com.kyant.shapes.RoundedRectangle
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import java.io.ByteArrayOutputStream
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

/** Settings → Report a problem (iOS `ReportProblemView`): the host builds it, the person sees it, then confirms. */
@Composable internal fun ReportProblemSheet(store: AppStore) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val state = store.state.collectAsStateWithLifecycle().value
    // The open bot and its last failed turn: identifiers only, never the message.
    val botId = state.selectedBot
    val entryId = botId?.let { id ->
        state.entries.filter { it.botId == id && it.data["style"]?.jsonPrimitive?.contentOrNull == "error" }
            .maxByOrNull { it.seq }?.id
    }
    var description by remember { mutableStateOf("") }
    var includeErrors by remember { mutableStateOf(true) }
    var includeLog by remember { mutableStateOf(false) }
    var screenshot by remember { mutableStateOf<ByteArray?>(null) }
    var preview by remember { mutableStateOf<ProblemReportPreview?>(null) }
    var reports by remember { mutableStateOf<List<ProblemReportRow>>(emptyList()) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    var sent by remember { mutableStateOf<String?>(null) }
    // Captured in composition: the button actions and their coroutines are not composable.
    val sentText = tr("Report sent. Thank you.")
    val savedText = tr("The report was saved. Codync will retry it.")
    val stillText = tr("Still not sent. Codync will try again.")
    val failedText = tr("The report could not be sent.")

    val pickScreenshot = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) { uri: Uri? ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                screenshot = withContext(Dispatchers.IO) { compressedScreenshot(context, uri) }
                preview = null
                if (screenshot == null) error = tr("The screenshot could not be read.")
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: Exception) {
                error = tr("The screenshot could not be read.")
            }
        }
    }

    fun loadReports() {
        scope.launch {
            try { reports = store.problemReports() } catch (_: Exception) { /* a host older than reports */ }
        }
    }
    LaunchedEffect(store) { loadReports() }

    fun retry(failed: ProblemReportRow) {
        busy = true
        error = null
        scope.launch {
            try {
                val report = store.retryProblemReport(failed.id)
                sent = if (report.state == "sent") sentText else stillText
                reports = runCatching { store.problemReports() }.getOrDefault(reports)
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                error = failure.message ?: failedText
            } finally {
                busy = false
            }
        }
    }

    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader(tr("Report a problem"))
        CardForm {
            CardSection(footer = "Nothing is sent until you confirm. Messages and files stay on this computer; a screenshot is attached only when you choose one.") {
                row {
                    PlainTextField(description, { description = it; preview = null; sent = null },
                        Modifier.fillMaxWidth().clip(RoundedRectangle(12.dp)).background(Palette.surface).padding(10.dp),
                        prompt = tr("What went wrong? What did you expect?"), minLines = 3, maxLines = 8)
                }
                row {
                    CodyncSwitch(includeErrors, { includeErrors = it; preview = null },
                        clickLabel = tr("Adds the latest errors, never your messages.")) {
                        Text(tr("Include recent errors"), style = Type.body, color = Palette.text)
                    }
                }
                row {
                    CodyncSwitch(includeLog, { includeLog = it; preview = null },
                        clickLabel = tr("Adds the end of the host log, with secrets removed.")) {
                        Text(tr("Include the end of the host log"), style = Type.body, color = Palette.text)
                    }
                }
            }
            CardSection(title = "Screenshot") {
                row {
                    SecondaryButton(if (screenshot == null) tr("Attach a screenshot") else tr("Replace the screenshot"),
                        clickLabel = tr(if (screenshot == null) "Adds one image to the report." else "Replaces the attached image.")) {
                        pickScreenshot.launch("image/*")
                    }
                    screenshot?.let { Text("${it.size / 1024} KB", style = Type.caption, color = Palette.tertiary) }
                }
            }
            CardSection {
                row {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        SecondaryButton(tr("Preview"), enabled = !busy && description.trim().length >= 3,
                            clickLabel = tr("Shows exactly what will be sent before you confirm.")) {
                            busy = true
                            error = null
                            sent = null
                            scope.launch {
                                try {
                                    preview = store.problemReportPreview(description, includeErrors, includeLog, screenshot, botId, entryId)
                                } catch (cancelled: CancellationException) {
                                    throw cancelled
                                } catch (failure: Exception) {
                                    error = failure.message ?: tr("The report could not be prepared.")
                                } finally {
                                    busy = false
                                }
                            }
                        }
                        PrimaryButton(tr("Send report"), enabled = !busy && preview != null,
                            clickLabel = tr("Sends the report you previewed.")) {
                            busy = true
                            error = null
                            scope.launch {
                                try {
                                    val report = store.submitProblemReport(description, includeErrors, includeLog, screenshot, botId, entryId)
                                    // "Sent" is the host's word: a failed delivery stays on the computer and is retried.
                                    sent = if (report.state == "sent") sentText else savedText
                                    description = ""
                                    screenshot = null
                                    preview = null
                                    reports = runCatching { store.problemReports() }.getOrDefault(reports)
                                } catch (cancelled: CancellationException) {
                                    throw cancelled
                                } catch (failure: Exception) {
                                    error = failure.message ?: failedText
                                } finally {
                                    busy = false
                                }
                            }
                        }
                    }
                }
                preview?.let { p ->
                    row {
                        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            Text(tr("This is what will be sent"), style = Type.footnote, color = Palette.text)
                            Text("Codync ${p.hostVersion} · app ${p.appVersion} · ${p.platform}", style = Type.caption, color = Palette.secondary)
                            Text("${p.errors} ${tr("recent errors")}" +
                                (if (includeLog) " · ${p.logLines} ${tr("log lines")}" else "") +
                                (if (screenshot != null) " · ${tr("one screenshot")}" else ""),
                                style = Type.caption, color = Palette.secondary)
                            Text(tr("The report names the bot, turn and session only. It never includes messages, files, file names or paths."),
                                style = Type.caption, color = Palette.tertiary)
                        }
                    }
                }
                sent?.let { note -> row { Text(note, style = Type.footnote, color = Palette.secondary) } }
                error?.let { message -> row { Text(tr(message), style = Type.footnote, color = Palette.danger) } }
            }
            if (reports.isNotEmpty()) {
                CardSection(title = "Recent reports") {
                    for (report in reports.take(5)) row {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(Instant.ofEpochMilli(report.at).atZone(ZoneId.systemDefault()).format(FORMAT),
                                    style = Type.caption, color = Palette.secondary)
                                Text(report.description.ifEmpty { report.kind }, style = Type.caption, color = Palette.secondary)
                            }
                            Text(
                                when {
                                    report.state == "sent" -> if (report.hasScreenshot) tr("sent, with screenshot") else tr("sent")
                                    report.nextAttemptAt != null -> tr("retrying")
                                    else -> tr("not sent")
                                },
                                style = Type.caption, color = Palette.tertiary,
                            )
                            if (report.state == "failed") {
                                SecondaryButton(tr("Retry"), enabled = !busy,
                                    clickLabel = tr("Tries to send this report again.")) { retry(report) }
                            }
                        }
                    }
                }
            }
        }
    }
}

private val FORMAT: DateTimeFormatter = DateTimeFormatter.ofPattern("MMM d, HH:mm")

/** A screenshot the host accepts over the encrypted channel: JPEG, at most 512 KB. */
private fun compressedScreenshot(context: Context, uri: Uri): ByteArray? {
    val original = context.contentResolver.openInputStream(uri)?.use { it.readBytes() } ?: return null
    val png = original.size >= 8 && original[0] == 0x89.toByte() && original[1] == 0x50.toByte() &&
        original[2] == 0x4e.toByte() && original[3] == 0x47.toByte()
    val jpeg = original.size >= 3 && original[0] == 0xff.toByte() && original[1] == 0xd8.toByte() &&
        original[2] == 0xff.toByte()
    if (original.size <= 512 * 1024 && (png || jpeg)) return original
    val bitmap = BitmapFactory.decodeByteArray(original, 0, original.size) ?: return null
    var quality = 80
    while (quality >= 20) {
        val out = ByteArrayOutputStream()
        bitmap.compress(Bitmap.CompressFormat.JPEG, quality, out)
        if (out.size() <= 512 * 1024) return out.toByteArray()
        quality -= 10
    }
    return null
}
