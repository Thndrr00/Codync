import CodyncKit
import SwiftUI

/// The image prompt catalog in its own sheet, grouped by category: the aspect and the whole brief.
/// Tapping one copies the text and closes; nothing is generated here.
struct ImagePromptSheet: View {
    @Environment(BotStore.self) private var model
    @Environment(\.dismissModal) private var dismiss
    @State private var catalog: DesignPromptCatalog?
    @State private var error: String?

    var body: some View {
        VStack(spacing: 0) {
            ModalHeader("Image prompts")
            CardForm {
                if let catalog {
                    if groups(catalog).isEmpty {
                        CardSection {
                            Text(L10n.tr("The catalog is empty.")).foregroundStyle(Palette.secondary)
                        }
                    }
                    ForEach(groups(catalog), id: \.0) { category, prompts in
                        CardSection(DesignPrompts.label(category)) {
                            ForEach(prompts) { prompt in
                                Button {
                                    Pasteboard.copy(prompt.prompt)
                                    dismiss()
                                } label: {
                                    VStack(alignment: .leading, spacing: 6) {
                                        HStack(spacing: 8) {
                                            Text(prompt.name).font(.body.weight(.medium)).foregroundStyle(Palette.text)
                                            Text(prompt.aspect).font(.caption).foregroundStyle(Palette.tertiary)
                                            Spacer(minLength: 8)
                                            Image(systemName: "doc.on.doc").font(.caption).foregroundStyle(Palette.secondary)
                                        }
                                        Text(prompt.prompt)
                                            .font(.subheadline)
                                            .foregroundStyle(Palette.secondary)
                                            .multilineTextAlignment(.leading)
                                            .fixedSize(horizontal: false, vertical: true)
                                    }
                                    .frame(maxWidth: .infinity, alignment: .leading)
                                    .contentShape(Rectangle())
                                }
                                .buttonStyle(.plain)
                                .accessibilityHint(L10n.tr("Copies this prompt"))
                            }
                        }
                    }
                } else if let error {
                    CardSection { Text(L10n.tr(error)).foregroundStyle(Palette.danger) }
                } else {
                    CardSection {
                        HStack(spacing: 8) {
                            Spinner(size: 12)
                            Text(L10n.tr("Reading the catalog…")).foregroundStyle(Palette.secondary)
                        }
                    }
                }
            }
        }
        .background(Palette.background)
        .task { await load() }
    }

    private func load() async {
        guard let client = model.client else {
            error = "Not connected to \(model.hostName)."
            return
        }
        do {
            catalog = try await client.designPrompts()
        } catch {
            self.error = error.localizedDescription
        }
    }

    /// The catalog by category, in the host's order, empty categories left out.
    private func groups(_ catalog: DesignPromptCatalog) -> [(String, [DesignPrompt])] {
        catalog.categories.compactMap { category in
            let prompts = catalog.prompts.filter { $0.category == category }
            return prompts.isEmpty ? nil : (category, prompts)
        }
    }
}
