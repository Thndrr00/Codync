package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.core.X
import com.codync.android.core.XStatus
import com.codync.android.design.*
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * The computer's X account: who answers there, and the account itself (iOS `XSheet`). Signing in
 * opens the X page in the browser on the computer; the sheet waits and reads the account again.
 * Nothing here holds a token.
 */
@Composable internal fun XSheet(state: AppState, store: AppStore) {
    var status by remember { mutableStateOf<XStatus?>(null) }
    var agent by remember { mutableStateOf("") }
    var clientId by remember { mutableStateOf("") }
    var waiting by remember { mutableStateOf(false) }
    var loaded by remember { mutableStateOf(false) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    // The sign-in finishes in the computer's browser, so the account is read again while this is open.
    LaunchedEffect(state.computers.firstOrNull()?.id) {
        while (true) {
            val next = store.xStatus()
            if (next != null) {
                status = next
                if (agent.isEmpty()) agent = next.agentId.orEmpty()
                if (next.configured) waiting = false
            }
            loaded = true
            delay(1_500)
        }
    }
    // The coroutine that finishes an action runs outside composition, so its words are read now.
    val failed = tr("That did not work.")
    fun act(work: suspend () -> Unit) {
        if (busy) return
        busy = true; error = null
        scope.launch {
            try { work() } catch (e: Exception) { error = e.message ?: failed } finally { busy = false }
        }
    }
    // The bots that may answer: not a group, not an external CLI.
    val choices = state.bots.filter { it.kind != "group" && it.backend != "external" }
    val current = status
    val signedIn = current?.configured == true
    // The account still reads as connected when a poll fails, so the poller's own words are said.
    val pollerFailure = current?.state?.takeIf { it.startsWith("error: ") }?.removePrefix("error: ")
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("X")
        CardForm {
            if (!loaded) {
                CardSection {
                    row { Text(tr("Checking the X account…"), style = Type.body, color = Palette.secondary) }
                }
            } else if (signedIn) {
                CardSection(footer = tr("The agent answers replies to your posts that mention it. It never posts, likes or follows on its own.")) {
                    row {
                        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text(current?.handle ?: tr("Connected"), style = Type.body, color = Palette.text)
                            Text(current?.agentName?.let { tr("Answers with {agent}").replace("{agent}", it) }
                                ?: tr("Pick the agent that answers on X."), style = Type.caption, color = Palette.secondary)
                        }
                    }
                    row {
                        ValueRow(tr("Agent")) {
                            ChoicePicker(agent, choices.map { it.id to it.name }, { choice ->
                                agent = choice
                                if (choice != current?.agentId.orEmpty()) act { status = store.setXAgent(choice) }
                            })
                        }
                    }
                    row { SecondaryButton(tr("Sign out"), enabled = !busy) { act { status = store.xSignOut(); waiting = false } } }
                    if (waiting) row {
                        Text(tr("Finish signing in in the browser on this computer."), style = Type.caption, color = Palette.secondary)
                    }
                    pollerFailure?.let { reason ->
                        row {
                            Text(tr("X stopped answering: {reason}").replace("{reason}", reason),
                                style = Type.caption, color = Palette.secondary)
                        }
                    }
                }
            } else {
                CardSection(footer = tr("X adds one agent to this computer. Reply to any post and mention your bot with what you want: summarize it, translate it, draft a reply. The answer comes back as a reply on X; the agent never posts, likes or follows on its own.")) {
                    row {
                        ValueRow(tr("Agent")) {
                            ChoicePicker(agent, choices.map { it.id to it.name }, { agent = it })
                        }
                    }
                    if (choices.isEmpty()) row {
                        Text(tr("Add a bot first."), style = Type.caption, color = Palette.secondary)
                    }
                    row {
                        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                            Text(tr("The X app's OAuth 2.0 client id"), style = Type.caption, color = Palette.secondary)
                            PlainInput(clientId, { clientId = it }, "", label = "The X app's OAuth 2.0 client id")
                            Text(tr("From the X developer portal. The app must allow the loopback address this computer opens."),
                                style = Type.caption, color = Palette.secondary)
                        }
                    }
                    row {
                        PrimaryButton(if (waiting) tr("Waiting for the browser…") else tr("Sign in to X"),
                            enabled = !busy && agent.isNotEmpty() && X.clientIdOk(clientId)) {
                            act {
                                status = store.xSignIn(agent, clientId)
                                waiting = status?.configured != true
                            }
                        }
                    }
                    if (waiting) row {
                        Text(tr("Finish signing in in the browser on this computer."), style = Type.caption, color = Palette.secondary)
                    }
                }
            }
            error?.let { message ->
                CardSection { row { ErrorRow(message) } }
            }
        }
    }
}
