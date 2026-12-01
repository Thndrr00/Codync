package com.codync.android

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.codync.android.core.AttentionAction
import com.codync.android.core.AttentionActionAnswer
import com.codync.android.core.AttentionFilter
import com.codync.android.core.AttentionItem
import com.codync.android.core.AttentionPage
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import kotlinx.serialization.json.encodeToJsonElement

/** The unified attention inbox for this computer (`attentionInbox`), with batch actions. */
internal class AttentionInboxModel(private val store: AppStore) {
    var page by mutableStateOf(AttentionPage()); private set
    var busy by mutableStateOf(false); private set
    var error by mutableStateOf<String?>(null); private set
    var failures by mutableStateOf<List<String>>(emptyList()); private set
    var filter by mutableStateOf(AttentionFilter()); private set
    /** True until the first answer arrives, so the sheet never says "nothing" before it asked. */
    var loading by mutableStateOf(true); private set
    private val json = Json { ignoreUnknownKeys = true }
    private var request = 0

    val total: Int get() = page.total
    val snoozed: Int get() = page.snoozed

    suspend fun refresh() {
        val current = ++request
        try {
            val answer = store.ready().call("attentionInbox", json.encodeToJsonElement(filter))
            if (current == request) {
                page = json.decodeFromJsonElement(AttentionPage.serializer(), answer)
                error = null
            }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            if (current == request) error = "Couldn't load attention: ${failure.message}"
        } finally {
            if (current == request) loading = false
        }
    }

    suspend fun setFilter(next: AttentionFilter) {
        filter = next
        failures = emptyList()
        refresh()
    }

    /** Runs one action on the selected rows; what failed stays listed. */
    suspend fun act(action: AttentionAction, selected: List<AttentionItem>, until: Long? = null): Boolean {
        if (busy || selected.isEmpty()) return false
        busy = true
        failures = emptyList()
        try {
            val body = buildJsonObject {
                put("action", action.name.lowercase())
                putJsonArray("keys") { selected.forEach { add(kotlinx.serialization.json.JsonPrimitive(it.key)) } }
                until?.let { put("until", it) }
            }
            val answer = store.ready().call("attentionAction", body)
            val results = json.decodeFromJsonElement(AttentionActionAnswer.serializer(), answer).results
            failures = results.filter { !it.ok }.map { it.error ?: "Failed" }
            refresh()
            return failures.isEmpty()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = "Couldn't finish that: ${failure.message}"
            return false
        } finally {
            busy = false
        }
    }

    fun sharedActions(selected: List<AttentionItem>): List<AttentionAction> {
        val first = selected.firstOrNull() ?: return emptyList()
        fun offered(item: AttentionItem): List<AttentionAction> =
            if (filter.snoozed) listOf(AttentionAction.Wake) else item.actions.filter { it != AttentionAction.Wake }
        return offered(first).filter { action -> selected.all { offered(it).contains(action) } }
    }
}
