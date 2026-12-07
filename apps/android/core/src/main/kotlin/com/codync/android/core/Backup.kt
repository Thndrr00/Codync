package com.codync.android.core

import kotlinx.serialization.Serializable

/** `backupStatus`: schedule, key fingerprint and recent encrypted uploads. */
@Serializable data class BackupStatus(val enabled: Boolean, val cadence: String, val hour: Int,
    val weekday: Int, val lastRunAt: Long? = null, val nextRunAt: Long? = null,
    /** Why the last backup failed, kept until one works. */
    val lastError: String? = null, val lastErrorAt: Long? = null,
    /** When a failed scheduled run is tried again. */
    val retryAt: Long? = null,
    val keyFingerprint: String? = null, val cloudReady: Boolean, val backups: List<BackupRecord>,
    val notice: String, val restoreNotice: String) {
    /** Why the last backup stopped, and when it tries again; null when the last run worked. */
    val failure: BackupFailure? get() = lastError?.let { BackupFailure(it, retryAt) }
}

/** A failed backup's reason and its retry, as every client shows it. */
data class BackupFailure(val reason: String, val retryAt: Long?)

/** Where the restore wizard stands: a missing key comes first, then the preview, then the restore. */
enum class RestoreStep { Choose, Key, Preview, Restore }

/** `backupStatus.restoreStep`: what the wizard shows for the chosen backup. */
fun BackupStatus.restoreStep(selected: String, previewed: String?): RestoreStep = when {
    selected.isEmpty() -> RestoreStep.Choose
    keyFingerprint == null -> RestoreStep.Key
    previewed == selected -> RestoreStep.Restore
    else -> RestoreStep.Preview
}

@Serializable data class BackupRecord(val id: String, val sha256: String, val size: Long, val createdAt: Long)
@Serializable data class BackupKey(val key: String, val fingerprint: String, val notice: String)

/** `recoverBackupKey`: which key is saved, and whether a backup proved it opens. */
@Serializable data class BackupKeyRecovered(val keyFingerprint: String, val checked: Boolean = false)
@Serializable data class BackupRun(val record: BackupRecord, val status: BackupStatus)
