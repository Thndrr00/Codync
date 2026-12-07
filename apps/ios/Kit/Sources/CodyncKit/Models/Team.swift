import Foundation

// MARK: - Team (host `teams`)

/// A role a person may have with one bot or group.
public enum TeamRole: String, Codable, CaseIterable, Sendable {
    case owner, editor, operatorRole = "operator", reader

    public var title: String {
        switch self {
        case .owner: "Owner"
        case .editor: "Editor"
        case .operatorRole: "Operator"
        case .reader: "Reader"
        }
    }

    public var detail: String {
        switch self {
        case .owner: "Everything, including installing extensions."
        case .editor: "Chat, approve, change rules and see artifacts."
        case .operatorRole: "Chat, approve and see artifacts."
        case .reader: "See artifacts only."
        }
    }
}

public enum TeamTaskState: String, Codable, CaseIterable, Sendable {
    case todo, doing, blocked, done

    public var title: String {
        switch self {
        case .todo: "To do"
        case .doing: "Doing"
        case .blocked: "Blocked"
        case .done: "Done"
        }
    }
}

public enum TeamHandoffStatus: String, Codable, Sendable {
    case queued, running, completed, failed, cancelled

    public var title: String {
        switch self {
        case .queued: "Queued"
        case .running: "Running"
        case .completed: "Completed"
        case .failed: "Failed"
        case .cancelled: "Stopped"
        }
    }
}

public struct TeamPowers: Codable, Sendable {
    public var chat: Bool
    public var approve: Bool
    public var changeRules: Bool
    public var installExtensions: Bool
    public var viewArtifacts: Bool
}

public struct TeamMatrixRow: Codable, Sendable, Identifiable {
    public var role: String
    public var chat: Bool
    public var approve: Bool
    public var changeRules: Bool
    public var installExtensions: Bool
    public var viewArtifacts: Bool
    public var id: String { role }
}

public struct TeamRoleRow: Codable, Sendable, Identifiable {
    public var actor: String
    public var name: String
    public var platform: String
    public var role: String
    public var you: Bool
    public var assigned: Bool
    public var powers: TeamPowers?
    public var id: String { actor }
}

public struct TeamRoleBot: Codable, Sendable, Identifiable {
    public var botId: String
    public var name: String
    public var kind: String
    public var roles: [TeamRoleRow]
    public var matrix: [TeamMatrixRow]?
    public var id: String { botId }
}

public struct TeamSummary: Codable, Sendable {
    public var bots: Int
    public var groups: Int
    public var working: Int
    public var needsInput: Int
    public var blocked: Int
    public var tasksOpen: Int
    public var handoffsActive: Int
}

public struct TeamBudget: Codable, Sendable {
    public var used: Int64
    public var limit: Int64?
    public var level: String?
}

public struct TeamNode: Codable, Sendable, Identifiable {
    public var botId: String
    public var name: String
    public var kind: String
    public var lead: Bool
    public var hidden: Bool
    public var backend: String
    public var model: String?
    public var status: String
    public var activity: String
    public var startedAt: Int64?
    public var tasks: Int
    public var budget: TeamBudget
    public var canPause: Bool
    public var canAskSummary: Bool
    public var id: String { botId }
}

public struct TeamGroup: Codable, Sendable, Identifiable {
    public var botId: String
    public var name: String
    public var members: [String]
    public var status: String
    public var id: String { botId }
}

public struct TeamLink: Codable, Sendable {
    public var from: String
    public var to: String
    public var kind: String
    public var status: String?
}

public struct TeamBlocker: Codable, Sendable, Identifiable {
    public var kind: String
    public var botId: String?
    public var taskId: String?
    public var routineId: String?
    public var title: String
    public var detail: String?
    public var since: Int64?
    public var id: String { "\(kind)-\(taskId ?? routineId ?? botId ?? title)-\(since ?? 0)" }
}

public struct TeamEvidence: Codable, Sendable, Identifiable {
    public var at: Int64
    public var by: String
    public var text: String
    public var id: String { "\(at)-\(by)-\(text)" }
}

public struct TeamTaskLink: Codable, Sendable {
    public var botId: String
    public var entryId: String?

    public init(botId: String, entryId: String? = nil) {
        self.botId = botId
        self.entryId = entryId
    }
}

public struct TeamTask: Codable, Sendable, Identifiable {
    public var id: String
    public var title: String
    public var detail: String
    public var botId: String?
    public var state: String
    public var blocker: String?
    public var conversation: TeamTaskLink?
    public var routineId: String?
    public var createdBy: String
    public var createdAt: Int64
    public var updatedAt: Int64
    public var evidence: [TeamEvidence]

    public var stateValue: TeamTaskState { TeamTaskState(rawValue: state) ?? .todo }
}

public struct TeamHandoff: Codable, Sendable, Identifiable {
    public var id: String
    public var taskId: String?
    public var fromBotId: String
    public var toBotId: String
    public var title: String
    public var context: String
    public var status: String
    public var requestId: String
    public var result: String?
    public var error: String?
    public var computer: String?
    public var createdAt: Int64
    public var updatedAt: Int64

    public var statusValue: TeamHandoffStatus { TeamHandoffStatus(rawValue: status) ?? .queued }
}

public struct TeamControl: Codable, Sendable, Identifiable {
    public var id: String
    public var label: String
    public var icon: String
    public var detail: String
    public var needs: String
}

public struct TeamUsageRow: Codable, Sendable, Identifiable {
    public var id: String
    public var name: String
    public var percent: Double
    public var source: String
    public var updatedAt: Int64
}

public struct TeamAuditLine: Codable, Sendable, Identifiable {
    public var at: Int64
    public var action: String
    public var detail: String
    /// The device key that made the change; `local` for this computer, nil in older lines.
    public var by: String?
    /// `roles`, `cards`, `handoffs` or `interventions`, as the host classifies the line.
    public var kind: String?
    public var id: String { "\(at)-\(action)-\(detail)" }
}

public struct TeamRolePreset: Codable, Sendable, Identifiable {
    public var role: String
    public var label: String
    public var summary: String
    public var powers: TeamPowers
    public var id: String { role }
}

public struct TeamBoardFilter: Codable, Sendable, Equatable {
    public var query: String
    public var owner: String?
    public var state: String?

    public init(query: String = "", owner: String? = nil, state: String? = nil) {
        self.query = query
        self.owner = owner
        self.state = state
    }

    public var isActive: Bool {
        !query.trimmingCharacters(in: .whitespaces).isEmpty || owner != nil || state != nil
    }
}

public struct TeamBoardView: Codable, Sendable, Identifiable {
    public var id: String
    public var name: String
    public var filter: TeamBoardFilter
    public var sort: String
    public var descending: Bool?
    public var createdAt: Int64
    public var updatedAt: Int64
}

public struct TeamBoardSortOption: Codable, Sendable, Identifiable {
    public var id: String
    public var descending: Bool
}

public struct TeamOverview: Codable, Sendable {
    public var summary: TeamSummary
    public var nodes: [TeamNode]
    public var groups: [TeamGroup]
    public var links: [TeamLink]
    public var blockers: [TeamBlocker]
    public var tasks: [TeamTask]
    public var handoffs: [TeamHandoff]
    public var roles: [TeamRoleBot]
    public var roleMatrix: [TeamMatrixRow]?
    public var rolePresets: [TeamRolePreset]?
    public var audit: [TeamAuditLine]?
    public var controls: [TeamControl]
    public var usage: [TeamUsageRow]?
}

/// What a task update may change; omitted fields stay as they are.
public struct TeamTaskPatch: Encodable, Sendable {
    public var title: String?
    public var detail: String?
    public var botId: String?
    public var state: String?
    public var blocker: String?
    public var evidence: String?
    public var routineId: String?

    public init(title: String? = nil, detail: String? = nil, botId: String? = nil, state: String? = nil,
                blocker: String? = nil, evidence: String? = nil, routineId: String? = nil) {
        self.title = title
        self.detail = detail
        self.botId = botId
        self.state = state
        self.blocker = blocker
        self.evidence = evidence
        self.routineId = routineId
    }
}
