package com.codync.android

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.codync.android.core.RosterView
import com.codync.android.core.RosterViewFilter
import com.codync.android.core.RosterViewsAnswer
import com.codync.android.core.mergeRosterViews
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.put

/** Saved roster views for this device (`rosterViews`), copied to every computer shown and merged by id. */
internal class RosterViewsModel(private val stores: List<AppStore>) {
    var views by mutableStateOf<List<RosterView>>(emptyList()); private set
    var busy by mutableStateOf(false); private set
    var loaded by mutableStateOf(false); private set
    var error by mutableStateOf<String?>(null); private set
    /** The id a failed save keeps, so retrying updates the computers it already reached instead of adding rows. */
    private var pendingId: String? = null
    private val json = Json { ignoreUnknownKeys = true }

    /** The list, one page per computer shown, with this device's views merged by id and their badges summed. */
    suspend fun refresh() {
        val pages = stores.map { store ->
            try {
                json.decodeFromJsonElement(RosterViewsAnswer.serializer(), store.ready().call("rosterViews")).views
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                error = "Couldn't load saved views: ${failure.message}"
                emptyList()
            }
        }
        views = mergeRosterViews(pages)
        loaded = true
    }

    suspend fun save(view: RosterView): Boolean {
        // One id for every computer: the merged list is one row whose badge sums them.
        val id = view.id.ifBlank { pendingId ?: java.util.UUID.randomUUID().toString() }
        val saved = view.copy(id = id)
        val ok = change("saveRosterView") { put("view", json.encodeToJsonElement(saved)) }
        pendingId = if (ok) null else id
        return ok
    }

    suspend fun remove(id: String): Boolean = change("deleteRosterView") { put("id", id) }

    private suspend fun change(method: String, body: kotlinx.serialization.json.JsonObjectBuilder.() -> Unit): Boolean {
        if (busy) return false
        busy = true
        error = null
        try {
            val pages = stores.map {
                json.decodeFromJsonElement(RosterViewsAnswer.serializer(), it.ready().call(method, buildJsonObject(body))).views
            }
            views = mergeRosterViews(pages)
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
