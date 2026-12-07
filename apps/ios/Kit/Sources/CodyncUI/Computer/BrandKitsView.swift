import CodyncKit
import SwiftUI

/// The brand kits this computer keeps (`brandKits`), read-only: logos, fonts, colors and the rules
/// each kit teaches. Opened from the computer's card in Computer management; the desktop edits a
/// kit and applies it to bots.
public struct BrandKitsView: View {
    @Environment(BotStore.self) private var store
    @State private var kits: [BrandKit] = []
    @State private var loading = true
    @State private var error: String?

    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader {
                HStack(spacing: 8) {
                    Image(systemName: "paintpalette").font(.title2).accessibilityHidden(true)
                    Text(L10n.tr("Brand kits"))
                }
            } trailing: {
                IconButton("Refresh", systemImage: "arrow.clockwise") { Task { await load() } }
                    .accessibilityHint(L10n.tr("Reads this computer's brand kits again."))
            }
            CardForm {
                if loading {
                    CardSection {
                        HStack(spacing: 10) {
                            Spinner()
                            Text(L10n.tr("Reading this computer's brand kits…")).foregroundStyle(Palette.secondary)
                        }
                    }
                } else if let error {
                    CardSection(footer: error) {
                        Text(L10n.tr("The brand kits aren't available.")).foregroundStyle(Palette.secondary)
                    }
                } else if kits.isEmpty {
                    CardSection(footer: "A kit keeps logos, fonts, colors and rules together and generates tokens.css and DESIGN.md.") {
                        Text(L10n.tr("No brand kit yet.")).foregroundStyle(Palette.secondary)
                    }
                } else {
                    ForEach(kits) { kit in
                        card(kit)
                    }
                    CardSection(footer: "Editing a kit and applying it to bots stay in Settings → Brand kits on the computer.") {
                        Text(L10n.tr("Read-only from this device.")).foregroundStyle(Palette.secondary)
                    }
                }
            }
        }
        .background(Palette.background)
        .task { await load() }
    }

    private func card(_ kit: BrandKit) -> some View {
        CardSection(kit.name, footer: kit.description.isEmpty ? nil : kit.description) {
            HStack(spacing: 8) {
                ForEach(Array([kit.swatch.background, kit.swatch.surface, kit.swatch.text, kit.swatch.accent].enumerated()), id: \.offset) { item in
                    Circle()
                        .fill(color(item.element))
                        .frame(width: 22, height: 22)
                        .overlay(Circle().strokeBorder(Palette.border))
                }
                Text(L10n.tr("Palette")).font(.caption).foregroundStyle(Palette.secondary)
            }
            .padding(.vertical, 4)
            ValueRow("Base", value: kit.base)
            ValueRow("Followed by", value: kit.botsLine)
            ValueRow("Logos", value: kit.logosLine)
            ForEach(kit.logos.prefix(3)) { logo in
                ValueRow(logo.kindLabel, value: logo.url)
            }
            ValueRow("Fonts", value: kit.fontsLine)
            ForEach(kit.fonts) { font in
                ValueRow(font.family, detail: font.detail, value: font.role)
            }
            if !kit.rules.isEmpty {
                Text(L10n.tr("Rules"))
                    .font(.headline)
                    .foregroundStyle(Palette.secondary)
                    .accessibilityAddTraits(.isHeader)
                    .padding(.top, 6)
                ForEach(Array(kit.rules.enumerated()), id: \.offset) { _, rule in
                    Text("• \(rule)")
                        .font(.callout)
                        .foregroundStyle(Palette.text)
                        .fixedSize(horizontal: false, vertical: true)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
        }
    }

    private func load() async {
        loading = true
        error = nil
        if let loaded = await store.loadBrandKits() {
            kits = loaded
        } else {
            kits = []
            error = "The brand kits aren't available from this computer yet."
        }
        loading = false
    }

    /// The color a kit's swatch names, or the secondary text color when a host sends something odd.
    private func color(_ hex: String) -> Color {
        var value = hex.trimmingCharacters(in: .whitespacesAndNewlines)
        if value.hasPrefix("#") { value.removeFirst() }
        guard value.count == 6, let number = UInt32(value, radix: 16) else {
            guard value.count == 3, let short = UInt32(value, radix: 16) else { return Palette.secondary }
            let r = UInt32((short >> 8) & 0xF) * 17
            let g = UInt32((short >> 4) & 0xF) * 17
            let b = UInt32(short & 0xF) * 17
            return Color(red: Double(r) / 255, green: Double(g) / 255, blue: Double(b) / 255)
        }
        return Color(
            red: Double((number >> 16) & 0xFF) / 255,
            green: Double((number >> 8) & 0xFF) / 255,
            blue: Double(number & 0xFF) / 255
        )
    }
}
