import CodyncKit
import SwiftUI

struct RoutineToolsView: View {
    let botId: String
    /// The marketplace link asks the page it sits on for this computer's Extensions.
    var extensionsOpen: Binding<Bool>?
    @Environment(BotStore.self) private var model
    @State private var tools = RoutineToolsStore()
    /// The export being shared through the system sheet, once it's written to a file.
    @State private var exporting: URL?
    @State private var exportingError: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack(spacing: 10) {
                Button(L10n.tr("Refresh routine tools")) { Task { await tools.perform(client: model.client, botId: botId) } }
                    .disabled(tools.busy || model.isOffline)
                // A run export: a file the system share sheet can save or send.
                if let file = tools.exportFile {
                    Button(L10n.tr("Save {name}").replacingOccurrences(of: "{name}", with: file.name)) { write(file) }.buttonStyle(.secondary)
                }
            }
            if model.isOffline { Text(L10n.tr("Offline. Reconnect to use routine tools.")) }
            if let error = tools.error {
                Text(error).foregroundStyle(Palette.danger)
                Text(L10n.tr("Refresh to retry. An older host may need an update."))
            }
            if let exportingError { Text(exportingError).foregroundStyle(Palette.danger) }
            if tools.busy { Text(L10n.tr("Loading routine tools…")) }
            if let data = tools.data {
                ForEach(Array(data.cards.enumerated()), id: \.offset) { _, card in
                    VStack(alignment: .leading, spacing: 8) {
                        Text(card.title).font(.headline)
                            .foregroundStyle(card.warn == true ? Palette.danger : Palette.text)
                        if card.pre == true {
                            // A file kept whole: scrolls on its own so the page stays arm's length.
                            ScrollView(.vertical) {
                                Text(card.detail).font(.system(.caption, design: .monospaced)).textSelection(.enabled)
                                    .frame(maxWidth: .infinity, alignment: .leading)
                            }.frame(maxHeight: 220)
                        } else if card.diff == true { diff(card.detail) } else { Text(card.detail).textSelection(.enabled) }
                        if let columns = card.columns {
                            ViewThatFits(in: .horizontal) {
                                HStack(alignment: .top) { comparison(columns) }
                                VStack(alignment: .leading) { comparison(columns) }
                            }
                        }
                        ForEach(Array(card.actions.enumerated()), id: \.offset) { _, action in
                            RoutineToolForm(action: action, disabled: tools.busy || model.isOffline) { values in
                                // A card's action that leaves the page: the host has nothing to do.
                                if action.name == "openMarketplace" {
                                    extensionsOpen?.wrappedValue = true
                                    return
                                }
                                Task { await tools.perform(client: model.client, botId: botId, action: action.name, values: values) }
                            }
                        }
                    }.padding(.vertical, 8)
                }
            }
        }
        .task(id: botId) { await tools.perform(client: model.client, botId: botId) }
        .codyncSheet(item: Binding(get: { exporting.map(ExportTarget.init) }, set: { if $0 == nil { exporting = nil } })) { target in
            FileExportSheet(url: target.url) { exporting = nil }
        }
    }

    /// Writes the export to a temporary file so the share sheet can save or send it.
    private func write(_ file: RoutineToolsExport) {
        exportingError = nil
        do {
            let url = FileManager.default.temporaryDirectory.appendingPathComponent(file.name)
            try file.text.write(to: url, atomically: true, encoding: .utf8)
            exporting = url
        } catch {
            exportingError = error.localizedDescription
        }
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

/// The share sheet's item, so the URL survives while the sheet slides away.
private struct ExportTarget: Identifiable {
    let url: URL
    var id: String { url.absoluteString }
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
                        // A template search sends when Return is pressed; an install still needs its button.
                        .onSubmit { if action.name == "searchTemplates" { var values = action.values; for f in action.fields { values[f.key] = .string(value(f)) }; submit(values) } }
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
