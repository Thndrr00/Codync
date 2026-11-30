import CodyncKit
import Foundation
import Observation

@MainActor @Observable
final class SavedRepliesModel {
    var replies: [SavedReply] = []
    var busy = false
    var error: String?

    func request(_ store: BotStore, bot: String, method: String = "savedReplies", fields: [String: String] = [:]) async -> Bool {
        guard !busy else { return false }
        busy = true
        error = nil
        defer { busy = false }
        do {
            replies = try await store.withLink { try await $0.savedReplies(botId: bot, method: method, fields: fields) }
            return true
        } catch {
            self.error = "Saved replies unavailable: \(error.localizedDescription)"
            return false
        }
    }
}
