import Foundation

/// Cross-device state, global search, notification rules and the offline reconcile
/// handshake. The shapes live in `SyncedState.swift`.
extension HostClient {
    public func syncState(botId: String? = nil) async throws -> SyncState {
        struct Body: Encodable { var botId: String? }
        return try await call("syncState", Body(botId: botId))
    }

    public func saveSyncedDraft(botId: String, draft: String, baseRev: Int64) async throws -> DraftSave {
        struct Body: Encodable { var botId: String; var draft: String; var baseRev: Int64 }
        return try await call("saveSyncedDraft", Body(botId: botId, draft: draft, baseRev: baseRev))
    }

    public func saveReadingPosition(botId: String, seq: Int64, anchor: ScrollAnchor) async throws -> SyncedChatValue {
        struct Body: Encodable { var botId: String; var seq: Int64; var anchor: ScrollAnchor }
        struct Answer: Decodable { var state: SyncedChatValue }
        let answer: Answer = try await call("saveReadingPosition", Body(botId: botId, seq: seq, anchor: anchor))
        return answer.state
    }

    public func resolveDraftConflict(botId: String, keepMine: Bool, draft: String) async throws -> SyncedChat? {
        struct Body: Encodable { var id: String; var kind: String; var botId: String; var resolution: String; var draft: String }
        struct Answer: Decodable { struct Result: Decodable { var chat: SyncedChat? }; var result: Result }
        let answer: Answer = try await call("resolveOfflineConflict",
                                            Body(id: "draft:\(botId)", kind: "draft", botId: botId,
                                                 resolution: keepMine ? "keepMine" : "keepTheirs", draft: draft))
        return answer.result.chat
    }

    public func globalSearch(_ query: String) async throws -> GlobalSearchResults {
        struct Body: Encodable { var query: String }
        return try await call("globalSearch", Body(query: query))
    }

    /// Saves a routine from the exact request an offline queue kept. The host maps the
    /// `clientNonce` to one routine id, so a replay can't create a second routine.
    public func saveRoutineBody(_ body: JSONSample) async throws -> Routine {
        struct Response: Decodable { let routine: Routine }
        let response: Response = try await call("saveRoutine", body)
        return response.routine
    }

    public func notificationRules() async throws -> NotificationView {
        try await call("notificationRules")
    }

    public func setNotificationRules(_ settings: NotificationSettings) async throws -> NotificationView {
        struct Body: Encodable { var settings: NotificationSettings }
        return try await call("setNotificationRules", Body(settings: settings))
    }

    /// Saves one device's override into the shared document; empty fields keep the shared value.
    public func setDeviceNotificationRule(_ rule: DeviceNotificationRule) async throws -> NotificationView {
        return try await call("setDeviceNotificationRule", rule)
    }

    /// Forgets a device's override; it follows the shared rules again.
    public func clearDeviceNotificationRule(device: String) async throws -> NotificationView {
        struct Body: Encodable { var device: String }
        return try await call("clearDeviceNotificationRule", Body(device: device))
    }

    public func offlineReconcile(_ operations: [OfflineOperation]) async throws -> OfflineAnswer {
        struct Body: Encodable { var operations: [OfflineOperation] }
        return try await call("offlineReconcile", Body(operations: operations))
    }

    public func notificationDigest() async throws -> NotificationView {
        struct Answer: Decodable { var pending: [NotificationDigestItem]; var settings: NotificationSettings }
        let answer: Answer = try await call("notificationDigest")
        return NotificationView(settings: answer.settings, pending: answer.pending, nextDigest: nil)
    }
}
