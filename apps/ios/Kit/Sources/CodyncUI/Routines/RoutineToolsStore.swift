import CodyncKit
import Observation
@MainActor @Observable final class RoutineToolsStore {
    var data: RoutineTools?
    var error: String?
    var busy = false
    func perform(client: HostClient?, botId: String, action: String = "load", values: [String: JSONSample] = [:]) async {
        guard !busy, let client else { return }
        busy = true
        defer { busy = false }
        do { data = try await client.routineTools(botId: botId, action: action, values: values); error = nil }
        catch is CancellationError { }
        catch { self.error = error.localizedDescription }
    }
}
