package com.codync.android

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put

/** What the host says a report will contain, built from the same choices the submit uses. */
internal data class ProblemReportPreview(
    val hostVersion: String,
    val appVersion: String,
    val platform: String,
    val errors: Int,
    val logLines: Int,
)

/** One report the computer kept (iOS `ProblemReport`). */
internal data class ProblemReportRow(
    val id: String,
    val at: Long,
    val state: String,
    val attempts: Long,
    val nextAttemptAt: Long?,
    val kind: String,
    val description: String,
    val hasScreenshot: Boolean,
)

internal suspend fun AppStore.problemReportPreview(
    description: String,
    includeErrors: Boolean,
    includeLog: Boolean,
    screenshot: ByteArray?,
    botId: String? = null,
    entryId: String? = null,
): ProblemReportPreview = previewOf(hostCall("problemReportPreview", reportBody(
    description, includeErrors, includeLog, screenshot, consent = false, botId = botId, entryId = entryId), 30_000))

internal suspend fun AppStore.submitProblemReport(
    description: String,
    includeErrors: Boolean,
    includeLog: Boolean,
    screenshot: ByteArray?,
    botId: String? = null,
    entryId: String? = null,
): ProblemReportRow = reportOf(hostCall("submitProblemReport", reportBody(
    description, includeErrors, includeLog, screenshot, consent = true, botId = botId, entryId = entryId), 60_000).jsonObject["report"]!!.jsonObject)

internal suspend fun AppStore.problemReports(): List<ProblemReportRow> =
    (hostCall("problemReports", JsonObject(emptyMap())).jsonObject["reports"] as? JsonArray)
        .orEmpty().map { reportOf(it.jsonObject) }

/** Tries a failed report again now, with the content the person previewed. */
internal suspend fun AppStore.retryProblemReport(id: String): ProblemReportRow =
    reportOf(hostCall("retryProblemReport", buildJsonObject { put("id", id) }).jsonObject["report"]!!.jsonObject)

private fun reportBody(
    description: String,
    includeErrors: Boolean,
    includeLog: Boolean,
    screenshot: ByteArray?,
    consent: Boolean,
    botId: String?,
    entryId: String?,
): JsonObject = buildJsonObject {
    put("kind", "problem")
    put("description", description)
    put("includeErrors", includeErrors)
    put("includeLog", includeLog)
    put("platform", "android")
    put("appVersion", BuildConfig.VERSION_NAME)
    if (consent) put("consent", true)
    if (botId != null) put("botId", botId)
    if (entryId != null) put("entryId", entryId)
    if (screenshot != null) {
        put("screenshot", android.util.Base64.encodeToString(screenshot, android.util.Base64.NO_WRAP))
    }
}

private fun previewOf(answer: JsonObject): ProblemReportPreview {
    val versions = answer["versions"]?.jsonObject
    return ProblemReportPreview(
        hostVersion = versions?.get("host")?.jsonPrimitive?.contentOrNull.orEmpty(),
        appVersion = versions?.get("app")?.jsonPrimitive?.contentOrNull.orEmpty(),
        platform = answer["platform"]?.jsonPrimitive?.contentOrNull.orEmpty(),
        errors = (answer["errors"] as? JsonArray)?.size ?: 0,
        logLines = ((answer["diagnostics"] as? JsonObject)?.get("log") as? JsonArray)?.size ?: 0,
    )
}

private fun reportOf(value: JsonObject): ProblemReportRow = ProblemReportRow(
    id = value["id"]?.jsonPrimitive?.contentOrNull.orEmpty(),
    at = value["at"]?.jsonPrimitive?.longOrNull ?: 0,
    state = value["state"]?.jsonPrimitive?.contentOrNull.orEmpty(),
    attempts = value["attempts"]?.jsonPrimitive?.longOrNull ?: 0,
    nextAttemptAt = value["nextAttemptAt"]?.jsonPrimitive?.longOrNull,
    kind = value["kind"]?.jsonPrimitive?.contentOrNull.orEmpty(),
    description = value["description"]?.jsonPrimitive?.contentOrNull.orEmpty(),
    hasScreenshot = value["screenshot"] is JsonObject,
)
