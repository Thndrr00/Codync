package com.codync.android

import com.codync.android.core.AccountImportPreview
import com.codync.android.core.AccountImportReport
import com.codync.android.core.BackupKey
import com.codync.android.core.BackupKeyRecovered
import com.codync.android.core.BackupRun
import com.codync.android.core.BackupStatus
import com.codync.android.core.WireJson
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal suspend fun AppStore.backupStatus(): BackupStatus =
    WireJson.decodeFromJsonElement(hostQuery("backupStatus", buildJsonObject {}, timeoutMillis = 30_000))

internal suspend fun AppStore.setBackupSchedule(enabled: Boolean, cadence: String, hour: Int, weekday: Int): BackupStatus =
    WireJson.decodeFromJsonElement(hostQuery("setBackupSchedule", buildJsonObject {
        put("enabled", enabled); put("cadence", cadence); put("hour", hour); put("weekday", weekday)
    }))

internal suspend fun AppStore.runBackup(): BackupRun =
    WireJson.decodeFromJsonElement(hostQuery("runBackup", buildJsonObject {}, timeoutMillis = 180_000))

internal suspend fun AppStore.backupList(): BackupStatus =
    WireJson.decodeFromJsonElement(hostQuery("backupList", buildJsonObject {}, timeoutMillis = 60_000))

internal suspend fun AppStore.previewBackup(id: String, resolution: String, cwd: String): AccountImportPreview =
    WireJson.decodeFromJsonElement(hostQuery("previewBackup", restoreBody(id, resolution, cwd), timeoutMillis = 180_000))

internal suspend fun AppStore.restoreBackup(id: String, resolution: String, cwd: String): AccountImportReport =
    WireJson.decodeFromJsonElement(hostQuery("restoreBackup", restoreBody(id, resolution, cwd), timeoutMillis = 180_000))

internal suspend fun AppStore.deleteBackup(id: String): BackupStatus =
    WireJson.decodeFromJsonElement(hostQuery("deleteBackup", buildJsonObject { put("id", id) }, timeoutMillis = 60_000))

internal suspend fun AppStore.revealBackupKey(): BackupKey =
    WireJson.decodeFromJsonElement(hostQuery("revealBackupKey", buildJsonObject {}))

internal suspend fun AppStore.recoverBackupKey(key: String): BackupKeyRecovered =
    WireJson.decodeFromJsonElement(hostQuery("recoverBackupKey", buildJsonObject { put("key", key) }, timeoutMillis = 120_000))

private fun restoreBody(id: String, resolution: String, cwd: String) = buildJsonObject {
    put("id", id)
    put("resolution", resolution)
    if (cwd.isNotBlank()) put("cwd", cwd.trim())
    put("sections", kotlinx.serialization.json.buildJsonArray {
        for (name in listOf("bots", "routines", "memory", "artifacts", "settings")) add(kotlinx.serialization.json.JsonPrimitive(name))
    })
}
