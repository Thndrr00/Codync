import CodyncKit
import SwiftUI

/// The Services tab of Extensions (Android `ServicesSection`): the user's own instances on the
/// computer, with the address each keeps, the last update check, a way to open one inside Codync
/// (or in the browser) and to ask for a check. Editing an address stays on the computer.
struct ServicesTab: View {
    @Environment(BotStore.self) private var model
    @Environment(\.openURL) private var openURL
    @State private var catalog: ServiceCatalog?
    @State private var loading = false
    @State private var checking: String?
    @State private var error: String?
    @State private var opening: ServiceCatalog.Service?

    private var configured: [ServiceCatalog.Service] {
        catalog?.services.filter { $0.url != nil } ?? []
    }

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
                if configured.isEmpty {
                    Text(L10n.tr("No service has an address yet. Add them in Settings → Services on the computer."))
                        .font(.body)
                        .foregroundStyle(Palette.secondary)
                } else {
                    ForEach(configured) { service in
                        CardSection(service.name) {
                            ValueRow("Address") {
                                HStack(spacing: 8) {
                                    Text(service.url ?? "")
                                        .font(.callout)
                                        .foregroundStyle(Palette.secondary)
                                        .lineLimit(1)
                                        .truncationMode(.middle)
                                    Spacer(minLength: 0)
                                    if let address = service.url, localOnly(address) {
                                        Text(L10n.tr("On the computer"))
                                            .font(.caption)
                                            .foregroundStyle(Palette.tertiary)
                                    } else {
                                        Button(L10n.tr("Open")) { opening = service }
                                            .buttonStyle(SecondaryButtonStyle())
                                            .controlSize(.small)
                                        IconButton("Open in browser", systemImage: "safari") {
                                            if let url = service.url.flatMap(URL.init(string:)) { openURL(url) }
                                        }
                                    }
                                }
                            }
                            ValueRow("Updates", detail: updateText(service)) {
                                if loading && (checking == service.id || checking == "*") {
                                    Spinner()
                                } else {
                                    Button(L10n.tr("Check")) { Task { await load(check: service.id) } }
                                        .buttonStyle(SecondaryButtonStyle())
                                        .controlSize(.small)
                                        .disabled(loading)
                                }
                            }
                        }
                    }
                }
            } else if loading {
                SkeletonGrid()
            }
        }
        .task { if catalog == nil { await load(check: nil) } }
        .codyncSheet(item: $opening) { ServiceBrowser(service: $0) }
    }

    private var summary: some View {
        CardSection("Services", footer: "Your own instances, on this computer. Open one inside Codync or in the browser, or ask for its update check; the addresses stay on the computer.") {
            ValueRow("With an address") {
                Text(catalog.map { "\(configured.count)/\($0.services.count)" } ?? L10n.tr("Looking for the services…"))
                    .foregroundStyle(Palette.secondary)
            }
            HStack(spacing: 8) {
                Button(L10n.tr("Check all")) { Task { await load(check: "*") } }
                    .buttonStyle(SecondaryButtonStyle())
                    .controlSize(.small)
                    .disabled(configured.isEmpty || loading)
                Button(L10n.tr("Look again")) { Task { await load(check: nil) } }
                    .buttonStyle(SecondaryButtonStyle())
                    .controlSize(.small)
                    .disabled(loading)
                if loading { Spinner() }
            }
        }
    }

    /// A service that answers on this computer's loopback can only be opened there, not from a phone.
    private func localOnly(_ address: String) -> Bool {
        guard let host = URL(string: address)?.host?.lowercased() else { return false }
        return host == "127.0.0.1" || host == "localhost" || host == "::1" || host == "[::1]"
    }

    private func updateText(_ service: ServiceCatalog.Service) -> String {
        if let error = service.error { return error }
        let date = service.checkedAt.map {
            Date(timeIntervalSince1970: Double($0) / 1000).formatted(date: .abbreviated, time: .shortened)
        }
        let checked = date.map { " · \(L10n.tr("checked")) \($0)" } ?? ""
        if let version = service.version, let latest = service.latest {
            return service.updateAvailable
                ? "\(version) → \(latest) · \(L10n.tr("update available"))\(checked)"
                : "\(version) · \(L10n.tr("up to date"))\(checked)"
        }
        if let latest = service.latest { return "\(L10n.tr("latest release")) \(latest)\(checked)" }
        if let version = service.version { return "\(version)\(checked)" }
        if let date { return "\(L10n.tr("checked; this instance does not say its version")) · \(date)" }
        return L10n.tr("not checked yet")
    }

    private func load(check: String?) async {
        guard !loading else { return }
        loading = true
        error = nil
        checking = check
        do {
            if let check, check != "*" {
                catalog = try await model.checkService(check)
            } else if check == "*" {
                var next = try await model.services()
                for id in next.services.filter({ $0.url != nil }).map(\.id) {
                    next = try await model.checkService(id)
                }
                catalog = next
            } else {
                catalog = try await model.services()
            }
        } catch is CancellationError {
            loading = false
            checking = nil
            return
        } catch {
            self.error = error.localizedDescription
        }
        loading = false
        checking = nil
    }
}
