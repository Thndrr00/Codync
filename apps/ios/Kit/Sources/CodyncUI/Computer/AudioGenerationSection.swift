import CodyncKit
import SwiftUI

/// The OpenAI-compatible `audio/speech` endpoint a bot's `generate_audio` goes through. Anything
/// left empty falls back to the image provider above; the key lives on the computer, never here.
struct AudioGenerationSection: View {
    @Environment(BotStore.self) private var store
    @State private var provider: AudioProvider?
    @State private var endpoint = AudioProvider.defaultURL
    @State private var model = AudioProvider.defaultModel
    @State private var voice = AudioProvider.defaultVoice
    @State private var busy = false
    @State private var error: String?

    var body: some View {
        CardSection(
            "Audio generation",
            footer: "An OpenAI-compatible audio/speech endpoint, used when a bot speaks text. Anything left empty here comes from the image provider above. The key is entered and kept on the computer."
        ) {
            HStack(spacing: 8) {
                if provider == nil && error == nil { Spinner(size: 12) }
                Text(L10n.tr(status)).foregroundStyle(configured ? Palette.text : Palette.secondary)
                Spacer(minLength: 8)
            }
            Field("Endpoint") {
                TextField(AudioProvider.defaultURL, text: $endpoint)
                    .fieldBox()
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .keyboardType(.URL)
            }
            Field("Model") {
                TextField(AudioProvider.defaultModel, text: $model)
                    .fieldBox()
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
            }
            Field("Voice") {
                TextField(AudioProvider.defaultVoice, text: $voice)
                    .fieldBox()
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
            }
            HStack(spacing: 10) {
                Image(systemName: configured ? "key.fill" : "key")
                    .foregroundStyle(Palette.secondary)
                    .accessibilityHidden(true)
                VStack(alignment: .leading, spacing: 2) {
                    Text(L10n.tr(configured ? "Key saved" : "No key yet")).foregroundStyle(Palette.text)
                    Text(L10n.tr(configured
                                 ? "Stays on \(store.hostName)"
                                 : "Add it in Codync on that computer: Settings, then Image generation."))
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
                if let error { Text(error).font(.footnote).foregroundStyle(Palette.danger) }
            }
        }
        .task { await load() }
    }

    private var configured: Bool { provider?.configured == true }
    private var canSave: Bool {
        !endpoint.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            && !model.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            && !voice.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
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
            let answer = try await client.audioProvider()
            provider = answer
            if !answer.url.isEmpty { endpoint = answer.url }
            if !answer.model.isEmpty { model = answer.model }
            if !answer.voice.isEmpty { voice = answer.voice }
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
                let saved = try await client.setAudioProvider(
                    url: endpoint.trimmingCharacters(in: .whitespacesAndNewlines),
                    model: model.trimmingCharacters(in: .whitespacesAndNewlines),
                    voice: voice.trimmingCharacters(in: .whitespacesAndNewlines)
                )
                provider = saved
                if !saved.url.isEmpty { endpoint = saved.url }
                if !saved.model.isEmpty { model = saved.model }
                if !saved.voice.isEmpty { voice = saved.voice }
            } catch {
                self.error = error.localizedDescription
            }
            busy = false
        }
    }
}
