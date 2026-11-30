import Foundation

public extension HostClient {
    func savedReplies(botId: String, method: String = "savedReplies", fields: [String: String] = [:]) async throws -> [SavedReply] {
        struct Answer: Decodable { let replies: [SavedReply] }
        var body = fields
        body["botId"] = botId
        let answer: Answer = try await call(method, body)
        return answer.replies
    }
}
