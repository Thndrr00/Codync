package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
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
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codync.android.core.DEFAULT_IMAGE_MODEL
import com.codync.android.core.DEFAULT_IMAGE_URL
import com.codync.android.core.HostError
import com.codync.android.core.ImageProvider
import com.codync.android.core.LinkState
import com.codync.android.core.hasAudioProvider
import com.codync.android.core.hasDesignPrompts
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/**
 * The OpenAI-compatible endpoint a bot's image generation goes through, and the key this computer
 * keeps (iOS `ImageGenerationSettings`). Opened from the computer's card in Computer management. The
 * key is entered on the computer itself, which is why this sheet never shows it.
 */
@Composable internal fun ImageGenerationSettings(state: AppState, store: AppStore) {
    val scope = rememberCoroutineScope()
    var provider by remember { mutableStateOf<ImageProvider?>(null) }
    var endpoint by remember { mutableStateOf(DEFAULT_IMAGE_URL) }
    var model by remember { mutableStateOf(DEFAULT_IMAGE_MODEL) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    // False against a host whose version has no `imageProvider`: there is nothing to set up here.
    var available by remember { mutableStateOf(true) }
    var prompts by remember { mutableStateOf(false) }
    val hostVersion = state.hello?.text("version")
    val configured = provider?.configured == true
    val canSave = endpoint.isNotBlank() && model.isNotBlank()

    LaunchedEffect(store) {
        if (state.actualConnection !is LinkState.Ready) {
            error = "Not connected to ${state.hostName}."
            return@LaunchedEffect
        }
        try {
            val answer = store.imageProvider()
            provider = answer
            endpoint = answer.url.ifBlank { DEFAULT_IMAGE_URL }
            model = answer.model.ifBlank { DEFAULT_IMAGE_MODEL }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: HostError) {
            if (failure.status == 404) available = false else error = failure.message
        } catch (failure: Exception) {
            error = failure.message ?: "Couldn't read the image provider."
        }
    }

    fun save() {
        if (busy || !canSave) return
        busy = true
        error = null
        scope.launch {
            try {
                val saved = store.setImageProvider(endpoint.trim(), model.trim())
                provider = saved
                endpoint = saved.url.ifBlank { endpoint.trim() }
                model = saved.model.ifBlank { model.trim() }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                error = failure.message ?: "Couldn't save the image provider."
            } finally {
                busy = false
            }
        }
    }

    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader({
            Symbol("photo", size = 24.dp, tint = Palette.text)
            Spacer(Modifier.width(8.dp))
            Text(tr("Image generation"), style = Type.body.semibold, color = Palette.text, maxLines = 1,
                overflow = TextOverflow.Ellipsis)
        })
        CardForm {
            if (!available) {
                CardSection(footer = "Update Codync on this computer to set up image generation from this phone.") {
                    row {
                        Text(tr("This computer's Codync doesn't have image generation yet."), style = Type.body,
                            color = Palette.secondary)
                    }
                }
            } else CardSection("Image generation",
                footer = "An OpenAI-compatible images/generations endpoint, used when a bot makes a picture. The key is entered and kept on the computer; this phone changes the endpoint and model.") {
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
                row {
                    Field("Endpoint") {
                        FieldBox(endpoint, { endpoint = it }, DEFAULT_IMAGE_URL, capitalize = false)
                    }
                }
                row {
                    Field("Model") {
                        FieldBox(model, { model = it }, DEFAULT_IMAGE_MODEL, capitalize = false)
                    }
                }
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
            if (available && hasDesignPrompts(hostVersion)) CardSection("Image prompts",
                "Briefs for a picture, grouped by category. Copy one and put your subject where [subject] is.") {
                row {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text("A gallery of ready-made briefs, with the aspect each one asks for.", Modifier.weight(1f),
                            style = Type.body, color = Palette.secondary)
                        SecondaryButton("Browse prompts") { prompts = true }
                    }
                }
            }
            if (available && hasAudioProvider(hostVersion)) AudioGenerationSection(state, store)
        }
    }
    CodyncSheet(prompts, { prompts = false }) { ImagePromptSheet(store) }
}
