package com.codync.android.core

import kotlinx.serialization.Serializable

/**
 * One brief from the image prompt catalog (`designPrompts`): attribution-free text a person starts from. A prompt is
 * only ever copied; nothing here calls an image provider.
 */
@Serializable data class DesignPrompt(
    val id: String,
    val name: String,
    /** One of the catalog's categories. */
    val category: String,
    /** The shape to ask the image model for, as `width:height`. */
    val aspect: String,
    /** The brief itself; `[subject]` is the part the person replaces. */
    val prompt: String,
)

@Serializable data class DesignPromptCatalog(
    val prompts: List<DesignPrompt> = emptyList(),
    val categories: List<String> = emptyList(),
)

/** The catalog's first host; an older one has no method, so Settings leaves the gallery out. */
object DesignPrompts {
    const val FIRST_HOST = "2.39.0"

    /** A category's name; one this app doesn't know shows as it came. */
    fun label(id: String): String = when (id) {
        "editorial" -> "Editorial"
        "cinematic" -> "Cinematic"
        "product" -> "Product"
        "portrait" -> "Portrait"
        "infographic" -> "Infographic"
        "3d" -> "3D"
        else -> id.replaceFirstChar { it.uppercase() }
    }
}

/** Whether this computer lists the image prompt catalog; an older host has no `designPrompts` method. */
fun hasDesignPrompts(hostVersion: String?): Boolean =
    hostVersion != null && !AppVersion.isBelow(hostVersion, DesignPrompts.FIRST_HOST)
