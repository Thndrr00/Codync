import Foundation

/// Behaviors brought from agentes.chat. The host owns them; this extension only calls and decodes.

public struct PresenceStatus: Decodable, Sendable {
    public let text: String
    public let until: Int64?
}

public struct AgentesSetupStep: Decodable, Sendable, Identifiable {
    public let id: String
    public let done: Bool
    public let label: String
}

public struct SetupChecklist: Decodable, Sendable {
    public let steps: [AgentesSetupStep]
    public let done: Int
    public let total: Int
    public let complete: Bool
}

public struct StretchCard: Decodable, Sendable {
    public let type: String
    public let agent: String
    public let reason: String
    public let action: String
    public let bodyCode: String
}

public struct ApprovalRequest: Codable, Sendable {
    public let type: String
    public let requestId: String
    public let agent: String
    public let reason: String
    public let options: [ApprovalOption]
    public let status: String
    public let selected: String?
}

public struct ApprovalOption: Codable, Sendable, Identifiable {
    public let id: String
    public let label: String
    public let kind: String
}

public struct VaultEntry: Decodable, Sendable {
    public let name: String
    public let source: String
    public let masked: String
}

public struct QualityFlag: Decodable, Sendable {
    public let measure: String
    public let now: Double
    public let usual: Double
    public let fix: String
}

public struct QualityAnswer: Decodable, Sendable {
    public let flag: QualityFlag?
    public let week: Int64?
}

public struct AgentProxyDecision: Decodable, Sendable {
    public let useProxy: Bool
    public let sealed: String?
    public let text: String
}

public struct McpToolDecision: Decodable, Sendable {
    public let allowed: Bool
    public let reason: String
    public let vaultKey: String?
}

public struct ToolList: Decodable, Sendable {
    public let tools: [String]
}

public struct AllowDecision: Decodable, Sendable {
    public let allowed: Bool
}

public struct TurnThread: Decodable, Sendable {
    public let placement: String
    public let closed: Bool
}

public struct RoutineReport: Decodable, Sendable {
    public let appendTo: String?
    public let post: String?
    public let unread: Bool
    public let day: Int64
}

public struct AttachmentTiles: Decodable, Sendable {
    public let shown: Int
    public let extra: Int
}

public struct BootRead: Decodable, Sendable {
    public let read: String
    public let liveOnlyNew: Bool
}

public struct FrameTick: Decodable, Sendable {
    public let work: Bool
    public let idle: Bool
}

public struct FrameState: Decodable, Sendable {
    public let running: Bool
    public let still: Bool
    public let tick: FrameTick
}

public struct ChatScrollDecision: Decodable, Sendable {
    public let changed: Bool
    public let readFrom: String?
}

public struct MessageSplit: Decodable, Sendable {
    public let parts: [String]
}

public struct PartPosting: Decodable, Sendable {
    public let notify: Bool
    public let route: Bool
    public let meta: Bool
}

public struct FactLead: Decodable, Sendable {
    public let lead: String?
}

public struct TalkWork: Decodable, Sendable {
    public let state: [String]?
}

public struct HiddenRows: Decodable, Sendable {
    public let hidden: [String]
}

public struct ClaimSide: Decodable, Sendable {
    public let line: String
    public let agents: [Int]
}

public struct AcceptedSides: Decodable, Sendable {
    public let sides: [ClaimSide]
}

public struct ClaimAnswer: Decodable, Sendable {
    public let accepted: AcceptedSides?
}

public struct WithheldServer: Decodable, Sendable {
    public let name: String
    public let reason: String
    public let keys: [String]?
}

public struct MissingMcp: Decodable, Sendable {
    public let ownMcpMissing: [WithheldServer]
}

public struct WithheldStep: Decodable, Sendable {
    public let step: MissingMcp?
}

public struct SavepointEventAnswer: Decodable, Sendable {
    public let committed: Bool?
    public let dropped: Bool?
    public let skipped: Bool?
}

public extension HostClient {
    func presence(botId: String) async throws -> PresenceStatus? {
        struct Res: Decodable { var status: PresenceStatus? }
        let res: Res = try await call("botPresence", ["botId": botId])
        return res.status
    }

    func setPresence(botId: String, status: String, until: Int64? = nil) async throws -> PresenceStatus? {
        struct Body: Encodable { let botId: String; let status: String; let until: Int64? }
        struct Res: Decodable { var status: PresenceStatus? }
        let res: Res = try await call("botPresence", Body(botId: botId, status: status, until: until))
        return res.status
    }

    func setup(botId: String) async throws -> SetupChecklist {
        try await call("botSetup", ["botId": botId])
    }

    func stretchCard(agent: String, reason: String) async throws -> StretchCard {
        try await call("stretchCard", ["agent": agent, "reason": reason])
    }

    func approvalCard(agent: String, reason: String, requestId: String) async throws -> ApprovalRequest {
        try await call("agentApproval", ["agent": agent, "reason": reason, "requestId": requestId])
    }

    func decideApproval(_ card: ApprovalRequest, option: String) async throws -> ApprovalRequest {
        struct Body: Encodable { let op: String; let card: ApprovalRequest; let option: String }
        return try await call("agentApproval", Body(op: "decide", card: card, option: option))
    }

    func vaultMask(name: String, secret: String, source: String = "keychain") async throws -> VaultEntry {
        try await call("vaultMask", ["name": name, "secret": secret, "source": source])
    }

    func agentQuality<T: Encodable>(_ weeks: [T]) async throws -> QualityAnswer {
        struct Body: Encodable { let weeks: [T] }
        return try await call("agentQuality", Body(weeks: weeks))
    }

    func agentProxy(address: String?, tested: Bool, text: String) async throws -> AgentProxyDecision {
        struct Body: Encodable { let address: String?; let tested: Bool; let text: String }
        return try await call("agentProxy", Body(address: address, tested: tested, text: text))
    }

    func mcpTool(enabled: Bool, hidden: Bool, approved: Bool, vaultKey: String? = nil) async throws -> McpToolDecision {
        struct Body: Encodable { let enabled: Bool; let hidden: Bool; let approved: Bool; let vaultKey: String? }
        return try await call("mcpTool", Body(enabled: enabled, hidden: hidden, approved: approved, vaultKey: vaultKey))
    }

    func mcpTools<T: Encodable>(_ tools: [T], hidden: [String]) async throws -> ToolList {
        struct Body: Encodable { let tools: [T]; let hidden: [String] }
        return try await call("mcpTools", Body(tools: tools, hidden: hidden))
    }

    func egressAllowed(address: String, listed: [String]) async throws -> AllowDecision {
        struct Body: Encodable { let address: String; let listed: [String] }
        return try await call("egressAllowed", Body(address: address, listed: listed))
    }

    func turnThread(parts: Int, threadsOn: Bool, finished: Bool) async throws -> TurnThread {
        struct Body: Encodable { let parts: Int; let threadsOn: Bool; let finished: Bool }
        return try await call("turnThread", Body(parts: parts, threadsOn: threadsOn, finished: finished))
    }

    func routineReport(todayPost: String?, text: String, day: Int64) async throws -> RoutineReport {
        struct Body: Encodable { let todayPost: String?; let text: String; let day: Int64 }
        return try await call("routineReport", Body(todayPost: todayPost, text: text, day: day))
    }

    func attachmentTiles(count: Int) async throws -> AttachmentTiles {
        try await call("attachmentTiles", ["count": count])
    }

    func bootRead(returning: Bool, live: Bool) async throws -> BootRead {
        try await call("bootRead", ["returning": returning, "live": live])
    }

    func frameClock(
        paused: Bool,
        holds: UInt32,
        idleHolds: UInt32,
        workListeners: UInt32,
        idleListeners: UInt32,
    ) async throws -> FrameState {
        struct Body: Encodable {
            let paused: Bool
            let holds: UInt32
            let idleHolds: UInt32
            let workListeners: UInt32
            let idleListeners: UInt32
        }
        return try await call("frameClock", Body(paused: paused, holds: holds, idleHolds: idleHolds, workListeners: workListeners, idleListeners: idleListeners))
    }

    func chatScroll<T: Encodable>(appended: [T], landed: [String], openedAt: Int64) async throws -> ChatScrollDecision {
        struct Body: Encodable { let appended: [T]; let landed: [String]; let openedAt: Int64 }
        return try await call("chatScroll", Body(appended: appended, landed: landed, openedAt: openedAt))
    }

    func savepointEvent<T: Encodable>(_ body: T) async throws -> SavepointEventAnswer {
        try await call("savepointEvent", body)
    }

    func messageSplit(text: String, max: Int? = nil) async throws -> MessageSplit {
        struct Body: Encodable { let text: String; let max: Int? }
        return try await call("messageSplit", Body(text: text, max: max))
    }

    func messagePartPosting(parts: Int, index: Int) async throws -> PartPosting {
        try await call("messagePartPosting", ["parts": parts, "index": index])
    }

    func factLead(text: String, facts: String) async throws -> FactLead {
        try await call("factLead", ["text": text, "facts": facts])
    }

    func talkWork(state: String, mine: Bool, forMe: Bool) async throws -> TalkWork {
        struct Body: Encodable { let state: String; let mine: Bool; let forMe: Bool }
        return try await call("talkWork", Body(state: state, mine: mine, forMe: forMe))
    }

    func talkFolds<T: Encodable>(_ rows: [T]) async throws -> HiddenRows {
        try await call("talkFolds", ["rows": rows])
    }

    func claimQuotes<T: Encodable, A: Encodable>(sides: [T], agents: [A]) async throws -> ClaimAnswer {
        struct Body: Encodable { let sides: [T]; let agents: [A] }
        return try await call("claimQuotes", Body(sides: sides, agents: agents))
    }

    func withheldMcp<T: Encodable>(_ withheld: [T], noted: [String]) async throws -> WithheldStep {
        struct Body: Encodable { let withheld: [T]; let noted: [String] }
        return try await call("withheldMcp", Body(withheld: withheld, noted: noted))
    }
}
