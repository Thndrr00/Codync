package com.codync.android

import android.graphics.Color as AndroidColor
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.BrandKit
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
import kotlinx.coroutines.launch

/**
 * The brand kits this computer keeps (`brandKits`), read-only (iOS `BrandKitsView`): logos, fonts,
 * colors and the rules each kit teaches. Opened from the computer's card in Computer management.
 * Editing a kit and applying it to bots stay on the desktop.
 */
@Composable internal fun BrandKitsSheet(store: AppStore) {
    val scope = rememberCoroutineScope()
    var kits by remember { mutableStateOf<List<BrandKit>?>(null) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf<String?>(null) }

    suspend fun load() {
        loading = true
        error = null
        try {
            val loaded = store.loadBrandKits()
            if (loaded == null) {
                kits = emptyList()
                error = "The brand kits aren't available from this computer yet."
            } else {
                kits = loaded
            }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = failure.message ?: "Couldn't read the brand kits."
        } finally {
            loading = false
        }
    }

    LaunchedEffect(store) { load() }

    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({
            Symbol("paintpalette", size = 24.dp, tint = Palette.text)
            Spacer(Modifier.width(8.dp))
            Text(tr("Brand kits"), style = Type.body.semibold, color = Palette.text, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }, trailing = {
            IconButton(tr("Refresh"), "arrow.clockwise") { scope.launch { load() } }
        })
        CardForm {
            val current = kits
            if (current != null && error == null) {
                if (current.isEmpty()) {
                    CardSection(footer = "A kit keeps logos, fonts, colors and rules together and generates tokens.css and DESIGN.md.") {
                        row { Text(tr("No brand kit yet."), style = Type.body, color = Palette.secondary) }
                    }
                } else {
                    for (kit in current) card(kit)
                    CardSection(footer = "Editing a kit and applying it to bots stay in Settings → Brand kits on the computer.") {
                        row { Text(tr("Read-only from this device."), style = Type.body, color = Palette.secondary) }
                    }
                }
            } else if (loading) {
                CardSection {
                    row {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Spinner(12.dp)
                            Spacer(Modifier.width(10.dp))
                            Text(tr("Reading this computer's brand kits…"), style = Type.body, color = Palette.secondary)
                        }
                    }
                }
            } else {
                CardSection(footer = error ?: "Update Codync on this computer to see its brand kits here.") {
                    row { Text(tr("The brand kits aren't available."), style = Type.body, color = Palette.secondary) }
                }
            }
        }
    }
}

@Composable private fun card(kit: BrandKit) {
    CardSection(kit.name, footer = kit.description.takeIf { it.isNotBlank() }) {
        row {
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                for (hex in listOf(kit.swatch.background, kit.swatch.surface, kit.swatch.text, kit.swatch.accent)) {
                    Box(Modifier.size(22.dp).clip(CircleShape).background(swatchColor(hex)))
                }
                Text(tr("Palette"), style = Type.footnote, color = Palette.secondary)
            }
        }
        row { ValueRow("Base", value = kit.base) }
        row { ValueRow("Followed by", value = kit.botsLine) }
        row { ValueRow("Logos", value = kit.logosLine) }
        for (logo in kit.logos.take(3)) row { ValueRow(logo.kindLabel, value = logo.url) }
        row { ValueRow("Fonts", value = kit.fontsLine) }
        for (font in kit.fonts) row { ValueRow(font.family, detail = font.detail, value = font.role) }
        if (kit.rules.isNotEmpty()) {
            row { Text(tr("Rules"), style = Type.footnote.semibold, color = Palette.secondary) }
            for (rule in kit.rules) {
                row {
                    Text("• $rule", style = Type.body, color = Palette.text)
                }
            }
        }
    }
}

/** The color a kit's swatch names, or the secondary text color for an unreadable value. */
private fun swatchColor(hex: String): Color =
    runCatching { Color(AndroidColor.parseColor(hex.trim())) }.getOrDefault(Palette.secondary)
