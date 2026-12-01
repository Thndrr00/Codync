package com.codync.android

import android.util.AtomicFile
import com.codync.android.core.WireJson
import java.io.File
import kotlinx.serialization.encodeToString

/**
 * The work written while the computer was unreachable, kept across launches. Messages have
 * their own durable pending store; this keeps approvals, routines, drafts and reading
 * positions until the reconnect probe says what happened to each one.
 */
class OfflineQueue(private val directory: File, computerId: String) {
    private val file: AtomicFile
    init {
        require(computerId.matches(Regex("[A-Za-z0-9_-]{22}")))
        file = AtomicFile(File(directory, "offline-$computerId.json"))
    }

    @Synchronized fun read(): List<OfflineOperation> {
        if (!file.baseFile.exists()) return emptyList()
        require(file.baseFile.length() <= MAX_BYTES) { "The saved offline queue is too large." }
        val operations = runCatching {
            WireJson.decodeFromString<List<OfflineOperation>>(file.readFully().toString(Charsets.UTF_8))
        }.getOrElse { emptyList() }
        return operations.filter { it.id.isNotBlank() && it.kind in KINDS && it.botId.length <= 128 }.take(MAX_OPERATIONS)
    }

    @Synchronized fun save(operations: List<OfflineOperation>) {
        if (operations.isEmpty()) { file.delete(); return }
        val bytes = WireJson.encodeToString(operations.take(MAX_OPERATIONS)).toByteArray()
        require(bytes.size <= MAX_BYTES) { "The saved offline queue is too large." }
        val output = file.startWrite()
        try { output.write(bytes); file.finishWrite(output) }
        catch (error: Throwable) { file.failWrite(output); throw error }
    }

    private companion object {
        const val MAX_OPERATIONS = 100
        const val MAX_BYTES = 512 * 1024
        val KINDS = setOf("approval", "routine", "draft", "reading")
    }
}
