import CodyncKit
import SwiftUI
import WidgetKit

/// The selected computer's newest artifacts, and how many wait for the user's review. The app writes the snapshot into
/// the shared App Group; a tap opens the artifact through `codync://artifact/<id>`.
struct ArtifactsEntry: TimelineEntry {
    let date: Date
    var artifacts: [ArtifactSnapshot]
    var reviewCount: Int
    let paired: Bool
    var links: [String: URL] = [:]

    static var current: ArtifactsEntry {
        let storage = SharedStore.activeContext
        let computer = storage.lastComputerId ?? storage.artifacts.first?.computerId
        let artifacts = computer.map { id in
            storage.artifacts.filter { $0.computerId == id }.sorted { $0.updatedAt > $1.updatedAt }
        } ?? []
        let links = Dictionary(uniqueKeysWithValues: artifacts.map {
            ($0.id, storage.artifactURL(id: $0.id, computerId: $0.computerId))
        })
        return ArtifactsEntry(date: .now, artifacts: Array(artifacts.prefix(3)),
                              reviewCount: computer.flatMap { storage.artifactReviewCounts[$0] } ?? 0,
                              paired: !storage.computers.isEmpty, links: links)
    }
}

struct ArtifactsTimeline: TimelineProvider {
    func placeholder(in context: Context) -> ArtifactsEntry {
        ArtifactsEntry(date: .now, artifacts: ArtifactSnapshot.widgetPreview, reviewCount: 2, paired: true)
    }

    func getSnapshot(in context: Context, completion: @escaping (ArtifactsEntry) -> Void) {
        completion(context.isPreview ? placeholder(in: context) : .current)
    }

    /// The app writes the snapshot and reloads this widget when an artifact is published, renamed or reviewed.
    func getTimeline(in context: Context, completion: @escaping (Timeline<ArtifactsEntry>) -> Void) {
        completion(Timeline(entries: [.current], policy: .never))
    }
}

struct ArtifactsWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "CodyncArtifacts", provider: ArtifactsTimeline()) { entry in
            ArtifactsWidgetView(entry: entry)
                .deviceLanguage()
                .containerBackground(Palette.surface, for: .widget)
        }
        .configurationDisplayName("Artifacts")
        .description("The three newest artifacts of your selected computer, and what waits for review.")
        .supportedFamilies([.systemSmall, .systemMedium, .systemLarge])
    }
}

struct ArtifactsWidgetView: View {
    let entry: ArtifactsEntry
    @Environment(\.widgetFamily) private var family

    private var shown: [ArtifactSnapshot] { Array(entry.artifacts.prefix(3)) }

    var body: some View {
        if !entry.paired {
            empty("Open Codync to pair with your computer.")
        } else if shown.isEmpty {
            VStack(alignment: .leading, spacing: 6) {
                header
                Spacer(minLength: 0)
                Text(L10n.tr("No artifacts yet. Ones your bots publish show here."))
                    .font(.caption)
                    .foregroundStyle(Palette.secondary)
                Spacer(minLength: 0)
                reviewLine
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
        } else {
            VStack(alignment: .leading, spacing: 0) {
                header
                Spacer(minLength: 8)
                VStack(alignment: .leading, spacing: family == .systemLarge ? 12 : 9) {
                    ForEach(shown) { artifact in
                        Link(destination: entry.links[artifact.id] ?? AppEnvironment.current.link("computers")) {
                            row(artifact)
                        }
                        .buttonStyle(.plain)
                    }
                }
                Spacer(minLength: 6)
                reviewLine
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
        }
    }

    private var header: some View {
        HStack(spacing: 6) {
            Text("Artifacts")
                .font(.caption.weight(.medium))
                .foregroundStyle(Palette.text)
            Spacer(minLength: 0)
            Image(systemName: "chart.bar.doc.horizontal")
                .font(.caption2)
                .foregroundStyle(Palette.secondary)
        }
    }

    private func row(_ artifact: ArtifactSnapshot) -> some View {
        HStack(alignment: .top, spacing: 7) {
            Image(systemName: artifact.needsReview ? "circle.dashed" : "doc.text")
                .font(.caption2)
                .foregroundStyle(artifact.needsReview ? Palette.accent : Palette.tertiary)
                .padding(.top, 2)
            VStack(alignment: .leading, spacing: 2) {
                Text(artifact.title)
                    .font(.caption.weight(.medium))
                    .foregroundStyle(Palette.text)
                    .lineLimit(2)
                HStack(spacing: 4) {
                    Text(artifact.date.formatted(.relative(presentation: .named)))
                    if artifact.needsReview {
                        Text("·")
                        Text(L10n.tr(artifact.approval.label))
                    }
                }
                .font(.caption2)
                .foregroundStyle(Palette.tertiary)
                .lineLimit(1)
            }
            Spacer(minLength: 0)
        }
        .contentShape(Rectangle())
    }

    @ViewBuilder private var reviewLine: some View {
        HStack(spacing: 4) {
            Image(systemName: entry.reviewCount > 0 ? "eye" : "checkmark.circle")
            Text(entry.reviewCount > 0
                 ? "\(entry.reviewCount) " + L10n.tr("waiting for review")
                 : L10n.tr("All reviewed"))
        }
        .font(.caption2.weight(entry.reviewCount > 0 ? .medium : .regular))
        .foregroundStyle(entry.reviewCount > 0 ? Palette.accent : Palette.tertiary)
        .lineLimit(1)
    }

    private func empty(_ text: String) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Image(systemName: "chart.bar.doc.horizontal")
                .font(.title3)
                .foregroundStyle(Palette.secondary)
            Spacer(minLength: 0)
            Text(L10n.tr(text))
                .font(.caption)
                .foregroundStyle(Palette.secondary)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
    }
}

private extension ArtifactSnapshot {
    /// Sample rows for the widget gallery; no account or computer is involved.
    static var widgetPreview: [ArtifactSnapshot] {
        let now = Int64(Date.now.timeIntervalSince1970 * 1000)
        return [
            ArtifactSnapshot(computerId: "preview", id: "preview-pricing", botId: "preview-review",
                             title: "Pricing page", updatedAt: now - 12 * 60_000, approval: .inReview),
            ArtifactSnapshot(computerId: "preview", id: "preview-launch", botId: "preview-review",
                             title: "Launch deck", updatedAt: now - 86 * 60_000, approval: .draft),
            ArtifactSnapshot(computerId: "preview", id: "preview-docs", botId: "preview-docs",
                             title: "Docs refresh", updatedAt: now - 5 * 3_600_000, approval: .approved),
        ]
    }
}
