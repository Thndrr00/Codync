import Foundation

/// `routineWorkbench`: the host's routine tools page (load planner, pipelines, webhook inspector,
/// templates and run comparison). The host writes the cards; this client only renders them and
/// sends an action back with its fields' values.
public struct RoutineTools: Decodable, Sendable {
    public let cards: [Card]

    public struct Card: Decodable, Sendable {
        public let title: String
        public let detail: String
        public let actions: [Action]
        public let columns: [Column]?
        /// The detail is a run comparison whose `+`/`−` lines are changes.
        public let diff: Bool?
        /// The detail is a file kept whole (an export) to save or copy as `filename`.
        public let pre: Bool?
        public let filename: String?
        /// The card asks before it acts: shown with the warning color.
        public let warn: Bool?
    }

    public struct Column: Decodable, Sendable {
        public let title: String
        public let detail: String
    }

    public struct Action: Decodable, Sendable {
        public let name: String
        public let label: String
        public let values: [String: JSONSample]
        public let fields: [Field]
        public let submitOnChange: Bool?
    }

    public struct Field: Decodable, Sendable {
        public let key: String
        public let label: String
        public let value: String
        public let options: [Option]
    }

    public struct Option: Decodable, Sendable {
        public let value: String
        public let label: String
    }
}

public extension HostClient {
    func routineTools(botId: String, action: String = "load", values: [String: JSONSample] = [:]) async throws -> RoutineTools {
        struct Request: Encodable { let botId: String; let action: String; let values: [String: JSONSample] }
        return try await call("routineWorkbench", Request(botId: botId, action: action, values: values))
    }
}
