import CodyncKit
import Observation

/// A file the page made (a run export): its name and its whole text.
struct RoutineToolsExport: Sendable {
    let name: String
    let text: String
}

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

    /// The `pre` card with a `filename`, if the page carries one.
    var exportFile: RoutineToolsExport? {
        guard let card = data?.cards.first(where: { $0.pre == true && $0.filename != nil }), let name = card.filename else { return nil }
        return RoutineToolsExport(name: name, text: card.detail)
    }
}
