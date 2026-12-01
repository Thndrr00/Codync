import CodyncKit
import SwiftUI
import UniformTypeIdentifiers

/// Export the whole account as one file, or bring one in after seeing what each item would do here.
public struct AccountArchiveView: View {
    @Environment(BotStore.self) private var store
    @State private var exporting = false
    @State private var exportingFile: ExportFile?
    @State private var choosing = false
    @State private var importing = false
    @State private var file = Data()
    @State private var fileName = ""
    @State private var preview: AccountImportPreview?
    @State private var report: AccountImportReport?
    @State private var error: String?
    @State private var included = Set<String>()
    @State private var resolution = "skip"
    @State private var cwd = ""
    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader { Text(L10n.tr("Account archive")) }
            CardForm {
                CardSection("Export", footer: "Bots, their instructions and settings, routines, memory and artifact metadata in one file. Folders, accounts, connectors, keys, conversations and artifact contents stay on this computer.") {
                    Text(L10n.tr("Give the file to nobody you don't trust: memory and bot instructions are readable in it."))
                        .foregroundStyle(Palette.secondary)
                    Button(exporting ? L10n.tr("Preparing…") : L10n.tr("Export account file")) { Task { await export() } }
                        .buttonStyle(.secondary)
                        .disabled(exporting)
                }
                CardSection("Import", footer: preview?.notice) {
                    Text(L10n.tr("Choose a file this computer or another Codync made. Nothing is written until you import."))
                        .foregroundStyle(Palette.secondary)
                    Button(L10n.tr("Choose account file")) { choosing = true }.buttonStyle(.secondary)
                    if !fileName.isEmpty {
                        ValueRow("File", value: fileName)
                    }
                    if let preview {
                        if preview.sections.isEmpty {
                            Text(L10n.tr("This file has nothing to import."))
                                .foregroundStyle(Palette.secondary)
                        }
                        ForEach(preview.sections) { section in
                            Toggle(sectionTitle(section.section), isOn: binding(for: section.section))
                                .toggleStyle(.codync)
                            Text(summary(section)).font(.caption).foregroundStyle(Palette.secondary)
                            ForEach(Array(section.items.enumerated()), id: \.offset) { _, item in
                                HStack(alignment: .firstTextBaseline, spacing: 8) {
                                    Text(L10n.tr(item.title)).lineLimit(2)
                                    Spacer(minLength: 8)
                                    Text(L10n.tr(item.detail))
                                        .font(.caption)
                                        .foregroundStyle(item.status == "conflict" ? Palette.danger : Palette.secondary)
                                        .multilineTextAlignment(.trailing)
                                }
                            }
                        }
                        if included.contains("bots"),
                           (preview.sections.first(where: { $0.section == "bots" })?.imported ?? 0) > 0 {
                            TextField("Folder for new bots", text: $cwd, prompt: Text(L10n.tr("An absolute path on this computer")))
                                .textFieldStyle(.plain)
                                .plainTextInput()
                        }
                        ValueRow("When an item exists here") {
                            SegmentedChoice(selection: $resolution, options: [
                                (id: "skip", label: "Keep what's here"),
                                (id: "keepBoth", label: "Keep both"),
                            ])
                        }
                        Button(importing ? L10n.tr("Importing…") : L10n.tr("Import account")) { Task { await importFile() } }
                            .buttonStyle(.primary)
                            .disabled(importing || included.isEmpty || needsFolder)
                    }
                    if let report {
                        ForEach(report.sections) { section in
                            ValueRow(sectionTitle(section.section),
                                     value: "\(section.imported) \(L10n.tr("imported")) · \(section.skipped) \(L10n.tr("skipped"))")
                        }
                        ForEach(Array(report.failed.enumerated()), id: \.offset) { _, failure in
                            Text("\(L10n.tr(failure.title)): \(failure.error)")
                                .font(.caption)
                                .foregroundStyle(Palette.danger)
                        }
                    }
                    if let error {
                        Text(error).foregroundStyle(Palette.danger)
                        if !file.isEmpty {
                            Button(L10n.tr("Try again")) { Task { await refreshPreview(file: file, folder: cwd) } }
                                .buttonStyle(.secondary)
                        }
                        Button(L10n.tr("Choose another file")) { choosing = true }.buttonStyle(.secondary)
                    }
                }
            }
        }
        .background(Palette.background)
        .fileImporter(isPresented: $choosing, allowedContentTypes: [.json]) { result in
            Task {
                switch result {
                case let .success(url):
                    let access = url.startAccessingSecurityScopedResource()
                    defer { if access { url.stopAccessingSecurityScopedResource() } }
                    do {
                        let chosen = try Data(contentsOf: url)
                        let folder = store.hello?.home ?? ""
                        file = chosen
                        fileName = url.lastPathComponent
                        cwd = folder
                        // A file just chosen starts clean: a section set kept from an earlier import must not
                        // hide part of this one, and the preview must read the bytes read here, not a stale state.
                        included = []
                        preview = nil
                        report = nil
                        error = nil
                        await refreshPreview(file: chosen, folder: folder)
                    } catch {
                        self.error = error.localizedDescription
                    }
                case let .failure(failure):
                    error = failure.localizedDescription
                }
            }
        }
        .codyncSheet(item: $exportingFile) { item in
            FileExportSheet(url: item.url) { exportingFile = nil }
        }
        .onChange(of: resolution) { _, _ in
            Task { await refreshPreview(file: file, folder: cwd) }
        }
    }

    private var needsFolder: Bool {
        included.contains("bots")
            && (preview?.sections.first(where: { $0.section == "bots" })?.imported ?? 0) > 0
            && cwd.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    private func binding(for section: String) -> Binding<Bool> {
        Binding(
            get: { included.contains(section) },
            set: { on in
                Motion.animate {
                    if on { included.insert(section) } else { included.remove(section) }
                }
                Task { await refreshPreview(file: file, folder: cwd) }
            })
    }

    private func export() async {
        exporting = true
        error = nil
        do {
            let data = try await store.exportAccount()
            let url = FileManager.default.temporaryDirectory
                .appendingPathComponent("Codync Account \(Date.now.formatted(.iso8601.year().month().day())).json")
            try data.write(to: url, options: .atomic)
            Motion.animate { exportingFile = ExportFile(url: url) }
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
        exporting = false
    }

    private func refreshPreview(file data: Data, folder: String) async {
        guard !data.isEmpty else { return }
        // The host reads no sections as all of them; a preview is kept while every section is off, and Import waits.
        guard !included.isEmpty || preview == nil else { return }
        do {
            let next = try await store.previewAccountImport(
                file: data, sections: included, resolution: resolution, cwd: folder)
            preview = next
            if included.isEmpty { included = Set(next.sections.map(\.section)) }
            error = nil
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func importFile() async {
        importing = true
        error = nil
        do {
            report = try await store.importAccount(
                file: file, sections: included, resolution: resolution, cwd: cwd)
            preview = nil
            included = []
            Motion.animate { file = Data(); fileName = "" }
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
        importing = false
    }

    private func sectionTitle(_ section: String) -> String {
        switch section {
        case "bots": L10n.tr("Bots")
        case "routines": L10n.tr("Routines")
        case "memory": L10n.tr("Memory")
        case "artifacts": L10n.tr("Artifact metadata")
        case "settings": L10n.tr("Settings")
        default: section
        }
    }

    private func summary(_ section: AccountImportPreview.Section) -> String {
        "\(section.new) \(L10n.tr("new")) · \(section.conflicts) \(L10n.tr("conflicts")) · "
            + "\(section.same) \(L10n.tr("already here")) · \(section.unavailable) \(L10n.tr("unavailable"))"
    }
}

private struct ExportFile: Identifiable {
    let url: URL
    var id: URL { url }
}
