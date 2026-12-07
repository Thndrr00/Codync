import CodyncKit
import Foundation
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
    /// How many of a Check-all batch have answered, for the progress in its row.
    @State private var checked = 0
    @State private var error: String?
    @State private var opening: ServiceCatalog.Service?
    @State private var query = ""

    private var configured: [ServiceCatalog.Service] {
        catalog?.services.filter { $0.url != nil } ?? []
    }

    /// Rows worth showing: one with an address, or one this computer knows by default, most in need first.
    private var listed: [ServiceCatalog.Service] {
        let rows = catalog?.services.filter { $0.url != nil || $0.defaultUrl != nil } ?? []
        // The sort is not stable on its own, so the catalog's order comes in as the tie-breaker.
        return rows.enumerated()
            .sorted { lhs, rhs in
                let (a, b) = (need(lhs.element), need(rhs.element))
                return a == b ? lhs.offset < rhs.offset : a < b
            }
            .map(\.element)
    }

    /// 0: a newer release; 1: a failed check; 2: an address; 3: only the default the computer knows.
    private func need(_ service: ServiceCatalog.Service) -> Int {
        if service.updateAvailable { return 0 }
        if service.error != nil { return 1 }
        return service.url != nil ? 2 : 3
    }

    private var shown: [ServiceCatalog.Service] {
        guard !query.isEmpty else { return listed }
        return listed.filter {
            $0.name.localizedCaseInsensitiveContains(query)
                || ($0.url ?? $0.defaultUrl ?? "").localizedCaseInsensitiveContains(query)
        }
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
                if listed.isEmpty {
                    Text(L10n.tr("No service has an address yet. Add them in Settings → Services on the computer."))
                        .font(.body)
                        .foregroundStyle(Palette.secondary)
                } else {
                    SearchField("Search services", text: $query)
                    if shown.isEmpty {
                        Text(L10n.tr("Nothing matches “{query}”.").replacingOccurrences(of: "{query}", with: query))
                            .font(.body)
                            .foregroundStyle(Palette.secondary)
                    }
                    ForEach(shown) { service in
                        CardSection(service.name) {
                            ValueRow("Address") {
                                HStack(spacing: 8) {
                                    // A default address is a placeholder until the service uses it.
                                    Text(ServiceAddress.displayHost(service.url ?? service.defaultUrl)
                                         ?? service.url ?? service.defaultUrl ?? "")
                                        .font(.callout)
                                        .foregroundStyle(service.url == nil ? Palette.tertiary : Palette.secondary)
                                        .lineLimit(1)
                                        .truncationMode(.middle)
                                    Spacer(minLength: 0)
                                    // A service the phone cannot reach from here, or one still on its default.
                                    if let address = service.url ?? service.defaultUrl,
                                       ServiceAddress.isLoopback(address) {
                                        Text(L10n.tr("On the computer"))
                                            .font(.caption)
                                            .foregroundStyle(Palette.tertiary)
                                    } else if let address = service.url ?? service.defaultUrl,
                                              let target = URL(string: address) {
                                        if service.url == nil {
                                            Text(L10n.tr("Default"))
                                                .font(.caption)
                                                .foregroundStyle(Palette.tertiary)
                                        }
                                        Button(L10n.tr("Open")) { opening = service }
                                            .buttonStyle(SecondaryButtonStyle())
                                            .controlSize(.small)
                                        IconButton("Open in browser", systemImage: "safari") { openURL(target) }
                                    }
                                }
                            }
                            ValueRow("Updates", detail: updateText(service)) {
                                if service.url == nil {
                                    EmptyView()
                                } else if loading && (checking == service.id || checking == "*") {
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
        let updates = listed.filter { $0.updateAvailable }.count
        let failures = listed.filter { $0.error != nil }.count
        return CardSection("Services", footer: "Your own instances, on this computer. Open one inside Codync or in the browser, or ask for its update check; the addresses stay on the computer.") {
            ValueRow("With an address") {
                HStack(spacing: 8) {
                    if updates > 0 {
                        Text(updates == 1 ? L10n.tr("1 update") : L10n.tr("{n} updates").replacingOccurrences(of: "{n}", with: String(updates)))
                            .font(.caption)
                            .foregroundStyle(Palette.attention)
                    }
                    if failures > 0 {
                        Text(failures == 1 ? L10n.tr("1 failed check") : L10n.tr("{n} failed checks").replacingOccurrences(of: "{n}", with: String(failures)))
                            .font(.caption)
                            .foregroundStyle(Palette.danger)
                    }
                    Text(catalog.map { "\(configured.count)/\($0.services.count)" } ?? L10n.tr("Looking for the services…"))
                        .foregroundStyle(Palette.secondary)
                }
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
                if loading {
                    Spinner()
                    if checking == "*" {
                        Text(L10n.tr("Checking {done} of {all}…")
                            .replacingOccurrences(of: "{done}", with: String(checked))
                            .replacingOccurrences(of: "{all}", with: String(configured.count)))
                            .font(.caption)
                            .foregroundStyle(Palette.tertiary)
                    }
                }
            }
        }
    }

    private func updateText(_ service: ServiceCatalog.Service) -> String {
        if let error = service.error { return error }
        let stamp = service.checkedAt.map { millis in
            let date = Date(timeIntervalSince1970: Double(millis) / 1000)
            let formatter = RelativeDateTimeFormatter()
            formatter.dateTimeStyle = .named
            formatter.unitsStyle = .abbreviated
            let absolute = date.formatted(date: .abbreviated, time: .shortened)
            return "\(absolute) · \(formatter.localizedString(for: date, relativeTo: .now))"
        }
        let checked = stamp.map { " · \(L10n.tr("checked")) \($0)" } ?? ""
        if let version = service.version, let latest = service.latest {
            return service.updateAvailable
                ? "\(version) → \(latest) · \(L10n.tr("update available"))\(checked)"
                : "\(version) · \(L10n.tr("up to date"))\(checked)"
        }
        if let latest = service.latest { return "\(L10n.tr("latest release")) \(latest)\(checked)" }
        if let version = service.version { return "\(version)\(checked)" }
        if let stamp { return "\(L10n.tr("checked; this instance does not say its version")) · \(stamp)" }
        return L10n.tr("not checked yet")
    }

    private func load(check: String?) async {
        guard !loading else { return }
        loading = true
        error = nil
        checking = check
        checked = 0
        do {
            if let check, check != "*" {
                catalog = try await model.checkService(check)
            } else if check == "*" {
                var next = try await model.services()
                for id in next.services.filter({ $0.url != nil }).map(\.id) {
                    next = try await model.checkService(id)
                    checked += 1
                    catalog = next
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
        checked = 0
    }
}
