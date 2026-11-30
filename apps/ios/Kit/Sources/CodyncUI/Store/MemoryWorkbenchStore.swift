import CodyncKit
import Foundation
import Observation

@MainActor @Observable
final class MemoryWorkbenchStore {
    private let botId: String
    private let client: () async throws -> HostClient
    var view: MemoryWorkbench?
    var error: String?
    var busy = false
    private var request = 0

    init(botId: String, client: @escaping () async throws -> HostClient) {
        self.botId = botId
        self.client = client
    }

    func load() async {
        request += 1
        let asked = request
        do {
            let value = try await client().memoryWorkbench(botId: botId)
            if asked == request { view = value; error = nil }
        } catch { if asked == request { self.error = error.localizedDescription } }
    }

    func act(_ action: MemoryWorkbenchAction, args: [String: String], confirmed: Bool) async -> Bool {
        guard !busy else { return false }
        busy = true
        request += 1
        let asked = request
        error = nil
        defer { busy = false }
        do {
            let value = try await client().memoryWorkbenchAction(botId: botId, action: action.id, args: args, confirmed: confirmed)
            if asked == request { view = value }
            return true
        } catch { self.error = error.localizedDescription; return false }
    }
}
