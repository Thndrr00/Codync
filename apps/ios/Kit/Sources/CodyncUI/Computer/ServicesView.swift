import CodyncKit
import SwiftUI

/// The services this computer runs (`servicesOverview`): n8n, OpenDesign and ComfyUI, read-only
/// from a phone. ComfyUI's queue is live; starting, stopping, ports and updates stay in Settings
/// on the computer.
public struct ServicesView: View {
    @Environment(BotStore.self) private var store
    @State private var overview: ServicesOverview?
    @State private var loading = true

    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader {
                HStack(spacing: 8) {
                    Image(systemName: "server.rack").font(.title2).accessibilityHidden(true)
                    Text(L10n.tr("Services"))
                }
            } trailing: {
                IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await load() } }
            }
            CardForm {
                if let overview {
                    if overview.services.isEmpty {
                        CardSection(footer: "No services are configured on this computer yet.") {
                            Text(L10n.tr("Nothing to show.")).foregroundStyle(Palette.secondary)
                        }
                    } else {
                        ForEach(overview.services) { service in
                            CardSection(service.name, footer: "Managed on the computer; this page is read-only.") {
                                ValueRow("State", value: service.stateLabel)
                                if let version = service.version, !version.isEmpty {
                                    ValueRow("Version", value: version)
                                }
                                if let port = service.port {
                                    ValueRow("Port", value: String(port))
                                }
                                if let queue = service.queue {
                                    ValueRow("Queue", value: queue.summary)
                                }
                                if let bootstrap = service.bootstrap?.summary {
                                    ValueRow("Setup", value: bootstrap)
                                }
                            }
                        }
                    }
                } else if loading {
                    CardSection {
                        HStack(spacing: 10) {
                            Spinner()
                            Text(L10n.tr("Reading this computer's services…")).foregroundStyle(Palette.secondary)
                        }
                    }
                } else {
                    CardSection(footer: "Update Codync on this computer to see its services here.") {
                        Text(L10n.tr("The services aren't available.")).foregroundStyle(Palette.secondary)
                    }
                }
            }
        }
        .background(Palette.background)
        .task { await load() }
    }

    private func load() async {
        loading = true
        overview = await store.loadServicesOverview()
        loading = false
    }
}
