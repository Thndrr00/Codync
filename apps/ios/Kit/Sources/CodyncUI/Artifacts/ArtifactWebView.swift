import CodyncKit
import SwiftUI
import UIKit
import WebKit

/// An artifact's HTML in a web view of its own: its scripts run, nothing of the app is reachable from it, and what it
/// opens goes to the browser. Each artifact has an origin of its own, so what it keeps (a tracker's ticks) stays its own.
struct ArtifactWebView: UIViewRepresentable {
    let artifactId: String
    let html: ArtifactCache.HTML
    /// A deck's slide to scroll to (its `#slide-<n>` anchor); nil leaves the artifact where it is.
    var slide: Int? = nil
    /// A deck's swipe: 1 for the next slide, -1 for the previous one.
    var onSwipe: ((Int) -> Void)? = nil
    /// The chat card's preview: no touches, and the artifact opens nothing.
    var interactive = true
    /// The viewer's live tweaks: their values go back into the artifact after each change.
    var tweaks: [ArtifactTweak] = []
    /// The viewers' motion choice (`viewerPreferences`): the artifact's own animation and transitions stop.
    var reducedMotion = false
    /// The artifact's corner label (`watermarkArtifact`); cards leave it out, as on the desktop.
    var watermark: String? = nil
    /// The manifest an artifact announced (`window.codyncTweaks`), once it is ready.
    var onTweaks: (([ArtifactTweak]) -> Void)? = nil
    /// A `codync://artifact/<id>` link inside the artifact was followed: that artifact opens in the viewer.
    var onOpenArtifact: ((String) -> Void)? = nil
    /// A URL the artifact asked for (`window.codyncFetch`): the viewer fetches it through the host.
    var onFetch: ((_ url: String, _ method: String?, _ body: JSONSample?) async throws -> ArtifactFetchAnswer)? = nil
    /// The artifact posted a form (`{type: "codync:form", values}`) to be sent as the user's message.
    var onForm: (([String: JSONSample]) -> Void)? = nil
    /// The artifact's message couldn't be handled (a form without values, say).
    var onError: ((String) -> Void)? = nil
    /// The web view, once it exists: the viewer snapshots it before drawing ink over the artifact.
    var onReady: (@MainActor (WKWebView) -> Void)? = nil

    func makeCoordinator() -> Coordinator { Coordinator() }

    func makeUIView(context: Context) -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.userContentController.addUserScript(Self.viewport)
        // A card is still and answers nothing; only the viewer's page reaches the app.
        if interactive { configuration.userContentController.add(context.coordinator, name: ArtifactBridge.handler) }
        let view = WKWebView(frame: .zero, configuration: configuration)
        view.navigationDelegate = context.coordinator
        view.uiDelegate = context.coordinator
        context.coordinator.view = view
        for direction in [UISwipeGestureRecognizer.Direction.left, .right] {
            let swipe = UISwipeGestureRecognizer(target: context.coordinator, action: #selector(Coordinator.swiped(_:)))
            swipe.direction = direction
            // The slide's own controls and scrolling keep their touches.
            swipe.cancelsTouchesInView = false
            view.addGestureRecognizer(swipe)
        }
        onReady?(view)
        return view
    }

    func updateUIView(_ view: WKWebView, context: Context) {
        let coordinator = context.coordinator
        coordinator.interactive = interactive
        coordinator.slide = slide
        coordinator.onSwipe = interactive ? onSwipe : nil
        coordinator.tweaks = tweaks
        coordinator.onTweaks = onTweaks
        coordinator.onOpenArtifact = interactive ? onOpenArtifact : nil
        coordinator.onFetch = interactive ? onFetch : nil
        coordinator.onForm = interactive ? onForm : nil
        coordinator.onError = onError
        view.isUserInteractionEnabled = interactive
        let origin = Self.origin(artifactId)
        // A changed motion choice or watermark is a different document, as a new version is.
        let shown = "\(artifactId)@\(html.updatedAt)@\(reducedMotion ? 1 : 0)@\(watermark ?? "")"
        guard coordinator.shown != shown else {
            coordinator.scroll(view)
            coordinator.apply(tweaks, in: view)
            return
        }
        coordinator.shown = shown
        coordinator.origin = origin?.host
        coordinator.resetScroll()
        coordinator.resetTweaks()
        let text = ArtifactBridge.document(html.text, bridge: interactive, reducedMotion: reducedMotion, watermark: watermark)
        view.loadHTMLString(text, baseURL: origin)
        coordinator.scroll(view)
    }

    static func dismantleUIView(_ view: WKWebView, coordinator: Coordinator) {
        view.configuration.userContentController.removeScriptMessageHandler(forName: ArtifactBridge.handler)
    }

    /// Never resolves: relative links go nowhere, and the artifact gets an origin to keep its storage under.
    static func origin(_ artifactId: String) -> URL? {
        URL(string: "https://\(artifactId.lowercased()).artifact.codync.invalid/")
    }

    /// An artifact written without a viewport would lay out 980 points wide and show tiny on a phone.
    private static let viewport = WKUserScript(source: """
        if (!document.querySelector('meta[name="viewport"]')) {
          const meta = document.createElement('meta');
          meta.name = 'viewport';
          meta.content = 'width=device-width, initial-scale=1';
          document.head.appendChild(meta);
        }
        """, injectionTime: .atDocumentEnd, forMainFrameOnly: true)

    @MainActor final class Coordinator: NSObject, WKNavigationDelegate, WKUIDelegate, WKScriptMessageHandler {
        weak var view: WKWebView?
        var interactive = true
        var shown: String?
        var origin: String?
        var slide: Int?
        var onSwipe: ((Int) -> Void)?
        var tweaks: [ArtifactTweak] = []
        var onTweaks: (([ArtifactTweak]) -> Void)?
        var onOpenArtifact: ((String) -> Void)?
        var onFetch: ((_ url: String, _ method: String?, _ body: JSONSample?) async throws -> ArtifactFetchAnswer)?
        var onForm: (([String: JSONSample]) -> Void)?
        var onError: ((String) -> Void)?
        /// What each tweak's value was when it last went into the artifact, so unchanged ones aren't sent again.
        private var applied: [String: String] = [:]
        private var scrolled: Int?

        /// The viewer's bridge: a live-data request or a form the artifact posted.
        func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
            guard message.name == ArtifactBridge.handler, message.frameInfo.isMainFrame,
                  let body = message.body as? [String: Any], let type = body["type"] as? String else { return }
            switch type {
            case "codync:fetch": fetch(body)
            case "codync:form": form(body)
            default: break
            }
        }

        /// Asks the host for the artifact's URL (`artifactFetch`) and posts the answer back into the page.
        private func fetch(_ body: [String: Any]) {
            guard let requestId = body["requestId"] as? String, let url = body["url"] as? String else { return }
            guard onFetch != nil else {
                reply(["requestId": requestId, "error": "This artifact can't load live data here."])
                return
            }
            let method = (body["method"] as? String).flatMap { $0.isEmpty ? nil : $0 }
            let payload = body["body"].flatMap { JSONSample(any: $0) }
            Task { @MainActor [weak self] in
                await self?.fetchAndReply(url: url, method: method, payload: payload, requestId: requestId)
            }
        }

        private func fetchAndReply(url: String, method: String?, payload: JSONSample?, requestId: String) async {
            guard let onFetch else { return }
            do {
                let answer = try await onFetch(url, method, payload)
                reply(answer, requestId: requestId)
            } catch {
                reply(["requestId": requestId, "error": error.localizedDescription])
            }
        }

        /// The artifact's form values: one flat object of text, numbers, booleans or null, sent as the user's message.
        private func form(_ body: [String: Any]) {
            guard let raw = body["values"] as? [String: Any], !raw.isEmpty else {
                onError?("The form sent no values")
                return
            }
            var values: [String: JSONSample] = [:]
            for (name, value) in raw {
                guard let value = Self.formValue(value) else {
                    onError?("The form sent a value this app can't send")
                    return
                }
                values[name] = value
            }
            onForm?(values)
        }

        private static func formValue(_ value: Any) -> JSONSample? {
            switch value {
            case let text as String: return .string(text)
            case let flag as Bool: return .bool(flag)
            case let number as Int: return .int(number)
            case let number as Double: return .double(number)
            case is NSNull: return .null
            default: return nil
            }
        }

        private func reply(_ answer: ArtifactFetchAnswer, requestId: String) {
            var payload: [String: Any] = [
                "requestId": requestId,
                "status": answer.status,
                "contentType": answer.contentType,
                "bytes": answer.bytes,
            ]
            if let json = answer.json { payload["json"] = json.json }
            if let text = answer.text { payload["text"] = text }
            reply(payload)
        }

        /// Settles the page's promise: `{status, contentType, bytes, json? | text?}`, or a one-sentence error.
        private func reply(_ body: [String: Any]) {
            guard let data = try? JSONSerialization.data(withJSONObject: body),
                  let json = String(data: data, encoding: .utf8) else { return }
            view?.evaluateJavaScript("window.__codyncFetchResult(\(json))", completionHandler: nil)
        }

        @objc func swiped(_ recognizer: UISwipeGestureRecognizer) {
            onSwipe?(recognizer.direction == .left ? 1 : -1)
        }

        func resetScroll() {
            scrolled = nil
        }

        func resetTweaks() {
            applied = [:]
        }

        /// Reads the artifact's `window.codyncTweaks`, retrying while its scripts settle, and reports it once.
        func readTweaks(_ view: WKWebView, attempts: Int = 12) {
            guard interactive else { return }
            let version = shown
            Task { @MainActor [weak self, weak view] in
                guard let self, let view, let version, self.shown == version else { return }
                let json = await Self.manifest(in: view)
                guard self.shown == version else { return }
                if let json {
                    let list = ArtifactTweak.list(from: json)
                    if !list.isEmpty {
                        // The artifact already shows these values: they don't go back into it.
                        for tweak in list { self.applied[tweak.id] = Self.fingerprint(tweak.value) }
                        self.onTweaks?(list)
                        return
                    }
                }
                guard attempts > 1 else { return }
                try? await Task.sleep(for: .milliseconds(250))
                guard self.shown == version else { return }
                self.readTweaks(view, attempts: attempts - 1)
            }
        }

        /// The manifest as JSON, read with `evaluateJavaScript`; nil before the artifact sets it.
        private static func manifest(in view: WKWebView) async -> String? {
            await withCheckedContinuation { continuation in
                view.evaluateJavaScript("window.codyncTweaks ? JSON.stringify(window.codyncTweaks) : null") { result, _ in
                    continuation.resume(returning: result as? String)
                }
            }
        }

        /// Posts each tweak whose value changed into the artifact (`{type: "codync:tweak", id, value}`), no reload.
        func apply(_ tweaks: [ArtifactTweak], in view: WKWebView) {
            guard interactive, shown != nil else { return }
            for tweak in tweaks {
                let value = Self.fingerprint(tweak.value)
                guard applied[tweak.id] != value else { continue }
                applied[tweak.id] = value
                let payload: [String: Any] = ["type": "codync:tweak", "id": tweak.id, "value": tweak.value.json]
                guard let data = try? JSONSerialization.data(withJSONObject: payload),
                      let json = String(data: data, encoding: .utf8) else { continue }
                view.evaluateJavaScript("window.postMessage(\(json), '*')", completionHandler: nil)
            }
        }

        private static func fingerprint(_ value: ArtifactTweakValue) -> String {
            switch value {
            case .number(let number): return "n:\(number)"
            case .text(let text): return "s:\(text)"
            case .flag(let flag): return "b:\(flag)"
            }
        }

        /// Scrolls to a deck's slide (`#slide-<n>`, or a `[data-slide]`) once the document is there, and again when the
        /// slide changes. The artifact keeps its own scrolling otherwise.
        func scroll(_ view: WKWebView) {
            guard let slide, slide > 0, scrolled != slide, !view.isLoading else { return }
            scrolled = slide
            let find = "document.getElementById('slide-\(slide)') || document.querySelector('[data-slide=\"\(slide)\"]')"
            view.evaluateJavaScript("(function(){var e=\(find);if(e)e.scrollIntoView();})()", completionHandler: nil)
        }

        func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
            scroll(webView)
            readTweaks(webView)
            apply(tweaks, in: webView)
        }

        func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                     decisionHandler: @escaping @MainActor @Sendable (WKNavigationActionPolicy) -> Void) {
            decisionHandler(policy(for: action))
        }

        /// The artifact's own document (its #anchors too) and the frames it embeds load here; a link the user follows
        /// goes to the browser instead, and the artifact sending itself elsewhere goes nowhere.
        private func policy(for action: WKNavigationAction) -> WKNavigationActionPolicy {
            guard let url = action.request.url else { return .cancel }
            // A link inside an artifact to another artifact moves the viewer to it, in its own chat.
            if action.navigationType == .linkActivated, let id = artifactLinkId(url) {
                onOpenArtifact?(id)
                return .cancel
            }
            if (origin != nil && url.host == origin) || url.scheme == "about" { return .allow }
            let followed = action.navigationType == .linkActivated
            if action.targetFrame?.isMainFrame == false, !followed { return .allow }
            if followed { leave(to: url) }
            return .cancel
        }

        /// `target="_blank"` and `window.open` (WebKit lets a script open one only from a tap).
        func webView(_ webView: WKWebView, createWebViewWith configuration: WKWebViewConfiguration,
                     for action: WKNavigationAction, windowFeatures: WKWindowFeatures) -> WKWebView? {
            if let url = action.request.url {
                if let id = artifactLinkId(url) { onOpenArtifact?(id) } else { leave(to: url) }
            }
            return nil
        }

        /// Web, mail and phone links only, as on Android: another app's scheme goes nowhere.
        private func leave(to url: URL) {
            guard interactive, let scheme = url.scheme?.lowercased(), ["http", "https", "mailto", "tel"].contains(scheme)
            else { return }
            UIApplication.shared.open(url)
        }
    }
}
