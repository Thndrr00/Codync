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
    @Environment(\.dismissModal) private var dismiss
    @State private var session: Session
    @State private var controller = ServiceWebController()
    /// The service's own store, resolved once: its identifier is kept in this phone.
    private let ownStore: WKWebsiteDataStore

    /// How the page signs in: the session the app already has, or the service's own account.
    /// The choice is kept for the service, so a phone starts where the last open left it.
    enum Session: String, Hashable, Identifiable {
        case app
        case own
        var id: String { rawValue }
    }

    @MainActor
    init(service: ServiceCatalog.Service) {
        self.service = service
        _session = State(initialValue: Self.storedSession(for: service.id))
        ownStore = Self.persistentStore(for: service.id)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            // As `PageHeader` on Android: the close on a sheet's first page, back once it has gone somewhere.
            if controller.canGoBack {
                ScreenHeader {
                    BackButton(action: controller.back)
                } title: {
                    title
                } trailing: {
                    actions
                    IconButton("Close", systemImage: "xmark") { dismiss() }
                }
            } else {
                ModalHeader(service.name) { actions }
            }
            Text(session == .app
                 ? L10n.tr("The session Codync already has: a service signed in here stays signed in.")
                 : L10n.tr("A session kept for this service alone, so its own account stays apart from the app's."))
                .font(.caption)
                .foregroundStyle(Palette.secondary)
                .padding(.horizontal, 20)
            Group {
                if session == .own, ServiceAddress.isLoopback(service.url) {
                    Text(L10n.tr("This opens on the computer; a phone cannot reach 127.0.0.1."))
                        .font(.caption)
                        .foregroundStyle(Palette.tertiary)
                        .padding(.horizontal, 20)
                        .transition(.opacity)
                }
            }
            .animation(Motion.fade, value: session)
            if let failure = controller.failure {
                HStack(spacing: 8) {
                    Text(failure)
                        .font(.footnote)
                        .foregroundStyle(Palette.danger)
                    Spacer(minLength: 0)
                    Button(L10n.tr("Try again")) { withAnimation(Motion.fade) { controller.reload() } }
                        .buttonStyle(SecondaryButtonStyle())
                        .controlSize(.small)
                }
                .padding(.horizontal, 20)
            }
            if let url = address {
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
        .onChange(of: session) { _, chosen in
            UserDefaults.standard.set(chosen.rawValue, forKey: Self.sessionKey(service.id))
        }
    }

    /// The page to show: its own address, or the one this computer knows for it.
    private var address: URL? {
        (service.url ?? service.defaultUrl).flatMap(URL.init(string:))
    }

    private var title: some View {
        Text(L10n.tr(service.name))
            .font(.body.weight(.semibold))
            .foregroundStyle(Palette.text)
            .lineLimit(1)
    }

    @ViewBuilder private var actions: some View {
        ChoicePicker(selection: $session, options: [
            (.app, L10n.tr("Codync's")),
            (.own, L10n.tr("Its own")),
        ])
        // A failure banner carries its own Try again.
        if controller.failure == nil {
            IconButton("Reload", systemImage: "arrow.clockwise") {
                withAnimation(Motion.fade) { controller.reload() }
            }
        }
        IconButton("Open in browser", systemImage: "safari") {
            if let url = address { openURL(url) }
        }
    }

    private var store: WKWebsiteDataStore {
        session == .own ? ownStore : .default()
    }

    /// The session this phone last chose for this service, so the next open starts with it.
    private static func storedSession(for id: String) -> Session {
        UserDefaults.standard.string(forKey: sessionKey(id))
            .flatMap { Session(rawValue: $0) } ?? .app
    }

    private static func sessionKey(_ id: String) -> String { "service.session.\(id)" }

    /// A persistent store of this service's own (iOS 17's per-service stores), kept across runs.
    @MainActor
    private static func persistentStore(for id: String) -> WKWebsiteDataStore {
        let key = "service.store.\(id)"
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

    func makeCoordinator() -> Coordinator { Coordinator(controller: controller) }

    func makeUIView(context: Context) -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.websiteDataStore = store
        let view = WKWebView(frame: .zero, configuration: configuration)
        view.navigationDelegate = context.coordinator
        view.uiDelegate = context.coordinator
        view.allowsBackForwardNavigationGestures = true
        // The controller outlives a session switch, so its page state starts clean here.
        controller.canGoBack = false
        controller.failure = nil
        controller.start = url
        controller.webView = view
        view.load(URLRequest(url: url))
        return view
    }

    func updateUIView(_ view: WKWebView, context: Context) {}

    @MainActor final class Coordinator: NSObject, WKNavigationDelegate, WKUIDelegate {
        let controller: ServiceWebController

        init(controller: ServiceWebController) {
            self.controller = controller
        }

        func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                     decisionHandler: @escaping @MainActor @Sendable (WKNavigationActionPolicy) -> Void) {
            guard let target = action.request.url else { return decisionHandler(.cancel) }
            let scheme = target.scheme?.lowercased()
            // Web, mail and phone links stay usable; another app's scheme goes nowhere.
            guard let scheme, ["http", "https", "about"].contains(scheme) else {
                if ["mailto", "tel"].contains(scheme ?? "") { UIApplication.shared.open(target) }
                return decisionHandler(.cancel)
            }
            // A new window's page opens here too, in `createWebViewWith`.
            decisionHandler(.allow)
        }

        /// `target="_blank"` and `window.open`: the service's page opens in this same web view.
        func webView(_ webView: WKWebView, createWebViewWith configuration: WKWebViewConfiguration,
                     for action: WKNavigationAction, windowFeatures: WKWindowFeatures) -> WKWebView? {
            if let target = action.request.url, ["http", "https", "about"].contains(target.scheme?.lowercased() ?? "") {
                webView.load(URLRequest(url: target))
            }
            return nil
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
