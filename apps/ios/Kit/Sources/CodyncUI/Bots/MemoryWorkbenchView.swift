import CodyncKit
import SwiftUI

struct MemoryWorkbenchView: View {
    let botId: String
    let rev: Int64?
    @Environment(BotStore.self) private var host
    @State private var model: MemoryWorkbenchStore?
    @State private var sectionId = "graph"
    @State private var nodeId = ""
    @State private var expanded = false
    @State private var action: MemoryWorkbenchAction?
    @State private var arguments: [String: String] = [:]
    @State private var confirming = false

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            if let model {
                if let error = model.error { Text(error).foregroundStyle(Palette.danger).textSelection(.enabled) }
                Button(L10n.tr("Refresh")) { Task { await model.load() } }.buttonStyle(.secondary).disabled(model.busy)
                if let view = model.view { contents(view, model: model) }
                else if model.error == nil { Text(L10n.tr("Loading memory tools…")).foregroundStyle(Palette.secondary) }
                if let action { form(action, model: model) }
            }
        }
        .task(id: "\(botId)-\(rev ?? 0)") {
            let store = model ?? MemoryWorkbenchStore(botId: botId) { try await host.ready() }
            model = store
            await store.load()
        }
    }

    @ViewBuilder private func contents(_ view: MemoryWorkbench, model: MemoryWorkbenchStore) -> some View {
        ChoicePicker(selection: $sectionId, options: view.sections.map { ($0.id, $0.title) }, fill: Palette.bubbleUser)
            .accessibilityLabel(L10n.tr("Memory tools"))
            .onChange(of: sectionId) { _, _ in withAnimation(Motion.layout) { nodeId = ""; expanded = false } }
        if let section = view.sections.first(where: { $0.id == sectionId }) ?? view.sections.first {
            Text(L10n.tr(section.detail)).font(.footnote).foregroundStyle(Palette.secondary)
            actions(section.actions, model: model)
            if section.items.isEmpty { Text(L10n.tr("Nothing here yet.")).foregroundStyle(Palette.secondary) }
            else {
                ChoicePicker(selection: Binding(get: { nodeId.isEmpty ? section.items[0].id : nodeId }, set: { value in
                    withAnimation(Motion.layout) { nodeId = value; expanded = false }
                }), options: section.items.map { ($0.id, $0.title) }, fill: Palette.bubbleUser, fitsAvailableWidth: true)
                    .accessibilityLabel(L10n.tr(section.title))
                if let node = section.items.first(where: { $0.id == nodeId }) ?? section.items.first {
                    Text(node.title).fontWeight(.semibold)
                    Text(node.detail).font(.footnote).foregroundStyle(Palette.secondary).textSelection(.enabled)
                    ForEach(node.links) { link in
                        Button(link.label) { withAnimation(Motion.layout) { nodeId = link.id; expanded = false } }.buttonStyle(.secondary)
                    }
                    Button(L10n.tr(expanded ? "Hide contents and history" : "Contents and history")) {
                        withAnimation(Motion.layout) { expanded.toggle() }
                    }.buttonStyle(.secondary)
                    if expanded { Text(node.text).textSelection(.enabled).frame(maxWidth: .infinity, alignment: .leading) }
                    actions(node.actions, model: model)
                }
            }
        }
    }

    private func actions(_ list: [MemoryWorkbenchAction], model: MemoryWorkbenchStore) -> some View {
        ForEach(Array(list.enumerated()), id: \.offset) { _, value in
            Button(L10n.tr(value.label)) {
                withAnimation(Motion.layout) { action = value; arguments = value.initialArguments; confirming = false }
            }.buttonStyle(.secondary).disabled(model.busy || action != nil)
        }
    }

    private func binding(_ key: String) -> Binding<String> {
        Binding(get: { arguments[key] ?? "" }, set: { arguments[key] = $0; confirming = false })
    }

    private func form(_ action: MemoryWorkbenchAction, model: MemoryWorkbenchStore) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(L10n.tr(action.label)).fontWeight(.semibold)
            ForEach(action.fields) { field in
                Text(L10n.tr(field.label)).font(.footnote)
                if !field.options.isEmpty {
                    ChoicePicker(selection: binding(field.key), options: field.options.map { ($0.id, $0.label) }, fill: Palette.bubbleUser)
                        .accessibilityLabel(L10n.tr(field.label))
                } else if field.multiline {
                    TextEditor(text: binding(field.key)).frame(minHeight: 180).accessibilityLabel(L10n.tr(field.label))
                } else {
                    TextField(L10n.tr(field.label), text: binding(field.key)).textFieldStyle(.plain).plainTextInput()
                }
            }
            if confirming { Text(L10n.tr(action.confirmation)).foregroundStyle(Palette.danger) }
            Button(L10n.tr(model.busy ? "Saving…" : confirming ? "Confirm change" : "Apply")) {
                if !action.confirmation.isEmpty && !confirming { withAnimation(Motion.layout) { confirming = true }; return }
                Task {
                    if await model.act(action, args: arguments, confirmed: confirming) {
                        withAnimation(Motion.layout) { self.action = nil; confirming = false }
                    }
                }
            }.buttonStyle(.primary)
            Button(L10n.tr("Cancel")) { withAnimation(Motion.layout) { self.action = nil; confirming = false } }.buttonStyle(.secondary)
        }.disabled(model.busy)
    }
}
