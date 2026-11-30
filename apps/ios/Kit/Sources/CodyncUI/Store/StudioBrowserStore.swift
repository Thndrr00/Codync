import CodyncKit
import Observation

@MainActor @Observable
final class StudioBrowserStore {
    var page: StudioBrowserPage?
    var error: String?
    var loading = false
    private var request: [String: String] = [:]
    private var history: [[String: String]] = []
    var canGoBack: Bool { !history.isEmpty }

    func open(_ next: [String: String], on store: BotStore) async {
        guard !loading else { return }
        history.append(request)
        request = next
        await refresh(on: store)
    }
    func back(on store: BotStore) async {
        guard !loading, let previous = history.popLast() else { return }
        request = previous
        await refresh(on: store)
    }
    func refresh(on store: BotStore) async {
        guard !loading else { return }
        loading = true
        page = nil
        error = nil
        do { page = try await store.browseStudio(request) }
        catch { error = error.localizedDescription }
        loading = false
    }
}

extension BotStore {
    func browseStudio(_ request: [String: String]) async throws -> StudioBrowserPage {
        try await withLink(replay: true) { try await $0.studioBrowse(request) }
    }
}
