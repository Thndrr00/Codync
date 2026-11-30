import CodyncKit
import SwiftUI

/// The design projects shared on this computer (`designProjectsShared`): the workspace folders,
/// the bots that read each one and what they published. Read-only on a phone; the desktop shares,
/// updates or removes a folder.
public struct DesignProjectsView: View {
    @Environment(BotStore.self) private var store
    @State private var projects: [SharedDesignProject] = []
    @State private var loading = true
    @State private var error: String?

    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader {
                HStack(spacing: 8) {
                    Image(systemName: "folder").font(.title2).accessibilityHidden(true)
                    Text(L10n.tr("Design projects"))
                }
            } trailing: {
                IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await load() } }
            }
            CardForm {
                if loading {
                    CardSection {
                        HStack(spacing: 10) {
                            Spinner()
                            Text(L10n.tr("Reading this computer's shared folders…")).foregroundStyle(Palette.secondary)
                        }
                    }
                } else if let error {
                    CardSection(footer: error) {
                        Text(L10n.tr("The shared folders aren't available.")).foregroundStyle(Palette.secondary)
                    }
                } else if projects.isEmpty {
                    CardSection(footer: "A folder is shared on the computer, with the bots that read it as a design reference.") {
                        Text(L10n.tr("No folder is shared yet.")).foregroundStyle(Palette.secondary)
                    }
                } else {
                    ForEach(projects) { project in
                        CardSection(project.name, footer: "Shared on this computer; the desktop changes who reads it.") {
                            ValueRow("Folder", value: project.path)
                            ValueRow("Read by", value: project.membersLine)
                            ValueRow("Artifacts", value: project.artifactsLine)
                        }
                    }
                }
            }
        }
        .background(Palette.background)
        .task { await load() }
    }

    private func load() async {
        loading = true
        error = nil
        projects = await store.loadSharedDesignProjects()
        loading = false
    }
}
