import CodyncKit
import SwiftUI

/// A deck's slides across the top of its viewer: a thumbnail each, the one shown marked, and a check on the slides
/// the user approved (`setSlideApproval`). Tapping one shows it.
struct ArtifactDeckRail: View {
    let slides: [ArtifactSlide]
    @Binding var index: Int
    /// Whether the slide at a position (0-based) is approved; nil from an older host, which shows no check.
    var approved: ((Int) -> Bool)?

    var body: some View {
        ScrollViewReader { proxy in
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    ForEach(slides.indices, id: \.self) { at in
                        let slide = slides[at]
                        let checked = approved?(at) ?? false
                        Button { index = at } label: {
                            VStack(alignment: .leading, spacing: 4) {
                                HStack(spacing: 3) {
                                    Text("\(at + 1)")
                                        .font(.caption2.weight(.semibold))
                                        .foregroundStyle(at == index ? Palette.text : Palette.secondary)
                                    if checked {
                                        Image(systemName: "checkmark")
                                            .font(.system(size: 8, weight: .bold))
                                            .foregroundStyle(Palette.text)
                                    }
                                }
                                Text(slide.title)
                                    .font(.caption2)
                                    .foregroundStyle(at == index ? Palette.text : Palette.secondary)
                                    .lineLimit(2)
                                    .multilineTextAlignment(.leading)
                                    .frame(maxWidth: .infinity, alignment: .leading)
                            }
                            .padding(8)
                            .frame(width: 108, height: 62, alignment: .topLeading)
                            .background(Palette.surface, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                            .overlay {
                                RoundedRectangle(cornerRadius: 10, style: .continuous)
                                    .strokeBorder(at == index ? Palette.text : Palette.border)
                            }
                        }
                        .buttonStyle(PressScale())
                        .id(at)
                        .accessibilityLabel("\(at + 1). \(slide.title)\(checked ? " · \(L10n.tr("Approved"))" : "")")
                        .accessibilityAddTraits(at == index ? [.isSelected] : [])
                    }
                }
                .padding(.horizontal, 16)
            }
            .onChange(of: index) { proxy.scrollTo(index, anchor: .center) }
        }
        .padding(.vertical, 8)
        .background(Palette.background)
    }
}

/// The slide shown's place in its deck's review, under the notes: approving it is `setSlideApproval`, and the deck
/// is approved once every slide is.
struct ArtifactDeckApproval: View {
    let approved: Bool
    let busy: Bool
    let approve: () -> Void

    var body: some View {
        HStack(spacing: 10) {
            Text(approved ? L10n.tr("This slide is approved.") : L10n.tr("This slide still needs your look."))
                .font(.caption)
                .foregroundStyle(approved ? Palette.secondary : Palette.text)
                .frame(maxWidth: .infinity, alignment: .leading)
            Button(approved ? L10n.tr("Approved") : busy ? L10n.tr("Approving…") : L10n.tr("Approve slide"), action: approve)
                .buttonStyle(.secondary)
                .disabled(approved || busy)
        }
        .padding(.horizontal, 18)
        .padding(.vertical, 8)
        .background(Palette.surface)
        .overlay(alignment: .top) {
            Rectangle().fill(Palette.border).frame(height: 0.5)
        }
        .accessibilityElement(children: .combine)
        .accessibilityLabel(L10n.tr("Slide approval"))
    }
}

/// The speaker notes of the slide shown, under it; nothing when the slide has none.
struct ArtifactDeckNotes: View {
    let slide: ArtifactSlide?

    var body: some View {
        if let notes = slide?.notes, !notes.isEmpty {
            ScrollView {
                Text(notes)
                    .font(.caption)
                    .foregroundStyle(Palette.secondary)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal, 18)
                    .padding(.vertical, 10)
            }
            .frame(maxHeight: 92)
            .background(Palette.surface)
            .overlay(alignment: .top) {
                Rectangle().fill(Palette.border).frame(height: 0.5)
            }
            .accessibilityLabel(L10n.tr("Speaker notes"))
        }
    }
}
