import Foundation

/// A named side conversation of one bot (`branches`), with its own agent session.
public struct Branch: Codable, Identifiable, Hashable, Sendable {
    public enum State: String, Codable, Hashable, Sendable {
        case open, working, waiting, merged, archived
    }

    public var id: String
    public var botId: String
    public var name: String
    public var color: String
    public var state: State
    public var parentEntryId: String?
    public var parentSeq: Int64
    public var parentText: String
    public var createdAt: Int64
    public var updatedAt: Int64
    public var mergedAt: Int64?
    public var summary: String

    public var isOpen: Bool { state == .open || state == .working || state == .waiting }
    public var threadId: String { "branch:\(id)" }

    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        botId = try c.decodeIfPresent(String.self, forKey: .botId) ?? ""
        name = try c.decodeIfPresent(String.self, forKey: .name) ?? "Branch"
        color = try c.decodeIfPresent(String.self, forKey: .color) ?? "blue"
        state = try c.decodeIfPresent(State.self, forKey: .state) ?? .open
        parentEntryId = try c.decodeIfPresent(String.self, forKey: .parentEntryId)
        parentSeq = try c.decodeIfPresent(Int64.self, forKey: .parentSeq) ?? 0
        parentText = try c.decodeIfPresent(String.self, forKey: .parentText) ?? ""
        createdAt = try c.decodeIfPresent(Int64.self, forKey: .createdAt) ?? 0
        updatedAt = try c.decodeIfPresent(Int64.self, forKey: .updatedAt) ?? createdAt
        mergedAt = try c.decodeIfPresent(Int64.self, forKey: .mergedAt)
        summary = try c.decodeIfPresent(String.self, forKey: .summary) ?? ""
    }

    public var stateTitle: String {
        switch state {
        case .open: "Open"
        case .working: "Working"
        case .waiting: "Needs you"
        case .merged: "Brought back"
        case .archived: "Archived"
        }
    }
}

public let branchColors = ["blue", "violet", "green", "orange", "red", "cyan", "yellow", "magenta"]
