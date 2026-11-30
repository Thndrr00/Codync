package com.codync.android

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.material3.Text
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.design.CardSection
import com.codync.android.design.Palette
import com.codync.android.design.SecondaryButton
import com.codync.android.design.Spinner
import com.codync.android.design.Type
import com.codync.android.design.ValueRow
import com.codync.android.design.tr

/**
 * The Programs section of Extensions (iOS `ToolsTab`): what the computer has from Codync's open
 * catalog, area by area, with the desktop Tools page's search and `Show all`. Read-only: bots run
 * programs and the host starts engines.
 */
internal fun LazyListScope.toolCatalogItems(
    catalog: ToolCatalog?,
    loading: Boolean,
    error: String?,
    query: String,
    all: Boolean,
    showAll: (Boolean) -> Unit,
    scan: () -> Unit,
) {
    item(key = "programs:summary") {
        CardSection(
            title = tr("Programs"),
            footer = tr("Programs from Codync's open catalog, on this computer. A bot lists them with its own tools and runs the ones it needs; this page reads."),
        ) {
            row {
                ValueRow(
                    tr("Installed"),
                    if (catalog != null) {
                        tr("{installed} of {runnable} the host can run")
                            .replace("{installed}", catalog.installed.toString())
                            .replace("{runnable}", catalog.runnable.toString())
                    } else {
                        tr("Looking for the catalog…")
                    },
                )
            }
            row {
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    SecondaryButton(if (all) tr("Only installed") else tr("Show all"), enabled = catalog != null) {
                        showAll(!all)
                    }
                    SecondaryButton(tr("Look again"), enabled = !loading) { scan() }
                    if (loading) Spinner()
                }
            }
        }
    }
    error?.let {
        item(key = "programs:error") {
            Text(it, style = Type.footnote, color = Palette.danger)
        }
    }
    if (catalog == null && error != null) {
        item(key = "programs:older") {
            Text(
                tr("If this computer's Codync is older, update it on the computer and try again."),
                style = Type.footnote,
                color = Palette.tertiary,
            )
        }
    }
    if (catalog == null) {
        if (loading) item(key = "programs:loading") { SkeletonRows() }
        return
    }
    val areas = catalog.shown(query, all)
    if (areas.isEmpty()) {
        item(key = "programs:empty") {
            Text(
                if (query.isNotBlank()) {
                    tr("No programs match “{query}”.").replace("{query}", query.trim())
                } else {
                    tr("Nothing from the catalog is installed on this computer yet.")
                },
                style = Type.body,
                color = Palette.secondary,
            )
        }
        return
    }
    for ((area, tools) in areas) {
        val installed = area.tools.count { it.installed == true }
        item(key = "programs:${area.id}") {
            CardSection(
                title = area.title,
                footer = area.note,
                accessory = {
                    Text("$installed/${area.tools.size}", style = Type.caption, color = Palette.tertiary)
                },
            ) {
                for (tool in tools) row {
                    ValueRow(
                        tool.name,
                        detail = listOf(tool.mode, tool.license, tool.stance)
                            .filter { it.isNotBlank() }
                            .joinToString(" · "),
                    ) {
                        Text(
                            if (tool.installed == true) tool.version ?: tr("Installed") else tr("Not installed"),
                            style = Type.caption,
                            color = if (tool.installed == true) Palette.secondary else Palette.tertiary,
                        )
                    }
                }
            }
        }
    }
}
