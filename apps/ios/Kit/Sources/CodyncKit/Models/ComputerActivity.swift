import Foundation

/// One completed computer action as the host retains it: what ran, a bounded summary and the
/// outcome. Arguments, file contents, command lines and a secret's value never reach it.
public struct ComputerActivity: Decodable, Identifiable, Equatable, Sendable {
    public var id: Int64
    public var botId: String
    public var action: String
    /// `bot`, `person` or the device that acted.
    public var actorKind: String
    public var actorId: String
    /// `success` or `failed`.
    public var result: String
    /// Unix milliseconds.
    public var createdAt: Int64
    /// The conversation the action happened in; empty for work outside one (a panel).
    public var conversationId: String
    /// A bounded summary: a command's short output tail, a saved file's path and size, or a
    /// secret's name and length. Never file contents or a secret's value.
    public var detail: String
    /// The help request a control event belongs to; empty for ordinary actions.
    public var requestId: String

    public init(id: Int64, botId: String = "", action: String = "", actorKind: String = "", actorId: String = "",
                result: String = "", createdAt: Int64 = 0, conversationId: String = "", detail: String = "",
                requestId: String = "") {
        self.id = id
        self.botId = botId
        self.action = action
        self.actorKind = actorKind
        self.actorId = actorId
        self.result = result
        self.createdAt = createdAt
        self.conversationId = conversationId
        self.detail = detail
        self.requestId = requestId
    }

    /// A host older than the trail's detail and takeover fields still decodes: their absence is
    /// an empty string, as the host reads them.
    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        id = try values.decode(Int64.self, forKey: .id)
        botId = try values.decodeIfPresent(String.self, forKey: .botId) ?? ""
        action = try values.decodeIfPresent(String.self, forKey: .action) ?? ""
        actorKind = try values.decodeIfPresent(String.self, forKey: .actorKind) ?? ""
        actorId = try values.decodeIfPresent(String.self, forKey: .actorId) ?? ""
        result = try values.decodeIfPresent(String.self, forKey: .result) ?? ""
        createdAt = try values.decodeIfPresent(Int64.self, forKey: .createdAt) ?? 0
        conversationId = try values.decodeIfPresent(String.self, forKey: .conversationId) ?? ""
        detail = try values.decodeIfPresent(String.self, forKey: .detail) ?? ""
        requestId = try values.decodeIfPresent(String.self, forKey: .requestId) ?? ""
    }

    private enum CodingKeys: String, CodingKey {
        case id, botId, action, actorKind, actorId, result, createdAt, conversationId, detail, requestId
    }
}

/// `listComputerActivity`'s answer: one bot's retained rows, newest first.
public struct ComputerActivityPage: Decodable, Equatable, Sendable {
    public var items: [ComputerActivity]

    public init(items: [ComputerActivity] = []) {
        self.items = items
    }

    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        items = try values.decodeIfPresent([ComputerActivity].self, forKey: .items) ?? []
    }

    private enum CodingKeys: String, CodingKey { case items }
}
