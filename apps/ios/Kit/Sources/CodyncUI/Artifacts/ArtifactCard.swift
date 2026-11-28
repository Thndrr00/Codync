import CodyncKit
import SwiftUI

/// An artifact card in the chat: the top of the artifact itself, small and still, fading into a footer with the
/// artifact symbol, its title and "Artifact". It shows the newest version, whichever card it is; tapping opens it.
struct ArtifactCard: View {
    let botId: String
    let ref: ArtifactRef
    let open: () -> Void
    @Environment(BotStore.self) private var model
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @AppStorage(ArtifactDevice.storageKey) private var deviceRaw = ArtifactDevice.none.rawValue

    static let symbol = "chart.bar.doc.horizontal"
    private static let width: CGFloat = 280
    private static let previewHeight: CGFloat = 150
    /// The artifact lays out at twice the card's size and shows at half.
    private static let scale: CGFloat = 0.5
    private static let shape = RoundedRectangle(cornerRadius: 16, style: .continuous)

    private var deck: [ArtifactSlide] {
        if let details = model.artifacts.details[ref.id] { return details.deckSlides }
        return ref.kind == .deck ? (ref.slides ?? []) : []
    }
    private var device: ArtifactDevice { ArtifactDevice(rawValue: deviceRaw) ?? .none }

    /// "Deck · 8 slides", or "Artifact": what the footer says under the title.
    private var detail: String {
        deck.isEmpty ? L10n.tr("Artifact") : "\(L10n.tr("Deck")) · \(deck.count) \(L10n.tr(deck.count == 1 ? "slide" : "slides"))"
    }

    /// The approval that shows on the card: a draft or an artifact in review; an approved one stays quiet.
    private var reviewLabel: String? {
        let approval = model.artifacts.details[ref.id]?.approval ?? ref.approval ?? .approved
        return approval == .approved ? nil : L10n.tr(approval.label)
    }

    var body: some View {
        Button(action: open) {
            VStack(spacing: 0) {
                preview
                footer
            }
            .frame(width: Self.width)
            .background(Palette.bubbleAgent, in: Self.shape)
            .clipShape(Self.shape)
            .contentShape(Self.shape)
        }
        .buttonStyle(PressScale())
        .accessibilityLabel("\(L10n.tr("Artifact")): \(model.artifacts.title(ref))")
        // Read only once the row is on screen, and again when a newer version is published.
        .onAppear { model.showArtifact(ref, botId: botId) }
        .onChange(of: model.artifacts.newest(ref.id)) { model.loadArtifact(ref.id, botId: botId) }
    }

    private var preview: some View {
        let html = model.artifacts.html[ref.id]
        return ZStack {
            if let html {
                // ponytail: one live web view per card on screen; a cached snapshot per version if scrolling stutters.
                ArtifactWebView(artifactId: ref.id, html: html, interactive: false,
                                reducedMotion: model.viewerReducedMotion)
                    .frame(width: Self.width / Self.scale, height: Self.previewHeight / Self.scale)
                    .scaleEffect(Self.scale, anchor: .topLeading)
                    .frame(width: Self.width, height: Self.previewHeight, alignment: .topLeading)
                    .allowsHitTesting(false)
                    .transition(.opacity)
            } else if model.artifacts.failures[ref.id] == nil {
                Spinner()
            } else {
                Image(systemName: Self.symbol).font(.system(size: 34)).foregroundStyle(Palette.tertiary)
            }
        }
        .frame(width: Self.width, height: Self.previewHeight)
        .clipped()
        .overlay { ArtifactDeviceChrome(device: device) }
        .mask(LinearGradient(stops: [.init(color: .black, location: 0.5), .init(color: .clear, location: 1)],
                             startPoint: .top, endPoint: .bottom))
        .animation(Motion.reduced(Motion.fade, reduceMotion), value: html?.updatedAt)
        .accessibilityHidden(true)
    }

    private var footer: some View {
        HStack(spacing: 8) {
            Image(systemName: Self.symbol)
                .font(.system(size: 15, weight: .medium))
                .foregroundStyle(Palette.secondary)
            Text(model.artifacts.title(ref))
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(Palette.text)
                .lineLimit(1)
            Spacer(minLength: 8)
            Text(([detail, reviewLabel, device == .none ? nil : device.label].compactMap { $0 }).joined(separator: " · "))
                .font(.caption)
                .foregroundStyle(Palette.secondary)
                .lineLimit(1)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 12)
    }
}
