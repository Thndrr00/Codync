import CodyncKit
import SwiftUI

/// The OpenAI-compatible endpoint a bot's image generation goes through, and the key this computer
/// keeps. Opened from the computer's card in Computer management; the computer is the `BotStore` in
/// the environment. The key is entered on the computer itself, which is why this sheet never shows it.
public struct ImageGenerationSettings: View {
    @Environment(BotStore.self) private var store
    @State private var provider: ImageProvider?
    @State private var endpoint = ImageProvider.defaultURL
    @State private var model = ImageProvider.defaultModel
    @State private var busy = false
    @State private var error: String?
    /// False against a host whose version has no `imageProvider`: there is nothing to set up here.
    @State private var available = true
    /// The prompt gallery's sheet.
    @State private var prompts = false

    public init() {}

    public var body: some View {
        VStack(spacing: 0) {
            ModalHeader {
                HStack(spacing: 8) {
                    Image(systemName: "photo").font(.title2).accessibilityHidden(true)
                    Text(L10n.tr("Image generation"))
                }
            }
            CardForm {
                if available {
                    form
                    if supportsAudio {
                        AudioGenerationSection()
                    }
                    if supportsPrompts {
                        CardSection("Image prompts",
                                    footer: "Briefs for a picture, grouped by category. Copy one and put your subject where [subject] is.") {
                            HStack(spacing: 10) {
                                Text(L10n.tr("A gallery of ready-made briefs, with the aspect each one asks for."))
                                    .foregroundStyle(Palette.secondary)
                                Spacer(minLength: 8)
                                Button(L10n.tr("Browse prompts")) { prompts = true }
                                    .buttonStyle(SecondaryButtonStyle())
                            }
                        }
                    }
                } else {
                    CardSection(footer: "Update Codync on this computer to set up image generation from this iPhone.") {
                        Text(L10n.tr("This computer's Codync doesn't have image generation yet."))
                            .foregroundStyle(Palette.secondary)
                    }
                }
            }
        }
        .background(Palette.background)
        .task { await load() }
        .codyncSheet(isPresented: $prompts) { ImagePromptSheet() }
    }

    private var supportsAudio: Bool {
        guard let version = store.hostVersion?.version else { return false }
        return !AppVersion.isBelow(version, AudioProvider.firstHost)
    }

    private var supportsPrompts: Bool {
        guard let version = store.hostVersion?.version else { return false }
        return !AppVersion.isBelow(version, DesignPrompts.firstHost)
    }

    private var form: some View {
        CardSection("Image generation", footer: "An OpenAI-compatible images/generations endpoint, used when a bot makes a picture. The key is entered and kept on the computer; this iPhone changes the endpoint and model.") {
            HStack(spacing: 8) {
                if provider == nil && error == nil {
                    Spinner(size: 12)
                }
                Text(L10n.tr(status))
                    .foregroundStyle(configured ? Palette.text : Palette.secondary)
                Spacer(minLength: 8)
            }
            Field("Endpoint") {
                TextField(ImageProvider.defaultURL, text: $endpoint)
                    .fieldBox()
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .keyboardType(.URL)
            }
            Field("Model") {
                TextField(ImageProvider.defaultModel, text: $model)
                    .fieldBox()
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
            }
            HStack(spacing: 10) {
                Image(systemName: configured ? "key.fill" : "key")
                    .foregroundStyle(Palette.secondary)
                    .accessibilityHidden(true)
                VStack(alignment: .leading, spacing: 2) {
                    Text(L10n.tr(configured ? "Key saved" : "No key yet"))
                        .foregroundStyle(Palette.text)
                    Text(L10n.tr(configured ? "Stays on \(store.hostName)" : "Add it in Codync on that computer: Settings, then Image generation."))
                        .font(.caption)
                        .foregroundStyle(Palette.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
                Spacer(minLength: 8)
            }
            HStack(spacing: 10) {
                Button(L10n.tr(busy ? "Saving…" : "Save"), action: save)
                    .buttonStyle(.primary)
                    .disabled(busy || !canSave)
                if let error {
                    Text(error).font(.footnote).foregroundStyle(Palette.danger)
                }
            }
        }
    }

    private var configured: Bool { provider?.configured == true }

    private var canSave: Bool {
        !endpoint.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            && !model.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    private var status: String {
        guard provider != nil else { return error == nil ? "Checking…" : "Not configured" }
        return configured ? "Configured" : "Not configured"
    }

    private func load() async {
        guard let client = store.client else {
            error = "Not connected to \(store.hostName)."
            return
        }
        do {
            let answer = try await client.imageProvider()
            provider = answer
            if !answer.url.isEmpty { endpoint = answer.url }
            if !answer.model.isEmpty { model = answer.model }
        } catch let failure as HostError {
            if case .http(404, _) = failure {
                available = false
            } else {
                error = failure.errorDescription
            }
        } catch {
            self.error = error.localizedDescription
        }
    }

    private func save() {
        guard let client = store.client, canSave else { return }
        busy = true
        error = nil
        Task {
            do {
                let saved = try await client.setImageProvider(
                    url: endpoint.trimmingCharacters(in: .whitespacesAndNewlines),
                    model: model.trimmingCharacters(in: .whitespacesAndNewlines)
                )
                provider = saved
                if !saved.url.isEmpty { endpoint = saved.url }
                if !saved.model.isEmpty { model = saved.model }
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }
}
