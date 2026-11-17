import CodyncKit
import SwiftUI

/// A template's page: what the bot makes from it, how it renders, the scenario it serves and the
/// sections it produces in order. "Use template" starts a chat with it and closes Extensions.
struct TemplateSheet: View {
    let template: DesignTemplate
    let onUse: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader(template.name) {
                Button(L10n.tr("Use template"), action: onUse)
                    .buttonStyle(PrimaryButtonStyle())
                    .fixedSize()
                    .padding(.trailing, 6)
            }
            CardForm {
                CardSection {
                    Text(L10n.tr(template.description)).font(.subheadline).foregroundStyle(Palette.secondary)
                }
                CardSection("Shape") {
                    VStack(alignment: .leading, spacing: 10) {
                        ValueRow("Renders as", value: TemplateMode.label(template.mode))
                        ValueRow("Scenario", value: TemplateScenario.label(template.scenario))
                        if let aspect = template.aspect {
                            ValueRow("Frame", value: aspect)
                        }
                        if let duration = template.duration {
                            ValueRow("Length", value: "\(duration.min)–\(duration.max) \(L10n.tr("seconds"))")
                        }
                    }
                }
                CardSection("Outline", footer: "The sections the bot makes, in order.") {
                    VStack(alignment: .leading, spacing: 6) {
                        ForEach(template.outline.indices, id: \.self) { index in
                            HStack(alignment: .firstTextBaseline, spacing: 8) {
                                Text("\(index + 1).")
                                    .font(.subheadline.monospacedDigit())
                                    .foregroundStyle(Palette.tertiary)
                                Text(L10n.tr(template.outline[index])).font(.subheadline).foregroundStyle(Palette.text)
                                    .fixedSize(horizontal: false, vertical: true)
                            }
                        }
                    }
                }
            }
        }
        .background(Palette.background)
    }
}
