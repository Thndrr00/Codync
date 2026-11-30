package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.design.*
import kotlinx.coroutines.launch

@Composable internal fun StudioBrowserSheet(store: AppStore) {
    val browser = remember(store) { StudioBrowserStore() }
    val scope = rememberCoroutineScope()
    LaunchedEffect(store) { browser.refresh(store) }
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader(browser.page?.title ?: "Studio browser") {
            if (browser.canGoBack) IconButton("Back", "chevron.left") { scope.launch { browser.back(store) } }
            IconButton("Refresh", "arrow.clockwise") { scope.launch { browser.refresh(store) } }
        }
        CardForm {
            CardSection(footer = "Read-only. Editing and restoring stay in OpenDesign on the computer.") {
                if (browser.loading) row { Spinner(16.dp) }
                browser.error?.let { row { ErrorRow(it) } }
                browser.page?.let { page ->
                    if (page.items.isEmpty() && page.content.isNullOrEmpty()) row {
                        Text(tr("No items here yet."), style = Type.body, color = Palette.secondary)
                    }
                    for (item in page.items) row {
                        Column(Modifier.fillMaxWidth().plainButton { scope.launch { browser.open(item.request, store) } }) {
                            Text(item.label, style = Type.body, color = Palette.text)
                            Text(item.detail, style = Type.caption, color = Palette.secondary)
                        }
                    }
                    page.content?.let { content -> row { SelectionContainer { Text(content, style = Type.caption, color = Palette.text) } } }
                }
            }
        }
    }
}
