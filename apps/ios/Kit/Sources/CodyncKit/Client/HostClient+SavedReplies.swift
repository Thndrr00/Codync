import CodyncKit
import Foundation

/// The saved-reply text with its variables filled (`expandSavedReply`), and the variables that were filled.
public struct ExpandedReply: Decodable, Sendable {
    /// The text with `{{bot}}`, `{{computer}}`, `{{date}}`, `{{time}}` and `{{datetime}}` replaced.
    public var text: String
    /// Each variable filled, in the order it first appears.
    public var variables: [FilledVariable]

    public struct FilledVariable: Decodable, Hashable, Sendable {
        public var name: String
        public var value: String
    }

    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        text = try c.decodeIfPresent(String.self, forKey: .text) ?? ""
        variables = try c.decodeIfPresent([FilledVariable].self, forKey: .variables) ?? []
    }
}

public extension HostClient {
    /// `text` with its saved-reply variables filled for this chat and computer (`expandSavedReply`).
    func expandSavedReply(botId: String, text: String) async throws -> ExpandedReply {
        struct Body: Encodable { let botId: String; let text: String }
        return try await call("expandSavedReply", Body(botId: botId, text: text))
    }
}
