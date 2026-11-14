import CodyncKit
import SwiftUI

/// A deck's slides across the top of its viewer: a thumbnail each, the one shown marked. Tapping one shows it.
struct ArtifactDeckRail: View {
    let slides: [ArtifactSlide]
    @Binding var index: Int

    var body: some View {
        ScrollViewReader { proxy in
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    ForEach(slides.indices, id: \.self) { at in
                        let slide = slides[at]
                        Button { index = at } label: {
                            VStack(alignment: .leading, spacing: 4) {
                                Text("\(at + 1)")
                                    .font(.caption2.weight(.semibold))
                                    .foregroundStyle(at == index ? Palette.text : Palette.secondary)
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
                        .accessibilityLabel("\(at + 1). \(slide.title)")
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
