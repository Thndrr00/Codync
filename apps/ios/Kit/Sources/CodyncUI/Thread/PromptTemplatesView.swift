import CodyncKit
import SwiftUI

/// The prompt templates of this bot's project: a saved prompt with `{{variables}}` the host fills (`{{bot}}`, `{{date}}`)
/// and the ones the person types. Picking one fills it, `previewPromptTemplate` checks the required variables, and only a
/// ready prompt reaches the composer.
struct PromptTemplatesView: View {
    let botId: String
    var insert: (String) -> Void
    @Environment(BotStore.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var templates: [PromptTemplate]?
    @State private var error: String?
    @State private var picking: PromptTemplate?
    @State private var values: [String: String] = [:]
    @State private var preview: PromptPreview?
    @State private var name = ""
    @State private var text = ""
    @State private var editing: PromptTemplate?
    @State private var busy = false

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Project prompts")
            CardForm {
                if let error {
                    HStack(spacing: 8) {
                        Text(error).font(.caption).foregroundStyle(Palette.danger)
                        Button("Retry") { Task { await load() } }.buttonStyle(.secondary)
                    }
                }
                if let templates, templates.isEmpty {
                    Text("No prompt templates yet. Save one below.").font(.subheadline).foregroundStyle(Palette.secondary)
                }
                if let templates, !templates.isEmpty {
                    CardSection {
                        ForEach(templates) { template in
                            HStack(spacing: 8) {
                                Button { Task { await pick(template) } } label: {
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(template.name).font(.body.weight(.semibold)).foregroundStyle(Palette.text)
                                        if !template.description.isEmpty || !template.variables.isEmpty {
                                            Text(template.description.isEmpty
                                                 ? L10n.tr("{n} variables").replacingOccurrences(of: "{n}", with: "\(template.variables.count)")
                                                 : template.description)
                                                .font(.caption).foregroundStyle(Palette.secondary).lineLimit(1)
                                        }
                                    }
                                    .frame(maxWidth: .infinity, alignment: .leading)
                                }
                                .buttonStyle(.plain)
                                Button("Edit", systemImage: "pencil") { startEditing(template) }
                                    .labelStyle(.iconOnly).buttonStyle(.plain)
                                Button("Delete", systemImage: "trash") { Task { await remove(template) } }
                                    .labelStyle(.iconOnly).buttonStyle(.plain).foregroundStyle(Palette.danger)
                            }
                        }
                    }
                }
                if let picking {
                    VStack(alignment: .leading, spacing: 8) {
                        Text(picking.name).font(.system(size: 15, weight: .semibold))
                        ForEach(picking.variables) { variable in
                            VStack(alignment: .leading, spacing: 3) {
                                Text("\(variable.name)\(variable.required ? "" : " (\(L10n.tr("optional")))")\(variable.description.isEmpty ? "" : " — \(variable.description)")")
                                    .font(.caption2).foregroundStyle(Palette.secondary)
                                TextField(variable.name, text: Binding(get: { values[variable.name] ?? "" }, set: { values[variable.name] = $0; Task { await run(picking) } }))
                                    .textFieldStyle(.plain)
                                    .padding(9)
                                    .background(Palette.surface, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                            }
                        }
                        if let preview {
                            Text(preview.missing.isEmpty ? L10n.tr("Preview") : "\(L10n.tr("Still needed")): \(preview.missing.joined(separator: ", "))")
                                .font(.caption2).foregroundStyle(Palette.tertiary)
                            Text(preview.text)
                                .font(.footnote)
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .padding(8)
                                .background(Palette.surface, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                        }
                        HStack(spacing: 10) {
                            Button("Use prompt") {
                                guard let preview, preview.valid else { return }
                                insert(preview.text)
                                dismiss()
                            }
                            .buttonStyle(.primary)
                            .disabled(preview?.valid != true)
                            Button("Cancel") { picking = nil; preview = nil }.buttonStyle(.secondary)
                        }
                    }
                }
                VStack(alignment: .leading, spacing: 8) {
                    Text(editing == nil ? L10n.tr("New template") : L10n.tr("Edit template"))
                        .font(.system(size: 15, weight: .semibold))
                    TextField("Template name", text: $name)
                        .textFieldStyle(.plain)
                        .padding(9)
                        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                    TextEditor(text: $text)
                        .font(.body)
                        .scrollContentBackground(.hidden)
                        .padding(8)
                        .frame(minHeight: 100)
                        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                        .accessibilityLabel("Prompt text")
                    Text("Variables: \(namedVariables(text).joined(separator: ", "))")
                        .font(.caption2).foregroundStyle(Palette.tertiary)
                    HStack(spacing: 10) {
                        Button(editing == nil ? L10n.tr("Save template") : L10n.tr("Update template")) { Task { await save() } }
                            .buttonStyle(.primary)
                            .disabled(busy || name.trimmingCharacters(in: .whitespaces).isEmpty || text.trimmingCharacters(in: .whitespaces).isEmpty)
                        if editing != nil {
                            Button("Cancel edit") { editing = nil; name = ""; text = "" }.buttonStyle(.secondary)
                        }
                    }
                }
            }
        }
        .background(Palette.background)
        .task { await load() }
    }

    /// The variables in `text` the host doesn't fill on its own, once each.
    private func namedVariables(_ text: String) -> [String] {
        let builtIn: Set<String> = ["bot", "computer", "date", "time", "datetime"]
        var names: [String] = []
        var rest = Substring(text)
        while let open = rest.range(of: "{{"), let close = rest.range(of: "}}", range: open.upperBound..<rest.endIndex) {
            let name = rest[open.upperBound..<close.lowerBound].trimmingCharacters(in: .whitespaces)
            if !name.isEmpty, !builtIn.contains(name), !names.contains(name) { names.append(name) }
            rest = rest[close.upperBound...]
        }
        return names
    }

    private func load() async {
        do {
            templates = try await model.withLink { try await $0.promptTemplates(botId: botId) }
            error = nil
        } catch { self.error = error.localizedDescription }
    }

    private func pick(_ template: PromptTemplate) async {
        picking = template
        values = [:]
        await run(template)
    }

    private func run(_ template: PromptTemplate) async {
        do {
            preview = try await model.withLink { try await $0.previewPromptTemplate(botId: botId, id: template.id, values: values) }
            error = nil
        } catch { self.error = error.localizedDescription }
    }

    private func save() async {
        guard !busy else { return }
        busy = true; error = nil
        defer { busy = false }
        do {
            _ = try await model.withLink {
                try await $0.savePromptTemplate(botId: botId, id: editing?.id, name: name, text: text)
            }
            editing = nil; name = ""; text = ""
            await load()
        } catch { self.error = error.localizedDescription }
    }

    private func remove(_ template: PromptTemplate) async {
        do {
            try await model.withLink { try await $0.deletePromptTemplate(botId: botId, id: template.id) }
            if picking?.id == template.id { picking = nil; preview = nil }
            await load()
        } catch { self.error = error.localizedDescription }
    }

    private func startEditing(_ template: PromptTemplate) {
        editing = template
        name = template.name
        text = template.text
    }
}
