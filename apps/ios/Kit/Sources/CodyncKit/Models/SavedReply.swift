import Foundation

public struct SavedReply: Decodable, Identifiable, Sendable {
    public let id: String
    public let botId: String?
    public let name: String
    public let text: String
}

