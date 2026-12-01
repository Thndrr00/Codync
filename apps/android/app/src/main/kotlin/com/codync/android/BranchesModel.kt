package com.codync.android

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.codync.android.core.Branch
import com.codync.android.core.BranchAnswer
import com.codync.android.core.BranchesAnswer
import com.codync.android.core.WireJson
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/** A bot's conversation branches (`branches`, `createBranch`, `updateBranch`). */
internal class BranchesModel(private val store: AppStore, private val botId: String) {
    var branches by mutableStateOf<List<Branch>>(emptyList()); private set
    var busy by mutableStateOf(false); private set
    var error by mutableStateOf<String?>(null); private set

    suspend fun load() {
        try {
            branches = WireJson.decodeFromJsonElement(BranchesAnswer.serializer(),
                store.hostCall("branches", buildJsonObject { put("botId", botId) })).branches
            error = null
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = "Couldn't load branches: ${failure.message}"
        }
    }

    suspend fun create(name: String, color: String): Branch? = change("createBranch") {
        put("botId", botId); put("name", name); put("color", color)
    }

    suspend fun update(branch: Branch, action: String): Branch? = change("updateBranch") {
        put("botId", botId); put("branchId", branch.id); put("action", action)
    }

    private suspend fun change(method: String, body: kotlinx.serialization.json.JsonObjectBuilder.() -> Unit): Branch? {
        if (busy) return null
        busy = true
        error = null
        try {
            val branch = WireJson.decodeFromJsonElement(BranchAnswer.serializer(), store.hostCall(method, buildJsonObject(body))).branch
            if (method == "createBranch") branches = listOf(branch) + branches
            else branches = branches.map { if (it.id == branch.id) branch else it }
            return branch
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = "Couldn't finish that: ${failure.message}"
            return null
        } finally {
            busy = false
        }
    }
}
