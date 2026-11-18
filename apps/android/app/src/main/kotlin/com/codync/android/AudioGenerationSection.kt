package com.codync.android

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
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
import androidx.compose.ui.unit.dp
import com.codync.android.core.AudioProvider
import com.codync.android.core.DEFAULT_AUDIO_MODEL
import com.codync.android.core.DEFAULT_AUDIO_URL
import com.codync.android.core.DEFAULT_AUDIO_VOICE
import com.codync.android.core.LinkState
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/**
 * The OpenAI-compatible `audio/speech` endpoint a bot's audio generation goes through (iOS
 * `AudioGenerationSection`). Anything left empty falls back to the image provider; the key lives on the computer.
 */
@Composable internal fun AudioGenerationSection(state: AppState, store: AppStore) {
    val scope = rememberCoroutineScope()
    var provider by remember { mutableStateOf<AudioProvider?>(null) }
    var endpoint by remember { mutableStateOf(DEFAULT_AUDIO_URL) }
    var model by remember { mutableStateOf(DEFAULT_AUDIO_MODEL) }
    var voice by remember { mutableStateOf(DEFAULT_AUDIO_VOICE) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    val configured = provider?.configured == true
    val canSave = endpoint.isNotBlank() && model.isNotBlank() && voice.isNotBlank()

    LaunchedEffect(store) {
        if (state.actualConnection !is LinkState.Ready) {
            error = "Not connected to ${state.hostName}."
            return@LaunchedEffect
        }
        try {
            val answer = store.audioProvider()
            provider = answer
            endpoint = answer.url.ifBlank { DEFAULT_AUDIO_URL }
            model = answer.model.ifBlank { DEFAULT_AUDIO_MODEL }
            voice = answer.voice.ifBlank { DEFAULT_AUDIO_VOICE }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = failure.message ?: "Couldn't read the audio provider."
        }
    }

    fun save() {
        if (busy || !canSave) return
        busy = true
        error = null
        scope.launch {
            try {
                val saved = store.setAudioProvider(endpoint.trim(), model.trim(), voice.trim())
                provider = saved
                endpoint = saved.url.ifBlank { endpoint.trim() }
                model = saved.model.ifBlank { model.trim() }
                voice = saved.voice.ifBlank { voice.trim() }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                error = failure.message ?: "Couldn't save the audio provider."
            } finally {
                busy = false
            }
        }
    }

    CardSection("Audio generation",
        footer = "An OpenAI-compatible audio/speech endpoint, used when a bot speaks text. Anything left empty here comes from the image provider above. The key is entered and kept on the computer.") {
        row {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (provider == null && error == null) Spinner(12.dp)
                Text(tr(when {
                    provider == null -> if (error == null) "Checking…" else "Not configured"
                    configured -> "Configured"
                    else -> "Not configured"
                }), style = Type.body, color = if (configured) Palette.text else Palette.secondary)
            }
        }
        row { Field("Endpoint") { FieldBox(endpoint, { endpoint = it }, DEFAULT_AUDIO_URL, capitalize = false) } }
        row { Field("Model") { FieldBox(model, { model = it }, DEFAULT_AUDIO_MODEL, capitalize = false) } }
        row { Field("Voice") { FieldBox(voice, { voice = it }, DEFAULT_AUDIO_VOICE, capitalize = false) } }
        row {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Symbol(if (configured) "key.fill" else "key", size = 18.dp, tint = Palette.secondary)
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(tr(if (configured) "Key saved" else "No key yet"), style = Type.body, color = Palette.text)
                    Text(tr(if (configured) "Stays on ${state.hostName}"
                        else "Add it in Codync on that computer: Settings, then Image generation."),
                        style = Type.caption, color = Palette.secondary)
                }
            }
        }
        row {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                PrimaryButton(if (busy) "Saving…" else "Save", enabled = !busy && canSave, action = ::save)
                error?.let { Text(it, style = Type.footnote, color = Palette.danger) }
            }
        }
    }
}
