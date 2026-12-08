import CodyncKit
import SwiftUI

/// The computer activity trail under the screen: the same bounded rows, wording and newest-first
/// order as the desktop computer panel, a page at a time.
struct ScreenActivitySheet: View {
    let botId: String?
    let client: HostClient?

    @State private var trail = ScreenActivityStore()
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Computer activity") {
                IconButton("Refresh activity", systemImage: "arrow.clockwise") {
                    Task { await load() }
                }
                .disabled(trail.loading || botId == nil)
            }
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 12) {
                    if let error = trail.error {
                        Text(error).font(.caption).foregroundStyle(Palette.danger).textSelection(.enabled)
                    }
                    if trail.loading && trail.items.isEmpty {
                        Spinner()
                    } else if trail.visible.isEmpty {
                        Text("No computer activity recorded.").foregroundStyle(Palette.secondary)
                    }
                    ForEach(trail.visible) { item in
                        Text(line(item))
                            .font(.caption)
                            .foregroundStyle(item.result == "failed" ? Palette.danger : Palette.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                            .textSelection(.enabled)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    if trail.hasMore {
                        Button("Show older activity") {
                            withAnimation(Motion.reduced(Motion.layout, reduceMotion)) { trail.showMore() }
                        }
                        .buttonStyle(.secondary)
                    }
                }
                .padding(20)
            }
        }
        .background(Palette.background)
        .presentationDetents([.medium, .large])
        .task(id: botId) { await watch() }
    }

    /// Refreshes while the sheet is open, as the desktop panel does.
    private func watch() async {
        while !Task.isCancelled {
            await load()
            do { try await Task.sleep(for: .seconds(5)) } catch { return }
        }
    }

    private func load() async {
        guard let botId, let client else { return }
        await trail.load(botId: botId, client: client)
    }

    /// Desktop's line: what ran, its bounded detail, the outcome and when.
    private func line(_ item: ComputerActivity) -> String {
        let detail = item.detail.isEmpty ? "" : " · \(item.detail)"
        return "\(item.action)\(detail) · \(item.result) · \(date(item.createdAt))"
    }

    private func date(_ milliseconds: Int64) -> String {
        Date(timeIntervalSince1970: Double(milliseconds) / 1000)
            .formatted(date: .abbreviated, time: .standard)
    }
}
