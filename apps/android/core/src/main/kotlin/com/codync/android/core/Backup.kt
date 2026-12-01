package com.codync.android.core

import kotlinx.serialization.Serializable

/** `backupStatus`: schedule, key fingerprint and recent encrypted uploads. */
@Serializable data class BackupStatus(val enabled: Boolean, val cadence: String, val hour: Int,
    val weekday: Int, val lastRunAt: Long? = null, val nextRunAt: Long? = null,
    val keyFingerprint: String? = null, val cloudReady: Boolean, val backups: List<BackupRecord>,
    val notice: String, val restoreNotice: String)
@Serializable data class BackupRecord(val id: String, val sha256: String, val size: Long, val createdAt: Long)
@Serializable data class BackupKey(val key: String, val fingerprint: String, val notice: String)
@Serializable data class BackupRun(val record: BackupRecord, val status: BackupStatus)
