import Foundation

/// `backupStatus`: the encrypted cloud backup's schedule, key fingerprint and recent uploads.
public struct BackupStatus: Codable, Sendable {
    public let enabled: Bool
    public let cadence: String
    /// Local hour, 0–23.
    public let hour: Int
    /// ISO weekday: 1 is Monday, 7 is Sunday.
    public let weekday: Int
    public let lastRunAt: Int64?
    public let nextRunAt: Int64?
    /// Why the last backup failed, kept until one works.
    public let lastError: String?
    /// When that failure happened.
    public let lastErrorAt: Int64?
    /// When a failed scheduled run is tried again.
    public let retryAt: Int64?
    public let keyFingerprint: String?
    public let cloudReady: Bool
    public let backups: [BackupRecord]
    public let notice: String
    public let restoreNotice: String

    /// Why the last backup stopped, and when it tries again; `nil` when the last run worked.
    public var failure: (reason: String, retryAt: Int64?)? {
        guard let lastError else { return nil }
        return (lastError, retryAt)
    }
}

public struct BackupRecord: Codable, Sendable, Identifiable {
    public let id: String
    public let sha256: String
    public let size: Int64
    public let createdAt: Int64
}

/// `revealBackupKey`: the recovery code and what it is for.
public struct BackupKey: Codable, Sendable {
    public let key: String
    public let fingerprint: String
    public let notice: String
}

/// `recoverBackupKey`: which key is saved, and whether a backup proved it opens.
public struct BackupKeyRecovered: Codable, Sendable {
    public let keyFingerprint: String
    /// `false` when the host didn't check (an older host, or a fresh install with nothing to check).
    public var checked: Bool = false
}

/// `runBackup`'s answer.
public struct BackupRun: Codable, Sendable {
    public let record: BackupRecord
    public let status: BackupStatus
}
