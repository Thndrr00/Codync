package com.codync.android.core

import kotlinx.serialization.Serializable

/**
 * The host's `/` command catalog (`slashCommands`) and its check before a draft is sent (`resolveSlashCommand`), plus
 * the prompt templates of a project (`promptTemplates`) and a message's edit history (`messageEdits`). The host names each
 * command once with its arguments, so the phone, desktop and terminal complete and refuse the same input (iOS
 * `HostClient+ChatProductivity`).
 */

/** One argument of a command: what to type, and the values the host offers for it. */
@Serializable data class SlashArgument(val name: String = "", val placeholder: String = "", val required: Boolean = false,
    val values: List<String> = emptyList())

/** A command the host knows: a built-in one (`kind == "builtin"`) or a skill (`kind == "skill"`). */
@Serializable data class HostSlashCommand(val name: String, val title: String = "", val detail: String = "",
    val kind: String = "builtin", val args: List<SlashArgument> = emptyList())

@Serializable data class SlashCommandsAnswer(val commands: List<HostSlashCommand> = emptyList())

/** What `resolveSlashCommand` answers for a draft that starts with `/`. */
@Serializable data class ResolvedSlashCommand(val command: String = "", val kind: String? = null, val argument: String = "",
    /** What the agent reads for a skill (its "read this skill first" note and the task). */ val expanded: String? = null,
    /** The template a `/template` named. */ val templateId: String? = null)

/** One variable a prompt template declares. */
@Serializable data class PromptVariable(val name: String, val description: String = "", val required: Boolean = true)

/** A saved prompt of a project, with `{{variables}}` the host fills and the ones the person types. */
@Serializable data class PromptTemplate(val id: String, val project: String = "", val name: String, val description: String = "",
    val text: String, val variables: List<PromptVariable> = emptyList(), val missing: List<String>? = null)

@Serializable data class PromptTemplatesAnswer(val project: String = "", val templates: List<PromptTemplate> = emptyList())
@Serializable data class PromptTemplateAnswer(val template: PromptTemplate)

/** `previewPromptTemplate`: the text as it would be sent, and whether it is ready. */
@Serializable data class PromptPreview(val text: String = "", val filled: List<Filled> = emptyList(), val missing: List<String> = emptyList(),
    val valid: Boolean = false) {
    @Serializable data class Filled(val name: String = "", val value: String = "")
}

/** One version of a message the user edited (`messageEdits`), without its text. */
@Serializable data class MessageVersion(val version: Int = 1, val at: Long = 0, val chars: Int = 0, val current: Boolean = false)
@Serializable data class MessageEditsAnswer(val current: Int = 1, val versions: List<MessageVersion> = emptyList(), val chars: Int = 0)
@Serializable data class MessageDiffAnswer(val diff: String = "")

/**
 * The attachment limits the host announces in `hello` (`host/src/chat/uploads.rs`): one message's files, each one's bytes
 * and their total, the same in every client.
 */
@Serializable data class AttachmentLimits(val maxFileSize: Long = 100L * 1024 * 1024, val maxFiles: Int = 20,
    val maxTotal: Long = 256L * 1024 * 1024) {
    /**
     * Why these files can't all go with one message, in the words the other clients show: the first file over the limit is
     * named, then too many files, then their total. Null when they fit.
     */
    fun problem(files: List<Pair<String, Long>>): String? {
        val megabytes = maxFileSize / 1024 / 1024
        files.firstOrNull { it.second > maxFileSize }?.let { return "${it.first} is larger than $megabytes MB." }
        if (files.size > maxFiles) return "A message carries at most $maxFiles files."
        val total = files.sumOf { it.second }
        if (total > maxTotal) return "These files weigh more than ${maxTotal / 1024 / 1024} MB together."
        return null
    }

    companion object {
        /** What every client uses until its host says otherwise. */
        val Standard = AttachmentLimits()
    }
}

/**
 * The argument being typed after a command (`/fast o`): the command it belongs to, what follows the space, and the values
 * the host offers that hold it. Null while the draft is still the bare command or a command names no values (iOS
 * `SlashArguments`).
 */
data class SlashArgumentPick(val command: HostSlashCommand, val partial: String, val values: List<String>) {
    /** `draft` with `value` in place of the argument being typed, and a space after it. */
    fun completed(draft: String, value: String): String = draft.dropLast(partial.length) + value + " "
}

fun slashArgument(catalog: List<HostSlashCommand>, draft: String): SlashArgumentPick? {
    if (!draft.startsWith("/")) return null
    val space = draft.indexOfFirst(Char::isWhitespace)
    if (space < 0) return null
    val name = draft.substring(1, space)
    val command = catalog.firstOrNull { it.name == name } ?: return null
    val partial = draft.substring(space + 1)
    if (partial.any(Char::isWhitespace)) return null
    val needle = partial.lowercase()
    val values = command.args.flatMap { it.values }.distinct()
        .filter { needle.isEmpty() || it.lowercase().contains(needle) }
    return values.takeIf { it.isNotEmpty() }?.let { SlashArgumentPick(command, partial, it) }
}

/** The variables in a template's text the host doesn't fill on its own, once each, in order. */
fun promptVariables(text: String): List<String> {
    val builtIn = setOf("bot", "computer", "date", "time", "datetime")
    val names = mutableListOf<String>()
    var rest = text
    while (true) {
        val open = rest.indexOf("{{")
        if (open < 0) break
        val close = rest.indexOf("}}", open + 2)
        if (close < 0) break
        val name = rest.substring(open + 2, close).trim()
        if (name.isNotEmpty() && name !in builtIn && name !in names) names.add(name)
        rest = rest.substring(close + 2)
    }
    return names
}
