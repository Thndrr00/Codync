package com.codync.android

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.codync.android.core.SavedReply
import com.codync.android.core.SavedRepliesAnswer
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class SavedRepliesModel(private val store: AppStore, private val botId: String) {
    var replies by mutableStateOf<List<SavedReply>>(emptyList()); private set
    var busy by mutableStateOf(false); private set
    var error by mutableStateOf<String?>(null); private set
    suspend fun request(method: String = "savedReplies", fields: Map<String, String> = emptyMap()): Boolean {
        if (busy) return false
        busy = true; error = null
        return try {
            val result = store.ready().call(method, buildJsonObject { put("botId", botId); fields.forEach { (k, v) -> put(k, v) } })
            replies = Json { ignoreUnknownKeys = true }.decodeFromJsonElement(SavedRepliesAnswer.serializer(), result).replies
            true
        } catch (cancelled: CancellationException) { throw cancelled
        } catch (failure: Exception) { error = "Saved replies unavailable: ${failure.message}"; false
        } finally { busy = false }
    }

    /** `text` with its saved-reply variables filled for this chat and computer (`expandSavedReply`); `null` when the
     *  host can't fill it, so the caller inserts the text as saved. */
    suspend fun expand(text: String): String? = try {
        store.ready().call("expandSavedReply", buildJsonObject { put("botId", botId); put("text", text) })
            .let { it.jsonObject["text"]?.jsonPrimitive?.contentOrNull }
    } catch (cancelled: CancellationException) { throw cancelled
    } catch (failure: Exception) { null }
}
