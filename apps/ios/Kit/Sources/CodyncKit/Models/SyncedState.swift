import Foundation

/// Where a reader left a chat: the message and how far down the transcript.
public struct ScrollAnchor: Codable, Hashable, Sendable {
    public var seq: Int64?
    public var ratio: Double?
    public init(seq: Int64? = nil, ratio: Double? = nil) {
        self.seq = seq
        self.ratio = ratio
    }
}

/// A chat's draft and reading position, shared by every device of the same person.
public struct SyncedChat: Codable, Hashable, Sendable, Identifiable {
    public var botId: String
    public var draft: String
    public var draftRev: Int64
    public var draftAt: Int64
    public var draftDevice: String
    public var lastReadSeq: Int64
    public var scrollAnchor: ScrollAnchor?
    public var readAt: Int64
    public var id: String { botId }
}

public struct SyncedChatValue: Codable, Hashable, Sendable {
    public var chat: SyncedChat
    public var latestSeq: Int64
    public var unread: Int64
}

public struct SyncState: Codable, Sendable {
    public var chats: [SyncedChatValue]
    public var rev: Int64
}

public struct DraftSave: Codable, Sendable {
    public var saved: Bool
    public var state: SyncedChatValue
}

/// The host's event when another device saved a draft or reading position.
public struct SyncedChatEvent: Codable, Sendable {
    public var type: String
    public var chat: SyncedChat
    public var latestSeq: Int64?
}

public enum NotificationEvent: String, Codable, CaseIterable, Hashable, Sendable {
    case all, needsInput, done, failed, paused
}

public enum NotificationChannel: String, Codable, CaseIterable, Hashable, Sendable {
    case push, inApp, off
}

public struct NotificationRule: Codable, Hashable, Identifiable, Sendable {
    public var id: String
    public var botId: String?
    public var event: NotificationEvent
    public var channel: NotificationChannel
    public var quietStart: Int?
    public var quietEnd: Int?
    public var enabled: Bool

    public init(id: String = UUID().uuidString, botId: String?, event: NotificationEvent, channel: NotificationChannel,
                quietStart: Int? = nil, quietEnd: Int? = nil, enabled: Bool = true) {
        self.id = id
        self.botId = botId
        self.event = event
        self.channel = channel
        self.quietStart = quietStart
        self.quietEnd = quietEnd
        self.enabled = enabled
    }
}

public struct NotificationSettings: Codable, Hashable, Sendable {
    public var timezone: String
    public var quietStart: Int?
    public var quietEnd: Int?
    public var digest: String
    public var digestHour: Int
    public var rules: [NotificationRule]

    public init(timezone: String = "", quietStart: Int? = nil, quietEnd: Int? = nil, digest: String = "off",
                digestHour: Int = 9, rules: [NotificationRule] = []) {
        self.timezone = timezone
        self.quietStart = quietStart
        self.quietEnd = quietEnd
        self.digest = digest
        self.digestHour = digestHour
        self.rules = rules
    }
}

public struct NotificationDigestItem: Codable, Hashable, Sendable {
    public var botId: String
    public var botName: String
    public var kind: String
    public var title: String
    public var body: String
    public var from: String?
    public var at: Int64
}

public struct NotificationView: Codable, Sendable {
    public var settings: NotificationSettings
    public var pending: [NotificationDigestItem]
    public var nextDigest: NotificationDigest?
}

public struct NotificationDigest: Codable, Sendable {
    public var hour: Int
    public var timezone: String
}

/// The action a global search result runs.
public struct SearchAction: Codable, Hashable, Sendable {
    public enum Kind: String, Codable, Sendable {
        case openBot, openMessage, openArtifact, openFile, openRoutine, openSettings
    }
    public var kind: Kind
    public var botId: String?
    public var entryId: String?
    public var artifactId: String?
    public var routineId: String?
    public var settingsId: String?
    public var path: String?
}

public struct SearchBot: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var kind: String
    public var name: String
    public var description: String
    public var avatarColor: String
    public var avatarShape: String
    public var action: SearchAction
}

public struct SearchMessage: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var botId: String
    public var botName: String
    public var seq: Int64
    public var text: String
    public var createdAt: Int64
    public var action: SearchAction
}

public struct SearchArtifact: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var botId: String
    public var botName: String
    public var title: String
    public var updatedAt: Int64
    public var approval: String
    public var action: SearchAction
}

public struct SearchFile: Codable, Hashable, Sendable, Identifiable {
    public var name: String
    public var path: String
    public var botId: String?
    public var action: SearchAction
    public var id: String { path }
}

public struct SearchRoutine: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var botId: String
    public var botName: String
    public var name: String
    public var enabled: Bool
    public var nextRuns: [Int64]?
    public var action: SearchAction
}

public struct SearchSetting: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var label: String
    public var detail: String
    public var action: SearchAction
}

public struct GlobalSearchResults: Codable, Sendable {
    public var query: String
    public var bots: [SearchBot]
    public var messages: [SearchMessage]
    public var artifacts: [SearchArtifact]
    public var files: [SearchFile]
    public var routines: [SearchRoutine]
    public var settings: [SearchSetting]
}

/// One operation written while the computer was unreachable.
public struct OfflineOperation: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var kind: String
    public var botId: String
    public var clientNonce: String?
    public var replyTo: String?
    public var entryId: String?
    public var optionId: String?
    public var routineId: String?
    public var routineName: String?
    public var baseRev: Int64?
    public var draft: String?
    /// A reading position's fraction of the transcript (0…1).
    public var ratio: Double?
    /// The message text, kept for the replay after a relaunch.
    public var text: String?
    /// A routine creation's whole request, replayed as it was written.
    public var routine: JSONSample?

    public init(id: String, kind: String, botId: String, clientNonce: String? = nil, replyTo: String? = nil,
                entryId: String? = nil, optionId: String? = nil, routineId: String? = nil, routineName: String? = nil,
                baseRev: Int64? = nil, draft: String? = nil, text: String? = nil, ratio: Double? = nil,
                routine: JSONSample? = nil) {
        self.id = id
        self.kind = kind
        self.botId = botId
        self.clientNonce = clientNonce
        self.replyTo = replyTo
        self.entryId = entryId
        self.optionId = optionId
        self.routineId = routineId
        self.routineName = routineName
        self.baseRev = baseRev
        self.draft = draft
        self.text = text
        self.ratio = ratio
        self.routine = routine
    }
}

public struct OfflineResult: Codable, Sendable {
    public var id: String
    public var kind: String
    public var botId: String
    public var status: String
    public var result: JSONSample?
}

public struct OfflineAnswer: Codable, Sendable {
    public var results: [OfflineResult]
}

/// Whether a local minute is inside a quiet window; equal ends turn it off.
public func inQuietHours(start: Int?, end: Int?, minute: Int) -> Bool {
    guard let start, let end, start != end else { return false }
    return start < end ? (minute >= start && minute < end) : (minute >= start || minute < end)
}
