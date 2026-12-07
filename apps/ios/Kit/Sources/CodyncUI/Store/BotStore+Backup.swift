import CodyncKit
import Foundation

extension BotStore {
    public func backupStatus() async throws -> BackupStatus {
        try await call("backupStatus", Empty(), timeout: 30)
    }
    public func setBackupSchedule(enabled: Bool, cadence: String, hour: Int, weekday: Int) async throws -> BackupStatus {
        struct Request: Encodable { let enabled: Bool; let cadence: String; let hour: Int; let weekday: Int }
        return try await call("setBackupSchedule", Request(enabled: enabled, cadence: cadence, hour: hour, weekday: weekday))
    }
    public func runBackup() async throws -> BackupRun {
        try await call("runBackup", Empty(), timeout: 180)
    }
    public func backupList() async throws -> BackupStatus {
        try await call("backupList", Empty(), timeout: 60)
    }
    public func previewBackup(id: String, resolution: String, cwd: String) async throws -> AccountImportPreview {
        try await call("previewBackup", BackupRestore(id: id, resolution: resolution, cwd: cwd), timeout: 180)
    }
    public func restoreBackup(id: String, resolution: String, cwd: String) async throws -> AccountImportReport {
        try await call("restoreBackup", BackupRestore(id: id, resolution: resolution, cwd: cwd), timeout: 180)
    }
    public func deleteBackup(_ id: String) async throws -> BackupStatus {
        try await call("deleteBackup", BackupDelete(id: id), timeout: 60)
    }
    public func revealBackupKey() async throws -> BackupKey {
        try await call("revealBackupKey", Empty())
    }
    /// Checks and saves a recovery code; the answer says whether a backup proved it opens.
    public func recoverBackupKey(_ key: String) async throws -> BackupKeyRecovered {
        try await call("recoverBackupKey", BackupRecovery(key: key), timeout: 120)
    }

    private func call<T: Decodable, B: Encodable>(_ method: String, _ body: B,
                                                  timeout: TimeInterval = 20) async throws -> T {
        try await ready().call(method, body, timeout: timeout)
    }
}

private struct BackupRestore: Encodable {
    let id: String
    let resolution: String
    let cwd: String
    let sections = ["bots", "routines", "memory", "artifacts", "settings"]
}

private struct BackupDelete: Encodable {
    let id: String
}

private struct BackupRecovery: Encodable {
    let key: String
}
