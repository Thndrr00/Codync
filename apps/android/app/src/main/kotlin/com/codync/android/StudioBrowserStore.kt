package com.codync.android

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.codync.android.core.StudioBrowserPage
import com.codync.android.core.WireJson
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal class StudioBrowserStore {
    var page by mutableStateOf<StudioBrowserPage?>(null)
        private set
    var error by mutableStateOf<String?>(null)
        private set
    var loading by mutableStateOf(false)
        private set
    var canGoBack by mutableStateOf(false)
        private set
    private var request = emptyMap<String, String>()
    private val history = mutableListOf<Map<String, String>>()

    suspend fun open(next: Map<String, String>, store: AppStore) {
        if (loading) return
        history.add(request)
        canGoBack = true
        request = next
        refresh(store)
    }
    suspend fun back(store: AppStore) {
        if (loading || history.isEmpty()) return
        request = history.removeAt(history.lastIndex)
        canGoBack = history.isNotEmpty()
        refresh(store)
    }
    suspend fun refresh(store: AppStore) {
        if (loading) return
        loading = true
        page = null
        error = null
        try {
            val body = store.ready().call("studioBrowse", buildJsonObject { request.forEach { (key, value) -> put(key, value) } })
            page = WireJson.decodeFromJsonElement(StudioBrowserPage.serializer(), body)
        } catch (cancelled: CancellationException) { throw cancelled
        } catch (failure: Exception) { error = failure.message ?: "Couldn't read the studio."
        } finally { loading = false }
    }
}
