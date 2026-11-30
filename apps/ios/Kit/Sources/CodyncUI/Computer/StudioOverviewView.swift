import CodyncKit
import Foundation
import SwiftUI

/// The computer's OpenDesign studio, read-only (`studioOverview`): state, catalog, project folders,
/// render queue, kept backups and update status. Opened from the computer's card in Computer
/// management, on a phone that can't open the studio window itself; the desktop keeps the actions.
public struct StudioOverviewView: View {
    @Environment(BotStore.self) private var store
    @State private var overview: StudioOverview?
    @State private var loading = true
    @State private var error: String?
    @State private var browsing = false

    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader {
                HStack(spacing: 8) {
                    Image(systemName: "paintpalette").font(.title2).accessibilityHidden(true)
                    Text(L10n.tr("OpenDesign"))
                }
            } trailing: {
                IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await load() } }
            }
            CardForm {
                if let overview {
                    status(overview)
                    catalog(overview)
                    CardSection {
                        Button("Browse studio files and comments") { withAnimation(Motion.layout) { browsing = true } }
                            .buttonStyle(.secondary)
                    }
                    projects(overview.projects)
                    renders(overview.renders)
                    backups(overview)
                    update(overview.update)
                } else if loading {
                    CardSection {
                        HStack(spacing: 10) {
                            Spinner()
                            Text(L10n.tr("Reading this computer's studio…")).foregroundStyle(Palette.secondary)
                        }
                    }
                } else {
                    CardSection(footer: error ?? "Update Codync on this computer to see its OpenDesign studio here.") {
                        Text(L10n.tr("The studio isn't available.")).foregroundStyle(Palette.secondary)
                    }
                }
            }
        }
        .background(Palette.background)
        .task { await load() }
        .codyncSheet(isPresented: $browsing) { StudioBrowserView().environment(store) }
    }

    private func status(_ overview: StudioOverview) -> some View {
        CardSection("Studio",
                    footer: "Read-only from this device. Starting, updating and backing up the studio stay on the computer.") {
            ValueRow("State", value: overview.stateLabel)
            if let version = overview.version, !version.isEmpty {
                ValueRow("Version", value: version)
            }
            if let space = overview.space {
                ValueRow("Space used", value: ByteCountFormatter.string(fromByteCount: space, countStyle: .file))
            }
            if let detail = overview.error, !detail.isEmpty {
                Text(detail).font(.caption).foregroundStyle(Palette.secondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
    }

    private func catalog(_ overview: StudioOverview) -> some View {
        let catalog = overview.catalog
        return CardSection("Catalog", footer: "What the studio reports it can use. Edit it in the studio window on the computer.") {
            ValueRow("Skills", detail: overview.countLine(catalog.skills, names: catalog.skillNames),
                     value: catalog.skills.map { String($0) } ?? "—")
            ValueRow("Templates", detail: overview.countLine(catalog.templates, names: catalog.templateNames),
                     value: catalog.templates.map { String($0) } ?? "—")
            ValueRow("Plugins", value: catalog.plugins.map { String($0) } ?? "—")
            ValueRow("Image models", value: catalog.media?.images.map { String($0) } ?? "—")
            ValueRow("Video models", value: catalog.media?.videos.map { String($0) } ?? "—")
        }
    }

    private func projects(_ projects: [StudioOverview.Project]) -> some View {
        CardSection("Projects", footer: "The studio's own project folders. Each bot can follow one for its visual work.") {
            if projects.isEmpty {
                Text(L10n.tr("No project folders yet.")).foregroundStyle(Palette.secondary)
            } else {
                ForEach(projects) { project in
                    ValueRow(project.name, value: project.id)
                }
            }
        }
    }

    private func renders(_ renders: [StudioOverview.Render]) -> some View {
        CardSection("Render queue", footer: "Rendering itself stays in the studio window on the computer.") {
            if renders.isEmpty {
                Text(L10n.tr("No renders are queued.")).foregroundStyle(Palette.secondary)
            } else {
                ForEach(renders) { render in
                    let detail = [render.kind, render.state, render.progress.map { "\(Int($0 * 100))%" }]
                        .compactMap { $0 }.joined(separator: " · ")
                    ValueRow(render.projectName ?? L10n.tr("Render"), detail: detail.isEmpty ? nil : detail,
                             value: render.id)
                }
            }
        }
    }

    private func backups(_ overview: StudioOverview) -> some View {
        CardSection("Backups", footer: "The newest zips Codync keeps beside the studio's data. Creating or restoring one stays on the computer.") {
            if overview.backups.isEmpty {
                Text(L10n.tr(overview.backupsMessage ?? "No studio data has been backed up yet."))
                    .foregroundStyle(Palette.secondary)
            } else {
                ForEach(overview.backups, id: \.name) { backup in
                    ValueRow(backup.name, value: backupLine(backup))
                }
            }
        }
    }

    private func update(_ update: StudioOverview.Update) -> some View {
        CardSection("Updates", footer: "Checking for and installing a build stays in Settings → OpenDesign on the computer.") {
            ValueRow("Installed", value: update.installed ?? L10n.tr("Unknown"))
            if let latest = update.latest, !latest.isEmpty {
                ValueRow("Latest", value: update.available ? "\(latest) · \(L10n.tr("Update ready"))" : latest)
            }
            if let phase = update.phase, !phase.isEmpty, update.available {
                ValueRow("Last check", value: phase)
            }
        }
    }

    private func backupLine(_ backup: StudioOverview.Backup) -> String {
        var parts: [String] = []
        if let size = backup.size {
            parts.append(ByteCountFormatter.string(fromByteCount: size, countStyle: .file))
        }
        if let at = backup.createdAt {
            parts.append(Date(timeIntervalSince1970: Double(at) / 1000).formatted(date: .abbreviated, time: .shortened))
        }
        return parts.joined(separator: " · ")
    }

    private func load() async {
        loading = true
        error = nil
        overview = await store.loadStudioOverview()
        if overview == nil {
            error = "The studio isn't available from this computer yet."
        }
        loading = false
    }
}
