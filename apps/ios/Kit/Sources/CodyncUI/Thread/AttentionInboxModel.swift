import CodyncKit
import Foundation
import Observation

/// One computer's part of the attention inbox.
struct AttentionSource: Identifiable {
    let store: BotStore
    var page: AttentionPage?
    var error: String?

    var id: String { store.computer.id }
}

/// The unified attention inbox across every computer shown (`attentionInbox`). The host builds each computer's
/// list; this model merges them, keeps the filter and runs batch actions.
@MainActor @Observable
final class AttentionInboxModel {
    private(set) var sources: [AttentionSource]
    var filter = AttentionFilter()
    private(set) var busy = false
    private(set) var failures: [String] = []
    private var request = 0

    init(stores: [BotStore]) {
        sources = stores.map { AttentionSource(store: $0) }
    }

    /// Every row across computers, newest first.
    var items: [AttentionItem] {
        sources.flatMap { $0.page?.items ?? [] }.sorted { $0.since > $1.since }
    }

    var total: Int { sources.reduce(0) { $0 + ($1.page?.total ?? 0) } }
    var snoozed: Int { sources.reduce(0) { $0 + ($1.page?.snoozed ?? 0) } }
    var errors: [(name: String, error: String)] {
        sources.compactMap { source in source.error.map { (source.store.hostName, $0) } }
    }

    func refresh() async {
        request += 1
        let current = request
        for index in sources.indices {
            do {
                let page = try await sources[index].store.withLink { try await $0.attentionInbox(self.filter) }
                guard current == request else { return }
                sources[index].page = page
                sources[index].error = nil
            } catch {
                guard current == request else { return }
                sources[index].error = error.localizedDescription
            }
        }
    }

    func setFilter(_ next: AttentionFilter) {
        filter = next
        failures = []
        Task { await refresh() }
    }

    /// Runs `action` on `items`, computer by computer; what failed stays listed with its reason.
    @discardableResult
    func act(_ action: AttentionAction, items selected: [AttentionItem], until: Int64? = nil) async -> Bool {
        guard !busy, !selected.isEmpty else { return false }
        busy = true
        failures = []
        defer { busy = false }
        for source in sources {
            let keys = selected.filter { item in source.page?.items.contains(where: { $0.key == item.key }) == true }.map(\.key)
            guard !keys.isEmpty else { continue }
            do {
                let answer = try await source.store.withLink { try await $0.attentionAction(action, keys: keys, until: until) }
                failures += answer.results.filter { !$0.ok }.map { $0.error ?? "Failed" }
            } catch {
                failures += keys.map { _ in error.localizedDescription }
            }
        }
        await refresh()
        return failures.isEmpty
    }

    /// The actions every selected item takes; a snoozed item only wakes.
    func sharedActions(_ selected: [AttentionItem]) -> [AttentionAction] {
        guard let first = selected.first else { return [] }
        let offered: (AttentionItem) -> [AttentionAction] = { item in
            self.filter.snoozed ? [.wake] : item.actions.filter { $0 != .wake }
        }
        return offered(first).filter { action in selected.allSatisfy { offered($0).contains(action) } }
    }
}
