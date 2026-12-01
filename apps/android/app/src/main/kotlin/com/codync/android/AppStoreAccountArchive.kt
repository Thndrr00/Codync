package com.codync.android

import com.codync.android.core.AccountImportPreview
import com.codync.android.core.AccountImportReport
import com.codync.android.core.WireJson
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import java.io.File

/** The whole account as one file, for the share sheet (iOS `AccountArchiveView`). */
internal suspend fun AppStore.exportAccount(): JsonElement =
    hostQuery("exportAccount", buildJsonObject {}, timeoutMillis = 120_000)

internal suspend fun AppStore.shareAccountArchive() {
    val text = exportAccount().toString()
    val file = withContext(Dispatchers.IO) {
        File(attachments.shareFolder().apply { mkdirs() }, "Codync Account.json").apply { writeText(text) }
    }
    attachments.open(file, "Codync Account.json")
}

internal suspend fun AppStore.previewAccountImport(text: String, sections: Set<String>, resolution: String,
    cwd: String): AccountImportPreview = WireJson.decodeFromJsonElement(
    hostQuery("previewAccountImport", accountImportBody(text, sections, resolution, cwd), timeoutMillis = 120_000))

internal suspend fun AppStore.importAccount(text: String, sections: Set<String>, resolution: String,
    cwd: String): AccountImportReport = WireJson.decodeFromJsonElement(
    hostQuery("importAccount", accountImportBody(text, sections, resolution, cwd), timeoutMillis = 120_000))

/** The file's JSON is sent back as the host's own shape; sections keep the file's order, bots first. */
private fun accountImportBody(text: String, sections: Set<String>, resolution: String, cwd: String) = buildJsonObject {
    val archive = try { Json.parseToJsonElement(text) } catch (_: Exception) { error("That file isn't a Codync account file.") }
    put("archive", archive)
    put("resolution", resolution)
    if (cwd.isNotBlank()) put("cwd", cwd.trim())
    if (sections.isNotEmpty()) put("sections", buildJsonArray {
        for (section in listOf("bots", "routines", "memory", "artifacts", "settings")) {
            if (section in sections) add(kotlinx.serialization.json.JsonPrimitive(section))
        }
    })
}
