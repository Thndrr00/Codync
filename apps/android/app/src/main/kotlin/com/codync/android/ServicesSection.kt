package com.codync.android

import android.text.format.DateUtils
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.displayHost
import com.codync.android.core.isLoopbackService
import com.codync.android.design.CardSection
import com.codync.android.design.IconButton
import com.codync.android.design.Palette
import com.codync.android.design.SecondaryButton
import com.codync.android.design.Spinner
import com.codync.android.design.Type
import com.codync.android.design.ValueRow
import com.codync.android.design.tr
import java.text.DateFormat
import java.util.Date

/**
 * The user's own web services on the computer (iOS `ServicesTab`): the address each has, the last
 * update check and a way to open one inside Codync or in the browser. Editing an address stays on
 * the computer.
 */
internal fun LazyListScope.serviceItems(
    services: List<ServiceEntry>?,
    loading: Boolean,
    checking: String?,
    error: String?,
    /** The marketplace search box narrows the list too, by name or address. */
    query: String,
    open: (ServiceEntry) -> Unit,
    openInBrowser: (String) -> Unit,
    reload: () -> Unit,
    check: (String?) -> Unit,
) {
    val configured = services.orEmpty().filter { it.url != null || it.defaultUrl != null }
    // Most in need first: a newer release, then a failed check, then an address, then a default only.
    val ordered = configured.sortedBy {
        when {
            it.updateAvailable -> 0
            it.error != null -> 1
            it.url != null -> 2
            else -> 3
        }
    }
    val updates = configured.count { it.updateAvailable }
    val failures = configured.count { it.error != null }
    val needle = query.trim().lowercase()
    val shown = if (needle.isEmpty()) {
        ordered
    } else {
        ordered.filter {
            it.name.lowercase().contains(needle) || (it.url ?? it.defaultUrl.orEmpty()).lowercase().contains(needle)
        }
    }
    item(key = "services:summary") {
        CardSection(
            title = tr("Services"),
            footer = tr("Your own instances, on this computer. Open one inside Codync or in the browser, or ask for its update check; the addresses stay on the computer."),
        ) {
            row {
                ValueRow(
                    tr("With an address"),
                    if (services != null) {
                        buildString {
                            if (updates > 0) append(if (updates == 1) tr("1 update") else tr("{n} updates").replace("{n}", updates.toString())).append(" · ")
                            if (failures > 0) append(if (failures == 1) tr("1 failed check") else tr("{n} failed checks").replace("{n}", failures.toString())).append(" · ")
                            append("${configured.size}/${services.size}")
                        }
                    } else {
                        tr("Looking for the services…")
                    },
                )
            }
            row {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    SecondaryButton(tr("Check all"), enabled = configured.isNotEmpty() && !loading) { check("*") }
                    SecondaryButton(tr("Look again"), enabled = !loading) { reload() }
                    if (loading) {
                        Spinner()
                        // The id in flight (a batch reports each one as it starts), named when known.
                        val current = services?.firstOrNull { it.id == checking }?.name
                        if (current != null) {
                            Text(
                                tr("Checking {name}…").replace("{name}", current),
                                style = Type.caption,
                                color = Palette.tertiary,
                            )
                        }
                    }
                }
            }
        }
    }
    error?.let {
        item(key = "services:error") { Text(it, style = Type.footnote, color = Palette.danger) }
    }
    if (services == null && error != null) {
        item(key = "services:older") {
            Text(
                tr("If this computer's Codync is older, update it on the computer and try again."),
                style = Type.footnote,
                color = Palette.tertiary,
            )
        }
    }
    if (services == null) {
        if (loading) item(key = "services:loading") { SkeletonRows() }
        return
    }
    if (shown.isEmpty()) {
        item(key = "services:empty") {
            Text(
                if (needle.isEmpty()) tr("No service has an address yet. Add them in Settings → Services on the computer.")
                else tr("Nothing matches “{query}” in the services.").replace("{query}", query.trim()),
                style = Type.body,
                color = Palette.secondary,
            )
        }
        return
    }
    for (service in ordered) {
        item(key = "service:${service.id}") {
            val address = service.url ?: service.defaultUrl
            CardSection(title = service.name, footer = null) {
                row {
                    Row(
                        Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Text(
                            displayHost(address) ?: address.orEmpty(),
                            style = Type.body,
                            color = if (service.url == null) Palette.tertiary else Palette.secondary,
                            modifier = Modifier.weight(1f),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        when {
                            isLoopbackService(address) -> Text(
                                tr("On the computer"),
                                style = Type.caption,
                                color = Palette.tertiary,
                                modifier = Modifier.semantics { contentDescription = tr("This service answers on the computer itself; a phone cannot open it.") },
                            )
                            service.url == null && address != null -> Text(tr("Default"), style = Type.caption, color = Palette.tertiary)
                            address != null -> {
                                SecondaryButton(tr("Open")) { open(service) }
                                IconButton(tr("Open in browser"), "safari") { openInBrowser(address) }
                            }
                        }
                    }
                }
                row {
                    ValueRow(tr("Session"), detail = if (service.auth == "app") tr("The app's") else tr("Its own")) {
                        Text(
                            if (service.auth == "app") tr("Opens with Codync's session.") else tr("Opens with its own account."),
                            style = Type.caption,
                            color = Palette.secondary,
                        )
                    }
                }
                row {
                    ValueRow(tr("Updates"), detail = updateLine(service)) {
                        if (loading && (checking == service.id || checking == "*")) {
                            Spinner()
                        } else {
                            SecondaryButton(tr("Check"), enabled = !loading) { check(service.id) }
                        }
                    }
                }
            }
        }
    }
}

/** What the last check found: both versions, whether one is newer, when it ran, or why it failed. */
@Composable
private fun updateLine(service: ServiceEntry): String {
    service.error?.let { return it }
    val when_ = service.checkedAt?.let {
        val absolute = DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT).format(Date(it))
        // The relative form answers "did it run today?"; the absolute one compares across machines.
        val relative = DateUtils.getRelativeTimeSpanString(it, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS)
        " · " + tr("checked") + " " + absolute + " (" + relative + ")"
    }.orEmpty()
    return when {
        service.version != null && service.latest != null ->
            if (service.updateAvailable) {
                "${service.version} → ${service.latest} · ${tr("update available")}$when_"
            } else {
                "${service.version} · ${tr("up to date")}$when_"
            }
        service.latest != null -> "${tr("latest release")} ${service.latest}$when_"
        service.version != null -> "${service.version}$when_"
        service.checkedAt != null -> "${tr("checked; this instance does not say its version")} · ${DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT).format(Date(service.checkedAt))}"
        else -> tr("not checked yet")
    }
}
