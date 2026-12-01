import CodyncKit
import SwiftUI
import UIKit
import WebKit

/// A service's own page inside Codync (Android `ServiceBrowser`): the app's session, or one of its
/// own kept for that service, so the person chooses between signing in as Codync already is and the
/// service's own account without leaving the app. The service's pages, and the sign-in pages it
/// sends you to, stay here; mail and phone links open in their app.
struct ServiceBrowser: View {
    let service: ServiceCatalog.Service

    @Environment(\.openURL) private var openURL
    @State private var session: Session
    @State private var controller = ServiceWebController()

    /// How the page signs in: the session the app already has, or the service's own account.
    enum Session: String, Hashable, Identifiable {
        case app
        case own
        var id: String { rawValue }
    }

    init(service: ServiceCatalog.Service) {
        self.service = service
        _session = State(initialValue: service.auth == "app" ? .app : .own)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            ModalHeader(service.name) {
                if controller.canGoBack {
                    IconButton("Back", systemImage: "chevron.left") { controller.back() }
                }
                ChoicePicker(selection: $session, options: [
                    (.app, L10n.tr("Codync's")),
                    (.own, L10n.tr("Its own")),
                ])
                IconButton("Open in browser", systemImage: "safari") {
                    if let url = service.url.flatMap(URL.init(string:)) { openURL(url) }
                }
            }
            Text(session == .app
                 ? L10n.tr("The session Codync already has: a service signed in here stays signed in.")
                 : L10n.tr("A session kept for this service alone, so its own account stays apart from the app's."))
                .font(.caption)
                .foregroundStyle(Palette.secondary)
                .padding(.horizontal, 20)
            if let failure = controller.failure {
                HStack(spacing: 8) {
                    Text(failure)
                        .font(.footnote)
                        .foregroundStyle(Palette.danger)
                    Spacer(minLength: 0)
                    Button(L10n.tr("Try again")) { controller.reload() }
                        .buttonStyle(SecondaryButtonStyle())
                        .controlSize(.small)
                }
                .padding(.horizontal, 20)
            }
            if let url = service.url.flatMap(URL.init(string:)) {
                ServiceWebView(url: url, store: store, controller: controller)
                    .id(session)
                    .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                    .padding(.horizontal, 16)
                    .padding(.bottom, 16)
            } else {
                Text(L10n.tr("This service has no address yet. Add it in Settings, Services, on the computer."))
                    .font(.body)
                    .foregroundStyle(Palette.secondary)
                    .padding(20)
                Spacer(minLength: 0)
            }
        }
    }

    /// The app's own store, or a persistent store of this service's own (iOS 17's per-service stores).
    private var store: WKWebsiteDataStore {
        guard session == .own else { return .default() }
        let key = "service.store.\(service.id)"
        let defaults = UserDefaults.standard
        let identifier = defaults.string(forKey: key).flatMap(UUID.init(uuidString:)) ?? {
            let created = UUID()
            defaults.set(created.uuidString, forKey: key)
            return created
        }()
        return WKWebsiteDataStore(forIdentifier: identifier)
    }
}

/// The service's page in a web view with the chosen store, and where its back and error state live.
@MainActor @Observable final class ServiceWebController {
    weak var webView: WKWebView?
    /// Where the page starts, so trying again after a failure goes back to the service.
    var start: URL?
    var canGoBack = false
    var failure: String?

    func back() { webView?.goBack() }

    func reload() {
        failure = nil
        if let start { webView?.load(URLRequest(url: start)) } else { webView?.reload() }
    }
}

private struct ServiceWebView: UIViewRepresentable {
    let url: URL
    let store: WKWebsiteDataStore
    let controller: ServiceWebController

    func makeCoordinator() -> Coordinator { Coordinator(url: url, controller: controller) }

    func makeUIView(context: Context) -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.websiteDataStore = store
        let view = WKWebView(frame: .zero, configuration: configuration)
        view.navigationDelegate = context.coordinator
        view.uiDelegate = context.coordinator
        view.allowsBackForwardNavigationGestures = true
        controller.start = url
        controller.webView = view
        view.load(URLRequest(url: url))
        return view
    }

    func updateUIView(_ view: WKWebView, context: Context) {}

    @MainActor final class Coordinator: NSObject, WKNavigationDelegate, WKUIDelegate {
        let url: URL
        let controller: ServiceWebController

        init(url: URL, controller: ServiceWebController) {
            self.url = url
            self.controller = controller
        }

        func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                     decisionHandler: @escaping @MainActor @Sendable (WKNavigationActionPolicy) -> Void) {
            guard let target = action.request.url else { return decisionHandler(.cancel) }
            // Web, mail and phone links stay usable; another app's scheme goes nowhere.
            guard let scheme = target.scheme?.lowercased(), ["http", "https", "about"].contains(scheme) else {
                if ["mailto", "tel"].contains(target.scheme?.lowercased() ?? "") { UIApplication.shared.open(target) }
                return decisionHandler(.cancel)
            }
            // The service keeps its own pages; `target="_blank"` links open here rather than nowhere.
            if action.targetFrame == nil {
                webView.load(URLRequest(url: target))
                return decisionHandler(.cancel)
            }
            decisionHandler(.allow)
        }

        func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
            controller.canGoBack = webView.canGoBack
            controller.failure = nil
        }

        func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
            controller.canGoBack = webView.canGoBack
            controller.failure = error.localizedDescription
        }

        func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
            controller.failure = error.localizedDescription
        }
    }
}
