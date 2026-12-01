import Foundation

/// What an attention item is (`attentionInbox`).
public enum AttentionKind: String, Codable, CaseIterable, Identifiable, Hashable, Sendable {
    case approval, question, failure, routine, review

    public var id: String { rawValue }

    public var title: String {
        switch self {
        case .approval: "Approvals"
        case .question: "Questions"
        case .failure: "Failures"
        case .routine: "Routines"
        case .review: "Reviews"
        }
    }

    public var symbol: String {
        switch self {
        case .approval: "checkmark.shield"
        case .question: "questionmark.bubble"
        case .failure: "exclamationmark.triangle"
        case .routine: "clock.arrow.circlepath"
        case .review: "doc.text.magnifyingglass"
        }
    }
}

/// What can be done to many items at once.
public enum AttentionAction: String, Codable, Hashable, Sendable {
    case approve, reject, snooze, wake, retry

    public var title: String {
        switch self {
        case .approve: "Approve"
        case .reject: "Reject"
        case .snooze: "Snooze"
        case .wake: "Wake"
        case .retry: "Retry"
        }
    }
}

public struct AttentionItem: Codable, Identifiable, Hashable, Sendable {
    public var key: String
    public var kind: AttentionKind
    public var botId: String
    public var botName: String
    public var title: String
    public var detail: String
    public var since: Int64
    public var entryId: String?
    public var threadId: String?
    public var artifactId: String?
    public var snoozedUntil: Int64?
    public var actions: [AttentionAction]

    public var id: String { key }
    public var isSnoozed: Bool { snoozedUntil != nil }

    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        key = try c.decode(String.self, forKey: .key)
        kind = try c.decodeIfPresent(AttentionKind.self, forKey: .kind) ?? .question
        botId = try c.decodeIfPresent(String.self, forKey: .botId) ?? ""
        botName = try c.decodeIfPresent(String.self, forKey: .botName) ?? ""
        title = try c.decodeIfPresent(String.self, forKey: .title) ?? ""
        detail = try c.decodeIfPresent(String.self, forKey: .detail) ?? ""
        since = try c.decodeIfPresent(Int64.self, forKey: .since) ?? 0
        entryId = try c.decodeIfPresent(String.self, forKey: .entryId)
        threadId = try c.decodeIfPresent(String.self, forKey: .threadId)
        artifactId = try c.decodeIfPresent(String.self, forKey: .artifactId)
        snoozedUntil = try c.decodeIfPresent(Int64.self, forKey: .snoozedUntil)
        actions = try c.decodeIfPresent([AttentionAction].self, forKey: .actions) ?? []
    }
}

public struct AttentionPage: Codable, Sendable {
    public var items: [AttentionItem]
    public var counts: [String: Int]
    public var total: Int
    public var snoozed: Int

    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        items = try c.decodeIfPresent([AttentionItem].self, forKey: .items) ?? []
        counts = try c.decodeIfPresent([String: Int].self, forKey: .counts) ?? [:]
        total = try c.decodeIfPresent(Int.self, forKey: .total) ?? 0
        snoozed = try c.decodeIfPresent(Int.self, forKey: .snoozed) ?? 0
    }
}

/// `attentionInbox`'s body: every empty part means "everything awake".
public struct AttentionFilter: Encodable, Sendable, Equatable {
    public var kinds: [AttentionKind] = []
    public var botIds: [String] = []
    public var minAgeMs: Int64 = 0
    public var snoozed = false

    public init() {}

    public static let anyAge: [Int64] = [0, 3_600_000, 86_400_000]

    public static func ageTitle(_ value: Int64) -> String {
        switch value {
        case 3_600_000: "Over 1 hour"
        case 86_400_000: "Over 1 day"
        default: "Any age"
        }
    }
}

public struct AttentionActionResult: Codable, Sendable {
    public var key: String
    public var ok: Bool
    public var error: String?
}

public struct AttentionActionAnswer: Codable, Sendable {
    public var results: [AttentionActionResult]
}

extension AttentionItem {
    /// Snoozes end in an hour or at 9:00 the next morning.
    public static func snoozeUntil(hour: Bool, now: Date = .now) -> Int64 {
        if hour { return Int64(now.addingTimeInterval(3_600).timeIntervalSince1970 * 1000) }
        let calendar = Calendar.current
        let tomorrow = calendar.date(byAdding: .day, value: 1, to: now) ?? now
        let morning = calendar.date(bySettingHour: 9, minute: 0, second: 0, of: tomorrow) ?? tomorrow
        return Int64(morning.timeIntervalSince1970 * 1000)
    }
}
