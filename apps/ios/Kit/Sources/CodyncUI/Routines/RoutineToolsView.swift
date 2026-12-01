import CodyncKit
import SwiftUI

struct RoutineToolsView: View {
    let botId: String
    @Environment(BotStore.self) private var model
    @State private var tools = RoutineToolsStore()

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Button(L10n.tr("Refresh routine tools")) { Task { await tools.perform(client: model.client, botId: botId) } }
                .disabled(tools.busy || model.isOffline)
            if model.isOffline { Text(L10n.tr("Offline. Reconnect to use routine tools.")) }
            if let error = tools.error {
                Text(error).foregroundStyle(Palette.danger)
                Text(L10n.tr("Refresh to retry. An older host may need an update."))
            }
            if tools.busy { Text(L10n.tr("Loading routine tools…")) }
            if let data = tools.data {
                ForEach(Array(data.cards.enumerated()), id: \.offset) { _, card in
                    VStack(alignment: .leading, spacing: 8) {
                        Text(card.title).font(.headline)
                        if card.diff == true { diff(card.detail) } else { Text(card.detail).textSelection(.enabled) }
                        if let columns = card.columns {
                            ViewThatFits(in: .horizontal) {
                                HStack(alignment: .top) { comparison(columns) }
                                VStack(alignment: .leading) { comparison(columns) }
                            }
                        }
                        ForEach(Array(card.actions.enumerated()), id: \.offset) { _, action in
                            RoutineToolForm(action: action, disabled: tools.busy || model.isOffline) { values in
                                Task { await tools.perform(client: model.client, botId: botId, action: action.name, values: values) }
                            }
                        }
                    }.padding(.vertical, 8)
                }
            }
        }.task(id: botId) { await tools.perform(client: model.client, botId: botId) }
    }

    /// A comparison's changed lines keep the colors the app uses for code diffs.
    private func diff(_ text: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            ForEach(Array(text.split(separator: "\n", omittingEmptySubsequences: false).enumerated()), id: \.offset) { _, line in
                Text(line.isEmpty ? " " : String(line))
                    .font(.system(.caption, design: .monospaced))
                    .foregroundStyle(line.hasPrefix("+") ? Palette.added : line.hasPrefix("−") ? Palette.removed : Palette.text)
                    .textSelection(.enabled)
            }
        }
    }

    @ViewBuilder private func comparison(_ columns: [RoutineTools.Column]) -> some View {
        ForEach(Array(columns.enumerated()), id: \.offset) { _, column in
            VStack(alignment: .leading, spacing: 8) { Text(column.title).bold(); Text(column.detail).textSelection(.enabled) }
        }
    }
}

private struct RoutineToolForm: View {
    let action: RoutineTools.Action
    let disabled: Bool
    let submit: ([String: JSONSample]) -> Void
    @State private var draft: [String: String] = [:]
    private func value(_ field: RoutineTools.Field) -> String { draft[field.key] ?? (field.value.isEmpty ? field.options.first?.value ?? "" : field.value) }
    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            ForEach(action.fields, id: \.key) { field in
                Text(field.label).font(.caption)
                if field.options.isEmpty {
                    TextField(field.label, text: Binding(get: { value(field) }, set: { draft[field.key] = $0 }))
                        .textFieldStyle(.plain).padding(8).background(Palette.surface)
                } else {
                    ChoicePicker(selection: Binding(get: { value(field) }, set: { draft[field.key] = $0 }),
                                 options: field.options.map { (id: $0.value, label: $0.label) },
                                 fill: Palette.surface, fitsAvailableWidth: true)
                }
            }
            Button(action.label) {
                var values = action.values
                for field in action.fields { values[field.key] = .string(value(field)) }
                submit(values)
            }
        }.disabled(disabled)
    }
}
