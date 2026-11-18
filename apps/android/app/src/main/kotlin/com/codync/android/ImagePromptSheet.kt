package com.codync.android

import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import com.codync.android.core.DesignPromptCatalog
import com.codync.android.core.DesignPrompts
import com.codync.android.design.*
import kotlinx.coroutines.CancellationException

/**
 * The image prompt catalog in its own sheet, grouped by category: the aspect and the whole brief. Tapping one copies
 * the text and closes; nothing is generated here (iOS `ImagePromptSheet`).
 */
@Composable internal fun ImagePromptSheet(store: AppStore) {
    val dismiss = LocalDismissModal.current
    val context = LocalContext.current
    var catalog by remember { mutableStateOf<DesignPromptCatalog?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(store) {
        try { catalog = store.designPrompts() }
        catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { error = failure.message ?: "Couldn't read the catalog." }
    }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader("Image prompts")
        CardForm(Modifier.weight(1f)) {
            val loaded = catalog
            if (loaded == null) {
                CardSection {
                    row {
                        if (error == null) {
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Spinner(12.dp)
                                Text("Reading the catalog…", style = Type.body, color = Palette.secondary)
                            }
                        } else Text(tr(error!!), style = Type.body, color = Palette.danger)
                    }
                }
            } else if (loaded.prompts.isEmpty()) {
                CardSection { row { Text("The catalog is empty.", style = Type.body, color = Palette.secondary) } }
            } else {
                loaded.categories.forEach { category ->
                    val prompts = loaded.prompts.filter { it.category == category }
                    if (prompts.isNotEmpty()) CardSection(DesignPrompts.label(category)) {
                        prompts.forEach { prompt ->
                            row {
                                Row(Modifier.fillMaxWidth().plainButton {
                                    (context.getSystemService(ClipboardManager::class.java))
                                        ?.setPrimaryClip(ClipData.newPlainText("Prompt", prompt.prompt))
                                    dismiss()
                                }.padding(vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    verticalAlignment = Alignment.Top) {
                                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                            Text(prompt.name, style = Type.body.semibold, color = Palette.text)
                                            Text(prompt.aspect, style = Type.caption, color = Palette.tertiary)
                                        }
                                        Text(prompt.prompt, style = Type.subheadline, color = Palette.secondary)
                                    }
                                    Symbol("doc.on.doc", size = 16.dp, tint = Palette.secondary)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
