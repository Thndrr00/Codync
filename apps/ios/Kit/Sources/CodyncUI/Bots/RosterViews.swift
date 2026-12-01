import CodyncKit
import Foundation
import Observation
import SwiftUI

/// Saved roster views for this device, copied to every computer shown and merged by id with their badges summed.
@MainActor @Observable final class RosterViewsModel {
    struct Source: Identifiable {
        let store: BotStore
        var views: [RosterView] = []
        var error: String?
        var id: String { store.computer.id }
    }

    private(set) var sources: [Source]
    private(set) var busy = false
    private(set) var error: String?
    private(set) var loaded = false
    /// The id a failed save keeps, so retrying updates the computers it already reached instead of adding rows.
    private var pendingId: String?

    init(stores: [BotStore]) { sources = stores.map { Source(store: $0) } }

    var views: [RosterView] {
        var merged: [String: RosterView] = [:]
        for source in sources {
            for view in source.views {
                if var found = merged[view.id] {
                    found.count = (found.count ?? 0) + (view.count ?? 0)
                    merged[view.id] = found
                } else {
                    merged[view.id] = view
                }
            }
        }
        return merged.values.sorted { $0.name.localizedCaseInsensitiveCompare($1.name) == .orderedAscending }
    }

    func refresh() async {
        for index in sources.indices {
            do {
                sources[index].views = try await sources[index].store.withLink { try await $0.rosterViews() }
                sources[index].error = nil
            } catch {
                sources[index].error = error.localizedDescription
            }
        }
        loaded = true
    }

    func save(_ view: RosterView) async -> Bool {
        // One id for every computer: the merged list is one row whose badge sums them.
        var saved = view
        if saved.id.isEmpty { saved.id = pendingId ?? UUID().uuidString }
        let ok = await change { try await $0.saveRosterView(saved) }
        pendingId = ok ? nil : saved.id
        return ok
    }

    func remove(id: String) async -> Bool {
        await change { try await $0.deleteRosterView(id: id) }
    }

    private func change(_ call: @escaping @MainActor (HostClient) async throws -> [RosterView]) async -> Bool {
        guard !busy else { return false }
        busy = true
        error = nil
        defer { busy = false }
        for index in sources.indices {
            do {
                sources[index].views = try await sources[index].store.withLink(call)
                sources[index].error = nil
            } catch {
                self.error = error.localizedDescription
                return false
            }
        }
        return true
    }
}

/// The saved-views control in the roster header: a button that opens the device's list and a form for a new one.
public struct RosterViewsButton: View {
    let stores: [BotStore]
    /// The view the roster is narrowed to now, if one was picked.
    let active: RosterView?
    /// The status filter the roster uses now, so a new view starts from it rather than a default.
    var currentFilter: RosterFilter = .all
    let apply: (RosterView) -> Void
    @State private var model: RosterViewsModel
    @State private var open = false

    public init(stores: [BotStore], active: RosterView?, currentFilter: RosterFilter = .all, apply: @escaping (RosterView) -> Void) {
        self.stores = stores
        self.active = active
        self.currentFilter = currentFilter
        self.apply = apply
        _model = State(initialValue: RosterViewsModel(stores: stores))
    }

    /// What the save form starts from: the roster's filter and, when a saved view narrows it, that view's choices.
    private var initial: RosterView {
        let computer = active?.computerId.flatMap { id in
            stores.contains { $0.computer.id == id } ? id : nil
        }
        return RosterView(name: "", filter: currentFilter, model: active?.model, section: active?.section, computerId: computer)
    }

    public var body: some View {
        Button {
            open = true
        } label: {
            HStack(spacing: 5) {
                Image(systemName: "line.3.horizontal.decrease.circle")
                Text(active?.name ?? "Views").lineLimit(1)
                if let count = active?.count, count > 0 {
                    Text("\(count)")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(Palette.onAccent)
                        .padding(.horizontal, 5)
                        .padding(.vertical, 1)
                        .background(Palette.attention, in: Capsule())
                }
            }
        }
        .buttonStyle(.secondary)
        .codyncSheet(isPresented: $open) {
            RosterViewsSheet(model: model, stores: stores, initial: initial, apply: { view in apply(view); open = false })
                .id(stores.map(\.computer.id).joined(separator: ","))
        }
        .task { await model.refresh() }
    }
}

private struct RosterViewsSheet: View {
    let model: RosterViewsModel
    let stores: [BotStore]
    /// The filter and narrowing the form starts from.
    let initial: RosterView
    let apply: (RosterView) -> Void
    @State private var name = ""
    @State private var filter = RosterFilter.all
    @State private var modelId = ""
    @State private var section = ""
    @State private var computer = ""

    private var models: [(id: String, label: String)] {
        var seen = Set<String>()
        return stores.flatMap(\.roster).compactMap { bot in
            guard let value = bot.model, !value.isEmpty, seen.insert(value).inserted else { return nil }
            return (value, value)
        }
    }

    private var sections: [(id: String, label: String)] {
        var seen = Set<String>()
        return stores.flatMap(\.roster).compactMap { bot in
            guard let value = bot.section, !value.isEmpty, seen.insert(value).inserted else { return nil }
            return (value, value)
        }
    }

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Saved views")
            CardForm {
                if model.error != nil {
                    Text(model.error ?? "").font(.caption).foregroundStyle(Palette.danger)
                }
                if model.views.isEmpty {
                    Text(model.loaded ? "No saved views yet. Narrow the roster and save it below." : "Loading saved views…")
                        .font(.subheadline).foregroundStyle(Palette.secondary)
                } else {
                    CardSection {
                        ForEach(model.views) { view in
                            HStack(spacing: 8) {
                                Button {
                                    apply(view)
                                } label: {
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(view.name).font(.body.weight(.semibold)).foregroundStyle(Palette.text)
                                        Text(description(view)).font(.caption).foregroundStyle(Palette.secondary)
                                    }
                                    .frame(maxWidth: .infinity, alignment: .leading)
                                }
                                .buttonStyle(.plain)
                                if let count = view.count, count > 0 {
                                    Text("\(count)").font(.caption2.weight(.semibold)).foregroundStyle(Palette.secondary)
                                }
                                Button("Delete") { Task { _ = await model.remove(id: view.id) } }
                                    .buttonStyle(.secondary)
                                    .disabled(model.busy)
                            }
                            .padding(.vertical, 6)
                        }
                    }
                }
                VStack(alignment: .leading, spacing: 10) {
                    Text("Save a view").font(.system(size: 15, weight: .semibold))
                    SearchField("For example: my reviewers", text: $name)
                    ChoicePicker(selection: $filter, options: RosterFilter.allCases.map { (id: $0, label: $0.title) })
                    HStack(spacing: 8) {
                        ChoicePicker(selection: $modelId, options: [(id: "", label: "Every model")] + models.map { (id: $0.id, label: $0.label) })
                        ChoicePicker(selection: $section, options: [(id: "", label: "Every section")] + sections.map { (id: $0.id, label: $0.label) })
                    }
                    ChoicePicker(selection: $computer, options: [(id: "", label: "Every computer")]
                        + stores.map { (id: $0.computer.id, label: $0.hostName) })
                    Button("Save view") {
                        let view = RosterView(name: name, filter: filter, model: modelId.isEmpty ? nil : modelId,
                                              section: section.isEmpty ? nil : section, computerId: computer.isEmpty ? nil : computer)
                        Task {
                            if await model.save(view) { name = "" }
                        }
                    }
                    .buttonStyle(.primary)
                    .disabled(model.busy || name.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
        }
        .background(Palette.background)
        .onAppear {
            filter = initial.filter
            modelId = initial.model ?? ""
            section = initial.section ?? ""
            computer = initial.computerId ?? ""
        }
    }

    private func description(_ view: RosterView) -> String {
        [view.filter.title, view.model, view.section, view.computerId == nil ? nil : "one computer"]
            .compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: " · ")
    }
}
