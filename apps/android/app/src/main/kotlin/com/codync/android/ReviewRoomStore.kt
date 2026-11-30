package com.codync.android

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.codync.android.core.ArtifactReviewItem
import com.codync.android.core.ArtifactReviewRoom
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

/**
 * One artifact's design review room (`artifactReviewRoom`): the comparison with a saved version, the comments and the
 * verdict. Requesting changes sends the bot the open comments and the note (`requestArtifactRevision`).
 */
internal class ReviewRoomStore(private val item: ArtifactReviewItem) {
    var room by mutableStateOf<ArtifactReviewRoom?>(null)
        private set
    var error by mutableStateOf<String?>(null)
        private set
    var busy by mutableStateOf(false)
        private set
    var note by mutableStateOf("")
    private var compareAt: Long? = null

    suspend fun load(store: AppStore, at: Long? = compareAt) {
        compareAt = at
        error = null
        try {
            val body = store.ready().call("artifactReviewRoom", buildJsonObject {
                put("botId", item.botId); put("artifactId", item.artifactId)
                at?.let { put("compareAt", it) }
            })
            room = ArtifactReviewRoom.decode(body)
        } catch (cancelled: CancellationException) { throw cancelled
        } catch (failure: Exception) { error = failure.message ?: "Couldn't open the review room." }
    }

    /** Asks the bot for a new revision; `true` once the host took it. */
    suspend fun requestChanges(store: AppStore): Boolean = run(store) {
        store.ready().call("requestArtifactRevision", buildJsonObject {
            put("botId", item.botId); put("artifactId", item.artifactId)
            if (note.isNotBlank()) put("note", note.trim())
        })
    }

    /** Approves the current revision; `true` once the host took it. */
    suspend fun approve(store: AppStore): Boolean = run(store) {
        store.ready().call("setArtifactApproval", buildJsonObject {
            put("botId", item.botId); put("artifactId", item.artifactId); put("approval", "approved")
        })
    }

    private suspend fun run(store: AppStore, operation: suspend () -> Unit): Boolean {
        if (busy) return false
        busy = true
        error = null
        return try {
            operation()
            store.loadArtifactReviews()
            true
        } catch (cancelled: CancellationException) { throw cancelled
        } catch (failure: Exception) { error = failure.message ?: "Couldn't save the review."; false
        } finally { busy = false }
    }
}
