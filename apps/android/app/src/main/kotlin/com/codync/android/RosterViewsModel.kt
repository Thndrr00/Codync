package com.codync.android

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.codync.android.core.RosterView
import com.codync.android.core.RosterViewFilter
import com.codync.android.core.RosterViewsAnswer
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.put

/** Saved roster views for this device (`rosterViews`). */
internal class RosterViewsModel(private val store: AppStore) {
    var views by mutableStateOf<List<RosterView>>(emptyList()); private set
    var busy by mutableStateOf(false); private set
    var loaded by mutableStateOf(false); private set
    var error by mutableStateOf<String?>(null); private set
    private val json = Json { ignoreUnknownKeys = true }

    suspend fun refresh() {
        try {
            views = json.decodeFromJsonElement(RosterViewsAnswer.serializer(), store.ready().call("rosterViews")).views
            error = null
            loaded = true
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = "Couldn't load saved views: ${failure.message}"
        } finally {
            loaded = true
        }
    }

    suspend fun save(view: RosterView): Boolean = change("saveRosterView") {
        put("view", json.encodeToJsonElement(view))
    }

    suspend fun remove(id: String): Boolean = change("deleteRosterView") { put("id", id) }

    private suspend fun change(method: String, body: kotlinx.serialization.json.JsonObjectBuilder.() -> Unit): Boolean {
        if (busy) return false
        busy = true
        error = null
        try {
            views = json.decodeFromJsonElement(RosterViewsAnswer.serializer(), store.ready().call(method, buildJsonObject(body))).views
            loaded = true
            return true
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = "Couldn't save the view: ${failure.message}"
            return false
        } finally {
            busy = false
        }
    }
}

internal fun RosterViewFilter.toRosterFilter(): RosterFilter = when (this) {
    RosterViewFilter.All -> RosterFilter.All
    RosterViewFilter.Unread -> RosterFilter.Unread
    RosterViewFilter.Attention -> RosterFilter.NeedsInput
    RosterViewFilter.Working -> RosterFilter.Working
    RosterViewFilter.Pinned -> RosterFilter.Pinned
}

internal fun RosterFilter.toViewFilter(): RosterViewFilter = when (this) {
    RosterFilter.All -> RosterViewFilter.All
    RosterFilter.Unread -> RosterViewFilter.Unread
    RosterFilter.NeedsInput -> RosterViewFilter.Attention
    RosterFilter.Working -> RosterViewFilter.Working
    RosterFilter.Pinned -> RosterViewFilter.Pinned
    RosterFilter.Groups -> RosterViewFilter.All
}
