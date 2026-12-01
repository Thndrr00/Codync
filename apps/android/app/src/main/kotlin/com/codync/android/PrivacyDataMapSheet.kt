package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import com.codync.android.core.PrivacyDataMap
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException

@Composable internal fun PrivacyDataMapSheet(store: AppStore) {
    var data by remember { mutableStateOf<PrivacyDataMap?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    var loading by remember { mutableStateOf(true) }
    var attempt by remember { mutableIntStateOf(0) }
    var linkError by remember { mutableStateOf<String?>(null) }
    val uri = LocalUriHandler.current
    val open: (String) -> Unit = { url ->
        // A malformed or unsupported address must not crash the sheet.
        linkError = if (runCatching { uri.openUri(url) }.isFailure) "Couldn't open that link." else null
    }
    LaunchedEffect(store, attempt) {
        loading = true
        error = null
        try { data = store.privacyDataMap() }
        catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { error = failure.message ?: "Couldn't read the data map." }
        finally { loading = false }
    }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({ Text(tr("Data and privacy"), style = Type.body.semibold, color = Palette.text) },
            trailing = { IconButton(tr("Refresh"), "arrow.clockwise") { attempt++ } })
        CardForm {
            linkError?.let { message -> CardSection { row { Text(tr(message), style = Type.caption, color = Palette.danger) } } }
            when {
                loading -> CardSection { row { Spinner() } }
                error != null -> CardSection(footer = error) {
                    row { SecondaryButton(tr("Try again"), action = { attempt++ }) }
                }
                data != null -> {
                    if (data!!.entries.isEmpty()) CardSection {
                        row { Text(tr("No data categories reported by this computer."), color = Palette.secondary) }
                    }
                    for (entry in data!!.entries) CardSection(entry.title) {
                        row { Text(tr("Stored") + ": " + tr(entry.location), color = Palette.text, style = Type.body) }
                        row { Text(tr("Kept") + ": " + tr(entry.retention), color = Palette.secondary, style = Type.body) }
                        row { Text(tr("Leaves the computer") + ": " + tr(entry.egress), color = Palette.secondary, style = Type.body) }
                        row { SecondaryButton(tr("Export or remove this data"), action = { open(entry.manageUrl) }) }
                    }
                    PolicyLink(data!!.policyUrl, open)
                }
            }
        }
    }
}

@Composable private fun PolicyLink(url: String, open: (String) -> Unit) {
    CardSection { row { SecondaryButton(tr("Privacy policy"), action = { open(url) }) } }
}
