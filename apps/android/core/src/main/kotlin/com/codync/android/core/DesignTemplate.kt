package com.codync.android.core

import kotlinx.serialization.Serializable

/**
 * One render template (`designTemplates`): the shape a bot starts from when it makes a page, a deck or an email.
 * Picking one only sets the message a chat begins with.
 */
@Serializable data class DesignTemplate(
    val id: String,
    val name: String,
    /** `page`, `deck` or `email`: how the result renders. */
    val mode: String,
    /** `design`, `marketing`, `operation`, `engineering`, `product`, `finance`, `hr`, `sale` or `personal`. */
    val scenario: String,
    /** What the bot makes from it, in one sentence. */
    val description: String,
    /** The sections the bot should produce, in order. */
    val outline: List<String> = emptyList(),
) {
    /** The message the template puts in the bot's composer. */
    val prompt: String get() {
        val sentence = description.trim()
        val end = if (sentence.endsWith(".") || sentence.endsWith("!") || sentence.endsWith("?")) "" else "."
        return "Use the $name template ($id) and make $sentence$end"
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

        /** How a template renders: a page, a deck or an email. */
        fun modeLabel(mode: String): String = when (mode) {
            "page" -> "Page"
            "deck" -> "Deck"
            "email" -> "Email"
            else -> mode
        }
    }
}

/** Whether the computer's host lists render templates; an older one has no `designTemplates` method. */
fun hasDesignTemplates(hostVersion: String?): Boolean = hostVersion != null && !AppVersion.isBelow(hostVersion, DesignTemplate.FIRST_HOST)
