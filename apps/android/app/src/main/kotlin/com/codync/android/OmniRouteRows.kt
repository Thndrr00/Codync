package com.codync.android

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.dp
import com.codync.android.core.BotDraft
import com.codync.android.core.LinkState
import com.codync.android.core.OMNIROUTE_AGENTS
import com.codync.android.core.OmniRouteMode
import com.codync.android.core.OmniRouteStatus
import com.codync.android.design.Palette
import com.codync.android.design.SegmentedChoice
import com.codync.android.design.Type
import com.codync.android.design.tr

/**
 * The local OmniRoute gateway as one explicit three-way choice (desktop `OmniRouteCard`). The key and
 * the engine are set on the computer, so the phone only shows their state and the bot's route.
 */
@Composable
internal fun OmniRouteRows(state: AppState, store: AppStore, draft: BotDraft, change: (BotDraft) -> Unit) {
    val settings = draft.omniroute
    val supported = draft.backend in OMNIROUTE_AGENTS
    var status by remember(state.generation, state.computer?.id) { mutableStateOf<OmniRouteStatus?>(null) }
    var failure by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(state.generation, state.computer?.id) {
        if (state.actualConnection !is LinkState.Ready) return@LaunchedEffect
        try {
            status = store.omnirouteStatus()
            failure = null
        } catch (error: Exception) {
            failure = error.message
        }
    }

    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Field("OmniRoute", "A local gateway on this computer, on 127.0.0.1:20128.") {
            SegmentedChoice(settings.mode, listOf(
                OmniRouteMode.Off to tr("Off"),
                OmniRouteMode.Now to tr("Now"),
                OmniRouteMode.OnQuota to tr("On quota"),
            )) { mode ->
                if (supported || mode == OmniRouteMode.Off) {
                    failure = null
                    change(draft.copy(omniroute = settings.copy(mode = mode)))
                } else {
                    failure = tr("This agent cannot go through OmniRoute yet.")
                }
            }
        }

        if (!supported && settings.mode != OmniRouteMode.Off) {
            Text(tr("This agent cannot go through OmniRoute yet. Pick Claude Code, Codex or OpenCode, or turn it off."),
                style = Type.caption, color = Palette.warning)
        }

        when (settings.mode) {
            OmniRouteMode.Off -> Text(tr("The bot uses its own agent and account."),
                style = Type.caption, color = Palette.secondary)
            OmniRouteMode.Now -> Text(
                tr("Every turn goes through OmniRoute from the start. OmniRoute chooses the provider and applies its own fallback."),
                style = Type.caption, color = Palette.secondary)
            OmniRouteMode.OnQuota -> Text(
                tr("Your account answers first. When it reaches its usage limit or runs out of credits, the bot continues on OmniRoute in the same chat, and comes back when the limit resets."),
                style = Type.caption, color = Palette.secondary)
        }

        if (settings.mode != OmniRouteMode.Off) {
            Field("Model or combo", "The model OmniRoute routes to. Empty uses auto.") {
                FieldBox(settings.model.orEmpty(),
                    { change(draft.copy(omniroute = settings.copy(model = it.trim().ifBlank { null }))) },
                    "auto", 1, 1, capitalize = false)
            }
            SwitchRow("Start it when needed", "The host starts OmniRoute the first time a routed turn needs it.",
                settings.autostart) { on -> change(draft.copy(omniroute = settings.copy(autostart = on))) }

            status?.let { current ->
                Text(
                    when {
                        !current.keySaved -> tr("Set the OmniRoute key on the computer.")
                        current.keyWorks == false -> tr("Saved, but OmniRoute did not accept it.")
                        else -> tr("The key is saved on this computer.")
                    },
                    style = Type.caption, color = if (current.keySaved && current.keyWorks == false) Palette.danger else Palette.secondary,
                )
                Text(engineLine(current), style = Type.caption, color = Palette.tertiary)
                current.error?.let { Text(it, style = Type.caption, color = Palette.danger) }
            }
            Text(tr("The key and the engine are managed on the computer."),
                style = Type.caption2, color = Palette.tertiary)
            Text(
                tr("OmniRoute routes to third-party providers with their own terms. Codync does not create accounts or bypass their limits."),
                style = Type.caption, color = Palette.tertiary,
            )
        }

        failure?.let { Text(it, style = Type.caption, color = Palette.danger) }
    }
}

/** The engine's line: installed, running (and whether Codync started it), answering, starting or stopped. */
@Composable
private fun engineLine(status: OmniRouteStatus): String = when {
    !status.installed && !status.answering -> tr("OmniRoute is not installed on this computer.")
    status.running && status.external -> tr("Running on {url} (started outside Codync).").replace("{url}", status.url)
    status.running -> tr("Running on {url}.").replace("{url}", status.url)
    // Something holds the port but hasn't proved it is OmniRoute: the key never goes to it.
    status.answering -> tr("Something answers on {url} but is not confirmed as OmniRoute.").replace("{url}", status.url)
    status.starting -> tr("Starting on 127.0.0.1:{port}…").replace("{port}", status.port.toString())
    else -> tr("Stopped. The host starts it when a routed turn needs it.")
}
