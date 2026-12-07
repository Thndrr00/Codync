package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.ServicesOverview
import com.codync.android.design.CardForm
import com.codync.android.design.CardSection
import com.codync.android.design.IconButton
import com.codync.android.design.ModalHeader
import com.codync.android.design.Palette
import com.codync.android.design.Spinner
import com.codync.android.design.Symbol
import com.codync.android.design.Type
import com.codync.android.design.ValueRow
import com.codync.android.design.semibold
import com.codync.android.design.tr
import kotlinx.coroutines.CancellationException

/** The services this computer runs (`servicesOverview`), read-only from a phone (iOS `ServicesView`). */
@Composable internal fun ServicesSheet(store: AppStore) {
    var overview by remember { mutableStateOf<ServicesOverview?>(null) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf<String?>(null) }
    var attempt by remember { mutableIntStateOf(0) }

    LaunchedEffect(store, attempt) {
        loading = true
        error = null
        try {
            overview = store.loadServicesOverview()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = failure.message ?: "Couldn't read the services."
        } finally {
            loading = false
        }
    }

    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({
            Symbol("server.rack", size = 24.dp, tint = Palette.text)
            Spacer(Modifier.width(8.dp))
            Text(tr("Services"), style = Type.body.semibold, color = Palette.text, maxLines = 1,
                overflow = TextOverflow.Ellipsis)
        }, trailing = {
            IconButton("Refresh", "arrow.clockwise") { attempt++ }
        })
        CardForm {
            val current = overview
            val services = current?.services.orEmpty()
            when {
                services.isNotEmpty() -> for (service in services) {
                    CardSection(service.name, footer = "Managed on the computer; this page is read-only.") {
                        row { ValueRow("State", value = service.stateLabel) }
                        service.version?.takeIf { it.isNotBlank() }?.let { version ->
                            row { ValueRow("Version", value = version) }
                        }
                        service.port?.let { port -> row { ValueRow("Port", value = port.toString()) } }
                        service.queue?.let { queue -> row { ValueRow("Queue", value = queue.summary) } }
                        service.bootstrap?.summary?.let { setup -> row { ValueRow("Setup", value = setup) } }
                    }
                }
                current != null -> CardSection(footer = "No services are configured on this computer yet.") {
                    row { Text(tr("Nothing to show."), style = Type.body, color = Palette.secondary) }
                }
                loading -> CardSection {
                    row {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Spinner(12.dp)
                            Spacer(Modifier.width(10.dp))
                            Text(tr("Reading this computer's services…"), style = Type.body, color = Palette.secondary)
                        }
                    }
                }
                else -> CardSection(footer = error ?: "Update Codync on this computer to see its services here.") {
                    row { Text(tr("The services aren't available."), style = Type.body, color = Palette.secondary) }
                }
            }
        }
    }
}
