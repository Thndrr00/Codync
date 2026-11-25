package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.design.*
import com.kyant.shapes.RoundedRectangle
import kotlinx.serialization.json.*

/** What a tweak changes: a slider's number, a choice's text, or a switch's flag. */
internal enum class ArtifactTweakKind { Range, Select, Toggle }

/**
 * One live control an artifact offers (`window.codyncTweaks`): the viewer draws it, and each change goes back into the
 * artifact as `{type: "codync:tweak", id, value}` without a reload.
 */
internal data class ArtifactTweak(
    val id: String,
    val label: String,
    val kind: ArtifactTweakKind,
    val value: JsonElement,
    val min: Double? = null,
    val max: Double? = null,
    val step: Double? = null,
    val options: List<String> = emptyList(),
) {
    val number: Double get() = (value as? JsonPrimitive)?.doubleOrNull ?: min ?: 0.0
    val text: String get() = (value as? JsonPrimitive)?.contentOrNull ?: options.firstOrNull().orEmpty()
    val flag: Boolean get() = (value as? JsonPrimitive)?.booleanOrNull ?: false
    val lower: Double get() = min ?: 0.0
    val upper: Double get() = max ?: 100.0
    val increment: Double get() = step?.takeIf { it > 0 } ?: ((upper - lower) / 100).takeIf { it > 0 } ?: 1.0
}

/**
 * The manifest an artifact announced (`JSON.stringify(window.codyncTweaks)`), kept to the shape the viewer draws: one
 * entry per id, a known type and a value of that type. Anything else is left out.
 */
internal fun parseTweaks(json: String?): List<ArtifactTweak> {
    if (json.isNullOrBlank() || json == "null") return emptyList()
    val manifest = runCatching { Json.parseToJsonElement(json) }.getOrNull() as? JsonArray ?: return emptyList()
    val seen = mutableSetOf<String>()
    return manifest.mapNotNull { element ->
        val item = element as? JsonObject ?: return@mapNotNull null
        val id = (item["id"] as? JsonPrimitive)?.contentOrNull?.takeIf { it.isNotEmpty() } ?: return@mapNotNull null
        if (!seen.add(id)) return@mapNotNull null
        val label = (item["label"] as? JsonPrimitive)?.contentOrNull ?: id
        val raw = item["value"] ?: return@mapNotNull null
        val primitive = raw as? JsonPrimitive ?: return@mapNotNull null
        when ((item["type"] as? JsonPrimitive)?.contentOrNull) {
            "range" -> {
                val number = primitive.doubleOrNull ?: return@mapNotNull null
                val lower = (item["min"] as? JsonPrimitive)?.doubleOrNull ?: 0.0
                val upper = (item["max"] as? JsonPrimitive)?.doubleOrNull ?: 100.0
                ArtifactTweak(id, label, ArtifactTweakKind.Range, JsonPrimitive(number.coerceIn(minOf(lower, upper), maxOf(lower, upper))),
                    min = lower, max = upper, step = (item["step"] as? JsonPrimitive)?.doubleOrNull?.takeIf { it > 0 })
            }
            "select" -> {
                val options = (item["options"] as? JsonArray)?.mapNotNull { (it as? JsonPrimitive)?.contentOrNull }?.filter { it.isNotEmpty() }.orEmpty()
                if (options.isEmpty()) return@mapNotNull null
                val chosen = primitive.contentOrNull?.takeIf { it in options } ?: options.first()
                ArtifactTweak(id, label, ArtifactTweakKind.Select, JsonPrimitive(chosen), options = options)
            }
            "toggle" -> ArtifactTweak(id, label, ArtifactTweakKind.Toggle, JsonPrimitive(primitive.booleanOrNull ?: return@mapNotNull null))
            else -> null
        }
    }
}

/**
 * A compact panel of an artifact's tweaks over its lower corner: range, select and toggle rows, each posting its
 * change into the artifact.
 */
@Composable internal fun ArtifactTweaksPanel(tweaks: List<ArtifactTweak>, onChange: (ArtifactTweak, JsonElement) -> Unit, modifier: Modifier = Modifier) {
    var open by remember(tweaks.map { it.id }) { mutableStateOf(true) }
    Column(modifier.widthIn(max = 300.dp).heightIn(max = 260.dp).background(Palette.surface, RoundedRectangle(16.dp)).padding(12.dp)) {
        Row(Modifier.fillMaxWidth().plainButton { open = !open }, verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            Symbol("slider.horizontal.3", size = 13.dp, tint = Palette.secondary)
            Text(tr("Tweaks"), style = Type.caption.semibold, color = Palette.secondary)
            Spacer(Modifier.weight(1f))
            Symbol(if (open) "chevron.down" else "chevron.up", size = 10.dp, tint = Palette.secondary)
        }
        if (!open) return@Column
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(top = 8.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)) {
            for (tweak in tweaks) when (tweak.kind) {
                ArtifactTweakKind.Range -> Column {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(tweak.label, Modifier.weight(1f), style = Type.caption, color = Palette.secondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(formatTweak(tweak.number), style = Type.caption2, color = Palette.tertiary)
                    }
                    Slider(value = tweak.number.toFloat(), onValueChange = { onChange(tweak, JsonPrimitive(it.toDouble())) },
                        valueRange = tweak.lower.toFloat()..(if (tweak.upper > tweak.lower) tweak.upper else tweak.lower + 1).toFloat(),
                        steps = ((tweak.upper - tweak.lower) / tweak.increment).toInt().minus(1).coerceIn(0, 1000),
                        colors = SliderDefaults.colors(thumbColor = Palette.accentFill, activeTrackColor = Palette.accentFill,
                            inactiveTrackColor = Palette.bubbleUser))
                }
                ArtifactTweakKind.Select -> Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(tweak.label, Modifier.weight(1f), style = Type.caption, color = Palette.secondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    ChoicePicker(tweak.text, tweak.options.map { it to it }, { onChange(tweak, JsonPrimitive(it)) })
                }
                ArtifactTweakKind.Toggle -> CodyncSwitch(tweak.flag, { onChange(tweak, JsonPrimitive(it)) }) {
                    Text(tweak.label, style = Type.caption, color = Palette.text)
                }
            }
        }
    }
}

private fun formatTweak(value: Double): String =
    if (value == value.toLong().toDouble()) value.toLong().toString() else String.format(java.util.Locale.US, "%.2f", value)
