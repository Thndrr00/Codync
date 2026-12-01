package com.codync.android.core

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull

/** A mark a brand kit lists (`brandKits`): a role, or the HTML rel/meta name extraction reported. */
data class BrandKitLogo(val kind: String, val url: String) {
    /** "Icon", "Wordmark". */
    val kindLabel: String
        get() = kind.takeIf { it.isNotBlank() }?.replaceFirstChar { it.uppercase() } ?: "Logo"
}

/** A family a brand kit uses and the part it plays. */
data class BrandKitFont(
    val family: String,
    /** `heading` or `body`. */
    val role: String,
    /** Whether this computer has the family; null from an older host. */
    val available: Boolean?,
    val fallback: String?,
) {
    /** "heading · installed" or "body · not installed; use Georgia, serif". */
    val detail: String
        get() = when (available) {
            null -> role
            true -> "$role · installed"
            false -> "$role · not installed; use ${fallback ?: "a fallback"}"
        }
}

/** A bot or group that follows a kit. */
data class BrandKitBot(val id: String, val name: String, val kind: String?)

/**
 * A brand kit this computer keeps (`brandKits`): logos, fonts, colors and rules in one place. Its
 * id is also the design system bots follow. iPhone and Android show the list read-only; the
 * desktop edits it and applies it to bots.
 */
data class BrandKit(
    val id: String,
    val name: String,
    val description: String,
    val sourceUrl: String?,
    val base: String,
    val rules: List<String>,
    val logos: List<BrandKitLogo>,
    val fonts: List<BrandKitFont>,
    val bots: List<BrandKitBot>,
    val systemId: String,
    val swatch: DesignSwatch,
    val createdAt: Long,
    val updatedAt: Long,
    val licenseWarning: String?,
) {
    /** Who follows it, as its row says it. */
    val botsLine: String
        get() = if (bots.isEmpty()) "No bot follows it yet" else bots.joinToString(", ") { it.name }

    /** "1 logo" or "3 logos". */
    val logosLine: String get() = if (logos.size == 1) "1 logo" else "${logos.size} logos"

    /** "Inter (heading), Source Serif (body)". */
    val fontsLine: String
        get() = if (fonts.isEmpty()) "No font listed" else fonts.joinToString(", ") { "${it.family} (${it.role})" }

    companion object {
        /** The kits in one `brandKits` answer; an older host, or an answer this app can't read, has none. */
        fun list(answer: JsonElement): List<BrandKit> {
            val rows = (answer as? JsonObject)?.get("kits") as? JsonArray ?: return emptyList()
            return rows.mapNotNull { row ->
                val kit = row as? JsonObject ?: return@mapNotNull null
                val id = kit["id"].brandText()?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
                val swatch = (kit["swatch"] as? JsonObject)?.let { colors ->
                    DesignSwatch(
                        background = colors["background"].brandText() ?: "#ffffff",
                        surface = colors["surface"].brandText() ?: "#f4f4f4",
                        text = colors["text"].brandText() ?: "#141414",
                        accent = colors["accent"].brandText() ?: "#000000",
                    )
                } ?: DesignSwatch()
                BrandKit(
                    id = id,
                    name = kit["name"].brandText() ?: id,
                    description = kit["description"].brandText().orEmpty(),
                    sourceUrl = kit["sourceUrl"].brandText(),
                    base = kit["base"].brandText() ?: "neutral",
                    rules = (kit["rules"] as? JsonArray).orEmpty().mapNotNull { it.brandText() },
                    logos = (kit["logos"] as? JsonArray).orEmpty().mapNotNull { logo ->
                        val entry = logo as? JsonObject ?: return@mapNotNull null
                        val url = entry["url"].brandText()?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
                        BrandKitLogo(entry["kind"].brandText() ?: "logo", url)
                    },
                    fonts = (kit["fonts"] as? JsonArray).orEmpty().mapNotNull { font ->
                        val entry = font as? JsonObject ?: return@mapNotNull null
                        val family = entry["family"].brandText()?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
                        BrandKitFont(
                            family = family,
                            role = entry["role"].brandText() ?: "body",
                            available = (entry["available"] as? JsonPrimitive)?.booleanOrNull,
                            fallback = entry["fallback"].brandText(),
                        )
                    },
                    bots = (kit["bots"] as? JsonArray).orEmpty().mapNotNull { bot ->
                        val entry = bot as? JsonObject ?: return@mapNotNull null
                        val botId = entry["id"].brandText()?.takeIf { it.isNotBlank() } ?: return@mapNotNull null
                        BrandKitBot(botId, entry["name"].brandText() ?: botId, entry["kind"].brandText())
                    },
                    systemId = kit["systemId"].brandText() ?: id,
                    swatch = swatch,
                    createdAt = (kit["createdAt"] as? JsonPrimitive)?.contentOrNull?.toLongOrNull() ?: 0,
                    updatedAt = (kit["updatedAt"] as? JsonPrimitive)?.contentOrNull?.toLongOrNull() ?: 0,
                    licenseWarning = kit["licenseWarning"].brandText(),
                )
            }
        }
    }
}

/** A string field of one of the answer's objects, or null when it isn't one. */
private fun JsonElement?.brandText(): String? = (this as? JsonPrimitive)?.contentOrNull
