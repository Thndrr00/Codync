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
    public let keyFingerprint: String?
    public let cloudReady: Bool
    public let backups: [BackupRecord]
    public let notice: String
    public let restoreNotice: String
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

/// `runBackup`'s answer.
public struct BackupRun: Codable, Sendable {
    public let record: BackupRecord
    public let status: BackupStatus
}
