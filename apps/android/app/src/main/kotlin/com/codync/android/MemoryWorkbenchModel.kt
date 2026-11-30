package com.codync.android

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.codync.android.core.MemoryWorkbench
import com.codync.android.core.MemoryWorkbenchAction
import com.codync.android.core.WireJson
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.put

internal class MemoryWorkbenchModel(private val botId: String, private val store: AppStore) {
    var view by mutableStateOf<MemoryWorkbench?>(null); private set
    var error by mutableStateOf<String?>(null); private set
    var busy by mutableStateOf(false); private set
    private var request = 0

    suspend fun load() {
        val asked = ++request
        try {
            val value = WireJson.decodeFromJsonElement<MemoryWorkbench>(store.hostCall("memoryWorkbench", body("botId" to botId)))
            if (asked == request) { view = value; error = null }
        } catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { if (asked == request) error = failure.message ?: "Couldn't load memory tools." }
    }

    suspend fun act(action: MemoryWorkbenchAction, args: Map<String, String>, confirmed: Boolean): Boolean {
        if (busy) return false
        busy = true; error = null
        val asked = ++request
        return try {
            val value = WireJson.decodeFromJsonElement<MemoryWorkbench>(store.hostCall("memoryWorkbenchAction", buildJsonObject {
                put("botId", botId); put("action", action.id); put("confirmed", confirmed)
                put("args", buildJsonObject { args.forEach { (key, value) -> put(key, value) } })
            }))
            if (asked == request) view = value
            true
        } catch (cancelled: CancellationException) { throw cancelled }
        catch (failure: Exception) { error = failure.message ?: "The memory change failed."; false }
        finally { busy = false }
    }
}
