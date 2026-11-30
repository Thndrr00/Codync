import CodyncKit
import SwiftUI

/// The Programs tab of Extensions (Android `ToolCatalogSection`): what the computer has from
/// Codync's open catalog, area by area, with the desktop Tools page's search and **Show all**.
/// Read-only: bots run programs and the host starts engines.
struct ToolsTab: View {
    let query: String
    @Environment(BotStore.self) private var model
    @State private var catalog: ToolCatalog?
    @State private var loading = false
    @State private var error: String?
    @State private var showAll = false

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            summary
            if let error {
                Text(error).font(.footnote).foregroundStyle(Palette.danger)
            }
            if catalog == nil, error != nil {
                Text(L10n.tr("If this computer's Codync is older, update it on the computer and try again."))
                    .font(.footnote)
                    .foregroundStyle(Palette.tertiary)
            }
            if let catalog {
                let shown = catalog.shown(query: query, all: showAll)
                if shown.isEmpty {
                    Text(emptyText).font(.body).foregroundStyle(Palette.secondary)
                } else {
                    ForEach(shown) { entry in
                        CardSection(entry.area.title, footer: entry.area.note, content: {
                            ForEach(entry.tools) { tool in
                                ValueRow(tool.name, detail: detail(tool)) {
                                    Text(status(tool))
                                        .font(.caption)
                                        .foregroundStyle(tool.installed == true ? Palette.secondary : Palette.tertiary)
                                }
                            }
                        }, accessory: {
                            Text("\(entry.area.installed)/\(entry.area.tools.count)")
                                .font(.caption)
                                .foregroundStyle(Palette.tertiary)
                        })
                    }
                }
            } else if loading {
                SkeletonGrid()
            }
        }
        .task { if catalog == nil { await load(scan: false) } }
    }

    private var summary: some View {
        CardSection("Programs", footer: "Programs from Codync's open catalog, on this computer. A bot lists them with its own tools and runs the ones it needs; this page reads.") {
            ValueRow("Installed") {
                Text(countLine).foregroundStyle(Palette.secondary)
            }
            HStack(spacing: 8) {
                Button(showAll ? L10n.tr("Only installed") : L10n.tr("Show all")) { showAll.toggle() }
                    .buttonStyle(SecondaryButtonStyle())
                    .controlSize(.small)
                    .disabled(catalog == nil)
                Button(L10n.tr("Look again")) { Task { await load(scan: true) } }
                    .buttonStyle(SecondaryButtonStyle())
                    .controlSize(.small)
                    .disabled(loading)
                if loading { Spinner() }
            }
        }
    }

    private var countLine: String {
        guard let catalog else { return L10n.tr("Looking for the catalog…") }
        return L10n.tr("{installed} of {runnable} the host can run")
            .replacingOccurrences(of: "{installed}", with: "\(catalog.installed)")
            .replacingOccurrences(of: "{runnable}", with: "\(catalog.runnable)")
    }

    private var emptyText: String {
        let needle = query.trimmingCharacters(in: .whitespaces)
        return needle.isEmpty
            ? L10n.tr("Nothing from the catalog is installed on this computer yet.")
            : L10n.tr("No programs match “{query}”.").replacingOccurrences(of: "{query}", with: needle)
    }

    private func detail(_ tool: ToolCatalog.Tool) -> String {
        [tool.mode, tool.license, tool.stance].filter { !$0.isEmpty }.joined(separator: " · ")
    }

    private func status(_ tool: ToolCatalog.Tool) -> String {
        guard tool.installed == true else { return L10n.tr("Not installed") }
        return tool.version ?? L10n.tr("Installed")
    }

    private func load(scan: Bool) async {
        guard !loading else { return }
        loading = true
        error = nil
        do {
            catalog = try await model.toolCatalog(scan: scan)
        } catch is CancellationError {
            loading = false
            return
        } catch {
            self.error = error.localizedDescription
        }
        loading = false
    }
}
