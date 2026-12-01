import CodyncKit
import SwiftUI

public struct PrivacyDataMapView: View {
    @Environment(BotStore.self) private var store
    @State private var data: PrivacyDataMap?
    @State private var error: String?
    @State private var loading = true
    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader { Text(L10n.tr("Data and privacy")) } trailing: {
                IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await load() } }
            }
            CardForm {
                if loading {
                    CardSection { Spinner() }
                } else if let error {
                    CardSection {
                        Text(error).foregroundStyle(Palette.danger)
                        Button(L10n.tr("Try again")) { Task { await load() } }.buttonStyle(.secondary)
                    }
                } else if let data {
                    if data.entries.isEmpty {
                        CardSection { Text(L10n.tr("No data categories reported by this computer.")) }
                    }
                    ForEach(data.entries) { entry in
                        CardSection(entry.title) {
                            Text(L10n.tr("Stored") + ": " + L10n.tr(entry.location))
                            Text(L10n.tr("Kept") + ": " + L10n.tr(entry.retention))
                            Text(L10n.tr("Leaves the computer") + ": " + L10n.tr(entry.egress))
                            if let url = URL(string: entry.manageUrl) {
                                Link(L10n.tr("Export or remove this data"), destination: url)
                            }
                        }
                    }
                    if let url = URL(string: data.policyUrl) {
                        CardSection { Link(L10n.tr("Privacy policy"), destination: url) }
                    }
                }
            }
        }.background(Palette.background).task { await load() }
    }

    private func load() async {
        loading = true
        error = nil
        do { data = try await store.privacyDataMap() }
        catch is CancellationError { }
        catch { self.error = error.localizedDescription }
        loading = false
    }
}
