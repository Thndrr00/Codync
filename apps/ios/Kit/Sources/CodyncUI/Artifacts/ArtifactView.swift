import CodyncKit
import SwiftUI
import UIKit
import WebKit

/// An artifact to open: its bot and id, and the title to show until its details arrive.
struct ArtifactTarget: Identifiable, Equatable {
    let botId: String
    let id: String
    let title: String
}

/// A temporary `<title>.html` for the share sheet.
struct ArtifactFile: Identifiable {
    let url: URL
    var id: URL { url }
}

extension View {
    /// The share sheet for an artifact's `<title>.html` while `file` is set; the temporary copy goes when it closes.
    func artifactShareSheet(_ file: Binding<ArtifactFile?>) -> some View { modifier(ArtifactShareSheet(file: file)) }
}

private struct ArtifactShareSheet: ViewModifier {
    @Binding var file: ArtifactFile?
    @Environment(BotStore.self) private var model

    func body(content: Content) -> some View {
        content.codyncSheet(item: $file) { shared in
            FileExportSheet(url: shared.url) {
                file = nil
                model.removeArtifactFile(shared.url)
            }
        }
    }
}

/// An artifact full size, in a web view of its own: close, the title (tap to rename) and share on top, and a box at the
/// bottom for messages about the artifact, which go to the bot as replies to its card. The viewer stays open, and a
/// version the bot publishes meanwhile replaces the one shown.
struct ArtifactView: View {
    let target: ArtifactTarget
    @Environment(BotStore.self) private var model
    @Environment(\.dismissModal) private var dismiss
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var renaming: Artifact?
    @State private var sharing: ArtifactFile?
    @State private var shareError: String?
    @State private var viewerError: String?
    @State private var versions: Artifact?
    @State private var publicLink: Artifact?
    @State private var watermarking: Artifact?
    @State private var watermarkText = ""
    @State private var comments = false
    @State private var tweaks: [ArtifactTweak] = []
    @State private var deleting: Artifact?
    @State private var slideIndex = 0
    @State private var approvingSlide = false
    @State private var presenting = false
    /// The artifact's web view, for the ink overlay's snapshot.
    @State private var webView: WKWebView?
    @State private var inking = false
    @State private var inkBackground: UIImage?
    /// Another artifact opened from a `codync://artifact/<id>` link inside this one.
    @State private var linked: ArtifactTarget?
    @AppStorage(ArtifactDevice.storageKey) private var deviceRaw = ArtifactDevice.none.rawValue

    private var botId: String { target.botId }
    private var artifact: Artifact? { model.artifacts.details[target.id] }
    private var title: String { artifact?.title ?? target.title }
    private var slides: [ArtifactSlide] { artifact?.deckSlides ?? [] }
    private var device: ArtifactDevice { ArtifactDevice(rawValue: deviceRaw) ?? .none }

    var body: some View {
        VStack(spacing: 0) {
            if !presenting {
                // The sheet's grabber takes taps in its top ~30 pt, so the centred title (tap to rename) sits below them.
                header.padding(.top, 16)
            }
            content
        }
        .safeAreaInset(edge: .bottom) {
            VStack(spacing: 6) {
                if let viewerError {
                    Text(viewerError)
                        .font(.caption)
                        .foregroundStyle(Palette.danger)
                        .textSelection(.enabled)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 16)
                }
                // An artifact published without a card (a routine run, another bot's request) has nothing to reply to.
                if !presenting, let artifact, artifact.entryId != nil {
                    Composer(botId: botId, replyingTo: .constant(nil), artifact: artifact)
                }
            }
        }
        .background(presenting ? Color.black : Palette.background)
        .overlay(alignment: .topTrailing) {
            if presenting { presentControls.padding(12) }
        }
        .onAppear {
            model.loadArtifact(target.id, botId: botId)
            Task { await model.loadViewerPreferences() }
        }
        .onChange(of: model.artifacts.newest(target.id)) {
            model.loadArtifact(target.id, botId: botId)
            slideIndex = 0
            tweaks = []
            viewerError = nil
        }
        .codyncSheet(item: $renaming) { ArtifactRenameSheet(artifact: $0) }
        .codyncSheet(item: $versions) { ArtifactVersionsSheet(artifact: $0) }
        .codyncSheet(item: $publicLink) { ArtifactPublicLinkSheet(artifact: $0) }
        .codyncSheet(isPresented: $comments) {
            if let artifact { ArtifactCommentsSheet(artifact: artifact) }
        }
        .codyncSheet(item: $linked) { ArtifactView(target: $0) }
        .artifactShareSheet($sharing)
        .tracked(.screenViewed(.artifact))
        .codyncDialog("Watermark",
                      isPresented: Binding(get: { watermarking != nil }, set: { if !$0 { watermarking = nil } }),
                      message: "A short label the viewer and exported PDF or PNG keep in a corner. Leave it empty to remove it.",
                      field: DialogField("Draft", text: $watermarkText)) {
            let target = watermarking
            return [DialogAction("Save") {
                guard let target else { return }
                saveWatermark(target, text: watermarkText)
            }]
        }
        .codyncDialog("Something went wrong",
                      isPresented: Binding(get: { shareError != nil }, set: { if !$0 { shareError = nil } }),
                      message: shareError, cancel: "OK") { [] }
        .codyncDialog("Delete artifact?", isPresented: Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } }),
                      message: "Its cards stay in the chat. Its versions go too, and this can't be undone.") {
            [DialogAction("Delete artifact", destructive: true) {
                guard let target = deleting else { return }
                remove(target)
            }]
        }
    }

    private var header: some View {
        ScreenHeader {
            IconButton("Close artifact", systemImage: "xmark") { dismiss() }
        } title: {
            Button { renaming = artifact } label: {
                VStack(spacing: 1) {
                    HStack(spacing: 4) {
                        Text(title)
                            .font(.body.weight(.semibold))
                            .foregroundStyle(Palette.text)
                            .lineLimit(1)
                        if artifact?.pinned == true {
                            Image(systemName: "pin.fill").font(.caption2).foregroundStyle(Palette.secondary)
                        }
                    }
                    if let line = artifact?.provenanceLine {
                        Text(line)
                            .font(.caption2)
                            .foregroundStyle(Palette.tertiary)
                            .lineLimit(1)
                    }
                    if let signature = artifact?.signature {
                        Text("Signed by this computer · \(signature.algorithm)")
                            .font(.caption2)
                            .foregroundStyle(Palette.tertiary)
                            .lineLimit(1)
                    }
                }
                .padding(.horizontal, 84)
            }
            .buttonStyle(PressScale())
            .disabled(artifact == nil)
            .accessibilityHint(L10n.tr("Rename artifact"))
        } trailing: {
            DropdownMenu {
                ArtifactDevice.allCases.map { choice in
                    MenuItem(choice.label, selected: choice == device) { deviceRaw = choice.rawValue }
                }
            } label: {
                Image(systemName: "iphone")
                    .font(.system(size: 17, weight: .medium))
                    .foregroundStyle(Palette.secondary)
                    .frame(width: 36, height: 36)
                    .contentShape(Rectangle())
            }
            .accessibilityLabel(L10n.tr("View in"))
            IconButton("Share artifact", systemImage: "square.and.arrow.up") { share() }
                .disabled(model.artifacts.html[target.id] == nil)
            if let artifact {
                DropdownMenu {
                    [MenuItem("Implement this design", icon: "wrench.and.screwdriver") { implement(artifact) },
                     MenuItem("Comments", icon: "text.bubble") { comments = true },
                     MenuItem("Annotate", icon: "pencil.tip") { beginInk() },
                     MenuItem("Save as HTML", icon: "arrow.down.doc") { export(artifact) },
                     MenuItem("Save as PDF", icon: "doc.richtext") { export(artifact, format: .pdf) },
                     MenuItem("Save as PNG", icon: "photo") { export(artifact, format: .png) },
                     MenuItem("Public link…", icon: "link") { publicLink = artifact },
                     MenuItem(artifact.watermark == nil ? "Watermark…" : "Change watermark…", icon: "textformat.abc") {
                         watermarkText = artifact.watermark ?? ""
                         watermarking = artifact
                     },
                     MenuItem("Present", icon: "play.rectangle") { presenting = true },
                     MenuItem("Reduce motion", icon: "cursorarrow.motionlines", selected: model.viewerReducedMotion) {
                         toggleReduceMotion()
                     },
                     MenuItem("Sign artifact", icon: "checkmark.seal") { sign(artifact) },
                     MenuItem(artifact.pinned ? "Unpin" : "Pin", icon: "pin") { pin(artifact) },
                     MenuItem("Versions", icon: "clock.arrow.circlepath") { versions = artifact },
                     MenuItem("Delete artifact", icon: "trash", destructive: true) { deleting = artifact }]
                        + (artifact.signature == nil ? [MenuItem]() : [MenuItem("Check signature", icon: "checkmark.shield") { verify(artifact) }])
                } label: {
                    Image(systemName: "ellipsis")
                        .font(.system(size: 17, weight: .medium))
                        .foregroundStyle(Palette.secondary)
                        .frame(width: 36, height: 36)
                        .contentShape(Rectangle())
                }
                .accessibilityLabel(L10n.tr("More actions"))
            }
        }
    }

    @ViewBuilder private var content: some View {
        let html = model.artifacts.html[target.id]
        VStack(spacing: 0) {
            if !slides.isEmpty && !presenting {
                ArtifactDeckRail(slides: slides, index: $slideIndex, approved: { artifact?.isSlideApproved($0) })
            }
            stage(html)
            if !tweaks.isEmpty {
                ArtifactTweaksPanel(tweaks: $tweaks) { tweak, value in
                    guard let index = tweaks.firstIndex(where: { $0.id == tweak.id }) else { return }
                    tweaks[index].value = value
                }
                .frame(maxWidth: .infinity, alignment: .trailing)
            }
            if !slides.isEmpty {
                ArtifactDeckNotes(slide: slides.indices.contains(slideIndex) ? slides[slideIndex] : nil)
                if !presenting {
                    ArtifactDeckApproval(approved: artifact?.isSlideApproved(slideIndex) ?? false, busy: approvingSlide) {
                        approveSlide()
                    }
                }
            }
        }
        .animation(Motion.reduced(Motion.fade, reduceMotion), value: html?.updatedAt)
    }

    @ViewBuilder private func stage(_ html: ArtifactCache.HTML?) -> some View {
        ZStack {
            if let html {
                ArtifactDeviceFrame(device: presenting ? .none : device) {
                    ArtifactWebView(artifactId: target.id, html: html,
                                    slide: slides.isEmpty ? nil : slideIndex + 1,
                                    onSwipe: slides.isEmpty ? nil : moveSlide,
                                    tweaks: tweaks,
                                    reducedMotion: model.viewerReducedMotion,
                                    watermark: artifact?.watermark,
                                    onTweaks: { tweaks = $0 },
                                    onOpenArtifact: { openLink($0) },
                                    onFetch: { url, method, body in
                                        try await model.artifactFetch(botId: artifact?.botId ?? botId,
                                                                      url: url, method: method, body: body)
                                    },
                                    onForm: { values in send(form: values) },
                                    onError: { viewerError = $0 },
                                    onReady: { webView = $0 })
                }
                .transition(.opacity)
                if inking {
                    ArtifactInkOverlay(background: inkBackground, onCancel: closeInk) { note, png in
                        addInkComment(note: note, png: png)
                    }
                    .transition(.opacity)
                }
            } else if let failure = model.artifacts.failures[target.id] {
                VStack(spacing: 6) {
                    Text(L10n.tr("Couldn't open the artifact")).font(.headline).foregroundStyle(Palette.text)
                    Text(L10n.tr(failure)).font(.subheadline).foregroundStyle(Palette.secondary).textSelection(.enabled)
                }
                .multilineTextAlignment(.center)
                .padding(24)
            } else {
                Spinner(size: 20)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    /// One slide forward (`1`) or back (`-1`), from a swipe or a slide in the rail.
    private func moveSlide(_ step: Int) {
        slideIndex = min(max(slideIndex + step, 0), max(slides.count - 1, 0))
    }

    /// Presentation: the artifact alone, with a way out and the slides' arrows over it.
    private var presentControls: some View {
        HStack(spacing: 8) {
            if !slides.isEmpty {
                IconButton("Previous slide", systemImage: "chevron.left") { moveSlide(-1) }
                Text("\(slideIndex + 1) / \(slides.count)")
                    .font(.caption)
                    .foregroundStyle(.white)
                IconButton("Next slide", systemImage: "chevron.right") { moveSlide(1) }
            }
            IconButton("Exit presentation", systemImage: "xmark") { presenting = false }
        }
        .padding(6)
        .background(.black.opacity(0.55), in: Capsule())
    }

    /// A form the artifact filled in: sent as the user's message, quoting its card. Without a card there is nothing to
    /// reply to, so the viewer says so instead of inventing one.
    private func send(form values: [String: JSONSample]) {
        guard let artifact else {
            viewerError = "The artifact is still loading"
            return
        }
        guard artifact.replyQuote != nil else {
            viewerError = "This artifact has no card to answer"
            return
        }
        viewerError = nil
        model.sendForm(values, artifact: artifact)
    }

    /// Stills the artifact's own animation and transitions, or lets it run (`setViewerPreferences`).
    private func toggleReduceMotion() {
        Task {
            do {
                try await model.setReducedMotion(!model.viewerReducedMotion)
            } catch {
                viewerError = error.localizedDescription
            }
        }
    }

    /// Sets the artifact's corner label, or removes it with an empty text (`watermarkArtifact`).
    private func saveWatermark(_ artifact: Artifact, text: String) {
        Task {
            do {
                try await model.watermarkArtifact(artifact, text: text)
            } catch {
                viewerError = error.localizedDescription
            }
        }
    }

    /// Signs the version shown with this computer's identity (`signArtifact`).
    private func sign(_ artifact: Artifact) {
        Task {
            do {
                try await model.signArtifact(artifact)
            } catch {
                viewerError = error.localizedDescription
            }
        }
    }

    /// Whether the version shown still matches its signature (`verifyArtifact`).
    private func verify(_ artifact: Artifact) {
        Task {
            do {
                let answer = try await model.verifyArtifact(artifact)
                viewerError = answer.valid ? nil : answer.reason
            } catch {
                viewerError = error.localizedDescription
            }
        }
    }

    /// A `codync://artifact/<id>` link inside the artifact: that artifact opens, whatever chat it belongs to.
    private func openLink(_ id: String) {
        Task {
            do {
                let artifact = try await model.resolveArtifact(id)
                linked = ArtifactTarget(botId: artifact.botId, id: artifact.id, title: artifact.title)
            } catch {
                shareError = error.localizedDescription
            }
        }
    }

    private func share() {
        Task {
            do {
                sharing = ArtifactFile(url: try await model.artifactFile(target.id, botId: botId))
            } catch {
                shareError = error.localizedDescription
            }
        }
    }

    /// Asks the computer for the artifact's HTML (`exportArtifact`) or a rendered PDF/PNG (`exportArtifactFile`) while
    /// its Live Activity shows the request.
    private func export(_ artifact: Artifact, format: ArtifactFileFormat? = nil) {
        Task {
            do {
                let url: URL
                if let format {
                    url = try await model.exportArtifactFile(artifact, format: format)
                } else {
                    url = try await model.exportArtifact(artifact)
                }
                sharing = ArtifactFile(url: url)
            } catch {
                shareError = error.localizedDescription
            }
        }
    }

    /// Snapshots what the artifact shows now, then puts the PencilKit sheet over it.
    private func beginInk() {
        guard let webView else {
            inkBackground = nil
            inking = true
            return
        }
        webView.takeSnapshot(with: nil) { image, _ in
            inkBackground = image
            inking = true
        }
    }

    private func closeInk() {
        inking = false
        inkBackground = nil
    }

    /// Adds the annotated frame as a comment's `shot`; the bot reads it with the note as a surgical edit.
    private func addInkComment(note: String, png: Data) {
        guard let artifact else { closeInk(); return }
        let text = note.isEmpty ? L10n.tr("Annotated screenshot") : note
        let shot = png.base64EncodedString()
        closeInk()
        Task {
            do {
                _ = try await model.addArtifactComment(artifact, selector: "body", text: text, shot: shot)
            } catch {
                shareError = error.localizedDescription
            }
        }
    }

    /// Pins the artifact to the top of the Library, or unpins it.
    private func pin(_ artifact: Artifact) {
        Task {
            do {
                try await model.pinArtifact(artifact, pinned: !artifact.pinned)
            } catch {
                shareError = error.localizedDescription
            }
        }
    }

    /// Approves the slide shown (`setSlideApproval`); the deck is approved once every slide is.
    private func approveSlide() {
        guard let artifact, slides.indices.contains(slideIndex) else { return }
        approvingSlide = true
        Task {
            defer { approvingSlide = false }
            do {
                try await model.setSlideApproval(artifact, index: slideIndex)
            } catch {
                shareError = error.localizedDescription
            }
        }
    }

    /// Sends the artifact to its bot as the spec for the code it should become, in that bot's own chat, and closes the
    /// viewer. The bot's own tools make the branch, run the checks and open the PR.
    private func implement(_ artifact: Artifact) {
        model.send(artifact.implementationPrompt, to: artifact.botId)
        dismiss()
    }

    /// Deletes the artifact and its versions (its cards stay in the chat), then closes its viewer.
    private func remove(_ artifact: Artifact) {
        Task {
            do {
                try await model.deleteArtifact(artifact)
                dismiss()
            } catch {
                shareError = error.localizedDescription
            }
        }
    }
}
