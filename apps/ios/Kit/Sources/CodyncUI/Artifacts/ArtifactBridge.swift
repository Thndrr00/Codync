import Foundation

/// What a viewer adds to an artifact's own document, as the desktop app does in `main/artifacts.ts`: the
/// `window.codyncFetch` bridge that asks the viewer (and the host) for live data, the style that stills the artifact's
/// own animation and transitions, and the watermark label. The artifact keeps its own origin and never reaches the
/// host except through these messages.
enum ArtifactBridge {
    /// The script message handler a viewer's `codyncFetch` and form messages arrive on.
    static let handler = "codync"

    /// Stops the artifact's own animation and transitions, wherever they were declared (`viewerPreferences`).
    static let reducedMotionStyle =
        "<style id=\"codync-reduce-motion\">*{animation:none!important;transition:none!important}</style>"

    /// The page's bridge: `codyncFetch` posts a request to the viewer, which asks the host (`artifactFetch`) and settles
    /// the promise with `__codyncFetchResult`. A form the page posts to itself is passed on the same way. Only the page
    /// itself is heard; a frame inside the artifact goes nowhere.
    static let script = """
        <script>(function () {
          if (window.codyncFetch) return;
          var next = 0, waiting = {};
          function post(message) { window.webkit.messageHandlers.codync.postMessage(message); }
          window.codyncFetch = function (url, options) {
            options = options || {};
            var requestId = String(++next) + '-' + Math.random().toString(36).slice(2);
            return new Promise(function (resolve, reject) {
              waiting[requestId] = { resolve: resolve, reject: reject };
              post({ type: 'codync:fetch', requestId: requestId, url: String(url),
                method: options.method || 'GET', body: options.body });
              setTimeout(function () {
                if (!waiting[requestId]) return;
                delete waiting[requestId];
                reject(new Error('The request took too long'));
              }, 30000);
            });
          };
          window.__codyncFetchResult = function (data) {
            var pending = waiting[data.requestId];
            if (!pending) return;
            delete waiting[data.requestId];
            if (data.error) pending.reject(new Error(String(data.error)));
            else pending.resolve(data.json !== undefined ? data.json : data.text);
          };
          window.addEventListener('message', function (event) {
            if (event.source !== window) return;
            var data = event.data;
            if (!data || typeof data !== 'object') return;
            if (data.type === 'codync:form') post({ type: 'codync:form', values: data.values });
          });
        })();</script>
        """

    /// The artifact's HTML with `extras` placed just inside its `<head>` (or right after the doctype when it has none)
    /// and, with a watermark, the corner label just before `</body>` so it draws over the page and into an export.
    static func document(_ html: String, bridge: Bool, reducedMotion: Bool, watermark: String?) -> String {
        let script = bridge && !html.contains("codyncFetch") ? Self.script : ""
        let extras = script + (reducedMotion ? reducedMotionStyle : "")
        var output = extras.isEmpty ? html : inserting(extras, into: html)
        if let watermark, !watermark.isEmpty { output = inserting(watermarkMarkup(watermark), before: "</body", in: output) }
        return output
    }

    /// The fixed corner label: what `watermarkArtifact` stored, drawn by the page whatever its own styles do.
    private static func watermarkMarkup(_ text: String) -> String {
        let escaped = text
            .replacingOccurrences(of: "&", with: "&amp;")
            .replacingOccurrences(of: "<", with: "&lt;")
            .replacingOccurrences(of: ">", with: "&gt;")
            .replacingOccurrences(of: "\"", with: "&quot;")
        let style = ".codync-watermark{position:fixed;right:12px;bottom:12px;z-index:2147483647;"
            + "pointer-events:none;font:500 11px/1.4 ui-sans-serif,-apple-system,\"Segoe UI\",Roboto,Helvetica,Arial,sans-serif;"
            + "letter-spacing:.04em;text-transform:uppercase;color:rgba(0,0,0,.55);background:rgba(255,255,255,.82);"
            + "border-radius:999px;padding:3px 8px;box-shadow:0 1px 4px rgba(0,0,0,.12)}"
        return "<style id=\"codync-watermark-style\">\(style)</style>"
            + "<div class=\"codync-watermark\" role=\"note\">\(escaped)</div>"
    }

    private static func inserting(_ extras: String, into html: String) -> String {
        let at = afterTag("<head", in: html) ?? afterTag("<!doctype", in: html) ?? html.startIndex
        return html.replacingCharacters(in: at..<at, with: extras)
    }

    private static func inserting(_ markup: String, before tag: String, in html: String) -> String {
        guard let range = html.range(of: tag, options: .caseInsensitive) else { return html + markup }
        return html.replacingCharacters(in: range.lowerBound..<range.lowerBound, with: markup)
    }

    private static func afterTag(_ tag: String, in html: String) -> String.Index? {
        guard let range = html.range(of: tag, options: .caseInsensitive),
              let close = html[range.lowerBound...].firstIndex(of: ">") else { return nil }
        return html.index(after: close)
    }
}
