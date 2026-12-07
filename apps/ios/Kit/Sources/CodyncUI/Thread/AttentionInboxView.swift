import CodyncKit
import SwiftUI

/// The unified attention inbox: approvals, questions, failures, failed routines and reviews waiting from every
/// bot on every computer shown, with batch actions.
public struct AttentionInboxView: View {
    @State private var model: AttentionInboxModel
    @State private var picked: Set<String> = []
    @State private var kind = "all"
    @State private var bot = ""
    @State private var age: Int64 = 0
    @State private var snoozed = false
    @State private var applying = false
    @State private var snoozePicker = false
    @State private var snoozeAt = Date().addingTimeInterval(3_600)
    private let open: (BotStore, AttentionItem) -> Void

    public init(stores: [BotStore], open: @escaping (BotStore, AttentionItem) -> Void) {
        _model = State(initialValue: AttentionInboxModel(stores: stores))
        self.open = open
    }

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Attention")
            CardForm {
                HStack(spacing: 8) {
                    Text(loading ? "Loading…" : model.total == 0 ? "Nothing waiting" : "\(model.total) waiting")
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(model.total == 0 && !loading ? Palette.secondary : Palette.text)
                    Spacer()
                    if model.snoozed > 0 {
                        Text("\(model.snoozed) snoozed").font(.caption).foregroundStyle(Palette.secondary)
                    }
                }
                filters
                if !model.errors.isEmpty {
                    CardSection("Couldn’t load") {
                        ForEach(model.errors.indices, id: \.self) { index in
                            let source = model.errors[index]
                            HStack {
                                Text(source.name).font(.subheadline.weight(.medium))
                                Spacer()
                                Text(source.error).font(.caption).foregroundStyle(Palette.danger).lineLimit(2)
                            }
                        }
                    }
                }
                if !model.failures.isEmpty {
                    Text(model.failures.joined(separator: " · "))
                        .font(.caption).foregroundStyle(Palette.danger)
                }
                if !picked.isEmpty { batchBar }
                if !model.items.isEmpty {
                    CardSection {
                        ForEach(model.items) { item in row(item) }
                    }
                } else if loading {
                    Text("Loading…")
                        .font(.subheadline).foregroundStyle(Palette.secondary)
                        .frame(maxWidth: .infinity, alignment: .center)
                        .padding(.vertical, 24)
                } else if model.errors.isEmpty {
                    // An error card above already says why the inbox is empty.
                    Text(snoozed ? "No snoozed items." : "Nothing needs you right now.")
                        .font(.subheadline).foregroundStyle(Palette.secondary)
                        .frame(maxWidth: .infinity, alignment: .center)
                        .padding(.vertical, 24)
                }
            }
        }
        .background(Palette.background)
        .codyncDialog("Snooze until when?", isPresented: $snoozePicker) {
            [DialogAction("Snooze") {
                let until = Int64(snoozeAt.timeIntervalSince1970 * 1000)
                Task { await run(.snooze, until: until) }
            }]
        } content: {
            DatePicker("Until", selection: $snoozeAt, in: Date().addingTimeInterval(60)..., displayedComponents: [.date, .hourAndMinute])
                .datePickerStyle(.compact)
                .labelsHidden()
                .accessibilityLabel("Snooze until")
        }
        .task {
            await model.refresh()
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(15))
                await model.refresh()
            }
        }
    }

    private var loading: Bool { model.sources.allSatisfy { $0.page == nil && $0.error == nil } }

    private var filters: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                ChoicePicker(selection: $kind, options: [(id: "all", label: "All")]
                    + AttentionKind.allCases.map { (id: $0.rawValue, label: $0.title) })
                    .onChange(of: kind) { _, _ in applyFilter() }
                ChoicePicker(selection: $bot, options: [(id: "", label: "Every bot")] + bots.map { (id: $0.id, label: $0.name) })
                    .onChange(of: bot) { _, _ in applyFilter() }
            }
            HStack(spacing: 8) {
                ChoicePicker(selection: $age, options: AttentionFilter.anyAge.map { (id: $0, label: AttentionFilter.ageTitle($0)) })
                    .onChange(of: age) { _, _ in applyFilter() }
                Toggle("Snoozed", isOn: $snoozed)
                    .toggleStyle(.codync)
                    .onChange(of: snoozed) { _, _ in applyFilter() }
            }
        }
    }

    private var bots: [(id: String, name: String)] {
        var seen = Set<String>()
        return model.items.compactMap { item in
            guard seen.insert(item.botId).inserted else { return nil }
            return (item.botId, item.botName)
        }
    }

    private var selected: [AttentionItem] { model.items.filter { picked.contains($0.key) } }
    private var actions: [AttentionAction] { model.sharedActions(selected) }

    private var batchBar: some View {
        HStack(spacing: 8) {
            Text("\(selected.count) selected").font(.subheadline).foregroundStyle(Palette.secondary)
            Spacer()
            ForEach(actions.filter { $0 != .snooze }, id: \.rawValue) { action in
                if action == .approve {
                    Button(L10n.tr(action.title)) { Task { await run(action) } }
                        .buttonStyle(.primary)
                        .disabled(applying)
                } else {
                    Button(L10n.tr(action.title)) { Task { await run(action) } }
                        .buttonStyle(.secondary)
                        .disabled(applying)
                }
            }
            if actions.contains(.snooze) {
                DropdownMenu {
                    MenuItem("For 1 hour", icon: "clock") { Task { await run(.snooze, until: AttentionItem.snoozeUntil(hour: true)) } }
                    MenuItem("Until tomorrow", icon: "sunrise") { Task { await run(.snooze, until: AttentionItem.snoozeUntil(hour: false)) } }
                    MenuItem("Pick a date…", icon: "calendar") {
                        snoozeAt = Date().addingTimeInterval(3_600)
                        withAnimation(Motion.layout) { snoozePicker = true }
                    }
                } label: {
                    Text("Snooze").font(.subheadline)
                }
            }
            Button("Clear") { picked = [] }
                .buttonStyle(.secondary)
        }
        .padding(10)
        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
    }

    private func row(_ item: AttentionItem) -> some View {
        HStack(alignment: .center, spacing: 10) {
            Button {
                if picked.contains(item.key) { picked.remove(item.key) } else { picked.insert(item.key) }
            } label: {
                Image(systemName: picked.contains(item.key) ? "checkmark.circle.fill" : "circle")
                    .font(.body)
                    .foregroundStyle(picked.contains(item.key) ? Palette.accent : Palette.tertiary)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(picked.contains(item.key) ? "Deselect" : "Select")
            Image(systemName: item.kind.symbol)
                .font(.body)
                .foregroundStyle(Palette.secondary)
                .frame(width: 20)
            Button {
                if let store = model.sources.first(where: { $0.page?.items.contains(where: { $0.key == item.key }) == true })?.store {
                    open(store, item)
                }
            } label: {
                VStack(alignment: .leading, spacing: 2) {
                    Text(item.title).font(.body.weight(.semibold)).foregroundStyle(Palette.text).lineLimit(1)
                    Text([item.botName, item.detail, item.since > 0 ? Date(milliseconds: item.since).formatted(.relative(presentation: .named)) : nil]
                        .compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: " · "))
                        .font(.caption).foregroundStyle(Palette.secondary).lineLimit(2)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
        }
        .padding(.vertical, 8)
    }

    private func applyFilter() {
        var filter = AttentionFilter()
        filter.kinds = kind == "all" ? [] : AttentionKind(rawValue: kind).map { [$0] } ?? []
        filter.botIds = bot.isEmpty ? [] : [bot]
        filter.minAgeMs = age
        filter.snoozed = snoozed
        model.setFilter(filter)
        picked = []
    }

    @discardableResult
    private func run(_ action: AttentionAction, until: Int64? = nil) async -> Bool {
        applying = true
        defer { applying = false }
        let ok = await model.act(action, items: selected, until: until)
        if ok { picked = [] }
        return ok
    }
}

/// The roster's attention badge: awake items on every computer shown, refreshed while it is visible.
public struct AttentionBadgeButton: View {
    @State private var model: AttentionInboxModel
    private let open: () -> Void

    public init(stores: [BotStore], open: @escaping () -> Void) {
        _model = State(initialValue: AttentionInboxModel(stores: stores))
        self.open = open
    }

    public var body: some View {
        Button(action: open) {
            HStack(spacing: 5) {
                Image(systemName: "tray")
                if model.total > 0 {
                    Text(model.total > 99 ? "99+" : "\(model.total)")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(Palette.onAccent)
                        .padding(.horizontal, 5)
                        .padding(.vertical, 1)
                        .background(Palette.attention, in: Capsule())
                }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.secondary)
        .accessibilityLabel(model.total == 0 ? "Attention" : "Attention, \(model.total) waiting")
        .task {
            await model.refresh()
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(15))
                await model.refresh()
            }
        }
    }
}
