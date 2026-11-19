package com.codync.android

import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import com.codync.android.core.AgentModels
import com.codync.android.core.BotAudioProvider
import com.codync.android.core.BotDraft
import com.codync.android.core.BotImageProvider
import com.codync.android.core.Personality
import com.codync.android.core.PersonalityLayer
import com.codync.android.design.*

/** One personality field of the editor: its label, help, hint and the layer it edits. */
private data class EditorLayer(val title: String, val detail: String, val hint: String, val layer: PersonalityLayer)

private val LAYERS = listOf(
    EditorLayer("Soul", "Values and boundaries that never change. Written by you; the bot can't edit it.", "e.g. Honest, careful with other people's data.", PersonalityLayer.Soul),
    EditorLayer("Persona", "Its voice and manner.", "e.g. Dry and brief. No emoji.", PersonalityLayer.Persona),
    EditorLayer("Heartbeat", "What it does when it checks in on its own.", "e.g. Look for failing tests and say only if something broke.", PersonalityLayer.Heartbeat),
)

/** What the user writes about how a bot works: its check before done, its soul, persona and heartbeat, its background model. */
internal fun CardRows.characterRows(state: AppState, store: AppStore, draft: BotDraft, change: (BotDraft) -> Unit) {
    row {
        Field("Check before done", "A command run in the workspace after each turn. If it fails, the turn doesn't count as done.") {
            FieldBox(draft.verifyCommand.orEmpty(), { change(draft.copy(verifyCommand = it)) }, "e.g. npm test", 1, 3)
        }
    }
    for (layer in LAYERS) row {
        val current = draft.personality ?: Personality()
        Field(layer.title, layer.detail) { FieldBox(layer.layer.of(current), { change(draft.copy(personality = layer.layer.set(current, it))) }, layer.hint, 2, 8) }
    }
    if (state.designSystems.isNotEmpty()) row {
        // A system that is set but not in the catalog (an older host) stays pickable.
        val chosen = draft.designSystem.orEmpty()
        val listed = state.designSystems.map { it.id to it.name }
        val choices = listOf("" to "None") + listed + (if (chosen.isNotEmpty() && listed.none { it.first == chosen }) listOf(chosen to chosen) else emptyList())
        ValueRow("Design system", detail = "The look its artifacts, slides and emails follow: palette, type, layout and rules. Clear it for no shared look.") {
            // Null clears it on the host; an empty choice means no design system.
            ChoicePicker(chosen, choices, { change(draft.copy(designSystem = it.takeIf { id -> id.isNotEmpty() })) }, label = "Design system")
        }
    }
    if (state.designProjects.isNotEmpty()) row {
        // A project that is set but not listed (the source isn't connected now) stays pickable.
        val chosen = draft.designProject.orEmpty()
        val listed = state.designProjects.map { it.id to it.name }
        val choices = listOf("" to "None") + listed + (if (chosen.isNotEmpty() && listed.none { it.first == chosen }) listOf(chosen to chosen) else emptyList())
        ValueRow("OpenDesign project", detail = "The OpenDesign project its artifacts, slides and emails read from your computer. Clear it for none.") {
            // Null clears it on the host; an empty choice means no project.
            ChoicePicker(chosen, choices, { change(draft.copy(designProject = it.takeIf { id -> id.isNotEmpty() })) }, label = "OpenDesign project")
        }
    }
    // The projects shared on this computer that this bot reads: named here, shared from the desktop app.
    val shared = state.sharedDesignProjects.filter { project -> draft.id?.let(project::hasMember) == true }
    for (project in shared) row {
        ValueRow("Shared design project", project.name, detail = "${project.path} · ${project.artifactsLine} · ${project.membersLine}")
    }
    row {
        ValueRow("Image provider", detail = "Where this bot's pictures come from. Its key stays the one saved for this computer; only the endpoint and model change here.") {
            ChoicePicker(if (draft.imageProvider == null) "computer" else "own",
                listOf("computer" to "This computer’s provider", "own" to "This bot’s own"),
                { change(draft.copy(imageProvider = if (it == "own") draft.imageProvider ?: BotImageProvider() else null)) },
                label = "Image provider")
        }
    }
    if (draft.imageProvider != null) row {
        Field("Image endpoint") {
            FieldBox(draft.imageProvider?.url.orEmpty(), { url ->
                change(draft.copy(imageProvider = (draft.imageProvider ?: BotImageProvider()).copy(url = url.takeIf(String::isNotEmpty))))
            }, "https://api.openai.com/v1", 1, 1)
        }
    }
    if (draft.imageProvider != null) row {
        Field("Image model") {
            FieldBox(draft.imageProvider?.model.orEmpty(), { model ->
                change(draft.copy(imageProvider = (draft.imageProvider ?: BotImageProvider()).copy(model = model.takeIf(String::isNotEmpty))))
            }, "e.g. gpt-image-1", 1, 1)
        }
    }
    row {
        ValueRow("Audio provider", detail = "Where this bot's voices come from. Its key stays the one saved for this computer; what you leave empty falls back to the audio provider, then the image provider.") {
            ChoicePicker(if (draft.audioProvider == null) "computer" else "own",
                listOf("computer" to "This computer’s provider", "own" to "This bot’s own"),
                { change(draft.copy(audioProvider = if (it == "own") draft.audioProvider ?: BotAudioProvider() else null)) },
                label = "Audio provider")
        }
    }
    if (draft.audioProvider != null) row {
        Field("Audio endpoint") {
            FieldBox(draft.audioProvider?.url.orEmpty(), { url ->
                change(draft.copy(audioProvider = (draft.audioProvider ?: BotAudioProvider()).copy(url = url.takeIf(String::isNotEmpty))))
            }, "https://api.openai.com/v1", 1, 1)
        }
    }
    if (draft.audioProvider != null) row {
        Field("Audio model and voice") {
            FieldBox(draft.audioProvider?.model.orEmpty(), { model ->
                change(draft.copy(audioProvider = (draft.audioProvider ?: BotAudioProvider()).copy(model = model.takeIf(String::isNotEmpty))))
            }, "e.g. gpt-4o-mini-tts", 1, 1)
            FieldBox(draft.audioProvider?.voice.orEmpty(), { voice ->
                change(draft.copy(audioProvider = (draft.audioProvider ?: BotAudioProvider()).copy(voice = voice.takeIf(String::isNotEmpty))))
            }, "e.g. alloy", 1, 1)
        }
    }
    row {
        // The agent's own models; a model that is set but not listed (another agent, an older host) stays pickable.
        var models by remember(state.computers.firstOrNull()?.id, draft.backend, draft.account) { mutableStateOf<AgentModels?>(null) }
        LaunchedEffect(state.computers.firstOrNull()?.id, draft.backend, draft.account) {
            models = if (draft.backend == "custom") null else runCatching { store.agentModels(draft.backend, draft.account) }.getOrNull()
        }
        val chosen = draft.backgroundModel.orEmpty()
        val listed = models?.models.orEmpty().map { it.id to it.name }
        val choices = listOf("" to "The bot's own model") + listed + (if (chosen.isNotEmpty() && listed.none { it.first == chosen }) listOf(chosen to chosen) else emptyList())
        ValueRow("Background model", detail = "A cheaper model for routines and check-ins, where nobody is waiting.") {
            // Empty is sent as "" so a model that was set can be cleared.
            ChoicePicker(chosen, choices, { change(draft.copy(backgroundModel = it)) }, label = "Background model")
        }
    }
    if (draft.backgroundModel.orEmpty().isNotBlank() && state.bots.any { it.saver != null }) row {
        SwitchRow("Saver", "At 80 percent of this bot's daily token budget, new sessions start on the background model until tomorrow.",
            draft.saver ?: false, { change(draft.copy(saver = it)) })
    }
}
