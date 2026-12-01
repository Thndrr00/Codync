import Foundation

/// One turn in a conversation's outline.
public struct OutlineTool: Codable, Hashable, Sendable {
    public var kind: String
    public var title: String
    public var status: String
}

public struct OutlineArtifact: Codable, Identifiable, Hashable, Sendable {
    public var id: String
    public var title: String
}

public struct OutlineTurn: Codable, Identifiable, Hashable, Sendable {
    public enum Status: String, Codable, Hashable, Sendable { case done, working, queued, error }

    public var turn: Int64
    public var title: String
    public var entryId: String?
    public var lastEntryId: String?
    public var startedAt: Int64
    public var endedAt: Int64
    public var durationMs: Int64
    public var status: Status
    public var userMessages: Int
    public var agentReplies: Int
    public var tools: [OutlineTool]
    public var artifacts: [OutlineArtifact]
    public var approvals: Int
    public var pendingApprovals: Int
    public var errors: [String]

    public var id: Int64 { turn }

    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        turn = try c.decodeIfPresent(Int64.self, forKey: .turn) ?? 0
        title = try c.decodeIfPresent(String.self, forKey: .title) ?? "Turn \(turn)"
        entryId = try c.decodeIfPresent(String.self, forKey: .entryId)
        lastEntryId = try c.decodeIfPresent(String.self, forKey: .lastEntryId)
        startedAt = try c.decodeIfPresent(Int64.self, forKey: .startedAt) ?? 0
        endedAt = try c.decodeIfPresent(Int64.self, forKey: .endedAt) ?? 0
        durationMs = try c.decodeIfPresent(Int64.self, forKey: .durationMs) ?? 0
        status = try c.decodeIfPresent(Status.self, forKey: .status) ?? .done
        userMessages = try c.decodeIfPresent(Int.self, forKey: .userMessages) ?? 0
        agentReplies = try c.decodeIfPresent(Int.self, forKey: .agentReplies) ?? 0
        tools = try c.decodeIfPresent([OutlineTool].self, forKey: .tools) ?? []
        artifacts = try c.decodeIfPresent([OutlineArtifact].self, forKey: .artifacts) ?? []
        approvals = try c.decodeIfPresent(Int.self, forKey: .approvals) ?? 0
        pendingApprovals = try c.decodeIfPresent(Int.self, forKey: .pendingApprovals) ?? 0
        errors = try c.decodeIfPresent([String].self, forKey: .errors) ?? []
    }
}

public struct OutlineTotals: Codable, Hashable, Sendable {
    public var turns: Int
    public var durationMs: Int64
    public var tools: Int
    public var artifacts: Int
    public var approvals: Int
    public var errors: Int
}

public struct ConversationOutline: Codable, Sendable {
    public var turns: [OutlineTurn]
    public var totals: OutlineTotals

    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        turns = try c.decodeIfPresent([OutlineTurn].self, forKey: .turns) ?? []
        totals = try c.decodeIfPresent(OutlineTotals.self, forKey: .totals)
            ?? OutlineTotals(turns: 0, durationMs: 0, tools: 0, artifacts: 0, approvals: 0, errors: 0)
    }
}

public func outlineDuration(_ milliseconds: Int64) -> String {
    let seconds = max(0, milliseconds / 1000)
    let hours = seconds / 3600
    let minutes = (seconds % 3600) / 60
    return hours > 0
        ? String(format: "%d:%02d:%02d", hours, minutes, seconds % 60)
        : String(format: "%d:%02d", minutes, seconds % 60)
}
