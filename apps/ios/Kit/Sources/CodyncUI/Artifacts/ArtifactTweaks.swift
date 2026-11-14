import CodyncKit
import Foundation
import SwiftUI

/// A value a tweak holds: a slider's number, a choice's text, or a switch's flag.
enum ArtifactTweakValue: Hashable, Sendable {
    case number(Double)
    case text(String)
    case flag(Bool)

    var number: Double? {
        if case .number(let value) = self { value } else { nil }
    }

    var text: String? {
        if case .text(let value) = self { value } else { nil }
    }

    var flag: Bool? {
        if case .flag(let value) = self { value } else { nil }
    }

    /// The value as JSON writes it, for `window.postMessage`.
    var json: Any {
        switch self {
        case .number(let value): value
        case .text(let value): value
        case .flag(let value): value
        }
    }
}

extension ArtifactTweakValue: Codable {
    init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if let flag = try? container.decode(Bool.self) {
            self = .flag(flag)
        } else if let number = try? container.decode(Double.self) {
            self = .number(number)
        } else {
            self = .text(try container.decode(String.self))
        }
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        switch self {
        case .number(let value): try container.encode(value)
        case .text(let value): try container.encode(value)
        case .flag(let value): try container.encode(value)
        }
    }
}

/// One live control an artifact offers (`window.codyncTweaks`): the viewer draws it, and each change goes back into the
/// artifact as `{type: "codync:tweak", id, value}` without a reload.
struct ArtifactTweak: Identifiable, Hashable, Sendable {
    enum Kind: String, Codable, Sendable {
        case range
        case select
        case toggle
    }

    var id: String
    var label: String
    var kind: Kind
    var value: ArtifactTweakValue
    var min: Double?
    var max: Double?
    var step: Double?
    var options: [String]

    var lower: Double { min ?? 0 }
    var upper: Double { max ?? 100 }
    var increment: Double {
        if let step, step > 0 { return step }
        let span = upper - lower
        return span > 0 ? span / 100 : 1
    }
}

extension ArtifactTweak: Decodable {
    private enum CodingKeys: String, CodingKey {
        case id, label, type, value, min, max, step, options
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        id = try container.decode(String.self, forKey: .id)
        guard !id.isEmpty else { throw DecodingError.dataCorruptedError(forKey: .id, in: container, debugDescription: "no id") }
        label = try container.decodeIfPresent(String.self, forKey: .label) ?? id
        kind = try container.decodeIfPresent(Kind.self, forKey: .type) ?? .toggle
        min = try container.decodeIfPresent(Double.self, forKey: .min)
        max = try container.decodeIfPresent(Double.self, forKey: .max)
        step = try container.decodeIfPresent(Double.self, forKey: .step)
        options = (try container.decodeIfPresent([String].self, forKey: .options) ?? []).filter { !$0.isEmpty }
        let raw = try container.decode(ArtifactTweakValue.self, forKey: .value)
        switch kind {
        case .range: value = .number(raw.number ?? lower)
        case .select: value = .text(raw.text.flatMap { options.isEmpty || options.contains($0) ? $0 : nil } ?? options.first ?? "")
        case .toggle: value = .flag(raw.flag ?? false)
        }
    }

    /// The manifest an artifact announced (`[{id, label, type, value}]`), skipping entries that aren't tweaks.
    static func list(from json: String) -> [ArtifactTweak] {
        guard json != "null", let data = json.data(using: .utf8),
              let object = try? JSONSerialization.jsonObject(with: data),
              let items = object as? [[String: Any]] else { return [] }
        let decoder = JSONDecoder()
        var seen = Set<String>()
        return items.compactMap { item in
            guard let itemData = try? JSONSerialization.data(withJSONObject: item),
                  let tweak = try? decoder.decode(ArtifactTweak.self, from: itemData),
                  seen.insert(tweak.id).inserted else { return nil }
            return tweak
        }
    }
}

/// A compact panel of an artifact's tweaks over its lower edge: range, select and toggle rows, each posting its change.
struct ArtifactTweaksPanel: View {
    @Binding var tweaks: [ArtifactTweak]
    let onChange: (ArtifactTweak, ArtifactTweakValue) -> Void
    @State private var open = true

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 6) {
                Button {
                    withAnimation(Motion.morph) { open.toggle() }
                } label: {
                    HStack(spacing: 6) {
                        Image(systemName: "slider.horizontal.3").font(.caption.weight(.medium))
                        Text(L10n.tr("Tweaks")).font(.caption.weight(.semibold))
                        Spacer(minLength: 0)
                        Image(systemName: open ? "chevron.down" : "chevron.up").font(.caption2.weight(.semibold))
                    }
                    .foregroundStyle(Palette.secondary)
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(L10n.tr(open ? "Hide tweaks" : "Show tweaks"))
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            if open {
                ScrollView {
                    VStack(spacing: 10) {
                        ForEach(tweaks) { tweak in row(tweak) }
                    }
                    .padding(.horizontal, 12)
                    .padding(.bottom, 12)
                }
                .scrollIndicators(.hidden)
            }
        }
        .frame(maxHeight: open ? 220 : nil, alignment: .top)
        .background(Palette.surface, in: RoundedRectangle(cornerRadius: 14, style: .continuous))
        .shadow(color: .black.opacity(0.16), radius: 18, y: 6)
        .padding(14)
    }

    @ViewBuilder private func row(_ tweak: ArtifactTweak) -> some View {
        switch tweak.kind {
        case .range:
            VStack(spacing: 2) {
                HStack(spacing: 8) {
                    Text(tweak.label).font(.caption).foregroundStyle(Palette.secondary).lineLimit(1)
                    Spacer(minLength: 0)
                    Text(format(tweak.value.number ?? tweak.lower)).font(.caption2.monospacedDigit()).foregroundStyle(Palette.tertiary)
                }
                Slider(value: numberBinding(tweak), in: Swift.min(tweak.lower, tweak.upper)...Swift.max(tweak.upper, tweak.lower + 1),
                       step: tweak.increment)
                    .tint(Palette.accentFill)
                    .accessibilityLabel(tweak.label)
            }
        case .select:
            HStack(spacing: 8) {
                Text(tweak.label).font(.caption).foregroundStyle(Palette.secondary).lineLimit(1)
                Spacer(minLength: 0)
                ChoicePicker(selection: textBinding(tweak), options: tweak.options.map { (id: $0, label: $0) })
            }
        case .toggle:
            Toggle(isOn: flagBinding(tweak)) {
                Text(tweak.label).font(.caption).foregroundStyle(Palette.text)
            }
            .toggleStyle(.codync)
        }
    }

    private func numberBinding(_ tweak: ArtifactTweak) -> Binding<Double> {
        Binding(get: { tweak.value.number ?? tweak.lower }, set: { onChange(tweak, .number($0)) })
    }

    private func textBinding(_ tweak: ArtifactTweak) -> Binding<String> {
        Binding(get: { tweak.value.text ?? "" }, set: { onChange(tweak, .text($0)) })
    }

    private func flagBinding(_ tweak: ArtifactTweak) -> Binding<Bool> {
        Binding(get: { tweak.value.flag ?? false }, set: { onChange(tweak, .flag($0)) })
    }

    private func format(_ value: Double) -> String {
        value.rounded() == value ? String(Int(value)) : String(format: "%.2f", value)
    }
}
