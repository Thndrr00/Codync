package com.codync.android.core

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement

/**
 * One render template (`designTemplates`): the shape a bot starts from when it makes a page, a deck, an email or a
 * video. Picking one only sets the message a chat begins with.
 */
@Serializable data class DesignTemplate(
    val id: String,
    val name: String,
    /** `page`, `deck`, `email` or `video`: how the result renders. */
    val mode: String,
    /** `design`, `marketing`, `operation`, `engineering`, `product`, `finance`, `hr`, `sale` or `personal`. */
    val scenario: String,
    /** What the bot makes from it, in one sentence. */
    val description: String,
    /** The sections the bot should produce, in order. */
    val outline: List<String> = emptyList(),
    /** Video templates only: the frame it is shot for (`16:9`, `9:16`, `1:1`). */
    val aspect: String? = null,
    /** Video templates only: how long the clip runs. */
    val duration: DesignTemplateDuration? = null,
    /** A small JSON shape the bot fills with the user's facts; null from an older host. */
    val sample: JsonElement? = null,
) {
    /** The message the template puts in the bot's composer. */
    val prompt: String get() {
        val sentence = description.trim()
        val end = if (sentence.endsWith(".") || sentence.endsWith("!") || sentence.endsWith("?")) "" else "."
        val asked = "Use the $name template ($id) and make $sentence$end"
        val sample = sample ?: return asked
        return "$asked Fill this sample with the user's real facts, keeping its shape, and replace every placeholder:\n$sample"
    }

    companion object {
        /** The first host with `designTemplates`; an older one has no method, so Extensions leaves Templates out. */
        const val FIRST_HOST = "2.39.0"

        /** The scenarios the host groups by, in its order. */
        val SCENARIOS = listOf("design", "marketing", "operation", "engineering", "product", "finance", "hr", "sale", "personal")

        /** A scenario's name; one this app doesn't know shows as it came. */
        fun scenarioLabel(id: String): String = when (id) {
            "design" -> "Design"
            "marketing" -> "Marketing"
            "operation" -> "Operations"
            "engineering" -> "Engineering"
            "product" -> "Product"
            "finance" -> "Finance"
            "hr" -> "HR"
            "sale" -> "Sales"
            "personal" -> "Personal"
            else -> id.replaceFirstChar { it.uppercase() }
        }

        /** How a template renders: a page, a deck, an email or a video. */
        fun modeLabel(mode: String): String = when (mode) {
            "page" -> "Page"
            "deck" -> "Deck"
            "email" -> "Email"
            "video" -> "Video"
            else -> mode
        }
    }
}

/** How long a video template's clip runs, in seconds. */
@Serializable data class DesignTemplateDuration(val min: Int = 0, val max: Int = 0)

/** Whether the computer's host lists render templates; an older one has no `designTemplates` method. */
fun hasDesignTemplates(hostVersion: String?): Boolean = hostVersion != null && !AppVersion.isBelow(hostVersion, DesignTemplate.FIRST_HOST)
